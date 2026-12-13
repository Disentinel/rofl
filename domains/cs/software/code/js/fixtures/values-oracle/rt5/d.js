function cl1() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; };
  f();
  sink(o.k);
}
function cl2() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; };
  o.k = 'x';
  f();
  sink(o.k);
}
function cl3() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; };
  o.k = 'x';
  if (g1) f();
  sink(o.k);
}
function cl4() {
  const o = { k: 'a' };
  function f() { o.k = 'b'; }
  o.k = 'x';
  [1].forEach(f);
  sink(o.k);
}
function cl5() {
  const o = { k: 'a' };
  const f = () => o.k;
  o.k = 'x';
  sink(f());
  o.k = 'y';
}
function cl6() {
  const o = { k: 'a' };
  const f = () => o.k;
  sink(f());
  o.k = 'y';
}
function cl7() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; };
  const r = () => o.k;
  f();
  o.k = 'x';
  sink(r());
}
function cl8() {
  const o = { k: 'a' };
  const r = () => o.k;
  sink(r());
  o.k = 'x';
  sink(r());
}
function cl9() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; return 1; };
  o.k = 'x';
  sink(f() + o.k.length);
  sink(o.k);
}
function cl10() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; return 1; };
  o.k = 'x';
  const r = [f(), o.k];
  sink(r[1]);
}
function cl11() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; return 1; };
  o.k = 'x';
  sink(f() ? o.k : 0);
}
function cl12() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; return 1; };
  o.k = 'x';
  sink(o.k, f());
}
function cl13() {
  const o = { k: 'a' };
  const f = () => { o.k = 'b'; return 1; };
  sink(o.k);
  f();
  o.k = 'x';
}
let g1 = 1;
for (const f of [cl1,cl2,cl3,cl4,cl5,cl6,cl7,cl8,cl9,cl10,cl11,cl12,cl13]) { try { f(); } catch (e) {} }
