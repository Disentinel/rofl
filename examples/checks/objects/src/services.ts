class Fox { hit() { return 'fox'; } }
class Hen { hit() { return 'hen'; } }
class Elk { hit() { return 'elk'; } }
const keyFor = (name: string): any => { const key: any = (_t: any, _k: any, _i: number) => { }; key.toString = () => name; return key; };
const IFox = keyFor('fox'), IHen = keyFor('hen'), IElk = keyFor('elk');
class Services {
	private held = new Map<any, any>();
	set(id: any, v: any) { this.held.set(id, v); }
	find(id: any) { return this.held.get(id); }
	run(f: (a: any) => any) { return f({ get: (id: any) => this.find(id) }); }
}
class User { constructor(@IFox private fox: any, @IHen private hen: any) { } }
const all = new Services();
const elk = new Elk();
all.set(IFox, new Fox());
all.set(IHen, new Hen());
all.set(IElk, elk);
export function fox() { all.run(a => a.get(IFox).hit()); }
export function hen() { all.run(a => { const h = a.get(IHen); h.hit(); }); }
export function aelk() { all.run(a => { a.get(IElk).hit(); }); }
fox(); hen(); aelk();
