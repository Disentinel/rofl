// who runs a function handed on: named functions are the values here, `hit` says which ran
function f_map() { hit('f_map'); } [1].map(f_map);
function f_table() { hit('f_table'); } const table = { a: f_table }; ((k) => table[k]())('a');
function f_miss() { hit('f_miss'); } const two = { a: f_miss, b: f_hit }; function f_hit() { hit('f_hit'); } ((k) => two[k]())('b');
function f_rest() { hit('f_rest'); } const all = (...fs) => fs.forEach((f) => f()); all(f_rest);
function f_spread() { hit('f_spread'); } const run2 = (a, b) => b(); run2(...[0, f_spread]);
function f_apply() { hit('f_apply'); } f_apply.apply(null, []); function f_reflect() { hit('f_reflect'); } Reflect.apply(f_reflect, null, []);
function f_bind() { hit('f_bind'); } setTimeout(f_bind.bind(null), 0); function f_construct() { hit('f_construct'); } Reflect.construct(f_construct, []);
class K_sub { constructor() { hit('K_sub'); } } const make = (C) => new C(); make(K_sub);
function f_get() { hit('f_get'); } const go = { get g() { f_get(); return 1; } }; const { g } = go; function f_set() { hit('f_set'); } const so = { set s(v) { f_set(); } }; so.s = 1;
function f_iter() { hit('f_iter'); } for (const q of { *[Symbol.iterator]() { f_iter(); yield 1; } }); function f_str() { hit('f_str'); } `${{ toString() { f_str(); return ''; } }}`;
function f_strIn() { hit('f_strIn'); } const show = (o) => `${o}`; show({ toString() { f_strIn(); return ''; } }); function f_json() { hit('f_json'); } JSON.stringify({ toJSON() { f_json(); return 1; } });
function f_cmp() { hit('f_cmp'); return 0; } [2, 1].sort(f_cmp); function f_rep() { hit('f_rep'); return ''; } 'a'.replace(/a/, f_rep); function f_tag() { hit('f_tag'); } f_tag`x`;
function f_proxy() { hit('f_proxy'); return 1; } new Proxy({}, { get: f_proxy }).any; function f_proxyT() { hit('f_proxyT'); } new Proxy({ m: f_proxyT }, {}).m();
function f_dflt() { hit('f_dflt'); return 1; } (({ a = f_dflt() }) => a)({}); function f_noDflt() { hit('f_noDflt'); return 1; } (({ a = f_noDflt() }) => a)({ a: 1 });
function f_then() { hit('f_then'); } ({ then(ok) { f_then(); ok(1); } }); (async () => { await { then(ok) { f_thenable(); ok(1); } }; })(); function f_thenable() { hit('f_thenable'); }
function f_hasInst() { hit('f_hasInst'); return true; } ({}) instanceof { [Symbol.hasInstance]: f_hasInst }; function f_valueOf() { hit('f_valueOf'); return 1; } +{ valueOf: f_valueOf };
const wrap = (f) => (...a) => f(...a); function f_wrap() { hit('f_wrap'); } wrap(f_wrap)(); const pipe = (...fs) => (v) => fs.reduce((x, f) => f(x), v); function f_pipe(v) { hit('f_pipe'); return v; } pipe(f_pipe)(1);
class Bus { subs = new Set(); sub(f) { this.subs.add(f); return () => this.subs.delete(f); } pub() { this.subs.forEach((f) => f()); } } const bus = new Bus(); function f_bus() { hit('f_bus'); } bus.sub(f_bus); bus.pub();
const mw = []; const useMw = (f) => mw.push(f); const start = (i = 0) => { const f = mw[i]; if (f) f(() => start(i + 1)); }; function f_mw1(next) { hit('f_mw1'); next(); } function f_mw2() { hit('f_mw2'); } useMw(f_mw1); useMw(f_mw2); start();
const plugins = { init: [] }; function f_plug() { hit('f_plug'); } plugins.init.push(f_plug); for (const p of plugins.init) p(); const cond = Math.random() > 2; function f_never() { hit('f_never'); } if (false) f_never();
const objs = [{ run: f_objs }]; function f_objs() { hit('f_objs'); } for (const { run } of objs) run(); function f_opt() { hit('f_opt'); } ((o) => o?.cb?.())({ cb: f_opt }); function f_or() { hit('f_or'); } ((cb) => (cb || f_or)())();
const sel = (k) => ({ x: f_selX, y: f_selY })[k]; function f_selX() { hit('f_selX'); } function f_selY() { hit('f_selY'); } sel('x')(); function f_new() { hit('f_new'); } new f_new(); const later = {}; later.cb = f_later; function f_later() { hit('f_later'); } later.cb();
