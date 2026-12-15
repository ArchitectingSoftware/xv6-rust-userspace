// dangle: the classic dangling-pointer bug. make_greeting() builds a string
// in a buffer on its own stack and returns a pointer to it. The instant the
// function returns, that stack space is dead and free for the next call to
// reuse, so the returned pointer dangles.
//
// GCC actually warns about this (-Wreturn-local-addr), so we have to silence
// the warning on purpose to compile it. That's part of the lesson: C will
// flag the obvious case if you let it, but the warning is easy to turn off
// and misses the indirect versions. Compare user-rust/utils/src/bin/dangle.rs,
// which the Rust compiler refuses to build at all, with no way to opt out
// short of `unsafe`.

#include "kernel/types.h"
#include "user/user.h"

__attribute__((noinline)) char *
make_greeting(char *name)
{
  char buf[32];
  int i = 0;
  char *p = "hello, ";

  while (*p)
    buf[i++] = *p++;
  for (p = name; *p; p++)
    buf[i++] = *p;
  buf[i] = 0;

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wreturn-local-addr"
  return buf; // BUG: buf lives on this frame, which dies on return
#pragma GCC diagnostic pop
}

int
main(int argc, char *argv[])
{
  char *a = make_greeting("alice");
  char *b = make_greeting("bob");

  // a and b are the same dead stack address: the second call reused the
  // first's frame. Two "different" strings cannot both live there, yet C
  // handed us pointers to both.
  printf("a points at %p\n", a);
  printf("b points at %p\n", b);
  printf("a = %s\n", a);
  printf("b = %s\n", b);
  exit(0);
}
