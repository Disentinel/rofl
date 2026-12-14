function args(p) {
  p = 'a';
  arguments[0] = 'z';
  sink(p);
}
function wr(a) {
  a[0] = 'w';
}
function args2(p) {
  sink(p);
  wr(arguments);
  sink(p);
}
function args3(p, q) {
  q = 'b';
  arguments[1] = 'c';
  sink(q);
}
function defp(a, b = () => a) {
  a = 'r';
  sink(b());
}
function defp2(a, b = a) {
  a = 'r';
  sink(b);
  sink(a);
}
function destr({ x }) {
  x = 'n';
  sink(x);
}
function destr2([x = 'd']) {
  x = x + '!';
  sink(x);
}
args('i'); args2('i'); args3('i', 'j');
defp('i'); defp2('i'); defp2('i', 'k');
destr({ x: 'o' }); destr2(['e']); destr2([]);
