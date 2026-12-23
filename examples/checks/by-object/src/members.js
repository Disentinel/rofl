const safeAssign = Object.assign;
export function make(type) {
  function creator(x) { return { type, x }; }
  creator.match = (a) => a.type === type;
  Object.assign(creator, { peek() { return type; } }, { poke: () => 7 });
  return creator;
}
const on = make('on');
on(1); on.match(on(2)); on.peek(); on.poke();
class Api { constructor() { this.util = {}; this.inner = {}; } }
const api = { util: {}, internal: {} };
function fill(api, extra) { safeAssign(api.util, { reset: () => 1 }); Object.assign(api.internal, extra); }
fill(api, { sub: () => 2 });
api.util.reset(); api.internal.sub();
const merged = Object.assign({}, { left: () => 1 }, api.util);
merged.left(); merged.reset();
export function run(c) { return c.match({ type: 'on' }); }
run(on);
function list() { list.calls = () => 3; return list.calls(); }
list();
const addL = Object.assign(make('add'), { withTypes: () => addL });
addL.match(addL()); addL.withTypes();
export const thunk = (() => { function create(t) { return Object.assign(function ac() { return 1; }, { pending: make(t + '/p') }); } create.withTypes = () => create; return create; })();
thunk('x').pending.match({}); thunk('x')();
