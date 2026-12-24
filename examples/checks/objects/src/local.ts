class A { hit() { return 1; } go() { return true; } }
class B { hit() { return 2; } }
class Cell { set(k: string, v: any) { return v; } }
function made() { const r: any[] = []; r.push(new A()); return r; }
function table(k: string) { const d: any = {}; d[k] = new B(); return d; }
export function lists(key: string) {
	for (const x of made()) { x.hit(); }
	made().forEach(x => x.hit());
	made()[0].hit();
	const q = [...made()]; q.shift().hit();
	const w = made().filter(x => x.go()).map(x => x); w[0].hit();
	const d = table(key); d[key].hit();
	Object.values(d).forEach((v: any) => v.hit());
	const m = new Map<string, any>(); m.set(key, new A()); m.get(key).hit();
}
// a copy is asked as the original: at the key, and of this call's own argument
function clone(o: any): any {
	if (Array.isArray(o)) { const r: any[] = []; for (const e of o) { r.push(clone(e)); } return r; }
	const r: any = {}; for (const k in o) { r[k] = clone(o[k]); } return r;
}
export function copies() {
	clone({ a: new A(), b: new B() }).a.hit();
	clone([new B()])[0].hit();
	clone({ a: { b: new B() } }).a.b.hit();
}
// maps within a map: `set` is the map's own, not the `set` of a value that lies in it
class Nest {
	private d: Map<string, any> = new Map();
	put(v: any, k: string) {
		let m = this.d; if (!m.has(k)) { m.set(k, new Map()); } m = m.get(k);
		m.set(k, v);
	}
}
new Nest().put(new Cell(), 'a');
// past the `typeof` test no object is left
class Place {
	s: any; a: any;
	constructor(d: any, a?: any) {
		if (typeof d === 'object') { this.s = d.s; } else { this.s = d; this.a = a; }
	}
	run() {
		this.a.hit();
		this.s.hit();
	}
}
new Place(new A()).run(); new Place('x', new B()).run();
// `super.m()` runs the m of the class above, and hands it this subclass's own argument
class Base { m(x: any) { x.hit(); } }
class One extends Base { m(x: any) { super.m(new A()); } }
class Two extends Base { m(x: any) { super.m(x); } }
new One().m(new B()); new Two().m(new B());
// a symbol names one member: what is written at it is not read at another key
const kReady = Symbol('ready'), kStop = Symbol('stop');
function ready(o: any) { o[kReady].hit(); }
function start(o: any) { return o[kReady](); }
function table2(o: any, k: string) { o[k].hit(); }
export function symbols(k: string) {
	const o: any = { a: 1 }; o[kReady] = new A(); o[kStop] = new B(); ready(o);
	const f: any = { a: 1 }; f[kReady] = () => new A(); f[kStop] = () => new B(); start(f).hit();
	const t: any = { a: 1 }; t[k] = new A(); t[kStop] = new B(); table2(t, k);
}
// what a function gives back out of its rest arguments is the argument of that very call
function append(to: any, ...items: any[]) { if (items.length === 1) return items[0]; }
export function appended(to: any) {
	append(to, new A()).hit();
	append(to, new B()).hit();
}
