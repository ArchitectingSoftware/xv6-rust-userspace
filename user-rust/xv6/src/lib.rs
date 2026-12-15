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
        // exec() jumps here with argc in a0, argv in a1 and sp set up. Every
        // other register still holds whatever the previous program left in
        // it, because kexec() doesn't clear them. Zeroing ra and s0 (the frame
        // pointer) marks this as the outermost frame, so debuggers stop
        // unwinding here instead of wandering into the old program's stack.
        //
        // These two functions are the only unsafe items in every program:
        // exec() needs an unmangled `_start`, and only assembly can set
        // registers before any Rust code runs.
        #[allow(unsafe_code)]
        #[unsafe(naked)]
        #[unsafe(no_mangle)]
        pub extern "C" fn _start() -> ! {
            ::core::arch::naked_asm!(
                "li ra, 0",
                "li s0, 0",
                "tail {start}",
                start = sym __xv6_start,
            )
        }

        #[allow(unsafe_code)]
        extern "C" fn __xv6_start(argc: i32, argv: *const *const u8) -> ! {
            // SAFETY: reached exactly once, from _start, with the argc/argv
            // that exec() placed at the top of our stack.
            unsafe { $crate::rt::start(argc, argv, $main) }
        }
    };
}
