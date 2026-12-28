// what a class does for its heir, a function in a wrapper, and what node's streams run of the class written over them
const fs = require('fs');
const { Writable, Readable } = require('stream');

class Base { constructor() { this.init(); } init() {} each(xs) { return xs.map((x) => { return this.one(x); }); } one() {} }
class Reads extends Base { init() { fs.readFileSync('a'); } one(x) { return fs.statSync(x); } }
class Again extends Reads { constructor() { super(); this.z = 1; } }
class Quiet extends Base { init() { return 1; } one(x) { return x; } }
function new_read() { return new Reads(); }
function super_read() { return new Again(); }
function new_none() { return new Quiet(); }
function quiet_none(q = new Quiet()) { return new Quiet().each([1]); }

// one name said twice by one class is one answer
class Again2 { constructor(o) { if (o) this.flush = () => 1; } flush() { return fs.readFileSync('f'); } }
function run2(first) { const r = first ?? new Again2(); r.flush(); }
function flush_read() { run2(); }

// `wrap` gives back what it was handed, and `reduce` runs it in a function of its own
function slow(f) { return (...a) => { const cb = a.pop(); return cb(f(...a)); }; }
function wrap(f) { return f.slow ? slow(f) : f; }
function walk(xs, f, cb) { for (const x of xs) f(x, cb); }
function reduce(xs, memo, f, cb) {
  const it = wrap(f);
  return walk(xs, (x, done) => { it(memo, x, (v) => { memo = v; done(); }); }, cb);
}
function reduce_read() { reduce([1], 0, (a, x, cb) => { fs.readFileSync('x'); cb(a); }, () => {}); }
function reduce_none() { reduce([1], 0, (a, x, cb) => { cb(a + x); }, () => {}); }

class Out extends Writable {
  _write(c, e, cb) { fs.appendFileSync('a', c); cb(); }
  _final(cb) { fs.readFileSync('b'); cb(); }
}
class In extends Readable { _read() { fs.readFileSync('q'); } }
function put_write() { const w = new Out(); w.write('1'); }
function end_read() { const w = new Out(); w.end(); }
function in_read() { const r = new In(); r.read(); }
function cork_none() { const w = new Out(); w.cork(); }

// an app keeps what others put into it, and whoever made this very app and put a function in knows what it runs
class App { constructor() { this.hs = []; } on(h) { this.hs.push(h); } fire() { for (const h of this.hs) h(1); } }
function app_read() {
  const app = new App();
  app.on(() => fs.readFileSync('q'));
  return app.fire();
}
function app_none() {
  const app = new App();
  app.on(() => 1);
  return app.fire();
}
