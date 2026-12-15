//! dangle: the Rust counterpart of user/dangle.c.
//!
//! This version is CORRECT and compiles: make_greeting returns an owned
//! `String`, so the caller gets data it owns and nothing dangles.
//!
//! The point of the demo is the version that does NOT compile. Swap the
//! active make_greeting for the commented one below (return a `&str` that
//! borrows a local) and run `cargo build`. The compiler rejects it:
//!
//!     error[E0515]: cannot return reference to local variable `buf`
//!       --> utils/src/bin/dangle.rs
//!        |
//!        |         &buf
//!        |         ^^^^ returns a reference to data owned by the current function
//!
//! The function signature promises to return something that lives as long as
//! `name`, but `buf` dies when the function returns. The compiler tracks that
//! and refuses to build the program. There is no warning to silence: the C
//! bug simply cannot be expressed in safe Rust. See DEMO-dangle.md.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use xv6::println;

xv6::entry!(main);

// Correct: returns owned data. The caller owns the String; it lives as long
// as the caller keeps it, and drops when the caller is done.
fn make_greeting(name: &str) -> String {
    format!("hello, {name}")
}

// Broken on purpose: uncomment to watch the compiler reject it (see the
// module comment for the exact error).
//
// fn make_greeting(name: &str) -> &str {
//     let buf = format!("hello, {name}");
//     &buf
// }

fn main() {
    let a = make_greeting("alice");
    let b = make_greeting("bob");
    // a and b are independent owned strings, each valid for as long as it is
    // in scope. No shared dead slot, no dangling.
    println!("a = {a}");
    println!("b = {b}");
}
