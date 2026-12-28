const last = (f) => (...args) => { const done = args.pop(); return f(args, done); };
const wrap = (f) => function (...args) { return f.apply(this, args); };
const plain = (f) => (v, i, done) => f(v, done);
function steps(xs) { let i = -1; return () => (++i < xs.length ? { value: xs[i], key: i } : null); }
const limited = (n) => (xs, f, end) => {
  const next = steps(xs);
  let el;
  while ((el = next())) f(el.value, el.key, end);
};
const direct = (xs, f, end) => { for (let i = 0; i < xs.length; i++) f(xs[i], i, end); };
const each = wrap((xs, n, f, end) => (n === 1 ? limited(n) : direct)(xs, f, end));
const all = wrap((xs, f, end) => each(xs, 1, plain(f), end));
const many = wrap((xs, f, end) => each(xs, 2, plain(f), end));
all([() => hit('a1'), () => hit('a2')], (task, done) => task(use('all', done)), () => {});
many([() => hit('m1')], (task) => { hit('many'); task(); }, () => {});
all([1, 2], (n) => use('n', n), () => {});
many([() => hit('b1')], (job) => all([() => hit('b2')], (j) => { job(); j(); }, () => {}), () => {});
const cb = function (...args) { const done = args.pop(); done(); };
cb(() => hit('not the first'), () => hit('done'));
cb.apply(null, [1, () => hit('of a list')]);
last((args, done) => done(args[0]))(3, (x) => use('last', x));
