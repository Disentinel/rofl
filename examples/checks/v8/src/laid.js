// a getter a helper lays for a name, and a table read through one
{
// an object given back with a key laid on it by defineProperty, and a key laid by a helper that is handed the function that works it out
class Leaf { go() { hit('lkLeaf'); return 'leaf'; } }
function describe(type, inner, value) {
  const get = typeof value === 'function' ? () => value() : () => value;
  return Object.defineProperty({ type, inner }, 'fallback', { get, enumerable: true, configurable: true });
}
class Wrap { constructor(def) { this.def = def; } run() { return this.def.inner.go(); } }
use('lkGiven', new Wrap(describe('a', new Leaf(), 1)).run());
const plain = Object.defineProperty({ inner: new Leaf() }, 'x', { value: 1 });
use('lkPlain', plain.inner.go());
function lazily(object, key, getter) {
  let value;
  Object.defineProperty(object, key, { get() { if (value === undefined) value = getter(); return value; }, configurable: true });
}
const holder = {};
lazily(holder, 'inner', () => { hit('lkMake'); return new Leaf(); });
lazily(holder, 'other', () => { hit('lkOther'); return 5; });
use('lkLazy', holder.inner.go()); use('lkLazyOther', holder.other);
class Def { constructor(def) { this.box = {}; lazily(this.box, 'inner', () => def.getter()); } run() { return this.box.inner.go(); } }
use('lkLazyDef', new Def({ getter: () => new Leaf() }).run());
function derived(computes, table) {
  for (const key in computes) {
    const compute = computes[key];
    Object.defineProperty(table, key, { get() { return compute(this); } });
  }
  return table;
}
const table = derived({ size: (it) => { hit('lkSize'); return it.n; }, twice: (it) => { hit('lkTwice'); return it.n * 2; } }, { n: 4 });
use('lkSize', table.size); use('lkTwice', table.twice);
}
{
class Leaf { run() { return 'leaf'; } }
class A { constructor(def) { this.def = def; } run() { let out; const shape = this.def.shape; for (const key in shape) { const el = shape[key]; out = el.run(); } return out; } }
use('sh.own', new A({ shape: { a: new Leaf() } }).run());
class B { constructor(def) { this.run = () => { const v = { ...def, k: 1 }; return v.shape.a.run(); }; } }
use('sh.spread', new B({ shape: { a: new Leaf() } }).run());
class C { constructor(def) { const sh = def.shape ?? {}; const get = () => { const fresh = { ...sh }; return fresh; }; Object.defineProperty(def, 'shape', { get }); this.run = () => def.shape.a.run(); } }
use('sh.getter', new C({ shape: { a: new Leaf() } }).run());
class D { constructor(def) { const sh = def.shape ?? {}; const get = () => { const fresh = { ...sh }; return fresh; }; Object.defineProperty(def, 'shape', { get }); this.run = () => ({ ...def, k: 1 }).shape.a.run(); } }
use('sh.both', new D({ shape: { a: new Leaf() } }).run());
class E1 { constructor(def) { let value; this.run = () => { value ??= norm(def); return value.shape.a.run(); }; } }
function norm(def) { return { ...def, k: 1 }; }
use('sh.later', new E1({ shape: { a: new Leaf() } }).run());
const memo = new WeakMap(); function normed(def) { let value = memo.get(def); if (!value) { value = norm(def); memo.set(def, value); } return value; }
class F { constructor(def) { this.run = () => { const v = normed(def); return v.shape.a.run(); }; } }
use('sh.memo', new F({ shape: { a: new Leaf() } }).run());
class G { constructor(def) { this.def = def; } run() { let out; const v = { ...this.def, keys: Object.keys(this.def.shape) }; for (const key of v.keys) { const el = v.shape[key]; out = el.run(); } return out; } }
use('sh.keys', new G({ shape: { a: new Leaf() } }).run());
class H { constructor(def) { const desc = Object.getOwnPropertyDescriptor(def, 'shape'); const sh = desc?.get ? desc.get.raw : def.shape ?? {}; this.run = () => sh.a.run(); } }
use('sh.desc', new H({ shape: { a: new Leaf() } }).run());
}
{
// a table of parts handed over, copied by a getter laid on the settings, gone through by its keys
class Leaf { run() { hit('shLeaf'); return 'leaf'; } }
class Obj { constructor(def) {
    this.def = def;
    const sh = def.shape ?? {};
    const get = () => { const fresh = { ...sh }; Object.defineProperty(def, 'shape', { value: fresh }); get.raw = fresh; return fresh; };
    get.raw = sh;
    Object.defineProperty(def, 'shape', { get });
    let value;
    this.run = () => { value ??= normal(def); const shape = value.shape; let out; for (const key of value.keys) { const el = shape[key]; out = el.run(); } return out; };
  } }
function normal(def) { const keys = Object.keys(def.shape); return { ...def, keys }; }
function object(shape, params) { const def = { type: 'object', shape: shape ?? {}, ...params }; return new Obj(def); }
use('shObj', object({ a: new Leaf() }).run());
class Plain { constructor(def) { this.def = def; } run() { const v = normal(this.def); return v.shape.a.run(); } }
use('shPlain', new Plain({ type: 'o', shape: { a: new Leaf() } }).run());
}
