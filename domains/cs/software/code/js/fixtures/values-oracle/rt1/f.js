function cls() {
  let p = 'a';
  class C {
    x = p;
    static y = p;
  }
  p = 'b';
  sink(new C().x);
  sink(C.y);
}
function dfl() {
  let p = 'a';
  function g(v = p) {
    return v;
  }
  p = 'b';
  sink(g());
}
function alias() {
  const o = { k: 'a' };
  const q = o;
  q.k = 'b';
  sink(o.k);
}
function viaFn() {
  const o = { k: 'a' };
  function set(t) {
    t.k = 'b';
  }
  set(o);
  sink(o.k);
}
function objassign() {
  const o = { k: 'a' };
  Object.assign(o, { k: 'b' });
  sink(o.k);
}
function thisprop() {
  const o = {
    k: 'a',
    m() {
      this.k = 'b';
    },
  };
  o.m();
  sink(o.k);
}
function arrw() {
  const a = ['x', 'y'];
  a[1] = 'z';
  sink(a[1]);
}
function arrpush() {
  const a = [];
  a.push('x');
  sink(a[0]);
}
function spreadw() {
  const o = { k: 'a' };
  const q = { ...o, k: 'b' };
  sink(q.k);
}
function destrdef() {
  const { k = 'dflt' } = {};
  sink(k);
}
function cmp() {
  const key = 'k';
  const o = {};
  o[key] = 'v';
  sink(o.k);
}
function swlbl(k) {
  let p = 'a';
  switch (k) {
    default:
      sink(p);
      break;
    case 1:
      p = 'b';
      break;
  }
}
function gen2() {
  let p = 'a';
  function* g() {
    p = 'b';
    yield 1;
  }
  const it = g();
  sink(p);
  it.next();
  sink(p);
}
function glob() {
  globalThis.zz = 'a';
  zz = 'b';
  sink(globalThis.zz);
}
function strobj() {
  const o = { k: 'a' };
  delete o.k;
  sink(o.k);
}
cls(); dfl(); alias(); viaFn(); objassign(); thisprop(); arrw(); arrpush(); spreadw(); destrdef(); cmp(); swlbl(1); swlbl(2); gen2(); glob(); strobj();
