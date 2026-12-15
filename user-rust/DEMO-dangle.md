# Memory-safety demo: dangling pointer (compile-time catch)

The pair for "Rust catches it before the program runs." `overflow` shows a
bug caught at runtime (a clean panic); this one shows a bug caught at compile
time (the program never builds).

Keep it to two steps: run the C version, then try to build the Rust version.

## 1. C: the bug compiles and misbehaves

    make qemu
    $ dangle
    a points at 0x0000000000003fa0
    b points at 0x0000000000003fa0        <- same address as a
    a = hello, bob                        <- or garbage; not "hello, alice"
    b = hello, bob

`make_greeting` returned a pointer to a buffer on its own stack frame. The
second call reused that frame, so `a` and `b` are the same dead address and
"alice" is gone. GCC does warn about this, which is why dangle.c has a
`#pragma` silencing `-Wreturn-local-addr`. Point that out: the safety net
exists in C, but it's optional and it only catches the obvious shape.

## 2. Rust: the bug does not compile

In `user-rust/utils/src/bin/dangle.rs`, comment out the working
`make_greeting` and uncomment the broken one:

    fn make_greeting(name: &str) -> &str {
        let buf = format!("hello, {name}");
        &buf
    }

Then build:

    cd user-rust && cargo build --release --bin dangle

Expected output:

    error[E0515]: cannot return reference to local variable `buf`
      --> utils/src/bin/dangle.rs
       |
       |         &buf
       |         ^^^^ returns a reference to data owned by the current function

Put the working version back to make the tree build again.

## The one-sentence lesson
The return type `-> &str` promises a reference that lives as long as the
caller needs it, but `buf` dies when the function returns. Rust tracks that
lifetime and refuses to build the program. The only way to return borrowed
data is to borrow from something that outlives the call (an argument, a
`static`), or to return owned data (`String`), which is the working version.

## Why this is the strongest version of the demo
- No QEMU, no exploit, no allocator behavior to explain.
- The failure is deterministic: it's a compiler error, identical on every
  machine, not a runtime result that depends on timing.
- It makes the category clear: whole classes of C bugs are not "harder to
  write" in Rust, they're unrepresentable in safe Rust.
