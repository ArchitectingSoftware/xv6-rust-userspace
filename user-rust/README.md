# user-rust: Rust counterparts of the xv6 user programs

The kernel and the C programs in `user/` are unchanged. This directory holds
Rust versions of some of those programs, built on the same system calls, to
show what Rust's type system and ownership rules buy you in systems code.

| Crate | Role | C equivalent |
|---|---|---|
| `xv6-sys` | Raw `unsafe` bindings: `ecall` stubs, `#[repr(C)]` structs, and constants generated from `kernel/*.h` | `user/user.h`, `user/usys.S` |
| `xv6` | Safe, idiomatic interface (`File`, `Result`, `fork() -> Fork`, `println!`, heap) | `user/ulib.c`, `printf.c`, `umalloc.c` |
| `xv6-utils` | The programs, one per file in `src/bin/` | `user/*.c` |

Programs show up in xv6 with an `r` prefix: `ls` runs the C version and
`rls` runs the Rust version.

## Build

    rustup target add riscv64imac-unknown-none-elf   # once
    make qemu                                        # from the xv6 root

The Makefile runs `cargo build --release` for each program, strips a copy
into `user-rust/_r<name>` for `fs.img`, and writes `r<name>.asm` and
`r<name>.sym` alongside it. The unstripped ELF with full debug info stays in
`target/riscv64imac-unknown-none-elf/release/<name>`.

Add a program: create `utils/src/bin/<name>.rs` and add `<name>` to
`RUST_BINS` in the Makefile.

## Debug

    make qemu-gdb                     # terminal 1
    gdb-multiarch                     # terminal 2 (or riscv64-unknown-elf-gdb)
    (gdb) add-symbol-file user-rust/target/riscv64imac-unknown-none-elf/release/ls
    (gdb) b ls::ls
    (gdb) c

Then run `rls` in xv6. As with the C programs, every user program is loaded
at address 0, so a user-space breakpoint fires in whichever process reaches
that address first.
