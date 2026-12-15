//! The heap behind `Box`, `Vec` and `String`: a port of the K&R free-list
//! allocator in user/umalloc.c. Like the C version, it grows the heap with
//! sbrk().
//!
//! This is the biggest block of `unsafe` in the runtime, and it's worth
//! showing students for exactly that reason: the raw pointer manipulation
//! hasn't gone away. It's written once, here, behind an interface the
//! compiler checks. Programs that use `Vec` or `String` never see any of it.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr;

/// Free-list block header. Memory is handed out in units of this size, so
/// every block is 16-byte aligned, the largest alignment the RISC-V ABI uses.
#[repr(C, align(16))]
struct Header {
    next: *mut Header,
    units: usize,
}

const UNIT: usize = core::mem::size_of::<Header>();

/// Grow the heap by at least this many units (64 KiB) at a time, like umalloc.c.
const MIN_GROW: usize = 4096;

struct State {
    base: Header,
    freep: *mut Header,
}

pub(crate) struct Heap(UnsafeCell<State>);

// SAFETY: an xv6 user process has exactly one thread, so the allocator can
// never be entered concurrently.
unsafe impl Sync for Heap {}

impl Heap {
    pub(crate) const fn new() -> Self {
        Heap(UnsafeCell::new(State {
            base: Header { next: ptr::null_mut(), units: 0 },
            freep: ptr::null_mut(),
        }))
    }
}

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() > UNIT {
            return ptr::null_mut();
        }
        // SAFETY: single-threaded (see `Sync` above), and nothing in here
        // allocates, so there's never a second &mut to the state.
        let st = unsafe { &mut *self.0.get() };
        let nunits = layout.size().div_ceil(UNIT) + 1;

        unsafe {
            if st.freep.is_null() {
                let base = &raw mut st.base;
                (*base).next = base;
                (*base).units = 0;
                st.freep = base;
            }
            let mut prev = st.freep;
            let mut p = (*prev).next;
            loop {
                if (*p).units >= nunits {
                    if (*p).units == nunits {
                        (*prev).next = (*p).next;
                    } else {
                        // Hand out the tail end of the block.
                        (*p).units -= nunits;
                        p = p.add((*p).units);
                        (*p).units = nunits;
                    }
                    st.freep = prev;
                    return p.add(1).cast();
                }
                if p == st.freep {
                    // Wrapped around the free list without a fit.
                    p = morecore(st, nunits);
                    if p.is_null() {
                        return ptr::null_mut();
                    }
                }
                prev = p;
                p = (*p).next;
            }
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        let st = unsafe { &mut *self.0.get() };
        unsafe { free(st, ptr.cast::<Header>().sub(1)) };
    }
}

/// Asks the kernel for more memory and adds it to the free list.
unsafe fn morecore(st: &mut State, nunits: usize) -> *mut Header {
    let nunits = nunits.max(MIN_GROW);
    let Some(bytes) = nunits.checked_mul(UNIT).and_then(|b| i32::try_from(b).ok()) else {
        return ptr::null_mut();
    };
    let p = unsafe { xv6_sys::sbrk(bytes) };
    if p as isize == -1 {
        return ptr::null_mut();
    }
    let hp = p.cast::<Header>();
    unsafe {
        (*hp).units = nunits;
        free(st, hp);
    }
    st.freep
}

/// Puts a block back on the address-ordered free list, merging it with its
/// neighbors when they're adjacent.
unsafe fn free(st: &mut State, bp: *mut Header) {
    unsafe {
        let mut p = st.freep;
        while !(bp > p && bp < (*p).next) {
            if p >= (*p).next && (bp > p || bp < (*p).next) {
                break; // freed block at start or end of the arena
            }
            p = (*p).next;
        }
        if bp.add((*bp).units) == (*p).next {
            (*bp).units += (*(*p).next).units;
            (*bp).next = (*(*p).next).next;
        } else {
            (*bp).next = (*p).next;
        }
        if p.add((*p).units) == bp {
            (*p).units += (*bp).units;
            (*p).next = (*bp).next;
        } else {
            (*p).next = bp;
        }
        st.freep = p;
    }
}
