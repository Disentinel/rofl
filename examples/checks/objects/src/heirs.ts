class A { hit() { return 1; } }
class B { hit() { return 2; } }
class C { hit() { return 3; } }
class Keyed { private map = new Map<string, any>(); get(k: string) { return this.map.get(k); } set(k: string, v: any) { this.map.set(k, v); } }
class Owner { private store: any; constructor(store: any = new Map<string, any>()) { this.store = store; }
  get(k: string) { return this.store.get(k); }
  set(k: string, v: any) { this.store.set(k, v); } }
class Heir extends Owner { constructor() { super(new Keyed()); } }
class Base { protected keep<T>(o: T): T { return o; } }
class U extends Base { private m = this.keep(new Owner()); put() { this.m.set('a', new A()); }
  run() { this.m.get('a').hit(); } }
class V extends Base { private m = this.keep(new Owner()); put() { this.m.set('a', new B()); }
  run() { this.m.get('a').hit(); } }
const u = new U(), v = new V(), h = new Heir();
u.put(); u.run(); v.put(); v.run();
h.set('a', new C());
h.get('a').hit();
