//! Process startup, plus the two things the compiler requires of every
//! `no_std` program that uses `alloc`: a panic handler and a global
//! allocator. The Rust counterpart of start() in user/ulib.c.

use crate::{env, heap::Heap, process};
use core::fmt;

#[global_allocator]
static HEAP: Heap = Heap::new();

/// What `main` may return, like `std::process::Termination`.
pub trait Termination {
    fn report(self) -> i32;
}

impl Termination for () {
    fn report(self) -> i32 {
        0
    }
}

impl Termination for i32 {
    fn report(self) -> i32 {
        self
    }
}

impl<E: fmt::Display> Termination for Result<(), E> {
    fn report(self) -> i32 {
        match self {
            Ok(()) => 0,
            Err(e) => {
                crate::eprintln!("error: {e}");
                1
            }
        }
    }
}

/// Called by the `_start` that `entry!` generates.
///
/// # Safety
/// Must be called once, with the argc/argv that exec() put in a0/a1.
pub unsafe fn start<F, T>(argc: i32, argv: *const *const u8, main: F) -> !
where
    F: FnOnce() -> T,
    T: Termination,
{
    unsafe { env::init(argc, argv) };
    process::exit(main().report())
}

/// Out-of-bounds indexing, integer overflow, unwrap() on None and so on all
/// end up here: a clear message and a clean exit instead of silently
/// corrupting memory and carrying on.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    crate::eprintln!("{info}");
    // 101 is std's panic exit code. It also tells a panic apart from a
    // process the kernel killed, which exits with -1.
    process::exit(101)
}
