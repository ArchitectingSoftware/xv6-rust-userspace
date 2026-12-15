//! ls: the Rust counterpart of user/ls.c.
//!
//! Same system calls in the same order: open and fstat the path, read its
//! directory entries, then stat each entry. Same output format. What's gone:
//!
//! - the 512-byte path buffer and the manual length check that guards it
//! - fmtname()'s static buffer, which every call overwrites
//! - the pointer that walks one byte before the start of the string
//! - the NUL that has to be added by hand after each 14-byte name
//! - close(fd) on every exit path

#![no_std]
#![no_main]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use xv6::fs::{self, File, FileType, Metadata};
use xv6::sys::fs::DIRSIZ;
use xv6::{env, eprintln, println};

xv6::entry!(main);

fn main() {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_none() {
        ls(".");
    }
    for path in args {
        ls(path);
    }
}

fn ls(path: &str) {
    // `dir` is closed automatically when this function returns, on every path.
    let dir = match File::open(path) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("ls: cannot open {path}");
            return;
        }
    };
    let md = match dir.metadata() {
        Ok(md) => md,
        Err(_) => {
            eprintln!("ls: cannot stat {path}");
            return;
        }
    };

    // FileType is an enum, so this match must cover every kind of file.
    match md.file_type() {
        FileType::File | FileType::Device => print_entry(path, &md),
        FileType::Dir => {
            for entry in dir.read_dir() {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(e) => {
                        eprintln!("ls: {path}: {e}");
                        break;
                    }
                };
                // A String grows as needed, so there's no buffer to overflow.
                // The kernel's MAXPATH limit is still enforced, at the system
                // call boundary, as Error::PathTooLong.
                let mut child = String::from(path);
                child.push('/');
                child.push_str(entry.name());
                match fs::metadata(&child) {
                    Ok(md) => print_entry(&child, &md),
                    Err(e) => println!("ls: cannot stat {child}: {e}"),
                }
            }
        }
    }
}

/// One line of output, in the same format as ls.c.
fn print_entry(path: &str, md: &Metadata) {
    println!("{:<DIRSIZ$} {} {} {}", basename(path), md.file_type() as i16, md.ino(), md.len());
}

/// Replaces fmtname(). It returns a slice that borrows from `path`, so there's
/// no shared static buffer, and the compiler checks that the slice never
/// outlives the string it points into. Padding is the `{:<DIRSIZ$}` above.
fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
