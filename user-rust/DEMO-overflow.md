# Memory-safety demo: stack buffer overflow

Shows the same bug in C and Rust. The C version lets you redirect control
flow to a function that is never called; the Rust version stops with a
bounds-check panic before any memory is corrupted.

Setup: xv6 has no stack canaries (`-fno-stack-protector`) and no ASLR (every
user program loads at virtual address 0), so offsets and addresses are
identical on every run. That is what makes the attack repeatable in a
lecture, and it's a talking point in itself: address 0 holds valid program
code here, which is why a null-pointer dereference isn't caught.

## 0. Get the two magic numbers

    make qemu                        # build everything (then Ctrl-a x to quit)
    sh user-rust/overflow-nums.sh    # from the xv6 root

For the current build it prints:

    secret() ADDR = 0x0000000000000000
    frame=48  ra@sp+40  name@sp+0  ->  OFFSET = 40
    crash:   run 'overflow', type 48 A's
    hijack:  mkpayload 40 0x0000000000000000 > p  &&  overflow p

OFFSET is the distance from the start of `name` to the saved return address:
`greet` saves `ra` at `sp+40` and `name` sits at `sp+0`, so 40 filler bytes
land right on `ra`. `secret` happens to be linked at address 0, so the
injected "return address" is 8 zero bytes. If you edit overflow.c, rerun the
script; the numbers can shift.

## 1. Normal use

    $ overflow
    what's your name? Brian
    hello, Brian
    greet() returned normally

## 2. Crash: overwrite ra with garbage

    $ overflow
    what's your name? AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA   (48 A's)

Expect a kernel line like:

    usertrap(): unexpected scause 0xc pid=...  sepc=0x4141414141414141

The last 8 A's overwrote `ra`, so `greet` "returned" into 0x4141414141414141.
scause 0xc is an instruction page fault. Fewer than 41 A's won't reach `ra`.

## 3. Hijack: return into secret()

    $ mkpayload 40 0x0 > p
    $ overflow p
    what's your name? *** secret() called: control flow hijacked ***

`greet` never calls `secret`, yet it ran: the payload was 40 filler bytes
plus `secret`'s address (0) written over the saved `ra`.

## 4. Rust: same bug, caught

    $ roverflow
    what's your name? AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
    panicked at utils/src/bin/overflow.rs:NN:NN:
    range end index 48 out of range for slice of length 16
    $

    $ roverflow p
    (same panic, exit status 101; no "secret" line, ra never touched)

The bounds check runs before the copy, so the return address is never
overwritten. The C mistake itself, `read(fd, name, 128)` into a 16-byte
buffer, can't be written in safe Rust: `read()` takes a slice and uses its
own length.

## Talking points
- C: the bug is silent until something downstream breaks, and the attacker
  chooses where control goes.
- Rust: the same bug becomes a clean, located, immediate failure.
- The check isn't free and isn't magic: it's a compare-and-branch the
  compiler inserted. Show it in `user-rust/roverflow.asm`.
- Rust didn't delete the unsafety, it moved it: the bounds check works
  because the slice-indexing code in `core` was written once, correctly, so
  every program gets it.
