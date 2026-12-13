function args(a) { a = 'x'; sink(arguments[0]); }
function dest() { let p = 'a', q = 'b'; [p, q] = [q, p]; sink(p); sink(q); }
function logical() { let p = null; p ||= 'a'; sink(p); p &&= 'b'; sink(p); }
function comma() { let p = 'a'; sink((p = 'b', p)); sink(p); }
function chain() { let a, b; a = b = 'c'; sink(a); sink(b); }
function ifelse(k) { let p = 'a'; if (k) { p = 'b'; } else { p = 'c'; } sink(p); }
function early(k) { let p = 'a'; if (k) { p = 'b'; return; } sink(p); }
function param(o) { o = o || 'dflt'; sink(o); }
function cb() { let p = 'a'; [1].forEach(() => { p = 'b'; }); sink(p); }
function cb2() { let p = 'a'; sink(p); [1].forEach(() => { p = 'b'; }); }
function dflt(x = (() => { q = 'z'; return 'd'; })()) { var q = 'a'; sink(q); }
function same() { let p = 'a'; p = 'b'; sink(p); p = 'c'; } 
function one() { let p = 'a'; sink(p); p = 'b'; sink(p); }
function tern(k) { let p = 'a'; p = k ? 'b' : p; sink(p); }
function cat() { let s = 'a'; s += 'b'; sink(s); s = s + 'c'; sink(s); }
function obj() { const o = {}; o.k = 'a'; o.k = 'b'; sink(o.k); }
function arr() { const o = []; o[0] = 'a'; o[0] = 'b'; sink(o[0]); }
function mp() { const m = new Map(); m.set('k', 'a'); m.set('k', 'b'); sink(m.get('k')); }
args('p'); dest(); logical(); comma(); chain(); ifelse(1); ifelse(0); early(0); early(1); param(); param('p'); cb(); cb2(); dflt(); same(); one(); tern(1); cat(); obj(); arr(); mp();
