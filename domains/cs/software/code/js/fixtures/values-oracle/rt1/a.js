function lab() { let p = 'a'; outer: { sink(p); p = 'b'; break outer; } }
function gen() { let p = 'a'; const g = (function* () { sink(p); yield 1; sink(p); })(); g.next(); p = 'b'; g.next(); }
function fin() { let p = 'a'; try { p = 'b'; throw 1; } catch (e) { sink(p); } finally { sink(p); } }
function sw(k) { let p = 'a'; switch (k) { case 1: p = 'b'; case 2: sink(p); break; } }
function clos() { let p = 'a'; const f = () => sink(p); f(); p = 'b'; f(); }
function lbl() { let p = 'a'; l: for (const i of [1, 2]) { sink(p); p = 'b'; continue l; } }
function dw() { let p = 'a'; do { sink(p); p = 'b'; } while (p === 'a'); }
function fr() { let p = 'a'; for (let i = 0; i < 2; p = 'b', i++) { sink(p); } }
function hoist() { sink(v); var v = 'a'; sink(v); v = 'b'; }
function getter() { let p = 'a'; const o = { get x() { return p; } }; sink(o.x); p = 'b'; sink(o.x); }
function rec(n) { let p = 'a'; if (n > 0) { rec(n - 1); } sink(p); p = 'b'; }
async function asy() { let p = 'a'; const q = (async () => { await null; sink(p); })(); p = 'b'; await q; }
function ev() { let p = 'a'; eval("p = 'e'"); sink(p); }
function wh() { let p = 'a'; const o = { set p(v) {} }; sink(p); }
lab(); gen(); fin(); sw(1); sw(2); clos(); lbl(); dw(); fr(); hoist(); getter(); rec(1); asy(); ev(); wh();
