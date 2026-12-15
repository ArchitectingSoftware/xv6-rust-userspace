# Documentation

Teaching and reference material for the Rust userspace track. The code it
describes lives in `../user-rust/`.

## Contents

- **`rust-xv6-userspace.docx`** — the full write-up, meant to be shared and
  edited. Covers the idea (kernel stays C, Rust in userspace), the teaching
  approach and the three ways to adopt it, how the bindings are built, a
  C-versus-Rust comparison, worked examples, a section of bugs that compile in
  C but not in Rust, an honest list of what Rust does not fix, build and debug
  integration, and an appendix that is a programming reference for the
  bindings.

## Demo scripts

These live next to the code they drive, in `../user-rust/`:

- `../user-rust/DEMO-overflow.md` — the stack buffer overflow demo.
- `../user-rust/DEMO-dangle.md` — the compile-time dangling-pointer demo.
- `../user-rust/overflow-nums.sh` — prints the overflow demo's offset and
  address from the disassembly.

## Keeping the reference current

The appendix in the Word doc is a hand-written snapshot of the `xv6` crate's
API. The always-current version is generated from the source doc comments:

```
cd ../user-rust && cargo doc --open
```
