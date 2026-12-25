// what a function made by a function keeps
function counter(start) { let n = start; return { up() { n = n + 1; return n; }, now: () => n, tag: 'ct' }; }
const c1 = counter(5); const c2 = counter(9);
use('ownStart', c1.now()); use('otherStart', c2.now()); use('objTag', c1.tag);
function named(name) { return function () { return name; }; }
const na = named('na'); const nb = named('nb');
use('closeA', na()); use('closeB', nb());
const table = { a: named('ta'), b: named('tb') };
use('tableA', table.a()); use('tableB', table['b']());
function outer(x) { function mid(y) { return function inner(z) { return [x, y, z]; }; } return mid; }
const got = outer('ox')('oy')('oz');
use('deepX', got[0]); use('deepY', got[1]); use('deepZ', got[2]);
const fns = []; for (let i = 0; i < 2; i++) { fns.push(() => i); }
use('perLoop', fns[1]());
const fns2 = ['p', 'q'].map((v) => () => v);
use('mapFn0', fns2[0]()); use('mapFn1', fns2[1]());
function onceOf(f) { let done = false, r; return (...a) => { if (!done) { r = f(...a); done = true; } return r; }; }
const init = onceOf((v) => v + '!'); use('onceRes', init('i')); use('onceAgain', init('j'));
function memoize(f) { const m = {}; return (k) => (k in m ? m[k] : (m[k] = f(k))); }
const mem = memoize((k) => k + 'm'); use('memoFirst', mem('k')); use('memoKept', mem('k'));
const mod = (function () { let secret = 'sec'; return { get: () => secret, set: (v) => { secret = v; } }; })();
use('modBefore', mod.get()); mod.set('sec2'); use('modAfter', mod.get());
function make(kind) { if (kind === 'x') return { run: () => 'rx' }; return { run: () => 'ry' }; }
use('makeX', make('x').run()); use('makeY', make('y').run());
function pipe(...fs) { return (v) => fs.reduce((a, f) => f(a), v); }
use('piped', pipe((s) => s + '1', (s) => s + '2')('s'));
const self = () => self; use('selfFn', self()());
function later(cb) { return { fire: (v) => cb(v) }; }
let gotFire; later((v) => { gotFire = v; }).fire('fv'); use('firedInto', gotFire);
