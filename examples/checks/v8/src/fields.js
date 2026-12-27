// a function in one field run with what lies in another field of the same object
class Obs { constructor(v, eq) { this._v = v; this._eq = eq; } set(v) { if (!this._eq(this._v, v)) { this._v = v; } } get() { return this._v; } }
const A = { ma() { hit('obs.ma'); return 1; } }; const A2 = { ma() { hit('obs.ma2'); return 2; } };
const B = { mb() { hit('obs.mb'); return 1; } }; const B2 = { mb() { hit('obs.mb2'); return 2; } };
const oa = new Obs(A, (x, y) => { use('obs.ax', x.ma()); return x.ma() === y.ma(); });
const ob = new Obs(B, (x, y) => { use('obs.bx', x.mb()); return x.mb() === y.mb(); });
oa.set(A2); ob.set(B2);
class Lazy { constructor(o) { this.make = o.make; this.done = o.done; this.x = o.x; } go() { return this.done(this.make(this.x)); } }
const l1 = new Lazy({ x: 'l1', make: (x) => ({ v: x }), done: (r) => { use('lazy.1', r.v); return r; } });
const l2 = new Lazy({ x: 'l2', make: (x) => ({ v: x }), done: (r) => { use('lazy.2', r.v); return r; } });
l1.go(); l2.go();
