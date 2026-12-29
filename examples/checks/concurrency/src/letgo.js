// Let go while another turn waited: one method waits, another empties the place or lets its thing go, and the first one
// wakes. `gone`: it uses what is no longer there; `kept`: it cannot, or looks first. `left`: it puts a new thing where
// the closer has already been; `closed`: it does not.
import http from 'node:http';
import { EventEmitter } from 'node:events';

const later = (ms) => new Promise((ok) => { setTimeout(ok, ms); });
const open = () => new EventEmitter();

// gone: the socket emptied while the message was made
class Speaker {
  constructor() { this.sock = open(); }
  async say(text) { await later(5); this.sock.emit('text', text); }
  close() { this.sock = null; }
}
export function gone_socket(text) { const s = new Speaker(); s.say(text); return s; }

// ..in a callback of a later turn
class Asker {
  constructor() { this.job = open(); }
  ask(url) { http.get(url, () => { this.job.emit('done'); }); }
  stop() { delete this.job; }
}
export function gone_callback(url) { const a = new Asker(); a.ask(url); return a; }

// kept: it looks again, and leaves with braces
class Looker {
  constructor() { this.sock = open(); }
  async say(text) {
    await later(5);
    if (!this.sock) {
      return;
    }
    this.sock.emit('text', text);
  }
  close() { this.sock = null; }
}
export function kept_look(text) { const s = new Looker(); s.say(text); return s; }

// ..it asks the flag the closer raises
class Flagged {
  constructor() { this.sock = open(); this.closed = false; }
  async say(text) {
    await later(5);
    if (this.closed) return;
    this.sock.emit('text', text);
  }
  close() { this.closed = true; this.sock = null; }
}
export function kept_flag(text) { const s = new Flagged(); s.say(text); return s; }

// ..a helper that throws once it is closed asks it
class Guarded {
  constructor() { this.sock = open(); this.closed = false; }
  check() { if (this.closed) throw new Error('closed'); }
  async say(text) { await later(5); this.check(); this.sock.emit('text', text); }
  close() { this.closed = true; this.sock = null; }
}
export function kept_thrown(text) { const s = new Guarded(); s.say(text); return s; }

// ..the use stands before the wait
class Early {
  constructor() { this.sock = open(); }
  async say(text) {
    this.sock.emit('text', text);
    await later(5);
  }
  close() { this.sock = null; }
}
export function kept_before(text) { const s = new Early(); s.say(text); return s; }

// ..the wait stands in an arm that leaves
class Armed {
  constructor() { this.sock = open(); }
  async say(text) {
    if (text === '') { await later(5); return; }
    this.sock.emit('text', text);
  }
  close() { this.sock = null; }
}
export function kept_arm(text) { const s = new Armed(); s.say(text); return s; }

// ..only the waiter itself closes, when it is done
class Own {
  constructor() { this.sock = open(); }
  async say(text) { await later(5); this.sock.emit('text', text); this._end(); }
  _end() { this.sock = null; }
}
export function kept_own(text) { const s = new Own(); s.say(text); return s; }

// ..a list walks at once, no turn between
class Walker {
  constructor() { this.sock = open(); }
  say(texts) { texts.forEach((t) => { this.sock.emit('text', t); }); }
  close() { this.sock = null; }
}
export function kept_walk(texts) { const s = new Walker(); s.say(texts); return s; }

// ..the closer drops the timer the turn hangs on
class Timed {
  constructor() { this.sock = open(); }
  say(text) { this.t = setTimeout(() => { this.sock.emit('text', text); }, 5); }
  close() { clearTimeout(this.t); this.sock = null; }
}
export function kept_timer(text) { const s = new Timed(); s.say(text); return s; }

// left: a poll that sets its timer again after stop
class Poller {
  async poll() { await later(5); this.t = setTimeout(() => this.poll(), 100); }
  stop() { clearTimeout(this.t); }
}
export function left_timer() { const p = new Poller(); p.poll(); return p; }

// ..a server opened after close
class Host {
  constructor() { this.server = null; }
  async start() { await later(5); this.server = http.createServer(); }
  close() { if (this.server) { this.server.close(); } }
}
export function left_server() { const h = new Host(); h.start(); return h; }

// closed: it asks before it sets the timer
class Asked {
  constructor() { this.off = false; }
  async poll() {
    await later(5);
    if (!this.off) { this.t = setTimeout(() => this.poll(), 100); }
  }
  stop() { this.off = true; clearTimeout(this.t); }
}
export function closed_asked() { const p = new Asked(); p.poll(); return p; }

// ..it was told to stop by a signal
class Signalled {
  async start(signal) {
    await later(5);
    if (signal.aborted) { return; }
    this.server = http.createServer();
  }
  close() { if (this.server) { this.server.close(); } }
}
export function closed_signal(signal) { const h = new Signalled(); h.start(signal); return h; }

// ..it looks after it has made one, and lets it go itself
class Mended {
  constructor() { this.off = false; }
  async start() {
    await later(5);
    this.server = http.createServer();
    if (this.off) { this.server.close(); }
  }
  close() { this.off = true; if (this.server) { this.server.close(); } }
}
export function closed_after() { const h = new Mended(); h.start(); return h; }

// gone: a method anybody may call is not the waiter's own, though he calls it too
class Shared {
  constructor() { this.sock = open(); }
  async say(text) { await later(5); this.sock.emit('text', text); this.close(); }
  close() { this.sock = null; }
}
export function gone_shared(text) { const s = new Shared(); s.say(text); return s; }

// kept: on one line, and before the wait
class Line {
  constructor() { this.sock = open(); }
  async say(text) { return this.sock.emit('text', text) && await later(5); }
  close() { this.sock = null; }
}
export function kept_line(text) { const s = new Line(); s.say(text); return s; }

// closed: the name is the function's own, and it closes it behind the work it gave out
const given = async (work) => { await work(); };
export async function closed_own() {
  let server;
  try {
    await given(async () => {
      await later(5);
      server = http.createServer();
    });
  } finally {
    if (server) { server.close(); }
  }
}

// kept: the closer waits until the work is done
class Patient {
  constructor() { this.sock = open(); this.busy = Promise.resolve(); }
  say(text) { this.busy = this.send(text); }
  async send(text) { await later(5); this.sock.emit('text', text); }
  async close() {
    await this.busy;
    this.sock = null;
  }
}
export function kept_patient(text) { const s = new Patient(); s.say(text); return s; }

// kept: it puts the thing there itself, behind the wait or by it
class Again {
  constructor() { this.sock = null; }
  async say(text) {
    await later(5);
    this.sock = open();
    this.sock.emit('text', text);
  }
  async join(text) {
    this.sock = await given(open);
    this.sock.emit('text', text);
  }
  close() { this.sock = null; }
}
export function kept_again(text) { const s = new Again(); s.say(text); s.join(text); return s; }

// ..what it waits for reads the place first
class Reader {
  constructor() { this.job = { done: () => later(5) }; }
  async wait() { await this.job.done(); }
  stop() { this.job = null; }
}
export function kept_asked() { const r = new Reader(); r.wait(); return r; }

// ..the wait and the use stand in two arms
class Arms {
  constructor() { this.sock = open(); }
  async say(text) {
    if (text === '') {
      await later(5);
    } else {
      this.sock.emit('text', text);
    }
  }
  close() { this.sock = null; }
}
export function kept_arms(text) { const s = new Arms(); s.say(text); return s; }

// ..the closer is born behind the wait
export function kept_born(text) {
  let sock = open();
  const start = async () => {
    await later(5);
    sock.emit('text', text);
    return () => { sock = null; };
  };
  return start();
}

// ..the closer runs the waiter itself
class Runner {
  constructor() { this.sock = open(); }
  async _say(text) { await later(5); this.sock.emit('text', text); }
  close(text) { this._say(text); this.sock = null; this.sock = open(); }
}
export function kept_run(text) { const s = new Runner(); s.close(text); return s; }

// ..the closer calls off what is waited for
class Called {
  constructor() { this.sock = open(); this.job = null; }
  async say(text) {
    this.job = fetch(text);
    await this.job;
    this.sock.emit('text', text);
  }
  close() { this.job.cancel(); this.sock = null; }
}
export function kept_called(text) { const s = new Called(); s.say(text); return s; }

// ..a timer kept with `unref`
class Unref {
  constructor() { this.sock = open(); }
  say(text) { this.t = setTimeout(() => { this.sock.emit('text', text); }, 5).unref(); }
  close() { clearTimeout(this.t); this.sock = null; }
}
export function kept_unref(text) { const s = new Unref(); s.say(text); return s; }

// gone: the look itself uses the place
class Rash {
  constructor() { this.sock = open(); }
  async say(text) {
    await later(5);
    if (this.sock.emit('text', text)) { this.last = text; }
  }
  close() { this.sock = null; }
}
export function gone_look(text) { const s = new Rash(); s.say(text); return s; }

// left: made with `new`, and let go behind a look that leaves
class Fresh {
  constructor() { this.bus = null; this.on = true; }
  async start() { await later(5); this.bus = new EventEmitter(); }
  close() {
    if (!this.bus) { return; }
    this.bus.destroy();
  }
}
export function left_new() { const f = new Fresh(); f.start(); return f; }

// ..and taken from a promise, the closer asking two things at once
class Awaited {
  constructor() { this.bus = null; this.on = true; }
  async start() {
    this.bus = await given(open);
  }
  close() { if (this.on && this.bus) { this.bus.close(); } }
}
export function left_awaited() { const f = new Awaited(); f.start(); return f; }

// closed: the signal asked among other things
class Among {
  async start(signal, host) {
    await later(5);
    if (host && !signal.aborted) { this.server = http.createServer(); }
  }
  close() { if (this.server) { this.server.close(); } }
}
export function closed_among(signal, host) { const h = new Among(); h.start(signal, host); return h; }

// ..it waits in one arm and makes in the other
class Either {
  async start(slow) { return slow ? await later(5) : (this.server = http.createServer()); }
  close() { if (this.server) { this.server.close(); } }
}
export function closed_either(slow) { const h = new Either(); h.start(slow); return h; }
