//! find: the Rust counterpart of user/find.c.
//!
//! Same system calls, same output. What's gone compared with the C version:
//!
//! - the 512-byte path buffer on the stack at every level of recursion, and
//!   the length check that keeps it from overflowing. Each child path is a
//!   heap `String` built with `format!`, sized to fit.
//! - memmove() of the 14-byte name plus the NUL added by hand. `entry.name()`
//!   is already a `&str` of the right length.
//! - strcmp(). Strings compare with `==`.
//! - close(fd) on three separate exit paths. The directory's fd is owned by
//!   the `read_dir` iterator and closes whenever it goes out of scope.
//!
//! The kernel's limits haven't gone away: a path longer than MAXPATH comes
//! back as `Error::PathTooLong`, and recursing past NOFILE open directories
//! makes open() fail. They surface as reported errors, not silent truncation
//! or a smashed stack.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::format;
use xv6::fs::{self, File};
use xv6::{env, eprintln, println, process};

xv6::entry!(main);

fn main() {
    let mut args = env::args().skip(1);
    let (Some(dir), Some(name), None) = (args.next(), args.next(), args.next()) else {
        eprintln!("usage: find dir name");
        process::exit(1);
    };
    find(dir, name);
}

fn find(path: &str, name: &str) {
    let dir = match File::open(path) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("find: cannot open {path}");
            return;
        }
    };
    match dir.metadata() {
        Ok(md) if md.is_dir() => {}
        Ok(_) => return, // not a directory: nothing to search
        Err(_) => {
            eprintln!("find: cannot stat {path}");
            return;
        }
    }

    for entry in dir.read_dir() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("find: {path}: {e}");
                return;
            }
        };
        let entry_name = entry.name();
        if entry_name == "." || entry_name == ".." {
            continue;
        }

        let child = format!("{path}/{entry_name}");
        let md = match fs::metadata(&child) {
            Ok(md) => md,
            Err(e) => {
                println!("find: cannot stat {child}: {e}");
                continue;
            }
        };
        if entry_name == name {
            println!("{child}");
        }
        if md.is_dir() {
            find(&child, name);
        }
    }
}
