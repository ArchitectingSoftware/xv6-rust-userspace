//! Reading, writing and printing: a small subset of `std::io`.

use crate::error::check;
use crate::fs::File;
use crate::{Error, Result};
use core::fmt;
use xv6_sys as sys;

/// A raw file descriptor number, like `std::os::fd::RawFd`.
pub type RawFd = i32;

/// Something bytes can be read from.
pub trait Read {
    /// Reads into `buf`, returning how many bytes were read (0 at end of file).
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;

    /// Reads until `buf` is full or end of file, returning the number of
    /// bytes read. A short pipe read (common) is retried rather than being
    /// mistaken for EOF.
    fn read_full(&mut self, mut buf: &mut [u8]) -> Result<usize> {
        let mut total = 0;
        while !buf.is_empty() {
            match self.read(buf)? {
                0 => break,
                n => {
                    total += n;
                    buf = &mut buf[n..];
                }
            }
        }
        Ok(total)
    }
}

/// Something bytes can be written to.
pub trait Write {
    /// Writes some prefix of `buf`, returning how many bytes were written.
    fn write(&mut self, buf: &[u8]) -> Result<usize>;

    /// Writes all of `buf`, retrying after partial writes.
    fn write_all(&mut self, mut buf: &[u8]) -> Result<()> {
        while !buf.is_empty() {
            match self.write(buf)? {
                0 => return Err(Error::Syscall("write")),
                n => buf = &buf[n..],
            }
        }
        Ok(())
    }
}

// Shared by every fd-backed type. Because a slice carries its own length,
// there is no way to tell the kernel to read past the end of the buffer.
pub(crate) fn read_fd(fd: RawFd, buf: &mut [u8]) -> Result<usize> {
    let n = i32::try_from(buf.len()).unwrap_or(i32::MAX);
    let got = check("read", unsafe { sys::read(fd, buf.as_mut_ptr(), n) })?;
    Ok(got as usize)
}

pub(crate) fn write_fd(fd: RawFd, buf: &[u8]) -> Result<usize> {
    let n = i32::try_from(buf.len()).unwrap_or(i32::MAX);
    let put = check("write", unsafe { sys::write(fd, buf.as_ptr(), n) })?;
    Ok(put as usize)
}

fn write_all_fd(fd: RawFd, mut buf: &[u8]) -> Result<()> {
    while !buf.is_empty() {
        match write_fd(fd, buf)? {
            0 => return Err(Error::Syscall("write")),
            n => buf = &buf[n..],
        }
    }
    Ok(())
}

/// Standard input. Borrows fd 0 and never closes it.
pub struct Stdin;
/// Standard output. Borrows fd 1 and never closes it.
pub struct Stdout;
/// Standard error. Borrows fd 2 and never closes it.
pub struct Stderr;

pub fn stdin() -> Stdin {
    Stdin
}
pub fn stdout() -> Stdout {
    Stdout
}
pub fn stderr() -> Stderr {
    Stderr
}

impl Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        read_fd(0, buf)
    }
}

impl Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_fd(1, buf)
    }
}

impl Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_fd(2, buf)
    }
}

impl fmt::Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write_all_fd(1, s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl fmt::Write for Stderr {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write_all_fd(2, s.as_bytes()).map_err(|_| fmt::Error)
    }
}

/// Creates a pipe and returns `(read_end, write_end)`. Each end is closed
/// when it's dropped, but a reader still won't see end-of-file while any
/// write end is alive, so drop the ones you don't need, just as in C.
pub fn pipe() -> Result<(File, File)> {
    let mut fds = [0 as RawFd; 2];
    check("pipe", unsafe { sys::pipe(fds.as_mut_ptr()) })?;
    // SAFETY: the kernel just created these two fds and nothing else owns them.
    Ok(unsafe { (File::from_raw_fd(fds[0]), File::from_raw_fd(fds[1])) })
}

// ---------------------------------------------------------------------------
// print!, println!, eprint!, eprintln!
// ---------------------------------------------------------------------------

/// Collects one print!'s output so it reaches the kernel in as few write()
/// calls as possible. The C printf in user/printf.c calls write() once per
/// character, so output from two processes can interleave mid-line.
struct LineBuffer {
    fd: RawFd,
    buf: [u8; 256],
    len: usize,
}

impl LineBuffer {
    fn flush(&mut self) {
        let _ = write_all_fd(self.fd, &self.buf[..self.len]);
        self.len = 0;
    }
}

impl fmt::Write for LineBuffer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        if self.len + bytes.len() > self.buf.len() {
            self.flush();
        }
        if bytes.len() > self.buf.len() {
            return write_all_fd(self.fd, bytes).map_err(|_| fmt::Error);
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(fd: RawFd, args: fmt::Arguments<'_>) {
    let mut out = LineBuffer { fd, buf: [0; 256], len: 0 };
    // Like C's printf, output errors are ignored.
    let _ = fmt::write(&mut out, args);
    out.flush();
}

/// Prints to standard output. Format strings are checked at compile time,
/// unlike printf, where a mismatched `%s` reads garbage from the stack.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::io::_print(1, format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => { $crate::io::_print(1, format_args!("{}\n", format_args!($($arg)*))) };
}

#[macro_export]
macro_rules! eprint {
    ($($arg:tt)*) => { $crate::io::_print(2, format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! eprintln {
    () => { $crate::eprint!("\n") };
    ($($arg:tt)*) => { $crate::io::_print(2, format_args!("{}\n", format_args!($($arg)*))) };
}
