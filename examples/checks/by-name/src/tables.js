// functions kept in a list or a table that somebody else made, and run from it
// a table handed in and walked by its own names, each member a function or a list that ends in one
const wrap = (f) => (f.wrapped ? (...a) => f(...a) : f);
function auto(tasks) {
  const ready = [];
  Object.keys(tasks).forEach((key) => {
    const task = tasks[key];
    if (!Array.isArray(task)) { enqueue(key, [task]); return; }
    enqueue(key, task);
  });
  function enqueue(key, task) { ready.push(() => runTask(key, task)); }
  function runTask(key, task) {
    const taskCb = (v) => v;
    const fn = wrap(task[task.length - 1]);
    if (task.length > 1) fn({}, taskCb);
    else fn(taskCb);
  }
  while (ready.length) { const run = ready.shift(); run(); }
}
auto({
  one: (cb) => cb(1),
  two: ['one', (results, cb) => cb(2)],
});
// `for (k in map)`, a descriptor under each name
function extract(map) {
  for (const key in map) {
    const d = map[key];
    const isArray = Array.isArray(d);
    const { value } = describe(isArray ? d[0] : d);
    const fn = typeof value === 'function' ? value : (el) => el;
    fn(key);
  }
}
function describe(d) {
  if (typeof d === 'string') return { value: 'text' };
  return { value: d.value ?? 'text' };
}
extract({ a: 'a', b: { value: (k) => k + 1 }, c: [{ value: (k) => k + 2 }] });
// pairs of a table
function operator(op) { return (x) => op(x); }
function adapt(core) {
  const out = {};
  for (const [name, op] of Object.entries(core)) out[name] = operator(op);
  return out;
}
const adapted = adapt({ add: (x) => x + 1, sub: (x) => x - 1 });
adapted.add(1);
adapted.sub(1);
function eachPair(o) {
  Object.entries(o).forEach(([k, f]) => f(k));
  for (const f of Object.values(o)) f('v');
}
eachPair({ p: (k) => k, q: (k) => k + 'q' });
// a loop over a list of pairs somebody else pushed
class Matchers {
  constructor() { this.rows = []; }
  addMatcher(matcher, reducer) { this.rows.push({ matcher, reducer }); return this; }
}
function build(cb) {
  const m = new Matchers();
  cb(m);
  return m.rows;
}
function reduce(cb, action) {
  const rows = build(cb);
  let matched;
  for (const { matcher, reducer } of rows) {
    if (matcher(action) && reducer) (matched ??= []).push(reducer);
  }
  let state = {};
  if (matched) for (const r of matched) state = apply(state, r, action);
  return state;
}
function apply(state, r, action) { return r(state, action); }
reduce((b) => b.addMatcher((a) => a.ok, (s) => ({ ...s })), { ok: true });
// a list of functions kept in a field, cut and folded
class Global {
  constructor() { this.all = []; }
  add(cb) {
    if (Array.isArray(cb)) Array.prototype.push.apply(this.all, cb.map((c) => { c.first = false; return c; }));
    else this.all.push(cb);
  }
  get() { return this.all; }
}
function applyAll(start, list) {
  return list.reduce((acc, m) => {
    if (m.applied) return acc;
    const r = m(acc);
    return Object.assign(acc, r);
  }, start);
}
const g = new Global();
g.add((argv) => ({ x: 1 }));
g.add([(argv) => ({ y: 1 }), function (argv) { argv.z = 1; }]);
applyAll({}, g.get());
applyAll({}, [].concat(g.get()));
// functions made into a list and folded by a fold of the program
function seq(...functions) {
  const fs = functions.map(wrap);
  return function (...args) {
    const cb = args.pop();
    fold(fs, args, (now, fn, done) => { fn.apply(this, now.concat((...next) => { done(next); })); }, (r) => cb(...r));
  };
}
function fold(list, memo, step, end) {
  let i = 0;
  const next = (m) => { if (i === list.length) end(m); else step(m, list[i++], next); };
  next(memo);
}
seq((n, cb) => cb(n + 1), (n, cb) => cb(n * 2))(1, (r) => r);
// lists under the names of an object kept in a field
class Stream {
  constructor() { this.listeners = { data: [], error: [], end: [] }; }
  on(e, f) { if (e === 'data') this.listeners.data.push(f); else if (e === 'error') this.listeners.error.push(f); else this.listeners.end.push(f); }
  data(v) { this.listeners.data.forEach((l) => l(v)); }
  error(e) { this.listeners.error.slice(0).forEach((l) => l(e)); }
}
const st = new Stream();
st.on('data', (v) => v);
st.on('error', (e) => e);
st.data(1);
st.error(2);
// a pair pushed to a list that stays in the function, taken by place
function changes() {
  const changed = [];
  changed.push(['a', { hit() { return 1; } }]);
  for (const [k, v] of changed) v.hit(k);
  const jobs = [];
  jobs.push([(x) => x, 1]);
  for (const [f, x] of jobs) f(x);
}
changes();
// a table of kinds picked by a field of what is handed in
const kinds = new Map([
  ['ssh', { address: (c) => c.host }],
  ['ws', { address(c) { return c.url; } }],
]);
function config(type) {
  const c = kinds.get(type);
  if (!c) throw new Error('no');
  return c;
}
function configSwitch(type) {
  switch (type) {
    case 'ssh': return { address: (c) => c.host + 1 };
    default: return { address: (c) => c.url + 1 };
  }
}
const addressOf = (entry) => config(entry.connection.type).address(entry.connection);
const addressOf2 = (entry) => configSwitch(entry.connection.type).address(entry.connection);
for (const type of ['ssh', 'ws']) { addressOf({ connection: { type } }); addressOf2({ connection: { type } }); }
// a list a closure gives back, a filter of a list handed in, a list picked by its places
class Router {
  constructor() { this.rows = []; }
  add(h) { this.rows.push([h]); }
  match() { const f = () => this.rows; return f(); }
  matcher() { const f = () => this.rows; this.matcher = f; return f(); }
}
const ro = new Router();
ro.add((c) => c);
ro.match()[0][0](1);
ro.matcher()[0][0](1);
const present = (hs) => hs.filter((h) => !!h);
present([(c) => c + 1, null]).forEach((h) => h(1));
const es = [(c) => c + 2, (c) => c + 3];
const st2 = { a: [[1, 0].map((i) => es[i]), []] };
st2.a[0][0](1);
const nodes = [];
const put = (m, handler) => { const t = {}; t[m] = { handler }; nodes.push(t); };
put('get', (c) => c + 4);
put('all', (c) => c + 5);
for (const t of nodes) { const s = t['get'] || t.all; s.handler(1); }
// a loop over a list handed in, whose things are only handed on
class Thing { run() { return 1; } }
const use = (t) => t.run();
function made() { const xs = []; xs.push(new Thing()); return xs; }
for (const t of made()) use(t);
function runAll(xs) { for (const x of xs) x.run(); }
function runMore(ys) { runAll(ys); }
runMore([new Thing()]);
const m2 = new Map();
m2.set('t', new Thing());
const byKey = (k) => { const q = m2.get(k); return q.run(); };
byKey('t');
const direct = (k) => m2.get(k).run();
direct('t');
// a table handed on to a function that fills it, then run by a name
function register(helpers) { helpers.up = (s) => s + 'u'; helpers['down'] = (s) => s + 'd'; }
const helpers = {};
register(helpers);
for (const name of ['up', 'down']) helpers[name]('x');
// what a loop puts in a field of an own list
class App {
  constructor() { this.h = {}; }
  add(f) { this.h.s = (this.h.s || []).concat(f); }
  run() { this.h.s.forEach((f) => f(1)); }
}
const app = new App();
app.add((v) => v);
app.run();
const from = { f: (x) => x };
let taken = {};
({ a: taken.f } = { a: from.f });
taken.f(1);
const [first] = { *[Symbol.iterator]() { yield (x) => x; } };
first(1);
// a test written once for a table of rows: a row that is a list is spread over the parameters
const it = { each: (rows) => (title, fn) => { for (const row of rows) Array.isArray(row) ? fn(...row) : fn(row); } };
it.each([
  { move: (d) => d + 1 },
  { move: (d) => d + 2 },
])('moves', ({ move }) => { move(1); });
it.each([
  ['one', (d) => d + 3],
  ['two', (d) => d + 4],
])('%s', (_, move) => { move(1); });
// `map` with a function that gives back what it is handed past a test, and a list given back to front
const isAsync = (f) => f.kind === 'async';
const asyncify = (f) => (...a) => f(...a);
function wrapAsync(f) { if (typeof f !== 'function') throw new Error('no'); return isAsync(f) ? asyncify(f) : f; }
[(a) => a + 1].map(wrapAsync)[0](1);
function first2(...fs) { fs[0](1); }
function last2(...fs) { return first2(...fs.reverse()); }
last2((a) => a + 2);
// a table under words said by nobody at the call
const ways = new Map([['up', { go: (n) => n + 1 }]]);
function wayOf(name) { const w = ways.get(name); return w; }
for (const name of ['up']) wayOf(name).go(1);
// jobs kept under their own ids by whom the list of them is handed, and run by an id that comes from outside; another keeper's jobs are not its jobs
class Keeper {
  constructor() { this.jobs = {}; }
  keep(job) { this.jobs[job.id] = { ...job, on: true }; }
  serve() { return (ask) => { const job = this.jobs[ask.id]; return job.handle(ask); }; }
}
class Client {
  constructor(keeper, jobs) { this.keeper = keeper; jobs.forEach((job) => { this.keeper.keep(job); }); }
}
const SEND = { id: 'send', handle: (ask) => ask.to };
const SEAL = { id: 'seal', handle: (ask) => ask.doc };
const SWEEP = { id: 'sweep', handle: (ask) => ask.at };
class Broom extends Keeper {
  constructor() { super(); this.rows = {}; }
  keep(job) { this.rows[job.id] = job; }
  sweep(id) { return this.rows[id].handle({ at: 1 }); }
}
const keeper = new Keeper();
const broom = new Broom();
new Client(keeper, [SEND, SEAL]);
new Client(broom, [SWEEP]);
const serve = keeper.serve();
for (const id of ['send', 'seal']) serve({ id });
broom.sweep('sweep');
// a helper handed a list and what to do with each: the things of one call do not meet the function of another
function told(things, tell) { const r = []; for (const t of things) r.push(tell(t)); return r; }
const ones = [{ label() { return 1; } }];
const twos = [{ label() { return 2; } }];
told(ones, (t) => t.label());
told(twos, (t) => -t.label());
