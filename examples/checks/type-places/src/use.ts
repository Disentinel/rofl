import * as model from './model.js';
import { Dict, Expr, Index, IStore, Key, Range, Registry, Rows, Sync, URI, close, sumBy } from './model.js';

interface Content { value: URI; items: URI[]; when: Expr | undefined | null; at: Readonly<Range>; }

export class Snippets extends Sync {
	private readonly ranges = new Map<string, Range>();
	private readonly a = this.own.with('a');
	private readonly b = this.resource.with('b');
	go(m: model.ITextModel, c: Content, w: { model: model.ITextModel }): void {
		m.close();
		w.model.close();
		c.value.text();
		c.items[0].text();
		c.when?.evaluate();
		c.at.text();
		this.range.text();
		this.ranges.get('x')!.text();
		for (const [key, range] of this.ranges) {
			range.text();
		}
	}
}
export function names(e: Expr, rows: Rows, d: Dict<URI>, i: Index<Range>, r: Record<string, Key>, k: string): void {
	e.evaluate();
	rows[0].text();
	d[k].text();
	i[k].text();
	r[k].evaluate();
}
export function calls(s: IStore, rs: readonly Range[] | undefined, ks: Key[]): void {
	rs?.forEach((x) =>
		x.text());
	ks.filter((x) => !!x).slice(1)[0].evaluate();
	s.walk((x) =>
		x.evaluate());
	Registry.as<Range>('x').text();
	Registry.onRange((x) =>
		x.text());
	const made = s.add(new Key());
	made.evaluate();
	sumBy(ks, (x) =>
		x.evaluate() ? 1 : 0);
	close(new model.Model()).close();
}
export async function waits(p: Promise<Key[]>, q: Promise<Range>): Promise<void> {
	(await p)[0].evaluate();
	const v = await q;
	v.text();
	q.then((x) =>
		x.text());
}
export function places(f: model.IFolder, h: model.IHeld<Key>): void {
	f.path();
	h.path();
	h.get().evaluate();
}
