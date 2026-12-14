let g = 0;
function early1() {
  let x = 'a';
  function w() { if (g === 0) return; x = 'b'; }
  w();
  sink(x);
}
function early2() {
  let x = 'a';
  (function () { if (g === 0) return; x = 'b'; })();
  sink(x);
}
function early3() {
  let x = 'a';
  function w() { if (g === 0) return; x = 'b'; }
  w = function () {};
  w();
  sink(x);
}
function early4() {
  let x = 'a';
  function w() { x = 'b'; }
  { function w() { } }
  w();
  sink(x);
}
function early5() {
  let x = 'a';
  function w() { x = 'b'; }
  function w() { }
  w();
  sink(x);
}
function early6() {
  let x = 'a';
  function w(c) { x = 'b'; }
  let w2 = w;
  w = null;
  try { w2(); } catch (e) {}
  sink(x);
}
function thrower() {
  let x = 'a';
  function w() { throw 1; x = 'b'; }
  try { w(); } catch (e) {}
  sink(x);
}
function plus() {
  let x = 'a';
  try { x += { valueOf() { throw 1; } }; } catch (e) {}
  sink(x);
}
function destr() {
  let x = 'a';
  try { [x] = null; } catch (e) {}
  sink(x);
}
function destr2() {
  let x = 'a';
  try { ({ x } = null); } catch (e) {}
  sink(x);
}
function lab() {
  let x = 'a';
  l: { if (g === 0) break l; x = 'b'; }
  sink(x);
}
function lab2() {
  let x = 'a';
  l: { { if (g === 0) break l; } x = 'b'; }
  sink(x);
}
function wh() {
  let x = 'a';
  while (g === 0) { x = 'b'; break; }
  sink(x);
}
function wh2() {
  let x = 'a';
  for (; g === 1; ) { x = 'b'; }
  sink(x);
}
function forof() {
  let x = 'a';
  for (x of []) { }
  sink(x);
}
function forof2() {
  let x = 'a';
  for (const y of (x = 'b', [])) { }
  sink(x);
}
for (const f of [early1, early2, early3, early4, early5, early6, thrower, plus, destr, destr2, lab, lab2, wh, wh2, forof, forof2]) { try { f(); } catch (e) {} }
