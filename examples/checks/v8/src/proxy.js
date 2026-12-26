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
