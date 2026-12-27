// a callback is handed what came beside it at the same call
const run = (v, f) => f(v);
run('c1', (x) => { use('cb.1', x); }); run('c2', (x) => { use('cb.2', x); });
const f3 = (x) => { use('cb.3', x); }; const f4 = (x) => { use('cb.4', x); };
run('c3', f3); run('c4', f4);
function named5(x) { use('cb.5', x); } function named6(x) { use('cb.6', x); }
run('c5', named5); run('c6', named6);
const outer = (v, f) => run(v, f);
outer('c7', (x) => { use('cb.7', x); }); outer('c8', (x) => { use('cb.8', x); });
const wrapd = (v, f) => run(v, (z) => f(z));
wrapd('c9', (x) => { use('cb.9', x); }); wrapd('c10', (x) => { use('cb.10', x); });
class Im { produce(b, r) { return r(b); } both(b, r) { return this.produce(b, (d) => r(d)); }
  curry(r) { const self = this; return function (b) { return self.both(b, (d) => r.call(this, d)); }; } }
const im = new Im();
im.produce({ a: 'p1' }, (d) => { use('im.1', d.a); }); im.produce({ a: 'p2' }, (d) => { use('im.2', d.a); });
im.both({ a: 'p3' }, (d) => { use('im.3', d.a); }); im.both({ a: 'p4' }, (d) => { use('im.4', d.a); });
im.curry((d) => { use('im.5', d.a); })({ a: 'p5' }); im.curry((d) => { use('im.6', d.a); })({ a: 'p6' });
const { produce } = { produce: im.produce.bind(im) };
produce({ a: 'p7' }, (d) => { use('im.7', d.a); }); produce({ a: 'p8' }, (d) => { use('im.8', d.a); });
// a field handed to the constructor is run on another that was handed beside it
class Drawn { constructor(tag, props) { this.tag = tag; this.props = props; } draw() { return this.tag.call(null, this.props); } }
new Drawn((p) => { use('dr.1', p.a); }, { a: 'q1' }).draw(); new Drawn((p) => { use('dr.2', p.a); }, { a: 'q2' }).draw();
const el = (tag, props) => new Drawn(tag, props);
el((p) => { use('dr.3', p.a); }, { a: 'q3' }).draw(); el((p) => { use('dr.4', p.a); }, { a: 'q4' }).draw();
