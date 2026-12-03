static int step(int v) { return v + 1; }
int run(int (*cb)(int), int x) {
  int a = (*cb)(x);
  int b = (*step)(a);
  return a + b;
}
