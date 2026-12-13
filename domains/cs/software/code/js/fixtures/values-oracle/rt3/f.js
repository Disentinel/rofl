function hoist() {
  let p = 'a';
  w();
  sink(p);
  function w() {
    p = 'w';
  }
}
function hoist2() {
  var p = 'a';
  w();
  sink(p);
  function w() { p = 'w'; }
}
function hoist3(p) {
  w();
  sink(p);
  function w() { p = 'w'; }
}
function rhs() {
  let p = 'a';
  p = (sink(p), 'b');
  sink(p);
}
function cnd(k) {
  let p = 'a';
  p = 'b';
  if ((sink(p), k)) {
    p = 'x';
  } else {
    p = 'y';
  }
  sink(p);
}
function arm(k) {
  let p = 'a';
  if (k) {
    sink(p);
    p = 'x';
  } else {
    p = 'y';
  }
  sink(p);
}
function retex() {
  let p = 'a';
  p = 'b';
  if (p) {
    p = 'x';
    return sink(p);
  }
}
function trycatch() {
  let p = 'a';
  try {
    p = 'x';
    return thrower();
  } catch (e) {
    sink(p);
  }
}
function thrower() {
  throw 1;
}
function trycatch2() {
  let p = 'a';
  try {
    if (p) {
      p = 'x';
      return thrower();
    }
  } catch (e) {
    sink(p);
  }
  sink(p);
}
function tcall(k) {
  let p = 'a';
  try {
    p = 'x';
    thrower();
    p = 'y';
  } catch (e) {
    sink(p);
  }
}
function pdef(p,
  q = sink(p)) {
  p = 'w';
}
function pdef2(p, q = (p = 'dq')) {
  sink(p);
}
function pvar(p) {
  var p;
  sink(p);
}
function pfn(p) {
  sink(p);
  function p() {}
}
function pfn2(p) {
  p = 'z';
  sink(p);
  function p() {}
}
function wth() {
  let p = 'a';
  p = 'b';
  with ({ p: 'obj' }) {
    sink(p);
  }
}
function wth2() {
  let p = 'a';
  with ({ p: 'obj' }) {
    p = 'c';
  }
  sink(p);
}
hoist(); hoist2(); hoist3('i'); rhs(); cnd(1); cnd(0); arm(1); arm(0); retex(); trycatch(); trycatch2(); tcall();
pdef('i'); pdef2('i'); pdef2('i', 'q'); pvar('i'); pfn('i'); pfn2('i'); wth(); wth2();
