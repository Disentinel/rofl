// promises, async functions, generators, async iteration
const wait = (v) => new Promise((ok) => setTimeout(() => ok(v), 0));
const fail = (v) => new Promise((ok, no) => no(v));
async function a1() { return 'a1'; }
async function main() {
  use('await', await a1()); use('awaitPlain', await 'pl'); use('waited', await wait('w1'));
  try { await fail('no1'); } catch (e) { use('rejected', e); }
  const [p, q] = await Promise.all([a1(), wait('w2')]); use('allFirst', p); use('allSecond', q);
  use('race', await Promise.race([a1()])); use('any', await Promise.any([wait('an')]));
  const [st] = await Promise.allSettled([a1()]); use('settledStatus', st.status); use('settledValue', st.value);
  use('mapAll', (await Promise.all(['m1'].map(async (v) => v + '!')))[0]);
  for await (const v of agen()) use('forAwait', v);
  for await (const v of [a1()]) use('forAwaitList', v);
  const { promise, resolve } = Promise.withResolvers(); resolve('wr'); use('withResolvers', await promise);
  const objs = await Promise.all([{ k: 'ok' }].map(async (o) => ({ ...o, z: 'oz' }))); use('objs', objs[0].k); use('objsZ', objs[0].z);
}
a1().then((v) => { use('then', v); return 't2'; }).then((v) => use('thenNext', v));
a1().then((v) => wait('inner')).then((v) => use('thenPromise', v));
fail('f1').catch((e) => { use('catch', e); return 'rec'; }).then((v) => use('afterCatch', v));
fail('f2').then(null, (e) => use('thenSecond', e));
a1().finally(() => use('finally', 'fin')).then((v) => use('afterFinally', v));
Promise.resolve('res').then((v) => use('resolve', v)); Promise.reject('rej').catch((e) => use('reject', e));
async function thrower() { throw new Error('at'); } thrower().catch((e) => use('asyncThrow', e.message));
function* gen() { const got = yield 'y1'; use('sent', got); yield* inner(); return 'gr'; }
function* inner() { yield 'in1'; }
async function* agen() { yield 'ag'; }
const g = gen(); use('next1', g.next().value); g.next('sent1');
for (const v of gen()) use('forGen', v);
use('spreadGen', [...inner()][0]); const [d1] = inner(); use('destructGen', d1);
class Tree { constructor(v, kids = []) { this.v = v; this.kids = kids; } *[Symbol.iterator]() { yield this.v; for (const k of this.kids) yield* k; } }
for (const v of new Tree('root', [new Tree('leaf')])) use('tree', v);
const manual = { from: 0, [Symbol.iterator]() { let n = 0; return { next: () => n++ < 1 ? { value: 'mn', done: false } : { value: undefined, done: true } }; } };
for (const v of manual) use('manualIter', v);
queueMicrotask(() => use('micro', 'mi')); setTimeout((v) => use('timer', v), 0, 'tv');
const cbStyle = (v, cb) => cb(null, v); cbStyle('cbv', (e, v) => { use('cbErr', e); use('cbVal', v); });
const promisify = (f) => (...a) => new Promise((ok, no) => f(...a, (e, v) => e ? no(e) : ok(v)));
promisify(cbStyle)('pfy').then((v) => use('promisify', v));
main();
