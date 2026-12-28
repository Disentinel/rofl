// a word, an object or a case of a switch is of the calls that take it
const two = (...ys) => (ys.length > 1 ? 'many' : 'one'); use('one', two('a'));
function tri(...ys) { return ys.length > 1 ? 'many' : 'one'; } use('tri', tri('a'));
function if2(...ys) { if (ys.length > 1) return 'many'; return 'one'; } use('if2', if2('a'));
function if3(a) { return a ? 'many' : 'one'; } use('if3', if3(null));
function if4(a) { return a === 'z' ? 'many' : 'one'; } use('if4', if4('y'));
class A{};function o(...ys){ return ys.length > 1 ? {a:1} : {b:2};} use('o', o('a').a); use('o2', o('a','b').b);
function p(x){ if (x === 'q') return {a:7}; return {a:8}; } use('p1', p('q').a); use('p2', p('w').a); const w = (x) => p(x); use('p3', w('q').a);
class App { constructor() { this.s = {}; } set(k, v) { if (arguments.length === 1) { return this.s[k]; } this.s[k] = v;
  switch (k) { case 'etag': this.set('etag fn', mk(v)); break; case 'q': this.set('q fn', mk(v)); break; } return this; } }
function mk(v) { if (typeof v === 'function') return v; return () => { use('mk', v); return 'made'; }; }
const app = new App(); app.set('etag', 'weak'); app.set('q', (z) => 'own'); app.set('view', (z) => 'view'); app.set('n', 3);
use('ef', app.set('etag fn')()); use('qf', app.set('q fn')()); use('vw', app.set('view')());
function sw(k, v) { switch (k) { case 1: return v; case 2: case 3: use('s23', v); break; default: use('sd', v); } } use('s1', sw(1, 'x1')); sw(2, 'x2'); sw(3, 'x3'); sw(4, 'x4');
