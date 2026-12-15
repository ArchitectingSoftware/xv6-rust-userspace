# xv6-riscv with a Rust userspace (teaching fork)

A fork of MIT's [xv6-riscv](https://github.com/mit-pdos/xv6-riscv) for an
undergraduate operating systems course. The kernel and the original C user
programs are unchanged, so every MIT lab and the usual kernel material carry
over as is. On top of that, this fork adds `user-rust/`, a small Rust
userspace that reimplements a handful of the standard utilities against the
same system calls.

The goal is narrow. We are not rewriting the OS in Rust. We use userspace to
show, in a real systems setting, what Rust's type system and ownership rules
buy you: bounds that cannot be overrun, file descriptors that cannot leak,
errors that cannot be ignored by accident, and whole classes of C bugs that
do not compile. A student can run a C program and its Rust twin side by side
and see that the only thing that changed is the language.

See `docs/` for the full write-up, including the teaching approach and the
C-versus-Rust examples.

## What this fork adds

- `user-rust/`, three crates: `xv6-sys` (raw unsafe bindings to the syscall
  ABI), `xv6` (a safe, idiomatic interface: `File`, `Result`, `fork()` as an
  enum, `println!`, a heap allocator), and the utilities themselves.
- Rust counterparts of eight programs. Each is installed with an `r` prefix,
  so `ls` runs the C version and `rls` runs the Rust one, and both live in the
  same disk image.
- Three small kernel-side tunables (not logic changes): a four-page user
  stack, a ten-thousand-block file system, and an `mkfs` that takes the
  basename of each path so programs can be installed from any directory.

| Program | C | Rust | What it shows |
|---|---|---|---|
| echo | `echo` | `recho` | the toolchain end to end |
| ls | `ls` | `rls` | slices and `String` vs fixed buffers and hand-added NULs |
| pingpong | `pingpong` | `rpingpong` | `fork()` as an enum, pipe ends closed by `Drop` |
| primes | `primes` | `rprimes` | ownership across a process pipeline |
| find | `find` | `rfind` | the `read_dir` iterator vs manual `dirent` reads |
| xargs | `xargs` | `rxargs` | the safe `exec` wrapper building argv |
| overflow | `overflow` | `roverflow` | a buffer overflow caught at runtime as a panic |
| dangle | `dangle` | `rdangle` | a dangling pointer caught at compile time |

## Build and run

Prerequisites: a RISC-V toolchain (`riscv64-unknown-elf-` or
`riscv64-linux-gnu-`), QEMU (`qemu-system-riscv64`), and, for the Rust
programs, `rustup` with the bare-metal target:

```
rustup target add riscv64imac-unknown-none-elf
```

Then, from the repository root:

```
make qemu
```

The Makefile builds the Rust programs only when `cargo` is present, so the
kernel and C programs still build without a Rust toolchain. In xv6:

```
$ ls
$ rls
```

## Demos

- `user-rust/DEMO-overflow.md`: a stack buffer overflow. The C version can be
  driven to hijack control flow; the Rust version stops with a clean panic.
- `user-rust/DEMO-dangle.md`: a dangling pointer. The C version compiles and
  misbehaves; the Rust version does not compile at all.

## Credits and license

Based on xv6-riscv from MIT PDOS, which is itself a reimplementation of Unix
Version 6. See the original `README` for xv6's acknowledgments, and `LICENSE`
for the MIT license that this fork keeps.
