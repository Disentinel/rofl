// a function chosen by whether it is `async`, classes made where they are handed, the program's shared symbols
const isAsync = (f) => f[Symbol.toStringTag] === 'AsyncFunction';
const later = (f) => (v, done) => f(v).then((r) => done(r));
const wrap = (f) => isAsync(f) ? later(f) : f;
const run = (f) => wrap(f)(1, (r) => r);
run(async (v) => v + 1);
run((v, done) => done(v));
const named = (name, v, done) => done(name + v);
run(named.bind(null, 'bound'));

class Copy { constructor() { this.at = () => 'copy'; } does() { return this.at(); } }
class Paste { constructor() { this.put = () => 'paste'; } does() { return this.put(); } }
function register(Kind) { const kind = new Kind(); return kind.does(); }
register(Copy);
register(Paste);

const shown = Symbol.for('kinds.shown');
const page = { [shown]: { title: () => 'page' } };
const title = (thing) => thing[Symbol.for('kinds.shown')].title();
title(page);

const double = (x) => () => x() * 2;
const [first, second] = [() => 1, () => 2].map(double);
first();
second();
