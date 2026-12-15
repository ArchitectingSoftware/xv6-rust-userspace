use core::fmt;
use xv6_sys::param::{MAXARG, MAXPATH};

/// Why an operation failed.
///
/// xv6 system calls return -1 with no errno, so for kernel failures all we
/// can report is *which* call failed. The other variants are errors the
/// safe wrappers catch before ever trapping into the kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The named system call returned -1.
    Syscall(&'static str),
    /// A path doesn't fit in the kernel's MAXPATH buffer.
    PathTooLong,
    /// A string passed to the kernel contains a NUL byte.
    InteriorNul,
    /// exec was given more arguments than the kernel accepts.
    TooManyArgs,
    /// Data from the kernel (a file name) isn't valid UTF-8.
    InvalidUtf8,
    /// A read returned fewer bytes than a fixed-size record needs.
    ShortRead,
}

/// `Result` with this crate's error type, like `std::io::Result`.
pub type Result<T> = core::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Syscall(name) => write!(f, "{name} failed"),
            Error::PathTooLong => write!(f, "path too long (max {} bytes)", MAXPATH - 1),
            Error::InteriorNul => f.write_str("string contains a NUL byte"),
            Error::TooManyArgs => write!(f, "too many arguments (max {})", MAXARG - 1),
            Error::InvalidUtf8 => f.write_str("invalid UTF-8"),
            Error::ShortRead => f.write_str("short read"),
        }
    }
}

/// Turns a raw system call return value into a `Result`. Every xv6 call
/// signals failure with a negative return.
pub(crate) fn check(name: &'static str, ret: i32) -> Result<i32> {
    if ret < 0 { Err(Error::Syscall(name)) } else { Ok(ret) }
}
