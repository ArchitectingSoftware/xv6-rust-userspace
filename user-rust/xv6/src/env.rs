//! Command-line arguments, like `std::env::args()`.

use core::ffi::{CStr, c_char};
use core::sync::atomic::{AtomicPtr, AtomicUsize, Ordering::Relaxed};

static ARGC: AtomicUsize = AtomicUsize::new(0);
static ARGV: AtomicPtr<*const u8> = AtomicPtr::new(core::ptr::null_mut());

/// # Safety
/// `argv` must point to `argc` NUL-terminated strings that stay valid for
/// the rest of the program. They do: exec() copies them to the top of the
/// user stack, above main's frame.
pub(crate) unsafe fn init(argc: i32, argv: *const *const u8) {
    ARGC.store(argc as usize, Relaxed);
    ARGV.store(argv as *mut *const u8, Relaxed);
}

/// Returns the program's arguments, starting with the program name.
pub fn args() -> Args {
    Args { next: 0, end: ARGC.load(Relaxed) }
}

/// Iterator over the command-line arguments. Each item is a `&str` with a
/// known length: no strlen(), no walking off the end of argv.
pub struct Args {
    next: usize,
    end: usize,
}

impl Iterator for Args {
    type Item = &'static str;

    fn next(&mut self) -> Option<&'static str> {
        if self.next == self.end {
            return None;
        }
        let argv = ARGV.load(Relaxed);
        // SAFETY: init() guarantees argv[0..argc] are valid C strings that
        // live for the whole program, and next < argc.
        let arg = unsafe { CStr::from_ptr((*argv.add(self.next)).cast::<c_char>()) };
        self.next += 1;
        Some(arg.to_str().expect("argument is not valid UTF-8"))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.next;
        (n, Some(n))
    }
}

impl ExactSizeIterator for Args {}
