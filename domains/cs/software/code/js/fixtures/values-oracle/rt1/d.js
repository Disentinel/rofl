function ev() {
  let p = 'a';
  eval("p = 'e'");
  sink(p);
}
function wth() {
  let p = 'a';
  const o = { p: 'w' };
  with (o) {
    sink(p);
  }
}
function arr() {
  const o = [];
  o[0] = 'a';
  o[0] = 'b';
  sink(o[0]);
}
function arr2() {
  const o = ['a'];
  o[0] = 'b';
  sink(o[0]);
}
function arr3() {
  const o = [];
  o.push('a');
  o.push('b');
  sink(o[1]);
}
function sloppy(a) {
  arguments[0] = 'z';
  sink(a);
}
function aw() {
  let p = 'a';
  const f = async () => {
    await null;
    sink(p);
  };
  const r = f();
  p = 'b';
  return r;
}
function thrower() {
  let p = 'a';
  try {
    try {
      p = 'b';
      throw 1;
    } finally {
      sink(p);
    }
  } catch (e) {}
}
function rep() {
  let p = 'a';
  'x'.replace('x', () => {
    sink(p);
    return '';
  });
  p = 'b';
}
function valueOf() {
  let p = 'a';
  const o = {
    valueOf() {
      sink(p);
      return 1;
    },
  };
  p = 'b';
  +o;
}
function cond(k) {
  let p = 'a';
  k && (p = 'b');
  sink(p);
}
function dstr() {
  let p = 'a';
  ({ p } = { p: 'b' });
  sink(p);
}
function inc() {
  let p = 'a';
  const q = [p, (p = 'b')];
  sink(q[0]);
  sink(p);
}
ev(); wth(); arr(); arr2(); arr3(); sloppy('s'); aw(); thrower(); rep(); valueOf(); cond(1); dstr(); inc();
