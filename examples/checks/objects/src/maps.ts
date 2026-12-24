class A { hit() { return 1; } } class B { hit() { return 2; } }
class Entry<T> { constructor(readonly key: string, readonly value: T) { } }
// a map of the code's own: what is put in stands wrapped in an Entry
class KeyMap<T> {
  private readonly map = new Map<string, Entry<T>>();
  put(k: string, v: T) { this.map.set(k + '/', new Entry(k, v)); }
  take(k: string) { return this.map.get(k + '/')?.value; }
  *values() { for (const e of this.map.values()) { yield e.value; } }
}
function hitAll(xs: Iterable<any>) {
  for (const x of xs) { x.hit(); }
}
class HoldsA {
  private readonly m = new KeyMap<A>();
  fill() { this.m.put('a', new A()); }
  go() { this.m.take('a')!.hit(); }
  all() { hitAll(this.m.values()); }
}
class HoldsB {
  private readonly m = new KeyMap<B>();
  fill() { this.m.put('b', new B()); }
  go() { this.m.take('b')!.hit(); }
  all() { for (const x of this.m.values()) { x.hit(); } }
}
class Plain {
  private readonly m = new Map<string, B>();
  fill() { this.m.set('b', new B()); }
  all() { goAll(this.m.values()); }
}
function goAll(xs: Iterable<any>) {
  for (const x of xs) { x.hit(); }
}
const a = new HoldsA(); a.fill(); a.go(); a.all();
const b = new HoldsB(); b.fill(); b.go(); b.all();
const p = new Plain(); p.fill(); p.all();
class Val<T> {
  private v: T | undefined; constructor(first?: T) { this.v = first; }
  get() { return this.v; }
  set(x: T) { this.v = x; }
}
const va = new Val<A>(undefined); va.set(new A());
const vb = new Val<B>(undefined); vb.set(new B());
va.get()!.hit();
vb.get()!.hit();
class Slot {
  private held: any;
  get val() { return this.held; }
  set val(x: any) { x.hit(); this.held = x; }
}
const slot = new Slot(); slot.val = () => 1;
const run = slot.val;
run(new B());
class Keyed {
  private map: Map<any, Entry<any>> = new Map();
  private toKey: (k: any) => any;
  constructor(toKey?: (k: any) => any) { this.toKey = toKey ?? String; }
  put(k: any, v: any) { this.map.set(this.toKey(k), new Entry(k, v)); }
  each(f: (v: any) => void) { for (const [, e] of this.map) { f(e.value); } }
}
const byA = new Keyed(k => k.hit());
const byB = new Keyed(k => k.hit());
byA.put(new A(), new B());
byB.put(new B(), new A());
byA.each(v => v.hit());
byB.each(v => v.hit());
