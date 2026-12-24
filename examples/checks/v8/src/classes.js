// classes: fields, private members, statics, inheritance, super, accessors, mixins
class A {
  field = 'af'; #priv = 'ap'; static s = 'as'; static #sp = 'asp';
  static #count = 0; static { this.block = 'blk'; }
  constructor(v = 'dv') { this.v = v; this.init(); }
  init() { this.i = 'ai'; }
  priv() { return this.#priv; } setPriv(x) { this.#priv = x; return this; }
  static sp() { return A.#sp; }
  #hidden() { return 'hid'; } callHidden() { return this.#hidden(); }
  get acc() { return this.v; } set acc(x) { this.v = x; }
  over() { return 'A.over'; } callsOver() { return this.over(); }
  static create(v) { return new A(v); }
  static has(o) { return #priv in o; }
  ['dyn' + 'amic']() { return 'dyn'; }
}
class B extends A {
  field = 'bf';
  constructor() { super('fromB'); this.own = 'bo'; }
  init() { super.init(); this.i2 = 'bi'; }
  over() { return 'B.over'; }
  up() { return super.over(); }
  get acc() { return super.acc; }
}
use('field', new A().field); use('priv', new A().priv()); use('static', A.s); use('staticPriv', A.sp());
use('block', A.block); use('default', new A().v); use('ctorArg', new A('gv').v); use('init', new A().i);
use('setPriv', new A().setPriv('np').priv()); use('hidden', new A().callHidden());
use('accessor', new A('acc').acc);
const a = new A(); a.acc = 'set'; use('accessorSet', a.v);
use('create', A.create('cr').v); use('brand', A.has(new A()));
use('dynamic', new A().dynamic());
const b = new B();
use('fieldOver', b.field); use('superArg', b.v); use('inheritedInit', b.i); use('overInit', b.i2);
use('dispatch', b.callsOver()); use('superCall', b.up()); use('dispatchBase', a.callsOver()); use('superAcc', b.acc);
use('staticInherited', B.s); use('instanceof', b instanceof A); use('instanceNot', a instanceof B);
const Mixin = (Base) => class extends Base { mixed() { return 'mx'; } };
class C extends Mixin(A) { }
use('mixin', new C('cv').mixed()); use('mixinBase', new C('cv').v);
class NoCtor extends B { }
use('noCtor', new NoCtor().own);
class Counter { static #n = 0; static next() { return ++Counter.#n; } }
use('counter', Counter.next());
class Single { static inst; static get() { if (!Single.inst) Single.inst = new Single(); return Single.inst; } name = 'single'; }
use('singleton', Single.get().name);
class Reg { static items = new Map(); static of(k) { if (!this.items.has(k)) this.items.set(k, new this(k)); return this.items.get(k); } constructor(k) { this.k = k; } }
use('registry', Reg.of('rk').k);
const Expr = class Inner { who() { return Inner.tag; } static tag = 'innerTag'; };
use('classExpr', new Expr().who());
class Ret { constructor() { return { other: 'ro' }; } }
use('ctorReturns', new Ret().other);
class T { constructor() { this.t = new.target === T; } }
use('newTarget', new T().t);
class Lazy { get data() { const v = 'lz'; Object.defineProperty(this, 'data', { value: v }); return v; } }
use('lazy', new Lazy().data);
class Fluent { parts = []; add(p) { this.parts.push(p); return this; } first() { return this.parts[0]; } }
use('fluent', new Fluent().add('p1').add('p2').first());
class Ev { hs = {}; on(n, f) { (this.hs[n] ||= []).push(f); } fire(n, v) { for (const f of this.hs[n] ?? []) f(v); } }
const ev = new Ev(); ev.on('x', (v) => use('event', v)); ev.fire('x', 'evv');
