//! xargs: the Rust counterpart of user/xargs.c.
//!
//! Reads stdin line by line and runs the command once per line, with the
//! line appended as one more argument.
//!
//! The point of interest is `exec`. In C you build the argv array by hand: a
//! fixed `char *[MAXARG]`, filled in order and NULL-terminated, and getting
//! the length or the terminator wrong is on you. Here you hand `exec` a
//! `Vec<&str>`; the wrapper allocates the NULL-terminated pointer array, and
//! the MAXARG limit comes back as `Error::TooManyArgs` instead of a buffer
//! overrun. That pointer juggling is the one piece of real `unsafe` in the
//! whole userspace, written once in the `xv6` crate, so this program keeps
//! `#![deny(unsafe_code)]`.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use xv6::io::{self, Read};
use xv6::process::{self, Fork};
use xv6::{env, eprintln};

xv6::entry!(main);

fn main() -> xv6::Result<()> {
    let base: Vec<&str> = env::args().skip(1).collect();
    if base.is_empty() {
        eprintln!("usage: xargs command [args...]");
        process::exit(1);
    }

    let mut stdin = io::stdin();
    let mut line = String::new();
    let mut byte = [0u8; 1];
    while stdin.read(&mut byte)? == 1 {
        if byte[0] == b'\n' {
            run(&base, &line)?;
            line.clear();
        } else {
            line.push(byte[0] as char); // input is ASCII
        }
    }
    Ok(())
}

fn run(base: &[&str], line: &str) -> xv6::Result<()> {
    match process::fork()? {
        Fork::Child => {
            let mut args: Vec<&str> = base.to_vec();
            args.push(line);
            // exec returns only on failure, so it returns the error directly.
            Err(process::exec(base[0], &args))
        }
        Fork::Parent { .. } => {
            process::wait()?;
            Ok(())
        }
    }
}
