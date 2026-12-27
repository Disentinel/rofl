// what a maker's closure is handed goes to the function that closure was made of, and to no other
function withLast(fn) { return function (...args) { const cb = args.pop(); return fn.call(this, args, cb); }; }
function kept(f) { const all = []; const g = withLast((args, cb) => { all.push(cb); cb(null, f(...args)); }); g.all = all; return g; }
const add = withLast((args, cb) => { cb('add', args[0]); });
const cut = withLast((args, done) => { done('cut', args[1]); });
add('a1', (w, v) => { hit('addCb'); use('addWord', w); use('addArg', v); });
cut('c1', 'c2', (w, v) => { hit('cutCb'); use('cutWord', w); use('cutArg', v); });
const twice = kept((x) => x + x);
twice('t', (e, v) => { hit('keptCb'); use('keptArg', v); });
const flip = (fn) => (a, b) => fn(b, a);
const sayF = flip((x, y) => { use('flipF', x); return y(); }), sayG = flip((x, y) => { use('flipG', x); return y(); });
use('ranF', sayF(() => 'yf', 'xf')); use('ranG', sayG(() => 'yg', 'xg'));
function logged(fn) { return (first, ...rest) => { rest.push(first); return fn(rest, first); }; }
const one = logged((list, f) => f('one')), two = logged((list, f) => f('two'));
one((s) => { hit('oneF'); use('oneS', s); }, 1); two((s) => { hit('twoF'); use('twoS', s); }, 2);
const over = withLast(function (args, cb) { args.push((e, v) => cb(e, v)); return inner.apply(this, args); });
function inner(p, next) { next('in', p); }
over('ov', (e, v) => { hit('overCb'); use('overE', e); use('overV', v); });
