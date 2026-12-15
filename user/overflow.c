// overflow: a deliberately vulnerable program for the memory-safety demo.
// Compare user-rust/utils/src/bin/overflow.rs.
//
// greet() reads up to 128 bytes into a 16-byte stack buffer. On RISC-V,
// greet() saves its return address (ra) in its own stack frame, just above
// its locals, so overflowing name[] overwrites it. xv6 user programs have
// no stack canaries (-fno-stack-protector) and no ASLR (every program is
// loaded at address 0), so the attack works the same way on every run.
//
//   $ overflow                     type a short name: works
//   $ overflow                     type 40 A's: crashes, sepc=0x4141414141414141
//   $ mkpayload <off> <addr> > p   off and addr from user/overflow.asm
//   $ overflow p                   greet() "returns" into secret()

#include "kernel/types.h"
#include "kernel/fcntl.h"
#include "user/user.h"

void
secret(void)
{
  printf("*** secret() called: control flow hijacked ***\n");
  exit(0);
}

__attribute__((noinline)) void
greet(int fd)
{
  char name[16];
  int n;

  printf("what's your name? ");
  n = read(fd, name, 128); // BUG: name holds 16 bytes, not 128
  if (n > 0 && name[n - 1] == '\n')
    n--;
  name[n] = 0;
  printf("hello, %s\n", name);
}

int
main(int argc, char *argv[])
{
  int fd = 0;

  if (argc > 1 && (fd = open(argv[1], O_RDONLY)) < 0) {
    fprintf(2, "overflow: cannot open %s\n", argv[1]);
    exit(1);
  }
  greet(fd);
  printf("greet() returned normally\n");
  exit(0);
}
