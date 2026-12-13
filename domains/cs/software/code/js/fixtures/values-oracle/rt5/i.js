function n1() { const o = ['a']; o[3] = 'x'; sink(o.length); }
function n2() { const o = ['a', 'b']; o.length = 5; sink(o.length); }
function n3() { const o = ['a', 'b']; delete o.length; sink(o.length); }
function n4() { const o = ['a', 'b']; o.length = 1; sink(o.length); sink(o[1]); }
function n5() { const o = ['a', 'b']; sink(o.length); o[5] = 'c'; }
function n6() { const o = { length: 2 }; o.length = 7; sink(o.length); }
function n7() { const o = ['a', 'b']; o.length = 0; o[0] = 'z'; sink(o[0]); sink(o[1]); }
function n8() { const o = ['a', 'b']; o.length = 0; sink(o.length); }
function n9() { const o = ['a', 'b']; o[1] = 'c'; sink(o.length); }
function n10() { const o = ['a', 'b']; o[10] = 'c'; o.length = 2; sink(o.length); sink(o[10]); }
function p1() { const o = { k: 'a' }; delete o.k; o.__proto__ = { k: 'p' }; sink(o.k); }
function p2() { const o = {}; o.__proto__ = { k: 'p' }; sink(o.k); }
function p3() { const o = { k: 'a' }; o['__proto__'] = { k: 'p' }; delete o.k; sink(o.k); }
function p4() { const o = { k: 'a' }; o.k = 'b'; o.__proto__ = { q: 'p' }; sink(o.q); }
function p5() { const o = []; o.__proto__ = { k: 'p' }; o.k = 'b'; delete o.k; sink(o.k); }
function p6() { const o = { k: 'a' }; o.k = 'b'; sink(o.k); sink(o.constructor === Object ? 'ctor' : 'no'); }
function p7() { const o = { k: 'a' }; sink(o.hasOwnProperty); }
function p8() { const o = { toString: 'a' }; o.toString = 'b'; sink(o.toString); }
function p9() { const o = {}; o.valueOf = 'b'; sink(o.valueOf); }
function p10() { const o = {}; sink(o.constructor.name); }
function p11() { const o = { k: 'a' }; delete o.k; sink(o.k); sink(o.toString === undefined); }
function p12() { const o = [ 'a' ]; sink(o.length); sink(o.join === undefined); }
function p13() { const o = { k: 'a' }; Object.prototype.zz = 'P'; delete o.zz; sink(o.zz); delete Object.prototype.zz; }
function p14() { const o = {}; Object.prototype.zz = 'P'; o.zz = 'b'; delete o.zz; sink(o.zz); delete Object.prototype.zz; }
function p15() { Object.prototype.zy = 'P'; const o = {}; sink(o.zy); delete Object.prototype.zy; }
function p16() { Object.prototype.zx = 'P'; const o = {}; o.zx = 'b'; sink(o.zx); delete o.zx; sink(o.zx); delete Object.prototype.zx; }
for (const f of [n1,n2,n3,n4,n5,n6,n7,n8,n9,n10,p1,p2,p3,p4,p5,p6,p7,p8,p9,p10,p11,p12,p13,p14,p15,p16]) { try { f(); } catch (e) {} }
