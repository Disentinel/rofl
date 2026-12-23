export function createDecorator(name: string): any { const id: any = function (t: any, k: any, i: number) { }; return id; }
export const IInst = createDecorator('inst');
export class Desc { constructor(readonly ctor: any, readonly args: any[] = []) {} }
export class Coll {
	private m = new Map<any, any>();
	constructor(...e: any[]) { for (const [k, v] of e) { this.set(k, v); } }
	set(k: any, v: any) { this.m.set(k, v); }
	get(k: any) { return this.m.get(k); }
}
export class Inst {
	constructor(protected readonly c: Coll = new Coll()) { this.c.set(IInst, this); }
	createInstance(c: any, ...a: any[]): any { return undefined; }
}
