//! Converting Rust strings to the NUL-terminated C strings the kernel expects.

use crate::{Error, Result};
use xv6_sys::param::MAXPATH;

/// A path copied into a stack buffer with a trailing NUL.
///
/// The kernel copies at most MAXPATH bytes, including the NUL, so longer
/// paths are rejected here with a real error. A Rust `&str` knows its own
/// length and isn't NUL-terminated, so this copy is what makes it safe to
/// hand to C-style code.
pub(crate) struct CPath {
    buf: [u8; MAXPATH],
}

impl CPath {
    pub(crate) fn new(path: &str) -> Result<Self> {
        let bytes = path.as_bytes();
        if bytes.len() >= MAXPATH {
            return Err(Error::PathTooLong);
        }
        if bytes.contains(&0) {
            return Err(Error::InteriorNul);
        }
        let mut buf = [0u8; MAXPATH];
        buf[..bytes.len()].copy_from_slice(bytes);
        Ok(CPath { buf })
    }

    pub(crate) fn as_ptr(&self) -> *const u8 {
        self.buf.as_ptr()
    }
}
