// objects told apart by their place: a row of a table, a place counted up to, a member of each copied by name
const types = { a: { parse() { return 'a'; } },
  b: { parse() { return 'b'; } } };
const parse = (name) => types[name].parse();
parse('a'); parse('b');
const each = (list) => { for (let i = 0; i < list.length; i++) list[i](); };
each([() => 'x',
  () => 'y']);
const rules = { min: { method() { return this.add(); } },
  max: { method() { return this.add(); } } };
const proto = { add() { return 'added'; } };
for (const name of Object.keys(rules)) proto[name] = rules[name].method;
proto.min();
proto.max();
class Base { hi() { return 'hi'; }
  static extend() { return grow(this); } }
class One extends Base { one() { return 1; } }
function grow(cls) { return class More extends cls {}; }
const More = One.extend();
const more = new More();
more.hi();
more.one();
