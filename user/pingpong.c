// pingpong: parent sends a byte to a child and the child sends one back,
// over two pipes. Compare user-rust/utils/src/bin/pingpong.rs.
//
// Each process must close() the pipe ends it doesn't use by hand. Forgetting
// one doesn't hurt here (the reads are a fixed 1 byte), but the same habit
// is load-bearing in programs that rely on EOF, like a shell pipeline: a
// reader sees end-of-file only once *every* write end is closed.

#include "kernel/types.h"
#include "user/user.h"

int
main(void)
{
  int p2c[2]; // parent -> child
  int c2p[2]; // child -> parent
  char buf[1];

  if (pipe(p2c) < 0 || pipe(c2p) < 0) {
    fprintf(2, "pingpong: pipe failed\n");
    exit(1);
  }

  if (fork() == 0) {
    close(p2c[1]); // child won't write the parent->child pipe
    close(c2p[0]); // child won't read the child->parent pipe
    read(p2c[0], buf, 1);
    printf("%d: received ping\n", getpid());
    write(c2p[1], buf, 1);
    close(p2c[0]);
    close(c2p[1]);
    exit(0);
  }

  close(p2c[0]); // parent won't read the parent->child pipe
  close(c2p[1]); // parent won't write the child->parent pipe
  write(p2c[1], "x", 1);
  read(c2p[0], buf, 1);
  printf("%d: received pong\n", getpid());
  close(p2c[1]);
  close(c2p[0]);
  wait(0);
  exit(0);
}
