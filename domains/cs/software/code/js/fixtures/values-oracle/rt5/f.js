function v1() {
  var o = { k: 'a' };
  o.k = 'x';
  var o = { k: 'b' };
  sink(o.k);
}
function v2() {
  var o = { k: 'a' };
  sink(o.k);
  var o = { k: 'b' };
  o.k = 'x';
  sink(o.k);
}
function v3(c) {
  if (c) { var o = { k: 'a' }; } else { var o = { k: 'b' }; }
  o.k = 'x';
  sink(o.k);
}
function v4() {
  var o = { k: 'a' };
  sink(o.k);
  var o = { k: 'b' };
  sink(o.k);
  o.k = 'c';
}
function v5(o) {
  var o = { k: 'b' };
  o.k = 'c';
  sink(o.k);
}
function v6(o) {
  var o;
  o.k = 'c';
  sink(o.k);
}
function v7() {
  var o = { k: 'a' };
  o.k = 'x';
  { var o = { k: 'b' }; }
  sink(o.k);
}
function v8() {
  const o = { k: 'a' };
  o.k = 'x';
  { const o = { k: 'b' }; sink(o.k); }
}
function v9() {
  const o = { k: 'a' };
  { const o = { k: 'b' }; o.k = 'x'; }
  sink(o.k);
}
function v10() {
  const o = { k: 'a' };
  { const o = { k: 'b' }; sink(o.k); o.k = 'x'; }
  sink(o.k);
}
function v11() {
  const o = { k: 'a' };
  try { throw { k: 'b' }; } catch (o) { o.k = 'x'; sink(o.k); }
  sink(o.k);
}
function v12() {
  const o = { k: 'a' };
  o.k = 'x';
  for (const o of [{ k: 'b' }]) { sink(o.k); }
}
function v13() {
  const o = { k: 'a' };
  o.k = 'x';
  const f = function (o) { sink(o.k); };
  f({ k: 'b' });
}
function v14() {
  const o = { k: 'a' };
  o.k = 'x';
  const f = (o = { k: 'b' }) => { sink(o.k); };
  f();
}
function v15() {
  const o = { k: 'a' };
  o.k = 'x';
  class C { m() { const o = { k: 'b' }; sink(o.k); } }
  new C().m();
}
function v16() {
  const o = { k: 'a' };
  o.k = 'x';
  const q = { o: { k: 'b' } };
  sink(q.o.k);
}
function v17() {
  const o = { k: 'a' };
  o.k = 'x';
  const q = { o: { k: 'b' } };
  const { o: o2 } = q;
  sink(o2.k);
}
function v18() {
  const o = { k: 'a' };
  o.k = 'x';
  sink(({ k: 'b' }).k);
}
function v19() {
  const o = { k: 'a' };
  o.k = 'x';
  sink(o.k);
  return { k: 'b' };
}
function v20() {
  var o = { k: 'a' };
  for (var o = { k: 'b' }, i = 0; i < 1; i++) { o.k = 'x'; }
  sink(o.k);
}
function v21() {
  var o = { k: 'a' };
  o.k = 'x';
  function o() {}
  sink(o.k);
}
for (const f of [v1,v2,v3,v4,v5,v6,v7,v8,v9,v10,v11,v12,v13,v14,v15,v16,v17,v18,v19,v20,v21]) { try { f(true); } catch (e) {} }
v3(false);
