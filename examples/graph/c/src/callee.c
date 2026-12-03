#include "util.h"
int thrice(int x) { return add(x, x); }
int (*handler)(int) = thrice;
int (*pick(int k))(int) { return handler; }
int run(int (*cb)(int), int x) {
  int a = (*cb)(x);
  int b = (*handler)(x);
  int c = (*thrice)(x);
  int d = (cb)(x);
  int e = pick(x)(a);
  int f = (x ? cb : handler)(b);
  return a + b + c + d + e + f;
}
