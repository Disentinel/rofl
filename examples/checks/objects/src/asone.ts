class Pig { hit() { return 'pig'; } }
class Cow { hit() { return 'cow'; } }
// a list that is asked `hit` itself: no program does that, and a model that does has taken the list for its element
const first = (v: any) => Array.isArray(v) ? v[0] : v;
const later = (v: any) => new Promise<any>(done => { done(Array.isArray(v) ? v[0] : v); });
export function pigs() { const s: any = [new Pig()];
	first(s).hit(); }
export function cow() {
	first(new Cow()).hit(); }
export async function pigs2() { const s: any = [new Pig()]; const r: any = await later(s);
	r.hit(); }
export async function cow2() { const r: any = await later(new Cow());
	r.hit(); }
export function all() { const s: any[] = [new Pig()];
	[...s].forEach(o => o.hit());
	for (const o of [...s, new Cow()]) { o.hit(); } }
pigs(); cow(); pigs2(); cow2(); all();
