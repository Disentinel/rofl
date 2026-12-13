function sw(k) {
  let p;
  switch (k) {
    case 1:
      p = 'a';
      break;
    case 2:
      p = 'b';
      break;
    default:
      p = 'c';
  }
  sink(p);
}
function wt(k) {
  let p = 'a';
  while (true) {
    p = 'b';
    if (k) break;
    p = 'c';
    break;
  }
  sink(p);
}
function thw(k) {
  let p = 'a';
  p = 'b';
  if (k) {
    throw 1;
  }
  sink(p);
}
function neg(x) {
  if (!x) x = 'd';
  sink(x);
}
function opts(o) {
  o = Object.assign({}, { m: 'd' }, o);
  sink(o.m);
}
function nn(x) {
  x = x ?? 'd';
  sink(x);
}
function nn2() {
  let x = null;
  x ??= 'd';
  sink(x);
}
function ter(k) {
  let p = 'a';
  k ? (p = 'b') : (p = 'c');
  sink(p);
}
function ter2(k) {
  let p = 'a';
  k && (p = 'b');
  sink(p);
}
function lp() {
  let p = 'a';
  for (let i = 0; i < 2; i++) {
    sink(p);
    p = 'b';
  }
}
function wl() {
  let p = 'a';
  let i = 0;
  while (i < 2) {
    p = 'b';
    i++;
  }
  sink(p);
}
function fo() {
  let p = 'a';
  for (p of ['x', 'y']) {
  }
  sink(p);
}
function fi() {
  let p = 'a';
  for (p in { k: 1 }) {
  }
  sink(p);
}
sw(1); sw(2); sw(3); wt(1); wt(0); thw(0); thw(0); neg(0); neg('z'); opts({ m: 'o' }); opts({}); nn(null); nn('q'); nn2(); ter(1); ter(0); ter2(1); ter2(0); lp(); wl(); fo(); fi();
