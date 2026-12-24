class D {
  dispatch(o, h) { h.on(); return this; }
  wrap() { let d = this.dispatch.bind(this); d(1, { on() { return 1; } }); return d; }
}
const w = new D().wrap();
const back = w(1, { on() { return 2; } });
back.wrap();
function track(a, b, o) { return { detect() { return a(o); } }; }
const t = track.bind(null, (x) => x, 2);
t(3).detect();
function mk(o) { const { one, two } = parts({ base: o }); return { one, two }; }
function parts({ base }) { const one = () => base.run(); function two() { return one(); } return { one, two }; }
const r = mk({ run: () => 5 });
r.one(); r.two();
const { one: uno } = mk({ run: () => 6 });
uno();
const chain = [(next) => (x) => next(x), (next) => (x) => next(x)];
let disp = (x) => x;
for (const m of chain) disp = m(disp);
disp(1);
const q = []; q.push(() => 7); q.forEach((f) => f());
const composed = chain.reduce((acc, m) => m(acc), (x) => 9);
composed(1);
