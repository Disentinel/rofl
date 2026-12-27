// classes made by copying a prototype, as joi makes its types: one function makes them all, the call says which one it is
function type(from, options) {
  const base = Object.getPrototypeOf(from);
  const proto = Object.create(base);
  const made = from.fill(Object.create(proto));
  for (const name of Object.keys(options.rules)) {
    const rule = options.rules[name];
    proto[name] = rule.method;
    if (rule.alias) proto[rule.alias] = rule.method;
  }
  if (options.over) Object.assign(proto, options.over);
  proto.kind = options.kind;
  return made;
}
class Base {
  constructor() { this.rules = []; }
  fill(target) { target.rules = this.rules.slice(); return target; }
  clone() { return this.fill(Object.create(Object.getPrototypeOf(this))); }
  must() { hit('must'); return this.clone(); }
  tell() { hit('tell'); return 1; }
  extend(options) { return type(this, options); }
}
const any = new Base().extend({ kind: 'any', rules: { custom: { method() { hit('custom'); return this.clone(); } } } });
const num = any.extend({ kind: 'num', rules: { min: { method() { hit('numMin'); return this.clone(); }, alias: 'least' } } });
const str = any.extend({
  kind: 'str',
  rules: { min: { method() { hit('strMin'); return this.clone(); } }, trim: { method() { hit('trim'); return this.clone(); } } },
  over: { tell() { hit('strTell'); return 's'; } },
});
num.min(1);
num.must().least(2);
use('numTell', num.custom().tell());
str.min(1).trim();
use('strTold', str.must().tell());

// a root whose methods are made in a loop over the names of a table, and other names for them
const kinds = { num, str };
const other = { text: 'str' };
function give(root, schema) { schema.root = root; return schema; }
const root = { names: new Set(Object.keys(kinds)) };
for (const name of root.names) root[name] = function () { hit('given'); return give(this, kinds[name]); };
for (const alias of Object.keys(other)) root[alias] = root[other[alias]];
root.num().min(3);
root.str().trim();
use('rootStr', root.str().tell());
use('rootText', root.text().tell());

// ...the same as joi writes it: the tables are members of one object, the methods of the root lie in a table of their own, a copy of
// the root is made by one of them, a rule may leave its method out, and a type says how it is built again
const internals = { kinds: { any }, aliases: { whole: 'int' } };
function copy(x) { return Object.create(x); }
function derive(from, options) {
  const base = Object.getPrototypeOf(from);
  const proto = copy(base);
  const made = from.fill(Object.create(proto));
  const def = Object.assign({}, options);
  for (const name of Object.keys(def.rules)) {
    const rule = def.rules[name];
    let method = rule.method;
    if (method === undefined) {
      method = function () { hit('plain'); return this.clone(); };
    }
    proto[name] = method;
    if (rule.also) {
      for (const n of [].concat(rule.also)) proto[n] = rule.method;
    }
  }
  proto.def = def;
  return made;
}
internals.kinds.int = derive(any, {
  kind: 'int',
  rules: { odd: {}, max: { also: ['most', 'top'], method() { hit('intMax'); return this.clone(); } } },
  again: { build(it, n) { hit('again'); return it.max(n); } },
});
internals.kinds.word = derive(any, {
  kind: 'word',
  rules: { max: { also: 'longest', method() { hit('wordMax'); return this.clone(); } } },
  again: { build(it, n) { hit('wordAgain'); return it.longest(n); } },
});
function rebuild(it) { const def = it.def; return def.again.build(it, 1); }
rebuild(internals.kinds.int);
internals.root = function () {
  const made = { names: new Set(Object.keys(internals.kinds)) };
  for (const name of made.names) made[name] = function () { return give(this, internals.kinds[name]); };
  Object.assign(made, internals.methods);
  for (const alias of Object.keys(internals.aliases)) {
    const target = internals.aliases[alias];
    made[alias] = made[target];
  }
  return made;
};
internals.methods = {
  each() { hit('each'); for (const name of this.names) this[name]().tell(); },
  wrap(f) {
    hit('wrap');
    const out = Object.assign({}, this);
    for (const name of out.names) {
      const made = f(out[name]());
      out[name] = function () { hit('wrapped'); return give(this, made); };
    }
    return out;
  },
};
const lib = internals.root();
lib.int().odd().max(2);
lib.int().top(3);
lib.word().longest(4);
lib.whole().most(5);
lib.each();
use('wrapTell', lib.wrap((x) => x.must()).any().tell());

// the first of two arguments may be left out: past the test it is there only where both came
class Set1 { go() { hit('set1'); return 'one'; } }
class Set2 { go() { hit('set2'); return 'two'; } }
function check(prefs, tests) {
  if (!tests) {
    tests = prefs;
    prefs = null;
  }
  use('tests', tests.go());
  if (prefs) use('prefs', prefs.go());
}
check(new Set1());
check(new Set2(), new Set1());
