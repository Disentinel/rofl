let g = 0;
function c1() { let x = 'o'; try { x = 'a'; throw 1; } catch (e) { sink(x); } }
function c2() { let x = 'o'; x = 'p'; try { x = 'a'; foo(); } catch (e) { sink(x); } }
function c3() { let x = 'o'; try { x = 'a'; } finally { sink(x); } }
function c4() { let x = 'o'; try { x = 'a'; } catch (e) { sink(x); } finally { sink(x); } }
function c5() { let x = 'o'; const f = () => { x = 'q'; }; try { x = 'a'; f(); throw 1; } catch (e) { sink(x); } }
function c6() { let x = 'o'; try { x = 'a'; x = 'b'; } catch (e) { sink(x); } }
function c7() { let x = 'o'; try { x = 'a'; y = 'b'; z = 1 + null.q; } catch (e) { sink(x); } }
function c8() { let x = 'o'; try { x = 'a'; var y = 'b'; } catch (e) { sink(x); } }
function c9() { let x = 'o'; try { x = 'a'; throw 1; } catch (e) { x = 'c'; } sink(x); }
function c10() { let x = 'o'; try { y = 'a'; x = 'b'; throw 1; } catch (e) { sink(x); } }
function c11() { let x = 'o'; try { x = 'a'; x = 'b'; } finally { sink(x); } }
function c12() { let x = 'o'; try { x = 'a'; return; } finally { sink(x); } }
function c13() { let x = 'o'; for (const i of [1, 2]) { try { x = 'a'; if (i === 2) throw 1; } catch (e) { sink(x); } x = 'z'; } }
function c14() { let x = 'o'; for (const i of [1, 2]) { try { if (i === 2) throw 1; x = 'a'; } catch (e) { sink(x); } } }
function c15() { let x = 'o'; for (const i of [1, 2]) { try { x = 'a'; } finally { sink(x); } x = 'z'; } }
function c16() { let x = 'o'; try { x = 'a'; throw 1; } catch (e) { try { throw 2; } catch (e2) { sink(x); } } }
function c17() { let x = 'o'; function f() { sink(x); } try { x = 'a'; throw 1; } catch (e) { f(); } }
function c18() { let x = 'o'; try { x = 'a'; x = 'b'; throw 1; } catch (e) { sink(x); } finally { x = 'f'; } }
function c19() { let x = 'o'; try { x = 'a'; } catch (e) { } finally { x = 'f'; } sink(x); }
function c20() { let x = 'o'; try { x = 'a'; throw 1; } catch (e) { } finally { sink(x); } }
function c21() { let x = 'o'; try { try { x = 'a'; throw 1; } finally { x = 'b'; } } catch (e) { sink(x); } }
function c22() { let x = 'o'; try { x = 'a'; x = foo(); } catch (e) { sink(x); } }
function c23() { let x = 'o'; try { x = 'a'; x = 'b' + null.q; } catch (e) { sink(x); } }
function c24() { let x = 'o'; try { x = 'a'; x = `${null.q}`; } catch (e) { sink(x); } }
function c25() { let x = 'o'; try { x = 'a'; y = null.q; } catch (e) { sink(x); } }
function c26() { let x = 'o'; try { x = 'a'; x = 'b'; ({}).q(); } catch (e) { sink(x); } }
function c27() { let x = 'o'; try { x = 'a'; x = 'b'; ({}).q = 1; undefined.q = 1; } catch (e) { sink(x); } }
function c28() { let x = 'o'; try { x = 'a'; yy = 'b'; } catch (e) { sink(x); } }
function c29() { 'use strict'; let x = 'o'; try { x = 'a'; undefinedvar = 'b'; } catch (e) { sink(x); } }
function c30() { let x = 'o'; try { x = 'a'; Object.freeze(c30).q = 1; 'use strict'; } catch (e) { sink(x); } }
function c31() { let x = 'o'; try { x = 'a'; const q = 1; q = 2; } catch (e) { sink(x); } }
function c32() { let x = 'o'; try { x = 'a'; x = 'b'; q = 2; let q; } catch (e) { sink(x); } }
function c33() { let x = 'o'; try { x = 'a'; x = 'b'; r = 'z'; let r; } catch (e) { sink(x); } }
function c34() { let x = 'o'; try { x = 'a'; r = 'z'; let r; } catch (e) { sink(x); } }
function c35() { let x = 'o'; try { x = 'a'; b = 'z'; } catch (e) { sink(x); } let b; }
function c36() { 'use strict'; let x = 'o'; try { x = 'a'; Object.defineProperty(c36, 'name', { writable: false }); c36.name = 'q'; } catch (e) { sink(x); } }
function c37() { let x = 'o'; try { x = 'a'; x = 'b'; zz; } catch (e) { sink(x); } }
for (const f of [c1, c2, c3, c4, c5, c6, c7, c8, c9, c10, c11, c12, c13, c14, c15, c16, c17, c18, c19, c20, c21, c22, c23, c24, c25, c26, c27, c28, c29, c30, c31, c32, c33, c34, c35, c36, c37]) { try { f(); } catch (e) {} }
