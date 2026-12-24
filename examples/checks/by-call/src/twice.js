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
