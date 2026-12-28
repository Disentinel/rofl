// a method is taken by a name put together, and by a name that lies in a list, a map or a path
class Out {
  compile(node) { const f = this['compile' + node.kind]; if (f) f.call(this, node); else this.fail(node); }
  compileAdd(node) { hit('add'); this.left(node); }
  compileNeg() { hit('neg'); }
  left(node) { hit('left'); use('node', node.kind); }
  fail() { hit('fail'); }
  emit(what) { this[`on${what}`](what); }
  onOpen(x) { hit('open'); use('what', x); }
  onShut() { hit('shut'); }
  run(kind) { const name = kind + 'Task'; return this[name](); }
  fastTask() { hit('fast'); }
  slowTask() { hit('slow'); }
}
const out = new Out();
const nodes = [{ kind: 'Add' }, { kind: 'Neg' }, { kind: 'None' }];
for (const n of nodes) out.compile(n);
for (const w of 'Open Shut'.split(' ')) out.emit(w);
['fast', 'slow'].forEach((k) => out.run(k));

// the names are pushed several at a time, in a method of its own
class Col {
  constructor() { this.parts = []; this.add(); }
  add() { this.parts.push('one', 'two', 'three'); }
  all() { for (let i = 0; i < this.parts.length; i++) { const p = this.parts[i]; this[p](); } }
  one() { hit('one'); }
  two() { hit('two'); }
  three() { hit('three'); }
  four() { hit('four'); }
}
new Col().all();

// functions pushed several at a time
class Hooks {
  constructor() { this.fns = []; }
  add() { this.fns.push(() => hit('h1'), () => hit('h2')); this.fns.unshift(() => hit('h0'), () => hit('h00')); }
  go() { this.fns.forEach((f) => f()); }
}
const hooks = new Hooks(); hooks.add(); hooks.go();
const loose = []; loose.push(() => hit('l1'), () => hit('l2')); loose.forEach((f) => f());

// methods laid on `this` from a table: `this` in them is that object
const Alter = {
  rename(to) { this.said.push({ method: 'renamed', to }); return this; },
  drop() { this.said.push({ method: 'dropped' }); },
  column(name) { const self = this; return { gone() { self.said.push({ method: 'gone', to: name }); return this; } }; },
};
Alter.wipe = function () { this.said.push({ method: 'wiped' }); };
class Table {
  constructor(alter) { this.said = []; if (alter) Object.assign(this, Alter); }
  done(c) { for (const s of this.said) c[s.method](s.to); }
}
class Compiler {
  renamed(x) { hit('renamed'); use('to', x); }
  dropped() { hit('dropped'); }
  wiped() { hit('wiped'); }
  gone() { hit('gone'); }
  other() { hit('other'); }
}
const t = new Table(true);
t.rename('b').drop(); t.wipe(); t.column('c').gone(); t.done(new Compiler());

// a tree filled by a path
const add = (root, path, f) => {
  const names = path.split('.'); let cur = root;
  while (names.length > 1) { const s = names.shift(); cur[s] ??= Object.create(null); cur = cur[s]; }
  cur[names[0]] = f;
};
const root = Object.create(null);
add(root, 'a.b', () => hit('ab')); add(root, 'a.c.d', () => hit('acd')); add(root, 'e', () => hit('e'));
root.a.b(); root.a.c.d(); root.e();

// one function a key, each handed what lies under that key
const strats = { data: (a, b) => { hit('data'); return b(); }, list: (a, b) => { hit('list'); b.forEach((f) => f()); }, el: (a, b) => { use('el', b.tag); } };
function merge(to, from) { for (const key in from) { const strat = strats[key]; if (strat) to[key] = strat(to[key], from[key]); } return to; }
merge({}, { data: () => hit('of data'), list: [() => hit('of list')], el: { tag: 'p' } });

use('sure', 1);

// what is grouped is an object of a class, and its kind stands on the prototype
const groupBy = (xs, by) => xs.reduce((r, x) => { (r[x[by]] ||= []).push(x); return r; }, {});
class Join { constructor() { this.on = [{ type: 'onBasic' }]; } }
Object.assign(Join.prototype, { grouping: 'join' });
class Query {
  constructor() { this.parts = []; }
  join() { this.parts.push(new Join()); this.parts.push({ grouping: 'where', type: 'whereBasic' }); }
  run() { const g = groupBy(this.parts, 'grouping'); for (const j of g.join) for (const c of j.on) this[c.type](c); }
  onBasic() { hit('onBasic'); }
  whereBasic() { hit('whereBasic'); }
}
const q = new Query(); q.join(); q.run();

// a method laid on an object is met before the method its class has under that name
class Field {
  references(v) { hit('own references'); return back().onto(this).references(v); }
}
function back() {
  let it = { references(v) { hit('laid references'); use('to', v); return it; }, onto(b) { Object.assign(b, it); it = b; return b; } };
  return it;
}
new Field().references('users');
