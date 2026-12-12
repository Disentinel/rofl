function d1(o) {
  let p = 'a';
  [p = 'dd'] = o;
  sink(p);
}
function d2(o) {
  let p = 'a';
  [p] = o;
  sink(p);
}
function d3(o) {
  let p = 'a';
  ({ p = 'dd' } = o);
  sink(p);
}
function d4(o) {
  let p = 'a';
  const [q = 'k'] = o;
  sink(q);
}
function d5(o) {
  let p = 'a';
  for ([p = 'ff'] of o) {
  }
  sink(p);
}
function d6(o) {
  let p = 'a';
  ({ x: [p] } = o);
  sink(p);
}
function d7(o) {
  let p = 'a';
  [...p] = o;
  sink(p);
}
function ar(a) {
  a = 'x';
  arguments[0] = 'y';
  sink(a);
}
function ar2(a) {
  arguments[0] = 'y';
  sink(a);
}
function ar3(a) {
  a = 'x';
  sink(arguments[0]);
}
d1([]); d1(['e']); d2(['e']); d3({}); d4([]); d5([[]]); d6({ x: ['z'] }); d7(['r']);
ar('p'); ar2('p'); ar3('p');
