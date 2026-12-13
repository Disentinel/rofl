let g = 0;
function sw1(k) {
  let x = 'a';
  switch (k) { case 1: x = 'b'; break; default: x = 'c'; }
  sink(x);
}
function sw2(k) {
  let x = 'a';
  switch (k) { default: x = 'c'; case 1: if (g === 0) break; x = 'b'; }
  sink(x);
}
function sw3(k) {
  let x = 'a';
  switch (k) { case 1: x = 'b'; default: if (g === 0) { x = 'q'; } }
  sink(x);
}
function sw4(k) {
  let x = 'a';
  switch (k) { case (x = 'z', 1): x = 'b'; break; default: x = 'c'; }
  sink(x);
}
function sw5(k) {
  let x = 'a';
  switch (k) { case 1: { break; } default: x = 'c'; }
  sink(x);
}
function sw6(k) {
  let x = 'a';
  switch (k) { case 1: for (;;) { break; } x = 'b'; break; default: x = 'c'; }
  sink(x);
}
function sw7(k) {
  let x = 'a';
  switch (k) { case 1: if (g === 0) break; x = 'b'; break; default: x = 'c'; }
  sink(x);
}
function sw8(k) {
  let x = 'a';
  switch (k) { case 1: x = 'b'; default: x = 'c'; }
  sink(x);
}
function ifs(c) {
  let x = 'a';
  if (c) { x = 'b'; } else { if (g === 0) { x = 'c'; } }
  sink(x);
}
function ifs2(c) {
  let x = 'a';
  if (c) { x = 'b'; } else if (g === 0) { return; } else { x = 'q'; }
  sink(x);
}
function ifs3() {
  let x = 'a';
  if (g === 0) x = 'b'; else x = 'c';
  sink(x);
}
function ifs4() {
  let x = 'a';
  do { if (g === 0) continue; x = 'b'; } while (false);
  sink(x);
}
function ifs5() {
  let x = 'a';
  for (let i = 0; i < 2; i++) { if (g === 0) continue; x = 'b'; }
  sink(x);
}
function tr1() {
  let x = 'a';
  try { x = 'b'; } catch (e) { x = 'c'; }
  sink(x);
}
function tr2() {
  let x = 'a';
  try { throw 1; } catch (e) { x = 'c'; } finally { }
  sink(x);
}
function tr3() {
  let x = 'a';
  try { x = 'b'; throw 1; } catch (e) { sink(x); } finally { sink(x); }
}
function tr4() {
  let x = 'a';
  try { x = 'b'; g = g; } catch (e) { sink(x); }
}
function tr5() {
  let x = 'a';
  try { x = 'b'; null.f; } catch (e) { sink(x); }
}
function tr6() {
  let x = 'a';
  try { x = 'b'; x = 'c'; } finally { sink(x); }
}
function tr7() {
  let x = 'a';
  try { x = 'b'; ({}).f.g; x = 'c'; } catch (e) { sink(x); }
}
function tr8() {
  let x = 'a';
  try { x = 'b'; let y = 'c'; y = foo(); } catch (e) { sink(x); }
}
function tr9() {
  let x = 'a';
  try { x = 'b'; throw 1; } finally { sink(x); }
}
function tr10() {
  let x = 'a';
  try { x = 'b'; x = (() => { throw 1; })(); } catch (e) { sink(x); }
}
function tr11() {
  let x = 'a';
  try { x = 'b'; x = 'c'; y = 1; x = 'd'; } catch (e) { sink(x); }
}
function tr12() {
  let x = 'a';
  try { x = 'b'; x = null.q; } catch (e) { sink(x); }
}
function tr13() {
  let x = 'a';
  try { x = 'b'; x += null.q; } catch (e) { sink(x); }
}
function tr14() {
  let x = 'a';
  try { x = 'b'; } catch (e) { sink(x); }
  sink(x);
}
function tr15() {
  let x = 'a';
  try { x = 'b'; const z = 1; z = 2; } catch (e) { sink(x); }
}
for (const f of [sw1, sw2, sw3, sw4, sw5, sw6, sw7, sw8, ifs, ifs2, ifs3, ifs4, ifs5, tr1, tr2, tr3, tr4, tr5, tr6, tr7, tr8, tr9, tr10, tr11, tr12, tr13, tr14, tr15]) { for (const k of [1, 2]) { try { f(k); } catch (e) {} } }
