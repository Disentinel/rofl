const K = 1;
function k1() { let x = 'o'; try { x = 'a'; K = 'b'; } catch (e) { sink(x); } }
function k2() { let x = 'o'; const L = 1; try { x = 'a'; L = 'b'; } catch (e) { sink(x); } }
function k3() { let x = 'o'; try { x = 'a'; k3 = k3; k4 = 'z'; } catch (e) { sink(x); } }
function k4() { let x = 'o'; try { x = 'a'; undefined = 'b'; } catch (e) { sink(x); } }
function k5() { 'use strict'; let x = 'o'; try { x = 'a'; undefined = 'b'; } catch (e) { sink(x); } }
function k6() { let x = 'o'; try { x = 'a'; NaN = 'b'; } catch (e) { sink(x); } finally { sink(x); } }
function k7() { let x = 'o'; class C { static m() { try { x = 'a'; C = 'b'; } catch (e) { sink(x); } } } C.m(); }
function k8() { let x = 'o'; (function ff() { 'use strict'; try { x = 'a'; ff = 'b'; } catch (e) { sink(x); } })(); }
function k9() { let x = 'o'; const o = Object.freeze({}); try { x = 'a'; o.q = 'b'; } catch (e) { sink(x); } }
function k10() { 'use strict'; let x = 'o'; const o = Object.freeze({}); try { x = 'a'; o.q = 'b'; } catch (e) { sink(x); } }
function k11() { let x = 'o'; try { x = 'a'; for (const i of [1]) { i = 'b'; } } catch (e) { sink(x); } }
function k12() { let x = 'o'; try { x = 'a'; for (const i of [1]) { i = 'b'; } } finally { sink(x); } }
function k13() { let x = 'o'; try { x = 'a'; q = 'b'; } catch (e) { sink(x); } var q; }
function k14() { let x = 'o'; function f() { sink(x); } try { x = 'a'; K = 'b'; } catch (e) { f(); } }
function k15() { let x = 'o'; try { x = 'a'; arguments = 'b'; } catch (e) { sink(x); } }
function k17() { let x = 'o'; try { x = 'a'; this.q = 'b'; } catch (e) { sink(x); } }
function k18() { 'use strict'; let x = 'o'; try { x = 'a'; this.q = 'b'; } catch (e) { sink(x); } }
function k19() { let x = 'o'; try { x = 'a'; x2 = 'b'; } catch (e) { sink(x); } let x2; }
function k20() { let x = 'o'; for (let i = 0; i < 2; i++) { try { x = 'a'; K = 'b'; } catch (e) { sink(x); } } }
function k21() { let x = 'o'; for (let i = 0; i < 2; i++) { try { if (i) { throw 1; } x = 'a'; } catch (e) { sink(x); } } }
function k22() { let x = 'o'; for (let i = 0; i < 2; i++) { try { if (i) { throw 1; } x = 'a'; } finally { sink(x); } } }
function k23() { let x = 'o'; for (let i = 0; i < 2; i++) { try { x = 'a'; } catch (e) { } finally { sink(x); } x = 'b'; } }
function k24() { let x = 'o'; function f() { try { throw 1; } catch (e) { sink(x); } } x = 'q'; try { x = 'a'; f(); } catch (e) {} }
function k25() { let x = 'o'; const f = () => { try { throw 1; } catch (e) { sink(x); } }; try { x = 'a'; } finally { f(); } }
function k26() { let x = 'o'; try { x = 'a'; throw 1; } catch (e) { var f = () => sink(x); f(); } }
function k27() { let x = 'o'; label: try { x = 'a'; break label; } finally { sink(x); } }
function k28() { let x = 'o'; try { x = 'a'; K = 'b'; } catch (e) { x = 'c'; } finally { sink(x); } }
for (const f of [k1, k2, k3, k4, k5, k6, k8, k9, k10, k11, k12, k13, k14, k15, k17, k18, k19, k20, k21, k22, k23, k24, k25, k26, k27, k28, k7]) { try { f(); } catch (e) {} }
