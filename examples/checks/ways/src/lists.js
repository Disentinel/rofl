// what lies in a list, a map or a table of an object, and what is handed on as a list
const { Tool } = require('./run');
class Idle { go() {} }

class Table {
  tools = new Map([['a', new Tool()]]);
  idles = new Map([['a', new Idle()]]);
  by_map_made_whole(k) { const t = this.tools.get(k); t.go(); }
  none_map_made_whole(k) { const t = this.idles.get(k); t.go(); }
}
new Table().by_map_made_whole('a');
new Table().none_map_made_whole('a');

class Byname {
  constructor(ts) { this.ts = ts; this.by = new Map(); for (const t of this.ts) { this.by.set(t.name, t); } }
  by_field_put_into_another() { this.by.get('a').go(); }
}
new Byname([new Tool()]).by_field_put_into_another();

class Every {
  constructor(shape) { this.shape = shape; }
  by_any_key() { for (const k in this.shape) { const t = this.shape[k]; t.go(); } }
}
new Every({ a: new Tool() }).by_any_key();

class Fixed { static NONE = Object.freeze({ go() { new Tool().go(); } }); }
function by_frozen() { Fixed.NONE.go(); }

const gather = (...ts) => { const r = []; for (const t of ts) { if (t instanceof Idle) { r.push(t); continue; } r.push(t); } return r; };
function by_rest_of_the_arguments() { gather(new Tool())[0].go(); }
const rest = (...ts) => ts[1];
function none_rest_of_the_arguments() { rest(new Tool(), new Idle()).go(); }

function pair(...args) { let owner, t; if (args.length === 1) { [t] = args; } else { [owner, t] = args; } return { owner, t }; }
function by_count_of_arguments() { pair(new Tool()).t.go(); pair(new Idle(), new Idle()); }
function single(...args) { let t; if (args.length === 1) { [t] = args; } return t; }
function none_count_of_arguments() { single(new Tool(), new Idle()).go(); }

class Queue {
  waiting = [];
  add(t, data) { this.waiting.push([t, data]); }
  by_place_in_a_pair() { const [t, data] = this.waiting.shift(); t.go(); }
  none_place_in_a_pair() { const [t, data] = this.waiting.shift(); data.go(); }
}
const queue = new Queue();
queue.add(new Tool(), new Idle());
queue.by_place_in_a_pair();
queue.none_place_in_a_pair();

class Heard {
  heard = { tools: [], idles: [] };
  on(t, i) { this.heard.tools.push(t); this.heard.idles.push(i); }
  by_list_in_a_part() { this.heard.tools.slice(0).forEach((t) => t.go()); }
  none_list_in_a_part() { this.heard.idles.forEach((t) => t.go()); }
}
const heard = new Heard();
heard.on(new Tool(), new Idle());
heard.by_list_in_a_part();
heard.none_list_in_a_part();

class Swapped {
  now = new Set(); next = new Set(); idle = new Set();
  add(t, i) { this.next.add(t); this.idle.add(i); }
  by_swapped() { const old = this.now; this.now = this.next; this.next = old; for (const t of this.now) { t.go(); } }
  none_swapped() { for (const t of this.idle) { t.go(); } }
}
const swapped = new Swapped();
swapped.add(new Tool(), new Idle());
swapped.by_swapped();
swapped.none_swapped();

const joined = (a, b) => [].concat(a).concat(b);
function by_concat() { joined([], [new Tool()])[0].go(); }
function by_reduce() { [new Tool()].reduce((n, t) => n + t.go(), 0); }
async function by_all() { const [t] = await Promise.all([new Tool()].map(async (x) => x)); t.go(); }
function by_entries() { const m = new Map(); m.set('a', new Tool()); for (const [k, t] of Array.from(m.entries())) { t.go(); } }

const create = (Class, x) => new Class(x);
class Made { constructor(t) { t.go(); } }
class Quiet { constructor(t) {} }
function by_class_handed_in() { create(Made, new Tool()); }
const reflect = (Class) => Reflect.construct(Class, []);
class Spawns { constructor() { new Tool().go(); } }
reflect(Spawns);
const spread = (list) => run(...list);
const run = (t) => t.go();
function by_list_as_arguments() { spread([new Tool()]); }

const keep = (world) => { if (!world.kept) { world.kept = { go() { new Tool().go(); } }; } return world.kept; };
const kept = keep(globalThis);
function by_the_global_object() { kept.go(); }
