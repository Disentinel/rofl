#include "util.h"
static int twice(int v) { return add(v, v); }
int add(int a, int b) { return a + b; }
Point make_point(int x, int y) { Point p = { x, y }; p.x = twice(x); return p; }
