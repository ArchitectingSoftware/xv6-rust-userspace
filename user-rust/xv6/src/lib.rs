//! Safe, idiomatic Rust on top of the xv6 system calls.
//!
//! This crate plays the role `std` plays on Linux. It uses the same ~22
//! system calls as the C programs in `user/`, wrapped so that ownership,
//! lifetimes and types rule out whole classes of bugs: buffer overflows,
//! leaked or double-closed file descriptors, unterminated strings, ignored
//! errors. All of the `unsafe` code in the Rust userspace lives here and in
//! `xv6-sys`, so programs built on it can use `#![deny(unsafe_code)]`.

#![no_std]

extern crate alloc;

pub use xv6_sys as sys;

pub mod env;
mod error;
pub mod fs;
mod heap;
pub mod io;
mod path;
pub mod process;
#[doc(hidden)]
pub mod rt;

pub use error::{Error, Result};
pub use rt::Termination;

/// Declares a program's `main` function, like `fn main` in a normal Rust
/// program. `main` may return `()`, an `i32` exit status, or a `Result`.
///
/// ```ignore
/// xv6::entry!(main);
/// fn main() -> xv6::Result<()> { ... }
/// ```
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        // The one unavoidable unsafe item in every program: exec() jumps to
        // the symbol `_start`, so it needs an unmangled name.
        #[allow(unsafe_code)]
        #[unsafe(no_mangle)]
        pub extern "C" fn _start(argc: i32, argv: *const *const u8) -> ! {
            // SAFETY: exec() calls _start exactly once, with the argc/argv it
            // placed at the top of our stack.
            unsafe { $crate::rt::start(argc, argv, $main) }
        }
    };
}
