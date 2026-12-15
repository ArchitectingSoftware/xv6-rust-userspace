// xargs: read stdin line by line; for each line, run the command with that
// line appended as one more argument. Compare user-rust/utils/src/bin/xargs.rs.
//
//   $ echo hello | xargs echo bye   ->  bye hello
//
// The argv for exec() is built by hand: a fixed array of char*, filled in
// the right order and terminated with a NULL, staying under MAXARG.

#include "kernel/types.h"
#include "kernel/param.h"
#include "user/user.h"

int
main(int argc, char *argv[])
{
  char buf[512];
  char *cmdargs[MAXARG];
  int i, n;
  char c;

  if (argc < 2) {
    fprintf(2, "usage: xargs command [args...]\n");
    exit(1);
  }
  if (argc >= MAXARG) {
    fprintf(2, "xargs: too many arguments\n");
    exit(1);
  }
  for (i = 1; i < argc; i++)
    cmdargs[i - 1] = argv[i]; // base command and its args

  n = 0;
  while (read(0, &c, 1) == 1) {
    if (c == '\n') {
      buf[n] = 0;
      cmdargs[argc - 1] = buf; // the line as one more argument
      cmdargs[argc] = 0;       // NULL-terminate argv
      if (fork() == 0) {
        exec(cmdargs[0], cmdargs);
        fprintf(2, "xargs: exec %s failed\n", cmdargs[0]);
        exit(1);
      }
      wait(0);
      n = 0;
    } else if (n < sizeof(buf) - 1) {
      buf[n++] = c;
    }
  }
  exit(0);
}
