function acc() {
  let p = 'a';
  const o = {
    get g() { p = 'g'; return 1; },
    set s(v) { p = 's'; },
  };
  p = 'b';
  o.g;
  sink(p);
  o.s = 1;
  sink(p);
}
function thisw() {
  let p = 'a';
  const o = {
    m() { p = 'm'; },
  };
  p = 'b';
  o.m();
  sink(p);
}
function oc2(o) {
  let p = 'a';
  p = 'b';
  o?.[(p = 'c', 'k')];
  sink(p);
}
function cls() {
  let p = 'a';
  p = 'b';
  class C { static [(p = 'c', 'k')] = 1; }
  sink(p);
}
function tag() {
  let p = 'a';
  p = 'b';
  const f = (s) => s;
  f`${p = 'c'}`;
  sink(p);
}
function dflt(x = 'a') {
  sink(x);
}
function dflt2(o) {
  let { x = 'a', y = x } = o;
  sink(y);
  x = 'z';
  sink(x);
}
function ev() {
  let p = 'a';
  p = 'b';
  eval("p = 'e'");
  sink(p);
}
acc(); thisw(); oc2({}); oc2(null); cls(); tag(); dflt(); dflt(undefined); dflt(null); dflt2({}); dflt2({ x: 'q' }); dflt2({ y: 'w' });
