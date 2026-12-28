// what a class below makes comes to that class: straight, through a row of a map, through what it was handed itself
class Refs { constructor() { this.m = new Map(); } acquire(k) { let r = this.m.get(k); if (!r) { r = { n: 0, o: this.make(k) }; this.m.set(k, r); } r.n++; return { object: r.o, dispose: () => { this.drop(k, r.o); } }; } }
class RA extends Refs { make(k) { return { die: () => 'a' }; } drop(k, o) { use('ra', o.die()); } }
class RB extends Refs { make(k) { return { die: () => 'b' }; } drop(k, o) { use('rb', o.die()); } }
new RA().acquire('x').dispose(); new RB().acquire('x').dispose();
class Row { constructor() { this.refs = new Map(); }
 acquire(key) { let r = this.refs.get(key); if (!r) { r = { n: 0, object: this.make(key) }; this.refs.set(key, r); } this.kill(key, r.object); } }
class K1 extends Row { constructor() { super(); this.kept = { close() { hit('hh.a'); } }; } make(key) { return this.kept; } kill(key, o) { o.close(); } }
class B extends Row { constructor() { super(); this.box = { of(k) { return { close() { hit('hh.b'); } }; } }; } make(key) { return this.box.of(key); } kill(key, o) { o.close(); } }
class C extends Row { make(key) { return key.copy(); } kill(key, o) { o.close(); } }
class D extends Row { constructor() { super(); this.box = { in: { close() { hit('hh.d'); } } }; } make(key) { return this.box.in; } kill(key, o) { o.close(); } }
class E extends Row { make(key) { return this.other(key); } other(k) { return { close() { hit('hh.e'); } }; } kill(key, o) { o.close(); } }
class F extends Row { make(key) { const x = { close() { hit('hh.f'); } }; return x; } kill(key, o) { o.close(); } }
class G extends Row { make(key) { return key; } kill(key, o) { o.close(); } }
new K1().acquire('k'); new B().acquire('k'); new C().acquire({ copy() { return { close() { hit('hh.c'); } }; } }); new D().acquire('d'); new E().acquire('d'); new F().acquire('d'); new G().acquire({ close() { hit('hh.g'); } });
class Made extends Row { constructor(make) { super(); this.how = make; } make(key) { return this.how(key); } kill(key, o) { o.close(); } }
class Data { constructor(at) { this.rows = new Made(at ?? ((k) => ({ close() { hit('hh.own'); } }))); } go() { this.rows.acquire('k'); } }
new Data().go(); new Data(() => ({ close() { hit('hh.mine'); } })).go();
