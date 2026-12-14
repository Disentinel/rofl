const Z = { k: 'z' };
function r1() { let o = { k: 'a' }; ({ o } = { o: Z }); o.k; sink(o.k); }
function r2() { let o = { k: 'a' }; [o] = [Z]; sink(o.k); }
function r3() { let o = { k: 'a' }; for (o of [Z]) {} sink(o.k); }
function r4() { let o = { k: 'a' }; ({ x: o } = { x: Z }); sink(o.k); }
function r5() { let o = { k: 'a' }; ({ ...o } = { k: 'z' }); sink(o.k); }
function r6() { let o = { k: 'a' }; o ??= Z; sink(o.k); }
function r7() { let o = { k: 'a' }; const f = () => { o = Z; }; f(); sink(o.k); }
function r8() { let o = { k: 'a' }; eval('o = Z'); sink(o.k); }
function r9() { let o = { k: 'a' }; with ({}) { o = Z; } sink(o.k); }
function r10() { let o = { k: 'a' }; [...o] = []; sink(o.k); }
function r11() { let o = { k: 'a' }; ({ o = Z } = {}); sink(o.k); }
function r12() { let o = { k: 'a' }; for (o in { zz: 1 }) {} sink(o.k); }
function r13() { let o = { k: 'a' }; [o = Z] = []; sink(o.k); }
function r14(c) { let o = { k: 'a' }; o.k = 'b'; o = c ? o : Z; sink(o.k); }
function r15() { let o = { k: 'a' }; ({ a: { b: o } } = { a: { b: Z } }); sink(o.k); }
function r16() { var o = { k: 'a' }; function o2() { o = Z; } o2(); sink(o.k); }
function r17() { let o = { k: 'a' }; o.k = 'b'; [o] = [Z]; sink(o.k); }
function r18() { let o = { k: 'a' }; o.k = 'b'; eval('o = Z'); sink(o.k); }
function r19() { let o = { k: 'a' }; o.k = 'b'; ({ o } = { o: Z }); sink(o.k); }
function r20() { let o = { k: 'a' }; sink(o.k); o.k = 'b'; ({ o } = { o: Z }); }
function r21() { let o = { k: 'a' }; o.k = 'b'; for (o of [Z]) {} sink(o.k); }
function r22() { let o = [ 'a' ]; o[0] = 'b'; [o] = [['z']]; sink(o[0]); }
function r23() { let o = { k: 'a' }; o.k = 'b'; o = { k: 'c' }; sink(o.k); }
function r24() { let o = { k: 'a' }; o.k = 'b'; ({ o } = { o: { k: 'z' } }); sink(o.k); }
for (const f of [r1,r2,r3,r4,r5,r6,r7,r8,r9,r10,r11,r12,r13,r14,r15,r16,r17,r18,r19,r20,r21,r22,r23,r24]) { try { f(); } catch (e) {} }
