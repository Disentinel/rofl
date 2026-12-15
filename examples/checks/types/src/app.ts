// Calls the values cannot answer and the types can: each case is a function whose receiver comes from outside
// (a parameter, a field, a result), so only what TypeScript says of it tells which method runs.

export interface Store {
  save(key: string): void;
  load(key: string): string;
}

export class DiskStore implements Store {
  save(key: string): void { console.log("disk", key); }
  load(key: string): string { return "disk:" + key; }
}

export class MemStore implements Store {
  save(key: string): void { this.last = key; }
  load(key: string): string { return this.last + key; }
  last = "";
}

export interface Cache extends Store {
  drop(key: string): void;
}

export class LruCache extends MemStore implements Cache {
  drop(key: string): void { this.last = key; }
}

export class Base {
  run(): number { return 1; }
  name(): string { return "base"; }
}

export class Sub extends Base {
  run(): number { return 2; }
}

export class Leaf extends Base {}

export class Box<T> {
  constructor(private value: T) {}
  get(): T { return this.value; }
}

export class Pair<A, B> {
  constructor(private a: A, private b: B) {}
  second(): B { return this.b; }
}

export function viaInterface(s: Store): void {
  s.save("a");
}

export function viaSubInterface(c: Cache): void {
  c.drop("a");
  c.load("a");
}

export function viaClass(b: Base): number {
  return b.run();
}

export function viaInherited(l: Leaf): string {
  return l.name();
}

export function viaGeneric(b: Box<Store>): string {
  return b.get().load("k");
}

export function viaGenericSecond(p: Pair<string, Base>): number {
  return p.second().run();
}

export function viaMap(m: Map<string, Base>): number {
  return m.get("x")!.run();
}

export function viaArray(xs: Sub[]): number {
  let n = 0;
  for (const x of xs) n += x.run();
  return n;
}

export function viaUnion(x: Sub | DiskStore): void {
  if (x instanceof Sub) {
    x.run();
  } else {
    x.save("b");
  }
}

export function viaBoth(x: Sub | Leaf): number {
  return x.run();
}

export class Service {
  constructor(private store: Store) {}
  put(): void { this.store.save("d"); }
}

export function make(): Store {
  return new MemStore();
}

export function viaReturn(): string {
  return make().load("e");
}

export function viaLocal(s: Store): void {
  const t: Cache = s as Cache;
  t.drop("f");
}

export function viaAny(x: any): void {
  x.run();
}

export function isStore(x: unknown): x is Store {
  return typeof x === "object" && x !== null && "save" in x;
}

export function viaGuard(x: Base | Store): void {
  if (isStore(x)) x.save("g");
}
