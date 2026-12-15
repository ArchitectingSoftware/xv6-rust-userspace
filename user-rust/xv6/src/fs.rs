//! Files, metadata and directories: a subset of `std::fs`.

use crate::error::check;
use crate::io::{self, RawFd, Read, Write};
use crate::path::CPath;
use crate::{Error, Result};
use core::fmt;
use core::ops::BitOr;
use xv6_sys::{self as sys, fcntl, fs::DIRSIZ, stat};

/// An open file descriptor that is closed automatically when dropped.
///
/// Compare user/ls.c, which has to remember close(fd) on every return path.
/// Here the compiler inserts the close, and because `File` can't be copied,
/// the same fd can never be closed twice.
#[derive(Debug)]
pub struct File {
    fd: RawFd,
}

/// Flags for [`File::open_with`], the `O_*` constants from kernel/fcntl.h.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenFlags(i32);

impl OpenFlags {
    pub const RDONLY: Self = Self(fcntl::O_RDONLY);
    pub const WRONLY: Self = Self(fcntl::O_WRONLY);
    pub const RDWR: Self = Self(fcntl::O_RDWR);
    pub const CREATE: Self = Self(fcntl::O_CREATE);
    pub const TRUNC: Self = Self(fcntl::O_TRUNC);
}

impl BitOr for OpenFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl File {
    /// Opens a file read-only.
    pub fn open(path: &str) -> Result<File> {
        Self::open_with(path, OpenFlags::RDONLY)
    }

    /// Creates a file for writing, truncating it if it exists.
    pub fn create(path: &str) -> Result<File> {
        Self::open_with(path, OpenFlags::CREATE | OpenFlags::WRONLY | OpenFlags::TRUNC)
    }

    pub fn open_with(path: &str, flags: OpenFlags) -> Result<File> {
        let path = CPath::new(path)?;
        let fd = check("open", unsafe { sys::open(path.as_ptr(), flags.0) })?;
        Ok(File { fd })
    }

    /// Returns this file's metadata (fstat).
    pub fn metadata(&self) -> Result<Metadata> {
        let mut st = sys::Stat::default();
        check("fstat", unsafe { sys::fstat(self.fd, &mut st) })?;
        Metadata::from_raw(st)
    }

    /// Turns an open directory into an iterator over its entries. Consumes
    /// the `File`, so the fd is closed when the iterator is dropped.
    pub fn read_dir(self) -> ReadDir {
        ReadDir { file: self, done: false }
    }

    /// Duplicates the file descriptor (dup).
    pub fn try_clone(&self) -> Result<File> {
        let fd = check("dup", unsafe { sys::dup(self.fd) })?;
        Ok(File { fd })
    }

    pub fn as_raw_fd(&self) -> RawFd {
        self.fd
    }

    /// Gives up ownership of the fd without closing it.
    pub fn into_raw_fd(self) -> RawFd {
        let fd = self.fd;
        core::mem::forget(self);
        fd
    }

    /// Takes ownership of an fd.
    ///
    /// # Safety
    /// `fd` must be open and owned by nothing else, or it will be closed twice.
    pub unsafe fn from_raw_fd(fd: RawFd) -> File {
        File { fd }
    }
}

impl Drop for File {
    fn drop(&mut self) {
        unsafe { sys::close(self.fd) };
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        io::read_fd(self.fd, buf)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        io::write_fd(self.fd, buf)
    }
}

impl fmt::Write for File {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

/// The kind of file, from `T_*` in kernel/stat.h. A C `short` can hold any
/// value; this enum can only hold the three that exist, and `match` makes
/// you handle all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum FileType {
    Dir = stat::T_DIR,
    File = stat::T_FILE,
    Device = stat::T_DEVICE,
}

/// File metadata, from `struct stat`.
#[derive(Debug, Clone, Copy)]
pub struct Metadata {
    file_type: FileType,
    dev: i32,
    ino: u32,
    nlink: i16,
    size: u64,
}

impl Metadata {
    fn from_raw(st: sys::Stat) -> Result<Metadata> {
        let file_type = match st.typ {
            stat::T_DIR => FileType::Dir,
            stat::T_FILE => FileType::File,
            stat::T_DEVICE => FileType::Device,
            _ => return Err(Error::Syscall("fstat")),
        };
        Ok(Metadata { file_type, dev: st.dev, ino: st.ino, nlink: st.nlink, size: st.size })
    }

    pub fn file_type(&self) -> FileType {
        self.file_type
    }
    pub fn is_dir(&self) -> bool {
        self.file_type == FileType::Dir
    }
    pub fn is_file(&self) -> bool {
        self.file_type == FileType::File
    }
    /// Size in bytes.
    pub fn len(&self) -> u64 {
        self.size
    }
    pub fn ino(&self) -> u32 {
        self.ino
    }
    pub fn dev(&self) -> i32 {
        self.dev
    }
    pub fn nlink(&self) -> i16 {
        self.nlink
    }
}

/// An entry in a directory.
#[derive(Debug, Clone, Copy)]
pub struct DirEntry {
    ino: u16,
    name: [u8; DIRSIZ],
    len: usize,
}

impl DirEntry {
    pub fn ino(&self) -> u16 {
        self.ino
    }

    /// The entry's name, with the right length. On disk a 14-byte name has
    /// no NUL terminator, so C code must copy it out and add one by hand.
    pub fn name(&self) -> &str {
        // Validated as UTF-8 when the entry was read, so this never fails.
        core::str::from_utf8(&self.name[..self.len]).unwrap_or("")
    }
}

/// Iterator over a directory's entries. Skips free slots (inum 0) but, like
/// C, still yields "." and "..".
pub struct ReadDir {
    file: File,
    done: bool,
}

impl Iterator for ReadDir {
    type Item = Result<DirEntry>;

    fn next(&mut self) -> Option<Result<DirEntry>> {
        let mut raw = [0u8; core::mem::size_of::<sys::Dirent>()];
        while !self.done {
            let err = match self.file.read(&mut raw) {
                Ok(0) => None,
                Ok(n) if n < raw.len() => Some(Error::ShortRead),
                Ok(_) => {
                    // Decode the on-disk record field by field. No pointer
                    // casts, no trusting the bytes to be a valid C struct.
                    let ino = u16::from_le_bytes([raw[0], raw[1]]);
                    if ino == 0 {
                        continue; // free slot
                    }
                    let mut name = [0u8; DIRSIZ];
                    name.copy_from_slice(&raw[2..]);
                    let len = name.iter().position(|&b| b == 0).unwrap_or(DIRSIZ);
                    if core::str::from_utf8(&name[..len]).is_err() {
                        Some(Error::InvalidUtf8)
                    } else {
                        return Some(Ok(DirEntry { ino, name, len }));
                    }
                }
                Err(e) => Some(e),
            };
            self.done = true;
            return err.map(Err);
        }
        None
    }
}

/// Returns a path's metadata. Like stat() in user/ulib.c: open, fstat, close.
pub fn metadata(path: &str) -> Result<Metadata> {
    File::open(path)?.metadata()
}

/// Opens a directory and iterates over its entries.
pub fn read_dir(path: &str) -> Result<ReadDir> {
    Ok(File::open(path)?.read_dir())
}

pub fn mkdir(path: &str) -> Result<()> {
    let path = CPath::new(path)?;
    check("mkdir", unsafe { sys::mkdir(path.as_ptr()) }).map(|_| ())
}

pub fn unlink(path: &str) -> Result<()> {
    let path = CPath::new(path)?;
    check("unlink", unsafe { sys::unlink(path.as_ptr()) }).map(|_| ())
}

pub fn link(old: &str, new: &str) -> Result<()> {
    let (old, new) = (CPath::new(old)?, CPath::new(new)?);
    check("link", unsafe { sys::link(old.as_ptr(), new.as_ptr()) }).map(|_| ())
}

pub fn chdir(path: &str) -> Result<()> {
    let path = CPath::new(path)?;
    check("chdir", unsafe { sys::chdir(path.as_ptr()) }).map(|_| ())
}

pub fn mknod(path: &str, major: i16, minor: i16) -> Result<()> {
    let path = CPath::new(path)?;
    check("mknod", unsafe { sys::mknod(path.as_ptr(), major, minor) }).map(|_| ())
}
