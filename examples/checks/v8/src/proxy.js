// what is read through a proxy: the target's own, another table's, a function made for the name, another proxy
const target = { foo() { hit('targetFoo'); return 1; }, size: 'ts' };
const own = { foo() { hit('ownFoo'); return 3; } };
new Proxy(target, {}).foo(); use('pxNoTrap', new Proxy(target, {}).size);
const over = new Proxy(target, { get(t, k) { return own[k]; } }); use('pxOwn', over.foo());
const through = new Proxy({ go() { hit('through'); return 'go'; } }, { get(t, k, r) { return Reflect.get(t, k, r); } }); use('pxReflect', through.go());
const direct = new Proxy({ go() { hit('direct'); return 'dgo'; } }, { get(t, k) { return t[k]; } }); use('pxDirect', direct.go());
// a draft, as immer makes it: a function for the names the trap tests, a proxy for the rest, a class object, and the pair it comes in
const CHANGING = new Set(['push', 'pop']);
const changes = (name) => CHANGING.has(name);
function method(state, name) { return function changing() { hit('changing'); return name; }; }
class Bag { put() { hit('bagPut'); return 9; } }
const traps = {
  get(state, k) {
    if (k === 'bag') return new Bag();
    if (changes(k)) return method(state, k);
    if (k === 'read') return function reading() { hit('reading'); };
    return draft(state.base[k])[0];
  },
};
function draft(base) { const { proxy, revoke } = Proxy.revocable({ base }, traps); return [proxy, revoke]; }
function create(base) { const [d] = base ? draft(base) : draft({}); return d; }
function produce(base, recipe) { const d = create(base); recipe(d); }
produce({ items: { list: [] } }, (d) => { d.items.push(1); d.items.list.pop(); d.bag.put(); d.read(); });
// a proxy that is called: its `apply`, its `construct`, and with neither the target
const maker = (path) => new Proxy(function base() { hit('base'); }, { get(t, k) { return maker([...path, k]); }, apply(t, self, args) { hit('applied'); t(); return path.length; } });
const api = maker([]); use('pxApply', api.users.list() > 0);
class Made { constructor() { hit('made'); } }
new (new Proxy(Made, { construct(t, args) { hit('constructing'); return new Made(...args); } }))();
new Proxy(function plainly() { hit('plainly'); }, {})();
// names of a set that stand past a spread, and a function handed to what the trap gives
const FIRST = new Set(['find']), READING = new Set([...FIRST, 'some']);
class Shelf { get(k) { hit('shelfGet'); return shelf(k)[0]; } keep() { hit('shelfKeep'); return this; } }
const looks = {
  get(state, k) {
    if (READING.has(k)) return function looking(test) { hit('looking'); return test(state.base); };
    return (state.child = child(state.base[k]));
  },
};
function shelf(base) { return [new Shelf(base), base]; }
function open(base) { return [Proxy.revocable({ base }, looks).proxy, base]; }
function child(base) { const [d, state] = base instanceof Map ? shelf(base) : open(base); state.seen = true; return d; }
function look(base, recipe) { const d = child(base); recipe(d); }
look({ rows: { deep: {} }, map: new Map() }, (d) => {
  d.rows.some((x) => { hit('someTest'); return x; });
  d.rows.deep.find(function (x) { hit('findTest'); return x; });
  d.map.get('a').keep().keep();
});
function pair(v) { return [function got() { hit('pairFn'); return v; }, 1]; }
function first(v) { const [get, n] = pair(v); return get; }
use('pairCalled', first('pv')());
