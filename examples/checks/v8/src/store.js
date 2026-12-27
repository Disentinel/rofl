// what a call puts under a key it says is met by the calls that say the key
class Reg { constructor() { this.m = new Map(); this.o = {}; } put(k, v) { this.m.set(k, v); } get(k) { return this.m.get(k); } sput(k, v) { this.o[k] = v; } sget(k) { return this.o[k]; } }
const r = new Reg(); r.put('a', () => { hit('st.a'); }); r.put('b', () => { hit('st.b'); }); r.get('a')(); r.get('b')();
r.sput('a', 'sa'); r.sput('b', 'sb'); use('st.sa', r.sget('a')); use('st.sb', r.sget('b'));
r.put('x', 'mx'); r.put('y', 'my'); use('st.mx', r.get('x')); use('st.my', r.get('y'));
const table = new Map(); const add = (k, v) => { table.set(k, v); }; const find = (k) => table.get(k);
add('p', () => { hit('st.p'); }); add('q', () => { hit('st.q'); }); find('p')(); find('q')();
const app = { settings: {}, set(n, v) { if (arguments.length === 1) { return this.settings[n]; } this.settings[n] = v; return this; }, get(n) { return this.set(n); } };
app.set('etag', () => { hit('st.etag'); }); app.set('query', () => { hit('st.query'); }); app.get('etag')(); app.get('query')();
// a map says under its word what was put under that word, and in a walk over it all of them
const said = new Map([['z', () => { hit('st.z'); }]]); said.set('m', () => { hit('st.m'); }); said.set('n', () => { hit('st.n'); });
said.get('m')(); said.get('n')(); for (const f of said.values()) f();
