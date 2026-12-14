function v1() { let x = 'a'; x &&= 'c'; sink(x); }
function v2() { let x; x ??= 'c'; sink(x); }
function v3() { let x = 'a'; [x] = ['c']; sink(x); }
function v4() { let x = 'a'; for (x of ['c']) {} sink(x); }
function v5() { let x = 'a'; ({ y: x } = { y: 'c' }); sink(x); }
// member forms, object NOT held-only (passed on) so the new rule is off
function m1() { const o = { k: 'a' }; o.k &&= 'c'; sink(o.k); g(o); }
function m2() { const o = { k: undefined }; o.k ??= 'c'; sink(o.k); g(o); }
function m3() { const o = { k: 'a' }; [o.k] = ['c']; sink(o.k); g(o); }
function m4() { const o = { k: 'a' }; for (o.k of ['c']) {} sink(o.k); g(o); }
function m5() { const o = { k: 'a' }; ({ y: o.k } = { y: 'c' }); sink(o.k); g(o); }
function m6() { const o = { 1: 'a' }; o['1'] = 'c'; sink(o[1]); g(o); }
function m7() { const o = ['a']; o['0'] = 'c'; sink(o[0]); g(o); }
function m8() { const o = { true: 'a' }; o[true] = 'c'; sink(o.true); g(o); }
function g() {}
for (const f of [v1,v2,v3,v4,v5,m1,m2,m3,m4,m5,m6,m7,m8]) f();
