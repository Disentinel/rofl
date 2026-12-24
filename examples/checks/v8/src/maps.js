// Map, Set, WeakMap, objects used as maps, Symbol keys
const m = new Map([['a', 'av']]);
m.set('b', 'bv');
use('get', m.get('a')); use('getSet', m.get('b')); use('getNone', m.get('zz'));
use('has', m.has('a')); use('size', new Map().size);
for (const [k, v] of m) { use('forK', k); use('forV', v); }
m.forEach((v, k) => { use('eachV', v); use('eachK', k); });
use('values', [...m.values()][0]); use('keys', [...m.keys()][0]);
for (const v of m.values()) use('forValues', v);
for (const k of m.keys()) use('forKeys', k);
for (const [k, v] of m.entries()) { use('forEntriesK', k); use('forEntriesV', v); }
use('chainSet', new Map().set('c', 'cv').get('c'));
const s = new Set(['s1']); s.add('s2');
for (const v of s) use('setFor', v);
s.forEach((v) => use('setEach', v));
use('setSpread', [...s][0]);
const w = new WeakMap(); const key = {};
w.set(key, 'wv');
use('weak', w.get(key)); use('weakOther', w.get({}));
const o = { a: 'oa', b: 'ob' };
for (const k in o) use('forIn', k);
for (const k in o) use('forInVal', o[k]);
use('objKeys', Object.keys(o)[0]);
use('objValues', Object.values(o)[1]);
for (const [k, v] of Object.entries(o)) { use('entriesK', k); use('entriesV', v); }
Object.keys(o).forEach((k) => use('keysEach', o[k]));
Object.entries(o).map(([k, v]) => use('entriesMap', v));
use('assign', Object.assign({}, o, { c: 'oc' }).c);
use('assignFirst', Object.assign({}, o).a);
use('fromEntries', Object.fromEntries([['f', 'fv']]).f);
use('fromEntriesMap', Object.fromEntries(new Map([['g', 'gv']])).g);
use('hasOwn', Object.hasOwn(o, 'a')); use('in', 'a' in o); use('inNot', 'zz' in o);
const sym = Symbol('sym'); const so = { [sym]: 'symv' };
use('symbol', so[sym]);
use('template', o[`${'a'}`]);
const dict = {}; dict['x' + 'y'] = 'xy';
use('concatKey', dict.xy);
const nested = new Map([['in', new Map([['deep', 'nv']])]]);
use('nested', nested.get('in').get('deep'));
const cache = new Map();
function memo(k) { if (!cache.has(k)) cache.set(k, k + '!'); return cache.get(k); }
use('memo', memo('m'));
function getOr(mm, k, d) { return mm.get(k) ?? d; }
use('getOr', getOr(new Map(), 'q', 'dflt'));
delete o.a;
use('deleted', o.a);
const gone = new Map([['k', 'gv']]); gone.delete('k');
use('mapDeleted', gone.get('k'));
