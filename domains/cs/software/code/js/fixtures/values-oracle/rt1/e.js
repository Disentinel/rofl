function shadow() {
  let p = 'a';
  {
    let p = 'b';
    p = 'c';
  }
  sink(p);
}
function shadow2() {
  let p = 'a';
  try {
    throw 1;
  } catch (p) {
    p = 'c';
  }
  sink(p);
}
function shadow3() {
  let p = 'a';
  const f = function (p) {
    p = 'z';
  };
  f();
  sink(p);
}
function selfref(k) {
  let p = 'a';
  p = k ? 'b' : p;
  sink(p);
}
function selfref2() {
  let p = 'a';
  p = p || 'b';
  sink(p);
}
function selfref3() {
  let p = 'a';
  p = [p][0];
  sink(p);
}
function forof() {
  let p = 'a';
  for (p of []) {
  }
  sink(p);
}
function forof2() {
  let p = 'a';
  for (p of ['q']) {
  }
  sink(p);
}
function forin() {
  let p = 'a';
  for (p in { k: 1 }) {
  }
  sink(p);
}
function loophead() {
  let p = 'a';
  let i = 0;
  while (
    sink(p),
    i < 2
  ) {
    p = 'b';
    i++;
  }
}
function forhead() {
  let p = 'a';
  for (
    let i = 0;
    sink(p), i < 2;
    i++
  ) {
    p = 'b';
  }
}
function dowhile() {
  let p = 'a';
  let i = 0;
  do {
    i++;
    sink(p);
    p = 'b';
  } while (i < 2);
}
function destr() {
  let p = 'a';
  [p] = ['b'];
  sink(p);
}
function destrobj() {
  let p = 'a';
  ({ p = 'dd' } = {});
  sink(p);
}
function incr() {
  let p = 1;
  p++;
  sink(p);
}
function condwrite(k) {
  let p = 'a';
  if (k) p = 'b';
  sink(p);
}
function whilewrite(k) {
  let p = 'a';
  while (k-- > 0) p = 'b';
  sink(p);
}
function iife() {
  let p = 'a';
  (function () {
    p = 'b';
  })();
  sink(p);
}
function varredecl() {
  var p = 'a';
  var p = 'b';
  sink(p);
}
function catchfin() {
  let p = 'a';
  try {
    return;
  } finally {
    sink(p);
    p = 'b';
  }
}
shadow(); shadow2(); shadow3(); selfref(0); selfref(1); selfref2(); selfref3(); forof(); forof2(); forin(); loophead(); forhead(); dowhile(); destr(); destrobj(); incr(); condwrite(0); whilewrite(0); iife(); varredecl(); catchfin();
