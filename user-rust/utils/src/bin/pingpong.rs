//! pingpong: the Rust counterpart of user/pingpong.c.
//!
//! Two differences carry the lesson:
//!
//! - `fork()` returns a `Fork` enum, not an `int` that means three things.
//!   `match` makes you handle both the parent and the child; there's no way
//!   to forget the `== 0` test or to read the child pid on the wrong side.
//!
//! - A pipe end is a `File` that closes when it's dropped. The C version
//!   calls close() four times by hand; here each side `drop`s the two ends
//!   it doesn't use. Drop can't be forgotten silently: an unused `File`
//!   warns, and the fd is closed on every exit path, panic included.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

use xv6::io::{self, Read, Write};
use xv6::process::{self, Fork};
use xv6::println;

xv6::entry!(main);

fn main() -> xv6::Result<()> {
    let (mut p2c_r, mut p2c_w) = io::pipe()?; // parent -> child
    let (mut c2p_r, mut c2p_w) = io::pipe()?; // child -> parent
    let mut buf = [0u8; 1];

    match process::fork()? {
        Fork::Child => {
            drop(p2c_w); // child never writes the parent->child pipe
            drop(c2p_r); // child never reads the child->parent pipe
            p2c_r.read(&mut buf)?;
            println!("{}: received ping", process::getpid());
            c2p_w.write(&buf)?;
            Ok(())
        }
        Fork::Parent { .. } => {
            drop(p2c_r); // parent never reads the parent->child pipe
            drop(c2p_w); // parent never writes the child->parent pipe
            p2c_w.write(b"x")?;
            c2p_r.read(&mut buf)?;
            println!("{}: received pong", process::getpid());
            process::wait()?; // reap the child
            Ok(())
        }
    }
}
