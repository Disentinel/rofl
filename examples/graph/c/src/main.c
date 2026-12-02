#include <stdio.h>
#include "util.h"
int main(void) {
  Point p = make_point(1, 2);
  printf("%d\n", add(p.x, p.y));
  return 0;
}
