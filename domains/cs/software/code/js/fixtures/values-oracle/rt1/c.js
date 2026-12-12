function lab() {
  let p = 'a';
  outer: {
    sink(p);
    p = 'b';
    break outer;
  }
}
function gen() {
  let p = 'a';
  const g = (function* () {
    sink(p);
    yield 1;
    sink(p);
  })();
  g.next();
  p = 'b';
  g.next();
}
function fin() {
  let p = 'a';
  try {
    p = 'b';
    throw 1;
  } catch (e) {
    sink(p);
  }
}
function sw(k) {
  let p = 'a';
  switch (k) {
    case 1:
      p = 'b';
    case 2:
      sink(p);
      break;
  }
}
function clos() {
  let p = 'a';
  const f = () => sink(p);
  f();
  p = 'b';
  f();
}
function lbl() {
  let p = 'a';
  l: for (const i of [1, 2]) {
    sink(p);
    p = 'b';
    continue l;
  }
}
function fr() {
  let p = 'a';
  for (let i = 0; i < 2; i++) {
    sink(p);
    if (i === 0) p = 'b';
  }
}
function getter() {
  let p = 'a';
  const o = {
    get x() {
      return p;
    },
  };
  sink(o.x);
  p = 'b';
  sink(o.x);
}
function rec(n) {
  let p = 'a';
  if (n > 0) {
    rec(n - 1);
  }
  sink(p);
  p = 'b';
}
lab(); gen(); fin(); sw(1); sw(2); clos(); lbl(); fr(); getter(); rec(1);
