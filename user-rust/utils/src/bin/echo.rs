//! echo: the Rust counterpart of user/echo.c.
//!
//! Makes exactly the same write() calls as the C version. The differences:
//! no strlen() (each &str knows its length), no argc/argv index arithmetic,
//! and write errors can't be silently ignored. `?` makes ignoring one an
//! explicit choice.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

use xv6::env;
use xv6::io::{self, Write};

xv6::entry!(main);

fn main() -> xv6::Result<()> {
    let mut out = io::stdout();
    let args = env::args().skip(1);
    let n = args.len();
    for (i, arg) in args.enumerate() {
        out.write_all(arg.as_bytes())?;
        out.write_all(if i + 1 < n { b" " } else { b"\n" })?;
    }
    Ok(())
}
