// primes: concurrent prime sieve. One process per prime, connected in a
// pipeline by pipes. Compare user-rust/utils/src/bin/primes.rs.
//
// The correctness hinges on closing pipe ends at the right time: a stage
// must close its write end to the next stage *before* wait(), or the child
// never sees EOF and the whole pipeline deadlocks.

#include "kernel/types.h"
#include "user/user.h"

void
sieve(int left)
{
  int p;
  if (read(left, &p, sizeof(p)) != sizeof(p)) {
    close(left); // pipeline drained
    return;
  }
  printf("prime %d\n", p);

  int right[2];
  pipe(right);
  if (fork() == 0) {
    close(right[1]); // child reads from right[0]
    close(left);     // child doesn't use this stage's input
    sieve(right[0]); // child becomes the next stage
    exit(0);
  }

  close(right[0]); // parent only writes to the child
  int n;
  while (read(left, &n, sizeof(n)) == sizeof(n))
    if (n % p != 0)
      write(right[1], &n, sizeof(n));
  close(left);
  close(right[1]); // let the child see EOF
  wait(0);
}

int
main(void)
{
  int p[2];
  pipe(p);
  if (fork() == 0) {
    close(p[1]);
    sieve(p[0]);
    exit(0);
  }
  close(p[0]);
  for (int i = 2; i <= 35; i++)
    write(p[1], &i, sizeof(i));
  close(p[1]); // feeder done
  wait(0);
  exit(0);
}
