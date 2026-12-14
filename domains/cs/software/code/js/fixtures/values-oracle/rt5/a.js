function setterProto() {
  Object.defineProperty(Object.prototype, 'sp', { set(v) {}, configurable: true });
  const o = {};
  o.sp = 'b';
  sink(o.sp);
  delete Object.prototype.sp;
}
function roProto() {
  Object.defineProperty(Object.prototype, 'rp', { value: 'p', writable: false, configurable: true });
  const o = {};
  o.rp = 'b';
  sink(o.rp);
  delete Object.prototype.rp;
}
function roProto2() {
  Object.defineProperty(Object.prototype, 'rq', { value: 'p', writable: false, configurable: true });
  const o = { };
  o.rq = 'b';
  const r = o.rq;
  sink(r);
  delete Object.prototype.rq;
}
function arrLen() {
  const o = ['a', 'b'];
  o.length = 0;
  sink(o[0]);
}
function arrLen2() {
  const o = ['a', 'b'];
  o.length = 1;
  sink(o[1]);
}
function delProto() {
  Object.prototype.dk = 'p';
  const o = { dk: 'a' };
  delete o.dk;
  sink(o.dk);
  delete Object.prototype.dk;
}
function arrProto() {
  Array.prototype[3] = 'q';
  const o = ['a'];
  o[3] = 'b';
  sink(o[3]);
  delete Array.prototype[3];
}
function arrHole() {
  const o = ['a', 'b'];
  delete o[0];
  Array.prototype[0] = 'h';
  sink(o[0]);
  delete Array.prototype[0];
}
function sw(x) {
  const o = { k: 'a' };
  switch (x) {
    case 1: o.k = 'b';
    case 2: sink(o.k);
  }
}
function sw2(x) {
  const o = { k: 'a' };
  switch (x) {
    case 1: o.k = 'b'; break;
    case 2: o.k = 'c';
    default: sink(o.k);
  }
}
for (const f of [setterProto, roProto, roProto2, arrLen, arrLen2, delProto, arrProto, arrHole]) { try { f(); } catch (e) {} }
sw(1); sw(2); sw(3);
sw2(1); sw2(2); sw2(3);
