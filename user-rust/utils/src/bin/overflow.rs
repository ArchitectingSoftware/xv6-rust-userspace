//! overflow: the Rust counterpart of user/overflow.c.
//!
//! The same bug, written as directly as safe Rust allows: read up to 128
//! bytes, then assume they fit in a 16-byte name buffer. In C that silently
//! overwrites greet()'s saved return address. Here the copy is
//! bounds-checked, so the program stops with a panic that says exactly what
//! went wrong, before any memory outside `name` is touched.
//!
//! The C version's literal mistake, read(fd, name, 128) on a 16-byte buffer,
//! can't even be written: read() takes a slice, and a slice carries its own
//! length.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

use xv6::fs::File;
use xv6::io::{self, Read};
use xv6::{env, print, println};

xv6::entry!(main);

fn main() -> xv6::Result<()> {
    match env::args().nth(1) {
        Some(path) => greet(&mut File::open(path)?)?,
        None => greet(&mut io::stdin())?,
    }
    println!("greet() returned normally");
    Ok(())
}

fn greet(src: &mut impl Read) -> xv6::Result<()> {
    print!("what's your name? ");
    let mut input = [0u8; 128];
    let mut n = src.read(&mut input)?;
    if n > 0 && input[n - 1] == b'\n' {
        n -= 1;
    }

    // The C bug, translated: assume the name fits in 16 bytes.
    let mut name = [0u8; 16];
    name[..n].copy_from_slice(&input[..n]); // panics if n > 16

    let name = core::str::from_utf8(&name[..n]).unwrap_or("?");
    println!("hello, {name}");
    Ok(())
}
