let g = 0;
function u1() { let x; if (g === 0) { x = 'a'; } sink(x); }
function u2() { let x; for (const k of [1]) { x = 'a'; } sink(x); }
function u3() { let x; for (const k of []) { x = 'a'; } sink(x); }
function u4() { let x; [x] = [undefined]; sink(x); }
function u5() { let x; ({ x } = {}); sink(x); }
function u6() { let x; x += 1; sink(x); }
function u7() { let x; x ??= 'a'; sink(x); }
function u8() { let x; x ||= 'a'; sink(x); }
function u9() { let x; x &&= 'a'; sink(x); }
function u10() { let x; x++; sink(x); }
function u11([a = 'd'] = []) { sink(a); }
function u12({ a = 'd' } = {}) { sink(a); }
function u13(a = 'd') { sink(a); }
function u14(a = 'd') { a = undefined; sink(a); }
function u15(a = 'd') { var a; sink(a); }
function u16(a = 'd') { sink(arguments[0]); }
function u17(a = 'd') { arguments[0] = undefined; sink(a); }
function u18(a) { arguments[0] = 'q'; sink(a); }
function u19(a) { a = 'z'; sink(arguments[0]); }
function u20() { let { a = 'd' } = { a: undefined }; sink(a); }
function u21() { let { a = 'd' } = { a: null }; sink(a); }
function u22() { let [a = 'd'] = [null]; sink(a); }
function u23() { let a; ({ a = 'd' } = {}); sink(a); }
function u24() { let a; ({ a = 'd' } = { a: null }); sink(a); }
function u25() { var a = 'q'; [a = 'd'] = [undefined]; sink(a); }
function u26() { let a; try { [a] = 0; } catch (e) {} sink(a); }
function u27() { let a; try { [a] = (function* () { yield 'k'; })(); } catch (e) {} sink(a); }
function u28() { let a; with ({ a: 1 }) { a = 'b'; } sink(a); }
function u29() { let a; ({ get x() { a = 'g'; return 1; } }).x; sink(a); }
function u30() { let a; ({ a } = { get a() { throw 1; } }); sink(a); }
function u31() { let a = 'o'; try { ({ a } = { get a() { throw 1; } }); } catch (e) {} sink(a); }
function u32() { let a = 'o'; { try { [a] = { [Symbol.iterator]() { throw 1; } }; } catch (e) {} } sink(a); }
function u33() { let a = 'o'; for (let i = 0; i < 1; i++) { try { a += { toString() { throw 1; } }; } catch (e) {} } sink(a); }
function u34() { let a = 'o'; try { a++; a = a.x.y; } catch (e) {} sink(a); }
function u35(a = 'd', b = a) { sink(b); }
function u36(a, b = (a = undefined, 1)) { sink(a); }
function u37(a = 'd') { sink(a); a = undefined; }
function u38(a = (() => { throw 1; })()) { sink(a); }
function u39({ a = 'd' }) { sink(a); }
function u40(...r) { sink(r[0]); }
function u41(a = 'd') { return () => { sink(a); }; }
function u42() { let x; const f = () => { x = 'a'; }; sink(x); f(); }
function u43() { let x; sink(x); const f = () => { x = 'a'; }; }
function u44() { let x; const f = function () { x = 'a'; }; f(); sink(x); }
function u45() { let x; const o = { m() { x = 'a'; } }; sink(x); o.m(); }
function u46() { let x; sink(x); class A { static { x = 'a'; } } }
function u47() { let x; class A { static m = (x = 'a'); } sink(x); }
for (const f of [u1, u2, u3, u4, u5, u6, u7, u8, u9, u10, u11, u12, u13, u14, u15, u16, u17, u18, u19, u20, u21, u22, u23, u24, u25, u26, u27, u28, u29, u30, u31, u32, u33, u34, u35, u36, u37, u38, u39, u40, u41, u42, u43, u44, u45, u46, u47]) { for (const args of [[], [undefined], [null], ['x'], [{}]]) { try { const r = f(...args); if (typeof r === 'function') r(); } catch (e) {} } }
