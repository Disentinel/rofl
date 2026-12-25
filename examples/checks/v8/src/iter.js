// what walks a list and what it stops at
function* nums() { const got = yield 'y1'; use('sent', got); yield 'y2'; return 'yr'; }
const it = nums(); use('n1', it.next().value); use('n2', it.next('in').value); const last = it.next(); use('nr', last.value); use('ndone', last.done);
function* wrapIt() { const r = yield* nums2(); use('delegated', r); } function* nums2() { yield 'd1'; return 'dr'; }
const all = [...wrapIt()]; use('delegate0', all[0]);
const iterable = { [Symbol.iterator]() { let i = 0; return { next: () => (i < 1 ? { value: 'iv' + i++, done: false } : { value: undefined, done: true }) }; } };
for (const v of iterable) use('byHand', v);
const [d0, , d2 = 'dd'] = ['a0', 'a1']; use('hole0', d0); use('holeDefault', d2);
const { a: { b: [deep] } } = { a: { b: ['dv'] } }; use('deepPat', deep);
for (const { id, tags: [tg] } of [{ id: 'i1', tags: ['t1'] }]) { use('loopId', id); use('loopTag', tg); }
for (const [k, v] of Object.entries({ ek: 'ev' })) { use('entK', k); use('entV', v); }
for (const [i, v] of ['z0'].entries()) { use('entI', i); use('entZ', v); }
outerLoop: for (const x of ['q1', 'q2']) { for (const y of ['r1']) { if (x === 'q1') continue outerLoop; use('labelX', x); use('labelY', y); } }
let w = 0; do { w++; } while (w < 3); use('doWhile', w);
const arr = ['b', 'c', 'a']; arr.sort(); use('sorted0', arr[0]); use('sortCmp', [3, 1, 2].sort((x, y) => x - y)[0]);
const sp = ['x0', 'x1', 'x2', 'x3']; const cut = sp.splice(1, 2, 'new'); use('cut0', cut[0]); use('cut1', cut[1]); use('after1', sp[1]); use('after2', sp[2]); use('cutLen', sp.length);
use('nestedMap', [['m0']].map(([m]) => m)[0]); use('flatDeep', [[['f0']]].flat(2)[0]);
use('reduceRight', ['1', '2'].reduceRight((a, b) => a + b)); use('joinDef', ['j', 'k'].join());
use('findObj', [{ k: 'a', v: 'va' }, { k: 'b', v: 'vb' }].find((o) => o.k === 'b').v);
use('filterObj', [{ k: 'a', v: 'va' }, { k: 'b', v: 'vb' }].filter((o) => o.k === 'a')[0].v);
use('mapObj', ['m'].map((id) => ({ id }))[0].id); use('sumLen', ['aa', 'b'].reduce((n, s) => n + s.length, 0));
const idx = Object.fromEntries([{ id: 'one', v: 1 }].map((o) => [o.id, o.v])); use('indexBy', idx.one);
const grouped = {}; for (const o of [{ t: 'g', n: 'gn' }]) (grouped[o.t] ??= []).push(o.n); use('groupPush', grouped.g[0]);
use('setSize', new Set(['a', 'a']).size); use('uniq0', [...new Set(['u', 'u'])][0]); use('arrIn', 1 in ['a']);
const copy = arr.slice(); copy.push('later'); use('copyApart', arr.length); use('keysLen', Object.keys({ a: 1, b: 2 }).length);
