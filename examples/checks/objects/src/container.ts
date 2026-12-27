import { createDecorator } from './inst';
const INote = createDecorator('note');
class Note { constructor(readonly pre: any) { } add() { return this.pre.hit(); } }
class Bind { constructor(readonly ctor: any, readonly args: any[] = []) { } }
const bound: any[] = [];
function bind(id: any, c: any, args: any[] = []) { bound.push([id, new Bind(c, args)]); }
class Factory {
	private held = new Map<any, any>();
	make(c: any, ...rest: any[]): any { return c instanceof Bind ? this.build(c.ctor, c.args.concat(rest)) : this.build(c, rest); }
	private build(c: any, args: any[]): any { return Reflect.construct(c, args.concat(c.needs.map((k: any) => this.held.get(k)))); }
}
class Fa { hit() { return 1; } }
class Fb { hit() { return 2; } }
class Fc { hit() { return 3; } }
class Plain { constructor(private x: any) { } go() { return this.x.hit(); } }
class Asks { constructor(private x: any, @INote private note: any) { this.note.add(); } go() { return this.x.hit(); } }
class Heir extends Asks { more() { return this.go(); } }
bind(INote, new Bind(Note, [new Fc()]));
const parts: any[] = [];
function part(id: string, c: any) { parts.push({ id, c }); }
class P1 { constructor(private x: any) { } start() { return this.x.hit(); } }
class P2 { constructor(private x: any, @INote private note: any) { } stop() { return this.note.add(); } }
part('p1', P1);
part('p2', P2);
const same = (c: any) => c;
const f = new Factory();
f.make(Plain, new Fa()).go();
f.make(Heir, new Fb()).more();
const heir = f.make(same(Heir), new Fc());
heir.more();
for (const p of parts) {
	const made = f.make(p.c, new Fa());
	made.start();
	made.stop();
}
