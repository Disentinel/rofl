function keys1() {
  const o = { 1: 'a' };
  o['1'] = 'b';
  sink(o[1]);
}
function keys2() {
  const o = { '1': 'a' };
  o[1.0] = 'b';
  sink(o['1']);
}
function keys3() {
  const o = { 16: 'a' };
  o[0x10] = 'b';
  sink(o[16]);
}
function keys4() {
  const o = { 1: 'a' };
  o[1.5] = 'b';
  sink(o[1]);
}
function keys5() {
  const o = { k: 'a' };
  o['k '] = 'b';
  sink(o.k);
}
function keys6() {
  const o = [ 'a', 'b' ];
  o['0'] = 'c';
  sink(o[0]);
}
function keys7() {
  const o = [ 'a', 'b' ];
  o[-0] = 'c';
  sink(o[0]);
}
function keys8() {
  const o = [ 'a', 'b' ];
  o['00'] = 'c';
  sink(o[0]);
}
function keys9() {
  const o = [ 'a', 'b' ];
  o[true] = 'c';
  sink(o.true);
}
function keys10() {
  const o = { k: 'a' };
  o[`k`] = 'c';
  sink(o.k);
}
function keys11() {
  const o = { null: 'a' };
  o[null] = 'c';
  sink(o.null);
}
function keys12() {
  const o = { k: 'a' };
  o['k'] = 'c';
  sink(o.k);
}
function keys13() {
  const o = { 1e3: 'a' };
  o[1000] = 'c';
  sink(o[1000]);
}
function keys14() {
  const o = { 0.1: 'a' };
  o[0.10] = 'c';
  sink(o['0.1']);
}
function keys15() {
  const o = { 1: 'a' };
  o[1n] = 'c';
  sink(o[1]);
}
function keys16() {
  const o = { k: 'a', k: 'z' };
  o.k = 'c';
  sink(o.k);
}
function keys17() {
  const o = { k: 'a' };
  sink(o.k);
  o.k = 'c';
}
function keys18() {
  const o = { k: 'a' };
  sink(o?.k);
  o.k = 'c';
}
function keys19() {
  const o = { k: 'a' };
  o.k ||= 'c';
  sink(o.k);
}
function keys20() {
  const o = { k: 'a' };
  o.k &&= 'c';
  sink(o.k);
}
function keys21() {
  const o = { k: undefined };
  o.k ??= 'c';
  sink(o.k);
}
function keys22() {
  const o = { k: 'a' };
  o.k += 'c';
  sink(o.k);
}
function keys23() {
  const o = { k: 'a' };
  [o.k] = ['c'];
  sink(o.k);
}
function keys24() {
  const o = { k: 'a' };
  ({ x: o.k } = { x: 'c' });
  sink(o.k);
}
function keys25() {
  const o = { k: 'a' };
  for (o.k of ['c']) {}
  sink(o.k);
}
function keys26() {
  const o = { k: 'a' };
  for (o.k in { c: 1 }) {}
  sink(o.k);
}
function keys27() {
  const o = { k: 'a' };
  o.k++;
  sink(o.k);
}
function keys28() {
  const o = { k: 'a' };
  const p = (o.k = 'c');
  sink(o.k);
}
for (const f of [keys1,keys2,keys3,keys4,keys5,keys6,keys7,keys8,keys9,keys10,keys11,keys12,keys13,keys14,keys15,keys16,keys17,keys18,keys19,keys20,keys21,keys22,keys23,keys24,keys25,keys26,keys27,keys28]) { try { f(); } catch (e) {} }
