function nest(o) {
  let p = 'a';
  [[p = 'b']] = o;
  sink(p);
}
function nest2(o) {
  let p = 'a';
  ({ k: [p = 'b'] } = o);
  sink(p);
}
function rest(o) {
  let p = 'a';
  [...p] = o;
  sink(p);
}
function rest2(o) {
  let p = 'a';
  ({ ...p } = o);
  sink(p);
}
function rest3(o) {
  let p = 'a';
  [, ...[p]] = o;
  sink(p);
}
function swap() {
  let a = 'x';
  let b = 'y';
  [a, b] = [b, a];
  sink(a);
  sink(b);
}
function forin(o) {
  let p = 'a';
  for ({ k: p = 'f' } of o) {
  }
  sink(p);
}
function forin2(o) {
  let p = 'a';
  for ([[p]] of o) {
  }
  sink(p);
}
function objdef(o) {
  let p = 'a';
  ({ q: p = 'd' } = o);
  sink(p);
}
nest([['n']]); nest([[]]);
nest2({ k: ['m'] }); nest2({ k: [] });
rest([1, 2]); rest2({ z: 1 }); rest3([1, 2, 3]);
swap();
forin([{ k: 'q' }, { }]); forin([]); forin2([[[7]]]);
objdef({ q: 'z' }); objdef({});
