let g = 0;
function or1() { const f = function () {}; const r = f || 'b'; sink(r); }
function or2() { let o = {}; const r = o || 'b'; sink(r); }
function or3() { let o = {}; o = 0; const r = o || 'b'; sink(r); }
function or4() { const o = {}; const r = o && 'b'; sink(r); }
function or5() { const r = 0 && 'b'; sink(r); }
function or6() { const r = '' ?? 'b'; sink(r); }
function or7() { const r = 'x' || 'b'; sink(r); }
function or8() { const r = [] ?? 'b'; sink(r); }
function or9() { const r = /a/ || 'b'; sink(r); }
function or10() { const r = -0 || 'b'; sink(r); }
function or11() { const r = 0n || 'b'; sink(r); }
function or12() { const r = NaN || 'b'; sink(r); }
function or13() { const r = null && 'b'; sink(r); }
function or14() { const r = void 0 ?? 'b'; sink(r); }
function or15() { const r = (0, 1) || 'b'; sink(r); }
function or16() { const c = class {}; const r = c || 'b'; sink(r); }
function or17() { const r = 'x' && 'b'; sink(r); }
function or18() { let a = [1]; a = null; const r = a ?? 'b'; sink(r); }
function or19() { let a = [1]; function z() { a = null; } z(); const r = a ?? 'b'; sink(r); }
function or20() { let a = [1]; const z = () => { a = null; }; z(); const r = a || 'b'; sink(r); }
function or21() { let a = [1]; [a] = [null]; const r = a || 'b'; sink(r); }
function or22() { let a = [1]; ({ a } = { a: 0 }); const r = a || 'b'; sink(r); }
function or23() { let a = [1]; for (a of [0]) {} const r = a || 'b'; sink(r); }
function or24() { let a = [1]; a++; const r = a || 'b'; sink(r); }
function or25() { let a = {}; a ??= null; a = a ?? 'b'; sink(a); }
function or26() { var a = {}; var a; a = 0; const r = a || 'b'; sink(r); }
function or27() { const a = {}; try { eval('a = 1'); } catch (e) {} const r = a || 'b'; sink(r); }
function or28(a = {}) { const r = a || 'b'; sink(r); }
function or29() { var a = {}; (function () { a = 0; })(); const r = a || 'b'; sink(r); }
function or30() { var a = {}; var h = () => { a = 0; }; h(); const r = a || 'b'; sink(r); }
function or31() { var a = {}; eval('var q = 1'); a = null; const r = a ?? 'b'; sink(r); }
function or32() { let a = {}; function k() { a = 0; } k(); sink(a || 'b'); }
function or33() { let a = {}; for (let i = 0; i < 2; i++) { sink(a || 'b'); a = 0; } }
function or34() { let a = {}; const k = () => sink(a || 'b'); a = 0; k(); }
function or35() { let a = {}; const fn = () => { a = 0; }; sink(a || 'b'); fn(); }
function or36() { let a = {}; const fn = () => { a = 0; }; const q = () => sink(a || 'b'); fn(); q(); }
function or37() { let a = {}; return [() => sink(a || 'b'), () => { a = 0; }]; }
function or38() { const h = or37(); h[1](); h[0](); }
function ok() { const o = { valueOf() { return 0; } }; sink(o || 'b'); }
for (const f of [or1, or2, or3, or4, or5, or6, or7, or8, or9, or10, or11, or12, or13, or14, or15, or16, or17, or18, or19, or20, or21, or22, or23, or24, or25, or26, or27, or28, or29, or30, or31, or32, or33, or34, or35, or36, or38, ok]) { try { f(); } catch (e) {} }
