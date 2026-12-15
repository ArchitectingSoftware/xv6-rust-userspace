/*
 * Linker script for Rust user programs. Same layout as user/user.ld
 * (load at 0, data starting on its own page) plus explicit program
 * headers: xv6's exec() requires every PT_LOAD segment to start on a
 * page boundary, and lld would otherwise give .rodata its own
 * unaligned segment.
 */
OUTPUT_ARCH("riscv")
ENTRY(_start)

PHDRS
{
  text PT_LOAD FLAGS(5);  /* R + X */
  data PT_LOAD FLAGS(6);  /* R + W */
}

SECTIONS
{
  . = 0x0;

  .text : {
    *(.text .text.*)
  } :text

  .rodata : ALIGN(16) {
    *(.srodata .srodata.*)
    *(.rodata .rodata.*)
  } :text

  .eh_frame : {
    *(.eh_frame .eh_frame.*)
  } :text

  . = ALIGN(0x1000);
  .data : {
    *(.sdata .sdata.*)
    *(.data .data.*)
    *(.got .got.*)
  } :data

  .bss : ALIGN(16) {
    *(.sbss .sbss.*)
    *(.bss .bss.*)
    *(COMMON)
  } :data

  PROVIDE(end = .);
}
