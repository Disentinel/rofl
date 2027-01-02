// What the instrumented files (instrument.ts) call while a repository's own tests run them. Loaded before anything else
// by NODE_OPTIONS=--require, in every process of the run; each process appends what it sees first to a file of its own.
//   S id n        call site id ran (at least n times)         F fn n        function fn was entered
//   P id fn how   the call at id ran fn: `direct`; `host`, run by the engine's own code the call went to (`xs.map(fn)`);
//                 `outside`, run by code that is not recorded (a package, a test)
//   I by fn       fn ran inside `by` with no call written (a getter, a setter, `toString`)
//   T id n        a throw ran                                 K id try     the try took what the throw at id threw
//   X fn eff how  fn did eff outside the program, itself or by what it called; `package`: through code that is not recorded
//   C id eff      the call at id is the host call that did it
'use strict';
const fs = require('fs'), http = require('http'), path = require('path'), worker = require('worker_threads');
const out = process.env.ROFL_RECORD;
if (out && !globalThis.$R$) {
  const file = path.join(out, `${process.pid}-${worker.threadId}-${Date.now()}.log`);
  // written at once: a test runner ends its workers without asking
  const write = fs.writeSync, fd = fs.openSync(file, 'a'), log = { push(l) { try { write(fd, l + '\n'); } catch {} } };
  const seen = new Map(), count = new Map();
  const tally = (k) => { const n = (count.get(k) || 0) + 1; count.set(k, n); if (n === 1 || n === 10 || n === 100 || n === 1000) log.push(k + ' ' + n); };

  const files = new Set();
  /** The frames below `skip`, as V8 keeps them; asked once for each new pair, never on the hot way. */
  const stack = (skip, n) => {
    const p = Error.prepareStackTrace, l = Error.stackTraceLimit, o = {};
    // (given back even where the stack of a test runs out here)
    try { Error.prepareStackTrace = (_, cs) => cs; Error.stackTraceLimit = n; Error.captureStackTrace(o, skip); const cs = o.stack; return Array.isArray(cs) ? cs : []; }
    finally { Error.prepareStackTrace = p; Error.stackTraceLimit = l; }
  };
  const who = (cs) => {
    const f = cs && cs.getFileName();
    return !cs || cs.isNative() || !f || f.startsWith('node:') || f === __filename ? 'host' : files.has(f) ? 'direct' : 'outside';
  };

  // cur: the call about to be made. act: where control is, {frame, site}; site -1 is the body of the frame itself.
  let cur = null, act = null;
  const enter = (fn, skip) => {
    tally('F ' + fn);
    const c = cur, a = c || act; cur = null;
    const up = a ? a.f : null, k = a && a.s >= 0 ? 'P ' + a.s + ' ' + fn : 'I ' + (up ? up.fn : -1) + ' ' + fn;
    let how = seen.get(k);
    if (how === undefined) { const [, c, d] = stack(skip, 3); how = who(c?.getFileName() === __filename && c.getFunctionName()?.endsWith('apply') ? d : c); seen.set(k, how); log.push(k + ' ' + how); }
    const foreign = how === 'outside';
    return { fn, up: foreign ? null : up, saved: act, eff: null, node: null };
  };
  const at = (f) => (f ? (f.node ??= { f, s: -1 }) : null);
  // frames entered at the first name a pattern of the parameters reads, before the body (`h`), until `e` or `g` takes them on
  const early = [];
  const taken = (fn) => (early.length && early[early.length - 1].fn === fn ? early.pop() : null);
  const R = {
    h(fn, k) { const f = enter(fn, R.h); f.deep = early.length; early.push(f); act = at(f); return k; },
    m(g) { if (g) realm(g); const f = stack(R.m, 1)[0]; if (f && f.getFileName()) files.add(f.getFileName()); return { fn: -1, up: null, saved: null, eff: null, node: null }; },
    e(fn) { const f = taken(fn) || enter(fn, R.e); act = at(f); return f; },
    g(fn) { const h = taken(fn), s = h ? h.saved : act, f = h || enter(fn, R.g); act = s; return f; },
    b(fn, g) { cur = null; const f = g && g.up !== undefined && 'saved' in g ? g : { fn, up: null, saved: null, eff: null, node: null }; f.saved = act; act = at(f); return f; },
    x(f) { act = f.saved; cur = null; if (f.deep < early.length) early.length = f.deep; },
    c(id, f) { tally('S ' + id); cur = act = { f, s: id }; return []; },
    r(v, f) { cur = null; act = at(f); return v; },
    w(f, v) { cur = null; act = f ? f.saved : null; if (f) f.saved = null; return v; },
    u(f, v) { cur = null; act = at(f); return v; },
    a(f, xs) {
      const own = xs?.[Symbol.asyncIterator], it = own ? own.call(xs) : xs[Symbol.iterator]();
      // control is in the loop's own function while the step is asked for, and leaves it when the step is given
      const step = (k) => (...v) => { act = at(f); cur = null;
        try { const r = it[k](...v); return own || r.done ? r : Promise.resolve(r.value).then((value) => ({ value, done: false })); } finally { act = f ? f.saved : null; if (f) f.saved = null; cur = null; } };
      return { [Symbol.asyncIterator]: () => ({ next: step('next'), ...(it.return ? { return: step('return') } : {}) }) };
    },
    y(f, v) { if (f) f.saved = act; cur = null; act = at(f); return v; },
    p() { return [cur, act]; },
    q(s, v) { cur = s[0]; act = s[1]; return v; },
    t(id, v) { tally('T ' + id); if (v !== null && (typeof v === 'object' || typeof v === 'function')) thrown.set(v, id); return v; },
    k(id, v, f) { cur = null; act = at(f); const s = v !== null && (typeof v === 'object' || typeof v === 'function') ? thrown.get(v) : undefined;
      if (s !== undefined) { const k = 'K ' + s + ' ' + id; if (!seen.has(k)) { seen.set(k, 1); log.push(k); } } },
  };
  const thrown = new WeakMap();
  globalThis.$R$ = R;

  let busy = false;
  const did = (e, skip) => {
    const a = act; if (!a || busy) return;
    busy = true;
    try {
      let how = 'package';
      const k = 'C ' + a.s + ' ' + e;
      if (cur) { let h = seen.get(k); if (h === undefined) { h = who(stack(skip, 1)[0]); seen.set(k, h); if (h === 'direct') log.push(k); } if (h === 'direct') how = 'direct'; }
      const key = e + ' ' + how;
      for (let f = a.f; f; f = f.up) { if (f.eff?.has(key)) break; (f.eff ??= new Set()).add(key); if (f.fn < 0) continue; const x = 'X ' + f.fn + ' ' + key; if (!seen.has(x)) { seen.set(x, 1); log.push(x); } }
    } finally { busy = false; cur = null; }
  };
  // THE HOST, as the model's own tables write it (ROFL_HOSTS, made by run.ts): {does: {root: [key]}, argc: {root: {key: [n]}},
  // lit and guard: {root: {key: {i: [value]}}}}. Root "" holds the globals that are called themselves. Whatever has a row there is
  // wrapped, so that a row of the table is not one the record is blind to.
  const own = Object.hasOwn, tell = process.env.ROFL_HOSTS, bare = (k, v) => (v && v.constructor === Object ? Object.assign(Object.create(null), v) : v);
  const T = tell ? JSON.parse(fs.readFileSync(tell, 'utf8'), bare) : { does: {}, argc: {}, lit: {}, guard: {} };
  const keys = (r) => (own(T.does, r) ? T.does[r] : []), calls = (v) => typeof v === 'function';
  const mine = new WeakSet(), stands = new WeakMap(), held = new WeakMap(), named = new WeakMap(), behind = new WeakMap();
  const itself = (v) => behind.get(v) ?? v, label = (root, k) => root + '|' + k;
  // what the argument says, where the table asks it: `Date|/0` (given none), `process|on/0="SIGINT"`; nothing where no row is for it
  const word = (root, k, a) => {
    const n = T.argc[root]?.[k], l = T.lit[root]?.[k], g = T.guard[root]?.[k];
    if (n) return n.includes(a.length) ? `${label(root, k)}/${a.length}` : null;
    for (const [i, vs] of Object.entries(g || l || {})) { const v = a[i] === undefined ? '' : a[i]; if (vs.includes(v)) return `${label(root, k)}/${i}=${encodeURIComponent(JSON.stringify(v))}`; }
    return l ? null : label(root, k);
  };
  /** f, which says when it is called; a value that says it under another name says it under this one. One f under one name is one value. */
  const ours = (f, root, k) => {
    if (!calls(f)) return f;
    if (mine.has(f)) { if (!behind.has(f)) return f; f = behind.get(f); }
    const l = label(root, k), had = held.get(f);
    if (had?.[l]) return had[l];
    const say = (a, skip, me) => { if (act && !busy) { const r = stands.get(me) ?? root, e = r === null ? null : word(r, k, a); if (e) did(e, skip); } };
    const made = root ? (k ? `${root}.${k}` : root) : k;
    // (a method of the host asks for the object itself and not for what stands before it, `through`)
    const h = { apply(t, me, a) { say(a, h.apply, itself(me)); return given(Reflect.apply(t, itself(me), a), made); }, construct(t, a, nt) { say(a, h.construct); return given(Reflect.construct(t, a, nt === p ? t : nt), made); } };
    const p = new Proxy(f, h);
    mine.add(p); behind.set(p, f); named.set(p, [root, k]);
    // (`Date.now = () => 0`: what a test put there says too)
    if (own(T.does, made)) h.get = (t, k) => { const v = Reflect.get(t, k, t); return typeof k === 'string' && own(t, k) && T.does[made].includes(k) ? ours(v, made, k) : v; };
    if (had) had[l] = p; else held.set(f, { [l]: p });
    return p;
  };
  const put = (o, k, v) => { const d = Object.getOwnPropertyDescriptor(o, k); try { Object.defineProperty(o, k, d ? { ...d, value: v } : { value: v, writable: true, configurable: true, enumerable: false }); } catch {} };
  /** The member k of o in place: where it stands, or on o where it is inherited from what others share; one behind a getter when it is asked for. */
  const member = (o, root, k) => {
    const d = Object.getOwnPropertyDescriptor(o, k);
    if (d?.get) { if (d.configurable) Object.defineProperty(o, k, { ...d, get() { return ours(d.get.call(this), root, k); } }); return; }
    const v = o[k], w = calls(v) ? ours(v, root, k) : v;
    if (w !== v) put(o, k, w);
  };
  // an object the host made (`http.request(..)`, then `.end()`): the methods its maker has rows for, on its class
  const classes = new WeakSet();
  function given(r, made) {
    const ks = own(T.does, made) ? T.does[made] : null;
    if (!ks || r === null || typeof r !== 'object') return r;
    const c = Object.getPrototypeOf(r), shared = c && c !== Object.prototype && !own(c, 'isPrototypeOf');
    if (!shared || !classes.has(c)) for (const k of ks) if (k) { if (shared && !own(r, k)) member(c, made, k); else member(r, made, k); }
    if (shared) classes.add(c);
    return r;
  }
  /** An object tests put their own methods on (`console`, `process`): seen through, so that what stands there when it is read is what says. */
  const through = (o, root) => {
    const had = mine.has(o) ? o : held.get(o);
    if (had) return had;
    const first = { ...Object.getOwnPropertyDescriptors(o) };
    const p = new Proxy(o, { get(t, k) {
      const v = Reflect.get(t, k, t);
      if (typeof k === 'string' && calls(v)) { if (stands.has(t) && mine.has(v)) return v; if (!T.does[root]?.includes(k) && !T.argc[root]?.[k] && !T.lit[root]?.[k] && !always[root]?.includes(k)) return v; return ours(v, root, k); }
      return v && typeof v === 'object' && typeof k === 'string' && keys(`${root}.${k}`).some((m) => calls(v[m])) ? through(v, `${root}.${k}`) : v;
    },
    // (an object made over it, `Object.create(console)`, keeps what is put on it)
    set: (t, k, v, r) => (r === p ? Reflect.set(t, k, v) : Reflect.set(t, k, v, r)),
    // (sinon takes its stub away when it does not read back as itself, and puts it there again over what it finds)
    deleteProperty: (t, k) => Reflect.deleteProperty(t, k) && (!calls(first[k]?.value) || t[k] !== undefined || Reflect.defineProperty(t, k, first[k])) });
    held.set(o, p); behind.set(p, o); mine.add(p);
    return p;
  };
  /** What a name with rows is: its own members, those of its instances, or those of what it gives back (`given`). */
  const rows = (v, root) => {
    for (const k of keys(root)) {
      if (!k) continue;
      if (calls(v) && v.prototype && k in v.prototype && !own(v, k)) { if (root === 'Object' || v.prototype[k] !== Object.prototype[k]) member(v.prototype, root, k); }
      else if (own(Object(v), k) || !calls(v)) member(v, root, k);
    }
  };
  const always = { console: ['log', 'info', 'warn', 'error', 'debug', 'trace'], process: ['cwd', 'hrtime', 'memoryUsage', 'kill', 'chdir', 'uptime', 'emitWarning'] };
  const seenThrough = ['console', 'process', 'Math', 'performance', 'crypto', 'navigator'], timers = ['clearTimeout', 'clearInterval', 'queueMicrotask'];
  const roots = [...new Set([...Object.keys(T.does), ...Object.keys(T.argc)])].filter((r) => r && !r.includes('.'));
  // the globals of a realm (a test runner gives the files a world of their own): each read through a getter, so that a clock, a console or a
  // `fetch` a test put in its place says too that the code called it
  const realm = (g) => {
    for (const n of new Set([...keys(''), ...timers, ...seenThrough, ...roots])) {
      // (to ask the WebSocket of Node for its descriptor, or to write over it, loads all of its `fetch`; `http` has the same one behind a getter)
      const lazy = n === 'WebSocket' && g === globalThis && own(http, n) && n in g;
      const d = lazy ? { get: () => itself(http[n]), set: (v) => { d.get = () => v; }, configurable: true } : Object.getOwnPropertyDescriptor(g, n);
      if (!d || !d.configurable || (d.get && mine.has(d.get))) continue;
      const called = keys('').includes(n) || timers.includes(n) || own(T.argc, n);
      if (!called && !d.get && !seenThrough.includes(n)) { if (!classes.has(d.value)) { classes.add(d.value); rows(d.value, n); } continue; }
      let value = d.value;
      const now = (v) => {
        if (v === null || v === undefined || mine.has(v)) return v;
        if (seenThrough.includes(n) && typeof v === 'object') return through(v, n);
        if (!classes.has(Object(v)) && own(T.does, n) && typeof v !== 'string') { classes.add(Object(v)); rows(v, n); }
        if (!calls(v) || !called) return v;
        const w = own(T.argc, n) ? ours(v, n, '') : ours(v, '', n);
        if (v.prototype && own(v.prototype, 'constructor') && v.prototype.constructor === v) put(v.prototype, 'constructor', w);
        return w;
      };
      const get = d.get ? () => now(d.get.call(g)) : () => now(value);
      mine.add(get);
      if (lazy) delete g[n];
      Object.defineProperty(g, n, { configurable: true, enumerable: d.enumerable, get, set: d.get ? (d.set ? (v) => d.set.call(g, v) : undefined) : (v) => { value = v; } });
    }
  };
  for (const m of ['fs', 'child_process', 'os', 'net', 'tls', 'http', 'https', 'http2', 'dns', 'crypto', 'dgram']) {
    const o = require(m);
    for (const k of Object.getOwnPropertyNames(o)) { const d = Object.getOwnPropertyDescriptor(o, k); if (d.writable && calls(d.value) && !/^[A-Z_]/.test(k)) member(o, m, k); }
  }
  for (const k of Object.getOwnPropertyNames(fs.promises)) member(fs.promises, 'fs/promises', k);
  const { builtinModules } = require('module');
  // a member of a member keeps the root in the table: `crypto.subtle.generateKey` is generateKey of crypto
  // (`getRandomValues` of the module is the one of the class, which alone can be written over)
  const web = require('crypto').webcrypto, under = [['crypto', web], ['crypto', web.subtle], ['timers/promises', require('timers/promises').scheduler], ['process', process.report]];
  for (const [r, v] of under) for (const k of keys(r)) if (v && k in v) member(own(v, k) ? v : Object.getPrototypeOf(v), r, k);
  for (const r of Object.keys(T.does)) {
    const [m, ...more] = r.split('.');
    if (!builtinModules.includes(m) || m === 'process' || m === 'console') continue;
    let v = require(m);
    for (const k of more) v = v?.[k];
    if (v === null || v === undefined) continue; // (`worker_threads.parentPort` of the main thread)
    rows(v, r);
  }
  // the console and the process as a module gives them (`import process from 'node:process'`), in place
  for (const k of new Set([...always.console, ...keys('console')])) member(console, 'console', k);
  for (const k of new Set([...always.process, ...keys('process'), ...Object.keys(T.argc.process ?? {}), ...Object.keys(T.lit.process ?? {})])) member(process, 'process', k);
  // the streams of the process, on the class and told there by the stream: a logger asks whether `write` is the one of the class
  const standing = (v, root) => {
    stands.set(v, root);
    for (const k of keys(root)) { if (mine.has(v[k])) continue; let c = v; while (c && !own(c, k)) c = Object.getPrototypeOf(c); if (c) member(c, c === v ? root : null, k); }
  };
  for (const n of ['stdout', 'stderr']) {
    const d = Object.getOwnPropertyDescriptor(process, n);
    if (d?.get && d.configurable) Object.defineProperty(process, n, { ...d, get() { const v = d.get.call(process); if (v && !stands.has(v)) standing(v, 'process.' + n); return v; } });
  }
  // Node asks of a stream whether it is `process.stdout` itself, which it does not end (`child.stdout.pipe(process.stdout)`)
  const stream = require('stream');
  for (const [o, k] of [[stream.Readable.prototype, 'pipe'], [stream, 'pipeline'], [stream.promises, 'pipeline']]) { const f = o[k]; put(o, k, Object.assign(function (...a) { return Reflect.apply(f, this, a.map(itself)); }, f)); }
  // `promisify(exec)` is exec
  const util = require('util'), promisify = util.promisify;
  util.promisify = Object.assign((f) => { const p = promisify(f), n = named.get(f); return n ? ours(p, ...n) : p; }, { custom: promisify.custom });
  realm(globalThis);
  // the mocks of node:test ask a property of the globals for its value, which one behind a getter has not got: as they look, it has
  if (process.env.NODE_TEST_CONTEXT) {
    const names = ['Date', 'fetch', ...timers, ...keys('')].filter((n) => n !== 'WebSocket'), { mock } = require('node:test'), tracker = Object.getPrototypeOf(mock);
    const plain = (o, k) => {
      const f = o[k];
      put(o, k, function (...a) {
        const was = names.map((n) => [n, Object.getOwnPropertyDescriptor(globalThis, n)]).filter(([, d]) => d && mine.has(d.get)).map(([n, d]) => [n, d, globalThis[n]]);
        for (const [n, d, value] of was) Object.defineProperty(globalThis, n, { value, writable: true, configurable: true, enumerable: d.enumerable });
        try { return Reflect.apply(f, this, a); } finally { for (const [n, d, v] of was) if (Object.getOwnPropertyDescriptor(globalThis, n)?.value === v) Object.defineProperty(globalThis, n, d); }
      });
    };
    plain(tracker, 'method');
    // (Node warns of its clock as soon as it is asked for)
    const d = Object.getOwnPropertyDescriptor(tracker, 'timers');
    let clock = null;
    Object.defineProperty(tracker, 'timers', { ...d, get() { const v = d.get.call(this); if (!clock) plain(clock = Object.getPrototypeOf(v), 'enable'); return v; } });
  }
  /** The rows whose place is known without a call and that are not wrapped there: none (scripts/nb_check.ts). */
  R.blind = () => Object.keys(T.does).flatMap((r) => {
    const [m, ...more] = r.split('.'), walk = (v) => more.reduce((x, k) => x?.[k], v);
    const at = [builtinModules.includes(m) ? walk(require(m)) : undefined, r ? walk(globalThis[m]) : globalThis, ...under.filter((u) => u[0] === r).map((u) => u[1])];
    return at.flatMap((v) => keys(r).filter((k) => { const o = Object(v), f = own(o, k) || !calls(v) ? o[k] : v.prototype?.[k];
      return k && calls(f) && !mine.has(f) && f !== Object.prototype[k] && !(r === 'crypto' && mine.has(Object.getPrototypeOf(web)[k])); }).map((k) => label(r, k)));
  });
  require('module').syncBuiltinESMExports();
}
