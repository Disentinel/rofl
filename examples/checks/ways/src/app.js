// ways from a use to a function that starts a process; the name of each function says the way
const { plain, Tool } = require('./run');
const run = require('./run');
const once = require('./once');
const cp = require('child_process');

function by_name() { plain(); }
function by_method() { run.method(); }
function by_added() { run.added(); }
function by_class() { new Tool().go(); }
function by_require() { require('./run').plain(); }
function by_run_at_once() { once.start(); }

class Box {
  #inner() { return this.started; }
  get started() { cp.exec('get'); return 1; }
  set started(v) { cp.exec('set'); }
  by_getter() { return this.started; }
  by_private() { this.#inner(); }
  by_setter() { this.started = 2; }
}
function by_pattern(b) { const { started } = b; return started; }
by_pattern(new Box());

function by_list(xs) { xs.map((x) => { cp.exec(x); }); }
by_list(process.argv);

const secret = new WeakMap();
class Keeper {
  constructor() { secret.set(this, { tool: new Tool() }); }
  by_weak_map() { secret.get(this).tool.go(); }
}
new Keeper().by_weak_map();

const mixins = [(cls) => class extends cls { spin() { cp.exec('spin'); } }, (cls) => class extends cls { rest() {} }];
const Base = mixins.reduce((a, b) => b(a), Object);
class Mixed extends Base {
  by_mixin() { this.spin(); }
  none_mixin() { this.rest(); }
}
const mix = (cls) => class extends cls { by_mixed_base() { this.go(); } };
class Two extends mix(Tool) {
  by_two() { this.go(); }
}

function none_method() { return run.method; }
function none_list(xs) { return xs.map((x) => x + 1); }

// a function handed beside a value runs on that value, not on what another call hands
const change = (x, fn) => changeIn(x, fn);
function changeIn(x, fn) {
  const changed = fn(x);
  if (changed) return changed;
  const out = [];
  for (const e of x) out.push(changeIn(e, fn));
  return out;
}
class Idle { go() {} }
change([[new Tool()]], function by_handed_beside(t) { return t.go(); });
change(new Idle(), function none_handed_beside(t) { return t.go(); });
const firstTwo = (xs, fn) => { const i = 0; const a = xs[i]; return fn(a, xs[i + 1]); };
firstTwo([new Tool(), new Tool()], function by_element_beside(a, b) { return a.go(); });
const on = (x, fn) => fn(x);
on(new Tool(), function by_beside(t) { return t.go(); });
on(new Idle(), function none_beside(t) { return t.go(); });
const append = (parent, ...children) => (children.length === 1 ? children[0] : parent);
function by_rest_given_back() { append(new Idle(), new Tool()).go(); }
function none_rest_given_back() { append(new Idle(), new Idle()).go(); append(new Tool(), new Idle()); }
const all = (xs) => { for (const x of Array.isArray(xs) ? xs : [xs]) { x.go(); } };
function by_one_or_many() { all([new Tool()]); }
const named = (x) => { if (x instanceof Tool) { x.go(); } };
function by_its_class() { named(new Tool()); }
const failed = (e) => { if (e instanceof Error) { e.go(); } };
class Broken extends Error { go() { plain(); } }
function by_host_class() { failed(new Broken()); }
class Never { go() { plain(); } }
const last = (x) => { if (x instanceof Error) { x.go(); } };
function none_host_class() { last(new Never()); }
