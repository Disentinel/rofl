// options copied, and the copy copied again before it is taken apart; an element of a list is not what a reduce gathers into
const extend = Object.assign;
function opened({ hoist = null }) { return { hoist }; }
function transform(options) { const context = opened(options); return context.hoist(1); }
function compile(options) {
  const resolved = extend({}, options, { prefix: 1 });
  return transform(extend({}, resolved, { list: [] }));
}
compile({ hoist: (n) => n });
const rows = [{ id: 'a', go: () => 'a' }, { id: 'b', go: () => 'b' }];
rows.reduce((into, each) => { if (into.go) into.go(); into[each.id] = each.go(); return into; }, {});
// methods laid on by the names of a table, and more copied over them; the thing goes back through two functions
function make(def) {
  const proto = Object.create({});
  for (const name of Object.keys(def.rules)) {
    const rule = def.rules[name];
    let method = rule.method;
    if (method === undefined) method = function () { return this; };
    proto[name] = method;
  }
  if (def.overrides) Object.assign(proto, def.overrides);
  return proto;
}
function second(def) { return make(def); }
const even = { method() { return 'even'; } };
const odd = { method() { return 'odd'; } };
const made = second({ rules: { even, odd }, overrides: { all() { return 'all'; } } });
made.even();
made.odd();
made.all();
