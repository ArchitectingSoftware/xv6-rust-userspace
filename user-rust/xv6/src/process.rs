//! Process control: fork, exec, wait, exit.
//!
//! There's deliberately no `Command` builder that hides the sequence of
//! system calls. Spelling out fork/exec/wait is the point of the exercise.

use crate::error::check;
use crate::path::CPath;
use crate::{Error, Result};
use alloc::{ffi::CString, vec::Vec};
use core::convert::Infallible;
use core::fmt;
use xv6_sys::{self as sys, param::MAXARG};

/// A process ID. A distinct type, so a pid can't be mixed up with an fd or
/// an exit status the way three `int`s can.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pid(i32);

impl Pid {
    pub fn as_raw(self) -> i32 {
        self.0
    }
}

impl fmt::Display for Pid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Which side of a fork we're on. In C, fork() returns an int that means
/// three different things (child pid, 0, or -1). Here each case is its own
/// variant, failure is a separate `Err`, and `match` makes you handle all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fork {
    Parent { child: Pid },
    Child,
}

/// Creates a new process. Safe here, unlike on Linux, because xv6 processes
/// are single-threaded: there's no other thread whose locks could be left
/// held in the child.
pub fn fork() -> Result<Fork> {
    match check("fork", unsafe { sys::fork() })? {
        0 => Ok(Fork::Child),
        pid => Ok(Fork::Parent { child: Pid(pid) }),
    }
}

/// Exits the process. Never returns.
pub fn exit(code: i32) -> ! {
    unsafe { sys::exit(code) }
}

/// Waits for a child to exit and returns its pid and exit status.
pub fn wait() -> Result<(Pid, i32)> {
    let mut status = 0;
    let pid = check("wait", unsafe { sys::wait(&mut status) })?;
    Ok((Pid(pid), status))
}

/// Replaces this process with the program at `path`, passing `args` as argv
/// (including argv[0]). On success exec never returns, so the only thing it
/// can return is the error.
pub fn exec(path: &str, args: &[&str]) -> Error {
    match try_exec(path, args) {
        Err(e) => e,
        Ok(never) => match never {},
    }
}

fn try_exec(path: &str, args: &[&str]) -> Result<Infallible> {
    if args.len() >= MAXARG {
        return Err(Error::TooManyArgs);
    }
    let path = CPath::new(path)?;
    // Each argument needs its own NUL-terminated copy, and argv itself needs
    // a NULL at the end. Both Vecs live until after the system call.
    let owned = args
        .iter()
        .map(|a| CString::new(*a).map_err(|_| Error::InteriorNul))
        .collect::<Result<Vec<CString>>>()?;
    let mut argv: Vec<*const u8> = owned.iter().map(|a| a.as_ptr().cast::<u8>()).collect();
    argv.push(core::ptr::null());
    unsafe { sys::exec(path.as_ptr(), argv.as_ptr()) };
    Err(Error::Syscall("exec"))
}

pub fn getpid() -> Pid {
    Pid(unsafe { sys::getpid() })
}

pub fn kill(pid: Pid) -> Result<()> {
    check("kill", unsafe { sys::kill(pid.0) }).map(|_| ())
}

/// Sleeps for `ticks` clock ticks (the xv6 `pause` system call).
pub fn pause(ticks: u32) -> Result<()> {
    let ticks = i32::try_from(ticks).unwrap_or(i32::MAX);
    check("pause", unsafe { sys::pause(ticks) }).map(|_| ())
}

/// Clock ticks since boot.
pub fn uptime() -> u32 {
    unsafe { sys::uptime() as u32 }
}
