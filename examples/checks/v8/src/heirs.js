// what a class below makes comes to that class
class Coll { constructor() { this.m = new Map(); } acquire(k) { let o = this.m.get(k); if (!o) { o = this.create(k); this.m.set(k, o); } return o; } release(k) { const o = this.m.get(k); this.destroy(o); } }
class CA extends Coll { create() { return { bye() { hit('hr.a'); } }; } destroy(o) { o.bye(); } }
class CB extends Coll { create() { return { bye() { hit('hr.b'); } }; } destroy(o) { o.bye(); } }
const ca = new CA(); const cb = new CB(); ca.acquire('x'); cb.acquire('x'); ca.release('x'); cb.release('x');
class Tpl { go() { return this.end(this.make()); } }
class T1 extends Tpl { make() { return 't1'; } end(x) { use('hr.t1', x); return x; } }
class T2 extends Tpl { make() { return 't2'; } end(x) { use('hr.t2', x); return x; } }
new T1().go(); new T2().go();
class Base { hello() { hit('sp.base'); } } class S1 extends Base { hello() { hit('sp.1'); super.hello(); } } class S2 extends Base { hello() { hit('sp.2'); super.hello(); } }
new S1().hello(); new S2().hello();
