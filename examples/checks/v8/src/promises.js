// What is of a promise and what is of its value; a helper every promise goes through; a promise settled through a field

// a method put on the promise is not of its value, and one of the value is not of the promise
{
  class Res { once() { hit('valueOnce'); return 'vo'; } stop() { hit('valueStop'); return 'vs'; } }
  const request = () => {
    const promise = new Promise((resolve) => { resolve(new Res()); });
    promise.once = () => { hit('promiseOnce'); return 'po'; };
    promise.stop = () => { hit('promiseStop'); return 'ps'; };
    return promise;
  };
  (async () => {
    const p = request(); use('onPromise', p.stop());
    const r = await p; use('onValue', r.once());
    request().then((v) => { use('inThen', v.once()); });
  })();
}

// the same through an async function
{
  const load = async () => ({ id: 'vid', name: () => { hit('loadName'); return 'n'; } });
  const q = load(); q.name = () => { hit('promName'); return 'pn'; };
  (async () => { use('pn', q.name()); const v = await q; use('vn', v.name()); })();
}

// a helper every promise goes through
{
  function pass(p, done) { p.then((v) => done(v)); }
  const one = async () => ({ go() { hit('oneGo'); return 'g1'; } });
  const two = async () => ({ go() { hit('twoGo'); return 'g2'; } });
  pass(one(), (a) => { use('one', a.go()); });
  pass(two(), (b) => { use('two', b.go()); });
  class Queue { constructor() { this.last = Promise.resolve(); } add(task) { this.last = this.last.then(() => task()); return this.last; } }
  const q = new Queue();
  (async () => { use('q1', await q.add(() => { hit('task1'); return 'r1'; })); use('q2', await q.add(() => { hit('task2'); return 'r2'; })); })();
  const ident = (p) => p.then((v) => v);
  (async () => { use('id1', await ident(Promise.resolve('i1'))); use('id2', await ident(Promise.resolve('i2'))); })();
  function direct(p, ok) { p.then(ok); }
  direct(one(), (a) => { hit('directOne'); use('d1', a.go()); }); direct(two(), (a) => { use('d2', a.go()); });
}

// a promise settled through a field, two objects
{
  class Deferred { constructor() { this.p = new Promise((c) => { this.done = c; }); } complete(v) { this.done(v); } }
  const a = new Deferred(); const b = new Deferred();
  a.complete({ run() { hit('aRun'); return 'ra'; } }); b.complete({ run() { hit('bRun'); return 'rb'; } });
  (async () => { const x = await a.p; use('da', x.run()); const y = await b.p; use('db', y.run()); })();
  class Seq { constructor() { this.last = Promise.resolve(); } add(task) { const p = this.last.then(() => task()); this.last = p.catch(() => {}); return p; } }
  const s = new Seq();
  (async () => { use('s1', await s.add(() => { hit('st1'); return 'sr1'; })); use('s2', await s.add(() => { hit('st2'); return 'sr2'; })); })();
  class Sub extends Deferred { finish(v) { this.done(v); } }
  const c = new Sub(), d = new Sub(); c.finish('fc'); d.complete('fd');
  (async () => { use('dc', await c.p); use('dd', await d.p); })();
}
