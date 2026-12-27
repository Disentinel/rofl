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
const fs = require('fs'), path = require('path'), worker = require('worker_threads');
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
    Error.prepareStackTrace = (_, cs) => cs; Error.stackTraceLimit = n;
    Error.captureStackTrace(o, skip); const cs = o.stack;
    Error.prepareStackTrace = p; Error.stackTraceLimit = l;
    return Array.isArray(cs) ? cs : [];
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
    if (how === undefined) { how = who(stack(skip, 2)[1]); seen.set(k, how); log.push(k + ' ' + how); }
    const foreign = how === 'outside';
    return { fn, up: foreign ? null : up, saved: act, eff: null, node: null };
  };
  const at = (f) => (f ? (f.node ??= { f, s: -1 }) : null);
  // frames entered at the first name a pattern of the parameters reads, before the body (`h`), until `e` or `g` takes them on
  const early = [];
  const taken = (fn) => (early.length && early[early.length - 1].fn === fn ? early.pop() : null);
  const R = {
    h(fn, k) { const f = enter(fn, R.h); f.deep = early.length; early.push(f); act = at(f); return k; },
    m() { const f = stack(R.m, 1)[0]; if (f && f.getFileName()) files.add(f.getFileName()); return { fn: -1, up: null, saved: null, eff: null, node: null }; },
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
  const wrap = (o, root, only) => {
    for (const k of only || Object.getOwnPropertyNames(o)) {
      const d = Object.getOwnPropertyDescriptor(o, k) || Object.getOwnPropertyDescriptor(Object.getPrototypeOf(o), k);
      if (!d || typeof d.value !== 'function' || !d.writable || /^[A-Z_]/.test(k)) continue;
      const f = d.value;
      const g = function (...a) { did(root + '|' + k, g); return new.target ? Reflect.construct(f, a, new.target === g ? f : new.target) : Reflect.apply(f, this, a); };
      for (const p of Reflect.ownKeys(f)) if (p !== 'prototype') try { Object.defineProperty(g, p, Object.getOwnPropertyDescriptor(f, p)); } catch {}
      try { o[k] = g; } catch {}
    }
  };
  for (const m of ['fs', 'child_process', 'os', 'net', 'tls', 'http', 'https', 'http2', 'dns', 'crypto', 'dgram']) wrap(require(m), m);
  wrap(fs.promises, 'fs/promises');
  wrap(Date, 'Date', ['now']); wrap(Math, 'Math', ['random']);
  wrap(performance, 'performance', ['now']);
  wrap(process, 'process', ['cwd', 'hrtime', 'memoryUsage', 'kill', 'chdir', 'uptime', 'emitWarning']);
  wrap(console, 'console', ['log', 'info', 'warn', 'error', 'debug', 'trace']);
  wrap(globalThis, '', ['fetch', 'setTimeout', 'setInterval', 'setImmediate', 'clearTimeout', 'clearInterval', 'queueMicrotask']);
  require('module').syncBuiltinESMExports();
}
