//! primes: the Rust counterpart of user/primes.c.
//!
//! A pipeline of processes, one per prime. The resource discipline that C
//! enforces with four hand-placed close() calls is carried here by the type
//! system: each pipe end is a `File` that closes on drop, and `fork()`
//! returns a `Fork` enum so neither side can run the other's code.
//!
//! The one place automatic cleanup isn't enough is timing. A stage must
//! close its write end to the child *before* it waits, or the child never
//! sees EOF and the pipeline deadlocks. Letting the `File` drop at the end
//! of scope would run that close after wait() returns, which is too late, so
//! the drop is written out explicitly. Rust automates cleanup; it doesn't
//! decide when a blocking call needs it to have already happened.

#![no_std]
#![no_main]
#![deny(unsafe_code)]

use xv6::fs::File;
use xv6::io::{self, Read, Write};
use xv6::process::{self, Fork};
use xv6::{Error, println};

xv6::entry!(main);

fn main() -> xv6::Result<()> {
    let (reader, mut writer) = io::pipe()?;
    match process::fork()? {
        Fork::Child => {
            drop(writer); // the feeder only writes; the first stage reads
            sieve(reader)
        }
        Fork::Parent { .. } => {
            drop(reader);
            for n in 2..=35 {
                write_i32(&mut writer, n)?;
            }
            drop(writer); // feeder done: the first stage now drains, then EOFs
            process::wait()?;
            Ok(())
        }
    }
}

/// One stage of the pipeline. The first number it reads is a prime; it prints
/// that, then forwards every later number not divisible by it to a fresh
/// child stage.
fn sieve(mut input: File) -> xv6::Result<()> {
    let Some(prime) = read_i32(&mut input)? else {
        return Ok(()); // no numbers left: end of the pipeline
    };
    println!("prime {prime}");

    let (reader, mut writer) = io::pipe()?;
    match process::fork()? {
        Fork::Child => {
            drop(writer); // child reads from `reader`
            drop(input); // child doesn't use this stage's input
            sieve(reader) // child becomes the next stage
        }
        Fork::Parent { .. } => {
            drop(reader); // parent only writes to the child
            while let Some(n) = read_i32(&mut input)? {
                if n % prime != 0 {
                    write_i32(&mut writer, n)?;
                }
            }
            // Must close the write end before waiting (see the module comment),
            // so this drop can't be left to end-of-scope.
            drop(writer);
            process::wait()?;
            Ok(())
            // `input` closes here, at end of scope.
        }
    }
}

/// Reads one little-endian i32, or `None` at a clean end of file.
fn read_i32(f: &mut File) -> xv6::Result<Option<i32>> {
    let mut b = [0u8; 4];
    match f.read_full(&mut b)? {
        0 => Ok(None),
        4 => Ok(Some(i32::from_le_bytes(b))),
        _ => Err(Error::ShortRead),
    }
}

fn write_i32(f: &mut File, n: i32) -> xv6::Result<()> {
    f.write_all(&n.to_le_bytes())
}
