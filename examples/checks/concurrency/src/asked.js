// Asked, waited, and done with no second look. `twice`: two turns find the place empty, wait, and both fill it, and what the
// first one made is lost or stands there twice; `single`: one turn alone gets there, or nothing is lost. `wiped`: a turn empties
// behind its wait what a newer one has put there; `spared`: it cannot.
import fs from 'node:fs';
import inflight from 'inflight'; import { EventEmitter } from 'node:events';

const later = (ms) => new Promise((ok) => { setTimeout(ok, ms); });
const open = async (name) => { await later(5); return { name, dispose() {} }; };

// twice: the first reference is never given back
class Holder {
  async model() {
    if (!this.ref) { this.ref = await open('a'); }
    return this.ref;
  }
  dispose() { this.ref?.dispose(); }
}
export function twice_ref() { const h = new Holder(); h.model(); h.model(); return h; }

// ..asked by a test that leaves, the thing made under a name of its own
class Window {
  async show() {
    if (this.win) { return; }
    const win = await open('w');
    this.win = win;
  }
  close() { if (this.win) { this.win.dispose(); } }
}
export function twice_named() { const w = new Window(); w.show(); return w; }

// ..a private field, and a timer
class Beat {
  #timer;
  async start() {
    if (this.#timer) return;
    await later(1);
    this.#timer = setInterval(() => {}, 1000);
  }
  stop() { clearInterval(this.#timer); }
}
export function twice_timer() { const b = new Beat(); b.start(); return b; }

// ..a table by its key, whose things are let go one by one, or taken out first
class Models {
  constructor() { this.all = new Map(); }
  async create(uri) {
    if (this.all.has(uri)) { throw new Error('there is one'); }
    const data = await later(3);
    this.all.set(uri, new Beat(data));
  }
  clear() { for (const m of this.all.values()) { m.stop(); } }
}
export function twice_table(uri) { const m = new Models(); m.create(uri); return m; }
class Terminals {
  constructor() { this.all = new Map(); }
  async create(uri) {
    if (this.all.has(uri)) return;
    await later(3);
    const made = { uri, kill() {} };
    this.all.set(uri, made);
  }
  drop(uri) { const t = this.all.get(uri); t.kill(); }
}
export function twice_taken(uri) { const t = new Terminals(); t.create(uri); return t; }
class Everyone {
  constructor() { this.all = new Set(); }
  async first() {
    if (!this.all.size) { await later(1); }
    this.all.add(later(2));
  }
}
export function twice_first() { const e = new Everyone(); e.first(); return e; }

// twice: the list is emptied before the wait and added to behind it
class Slots {
  constructor() { this.list = []; this.byKey = {}; }
  async discover() {
    this.reset();
    const found = await later(4);
    for (const one of found) this.list.push(one);
  }
  reset() { this.list = []; }
  async index() {
    this.byKey = new Map();
    const found = await later(4);
    this.byKey.set(found.key, found);
  }
}
export function twice_list() { const s = new Slots(); s.discover(); return s; }
export function twice_index() { const s = new Slots(); s.index(); return s; }

// single: it looks again, itself or by a function
class Again {
  async model() {
    if (!this.ref) {
      const ref = await open('b');
      if (!this.ref) this.ref = ref;
    }
  }
  has() { return !!this.ref; }
  async other() {
    if (this.ref) return;
    const ref = await open('b');
    if (this.has()) return;
    this.ref = ref;
  }
  dispose() { this.ref?.dispose(); }
}
export function single_again() { const a = new Again(); a.model(); a.other(); return a; }

// single: the place, or a flag, is taken before the wait
class Taken {
  async model() {
    if (!this.ref) {
      this.ref = open('c');
      this.ref = await this.ref;
    }
  }
  async guarded() {
    if (this.busy) return;
    if (this.win) return;
    this.busy = true;
    this.win = await open('d');
  }
  dispose() { this.ref.dispose(); this.win.dispose(); }
}
export function single_taken() { const t = new Taken(); t.model(); t.guarded(); return t; }

// single: an answer kept for later, nobody lets it go
class Memo {
  async tags() {
    if (!this.known) { this.known = await later(6); }
    return this.known;
  }
}
export function single_memo() { const m = new Memo(); m.tags(); return m; }

// single: the turn that waited leaves; and F goes on only where there is one
class Leaves {
  async model() {
    if (this.loading) { await this.loading; return; }
    this.loading = open('e');
  }
  async refresh() {
    if (!this.loading) return;
    await later(1);
    this.loading = open('f');
  }
  dispose() { this.loading.dispose(); }
}
export function single_leaves() { const l = new Leaves(); l.model(); l.refresh(); return l; }

// single: emptied behind the wait; and a list of the function's own
class Fresh {
  constructor() { this.list = []; }
  async discover() {
    this.list = [];
    const found = await later(4);
    this.list = [];
    this.list.push(found);
  }
  async own() {
    let mine = [1];
    mine = [];
    const found = await later(4);
    mine.push(found);
    return mine;
  }
}
export function single_fresh() { const f = new Fresh(); f.discover(); f.own(); return f; }

// wiped: what came while the last one was sent
class Sender {
  note(m) { this.next = m; }
  send(out) {
    const now = this.next;
    return out.write(now).then(() => { this.next = undefined; });
  }
  async flush(out) {
    await out.write(this.next);
    this.next = null;
  }
  timed(out) {
    const now = this.next;
    setTimeout(() => { this.next = undefined; }, 5, now);
  }
}
export function wiped_then(m, out) { const s = new Sender(); s.note(m); s.send(out); return s; }
export function wiped_await(m, out) { const s = new Sender(); s.note(m); s.flush(out); return s; }

// ..and taken out before the wait, what came meanwhile is emptied all the same
class Twice {
  note(m) { this.next = m; }
  async flush(out) {
    const now = this.next;
    this.next = null;
    await out.write(now);
    this.next = null;
  }
}
export function wiped_again(m, out) { const s = new Twice(); s.note(m); s.flush(out); return s; }

// spared: it looks what lies there, or asks whether it is still its turn; and who puts a new one asks first
class Careful {
  note(m) { this.next = m; }
  send(out) {
    const now = this.next;
    return out.write(now).then(() => { if (this.next === now) this.next = undefined; });
  }
  async flush(out) {
    const mine = ++this.turn;
    await out.write(this.next);
    if (mine === this.turn) {
      this.next = undefined;
    }
  }
}
export function spared_looks(m, out) { const s = new Careful(); s.note(m); s.send(out); s.flush(out); return s; }
class Polite {
  note(m) { if (!this.next) this.next = m; }
  async flush(out) { await out.write(this.next); this.next = null; }
}
export function spared_asked(m, out) { const s = new Polite(); s.note(m); s.flush(out); return s; }
class Flagged {
  run(m) {
    if (this.running) return;
    this.token = m;
    this.running = this.work(this.token).finally(() => { this.running = undefined; this.token = undefined; });
  }
  async work(m) { await later(m); this.token = m; }
}
export function spared_flag(m) { const s = new Flagged(); s.run(m); return s; }

// race: a table asked for a key and filled at it in a later turn
const stats = {};
export function race_key(path, done) {
  if (stats[path]) return done(stats[path]);
  fs.stat(path, (err, st) => { stats[path] = st; done(st); });
}
const held = new Map();
export function race_map(path, done) {
  if (!held.has(path)) {
    fs.stat(path, (err, st) => { held.set(path, st); done(st); });
  }
}
// atomic: asked again, noted at once, another key, or a gate that lets one through
export function atomic_again(path, done) {
  if (held.has(path)) return;
  fs.stat(path, (err, st) => { if (!held.has(path)) held.set(path, st); done(st); });
}
export function atomic_noted(path, done) {
  if (stats[path]) return;
  stats[path] = done;
  fs.stat(path, (err, st) => { stats[path] = st; });
}
export function atomic_other(path, copy, done) {
  if (stats[path]) return;
  fs.stat(path, (err, st) => { stats[copy] = st; done(st); });
}
export function atomic_gate(path, done) {
  if (stats[path]) return;
  done = inflight(path, done);
  if (!done) return;
  fs.stat(path, (err, st) => { stats[path] = st; done(st); });
}

// single: the second look is a function's, inside a test; spared: a turn that is not the last one leaves
class Asks {
  has() { return !!this.ref; }
  async model() {
    if (this.ref) return;
    const ref = await open('g');
    if (!this.has()) this.ref = ref;
  }
  dispose() { this.ref?.dispose(); }
}
export function single_asks() { const a = new Asks(); a.model(); return a; }
class Last {
  note(m) { this.next = m; }
  async flush(out) {
    const mine = ++this.turn;
    await out.write(this.next);
    if (mine !== this.turn) return;
    this.next = undefined;
  }
}
export function spared_last(m, out) { const s = new Last(); s.note(m); s.flush(out); return s; }

// atomic, and kept: the thing that lies there says itself that it is over
class Cache {
  constructor() { this.out = new EventEmitter(); }
  renew() { this.out = new EventEmitter(); }
  end(done) {
    if (!this.out) return done();
    this.out.on('drain', done).on('error', () => { this.out = undefined; done(); });
  }
  read() {
    this.out.on('data', (d) => { this.out.size += d.length; });
    this.out.on('close', () => { this.out = undefined; });
  }
}
export function atomic_own_end(done) { const c = new Cache(); c.renew(); c.end(done); return c; }
export function kept_own_end() { const c = new Cache(); c.read(); return c; }
