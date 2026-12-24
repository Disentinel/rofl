// what a name holds: branches, loops, closures, hoisting, try, switch, labels
let x = 'x0'; use('before', x); x = 'x1'; use('after', x);
function branch(c) { let r; if (c) r = 'yes'; else r = 'no'; return r; }
use('branchYes', branch(true)); use('branchNo', branch(false));
function early(c) { if (!c) return 'early'; return 'late'; }
use('early', early(false)); use('late', early(true));
function sw(k) { switch (k) { case 'a': return 'A'; case 'b': return 'B'; default: return 'D'; } }
use('switchA', sw('a')); use('switchD', sw('zz'));
function fall(k) { let r = ''; switch (k) { case 1: r = 'one'; case 2: r = 'two'; break; case 3: r = 'three'; } return r; }
use('fall', fall(1));
use('ternary', true ? 't' : 'f'); use('nullish', null ?? 'nn'); use('or', '' || 'orr'); use('and', 'a' && 'andd');
use('nullishKept', 0 ?? 'nn'); use('orKept', 'k' || 'z');
const counter = (() => { let n = 0; return { inc: () => ++n, get: () => n }; })();
counter.inc(); use('closure', counter.get());
use('hoisted', hoisted()); function hoisted() { return 'hs'; }
use('varBefore', later);
var later = 'lv'; use('varAfter', later);
let caught; try { throw new Error('boom'); } catch (e) { caught = e.message; } use('caught', caught);
try { throw 'str'; } catch (e) { use('caughtStr', e); }
function fin() { try { return 'try'; } finally { use('finally', 'ran'); } } use('finRet', fin());
function finOver() { try { return 'try'; } finally { return 'fin'; } } use('finOver', finOver());
function thrower() { throw { code: 'E1' }; } try { thrower(); } catch (e) { use('caughtDeep', e.code); }
try { try { throw 'in'; } catch (e) { throw e + 'ner'; } } catch (e) { use('rethrow', e); }
let last; for (const v of ['l1', 'l2']) last = v; use('loopLast', last);
let i = 0; while (i < 2) i++; use('while', i);
let acc = ''; for (const c of ['a', 'b']) acc += c; use('accumulate', acc);
outer: for (const a of [1]) { for (const b of [2]) { use('label', b); continue outer; } }
{ let x = 'inner'; use('shadow', x); } use('outerX', x);
const fact = (n) => n <= 1 ? 1 : n * fact(n - 1); use('recursion', fact(3));
const even = (n) => n === 0 ? 'even' : odd(n - 1), odd = (n) => n === 0 ? 'odd' : even(n - 1); use('mutual', even(3));
const curry = (a) => (b) => (c) => a + b + c; use('curry', curry('a')('b')('c'));
const compose = (f, g) => (v) => f(g(v)); use('compose', compose((s) => s + '1', (s) => s + '2')('v'));
const once = (f) => { let done, r; return () => done ? r : (done = true, r = f()); }; use('once', once(() => 'onced')());
const fns = []; for (let k = 0; k < 2; k++) fns.push(() => k); use('loopClosure', fns[1]());
use('iife', (function (a) { return a; })('ii')); use('typeof', typeof 'x'); use('void', void 0);
const tag = (s, ...v) => s[0] + v[0]; use('tagged', tag`t${'v'}`); use('raw', String.raw`a${1}`);
const obj = { f: null }; obj.f = () => 'late f'; use('lateFn', obj.f());
function setIt(o) { o.k = 'set'; } const so = {}; setIt(so); use('mutated', so.k);
function reassign(p) { p = 'other'; return p; } use('reassignParam', reassign('given'));
let undef; use('uninit', undef); function noRet() { } use('noReturn', noRet());
