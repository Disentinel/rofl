class A { hit() { return 1; } }
class B { hit() { return 2; } }
export class Box {
	private q: any[] = [];
	private m = new Map<string, any>();
	add(x: any) { this.q.push(x); }
	first() { return this.q[0]; }
	all() { for (const x of this.q) { x.hit(); } }
	each() { this.q.forEach(x => x.hit()); }
	pop() { const q = this.q; q.pop().hit(); }
	put(k: string, v: any) { this.m.set(k, v); }
	ents() { for (const [k, v] of this.m) { v.hit(); } }
	vals() { for (const v of this.m.values()) { v.hit(); } }
	sl() { this.q.slice().filter(x => x.hit()).shift().hit(); }
}
const b1 = new Box(); b1.add(new A()); b1.put('a', new B());
const b2 = new Box(); b2.add(new B());
b1.first().hit();
b2.first().hit();
export class Kept {
	private readonly m = new Map<string, Kept>();
	delete(k: string) { this.m.delete(k); }
	keep(k: string, v: Kept) { this.m.set(k, v); this.m.get(k)!.delete(k); }
}
export function nobody(x: A) { x.hit(); }
new Kept().keep('a', new Kept());
