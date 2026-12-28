// A function put in place of a parameter: what it gives back is among what the call gives.
function a2(f, x) { if (x) f = () => 'g2'; return f() }
function a3(f, x) { if (x) { f = () => 'g3' } const r = f(); return r }
function a5(f, x) { if (x) f = () => { hit('ran5'); return 'g5' }; return f() }
use('t2', a2(() => 'o2', 1))
use('t2-other', a2(() => 'p2', 0))
use('t3', a3(() => 'o3', 1))
use('t5', a5(() => 'o5', 1))
function b1(o, x) { if (x) o = { k() { return 'gk' }, v: 'gv' }; return o.k() }
function b2(o, x) { if (x) o = { k() { return 'gk2' }, v: 'gv2' }; return o.v }
use('b1', b1({ k() { return 'ok' } }, 1))
use('b2', b2({ v: 'ov' }, 1))
function c(f = () => 'by-default') { return f() }
use('c-none', c())
use('c-own', c(() => 'own'))
function d(f) { f = f || (() => 'or'); return f() }
use('d-none', d())
use('d-own', d(() => 'd-own'))
function e(f, x) { if (x) f = () => () => 'deep'; return f() }
use('deep', e(() => () => 'shallow', 1)())
function w(f, x) { return a2(f, x) }
use('through', w(() => 'tw', 1))
const curry = (f, x) => { if (x) f = () => 'cg'; return () => f() }
use('later', curry(() => 'co', 1)())
function first(fs) { return fs[0]() }
function p2(fs) { if (fs.length === 1) return first(fs); return 'many' }
use('q1', first([() => 'r1']))
use('q2', p2([() => 'r2']))
function first3(fs) { const g = fs[0]; return g() }
use('q3', first3([() => 'r3']))
