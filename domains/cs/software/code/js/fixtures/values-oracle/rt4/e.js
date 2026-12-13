function* gen() { yield 'k'; }
function v1() { let a = 'o'; [a] = gen(); sink(a); }
function v2() { let a = 'o'; [a] = 'str'; sink(a); }
function v3() { let a = 'o'; [a] = new Set(['s']); sink(a); }
function v4() { let a = 'o'; ({ a } = { get a() { return 'g'; } }); sink(a); }
function v5() { let a = 'o'; ({ a } = Object.create({ a: 'p' })); sink(a); }
function v6() { let a = 'o'; [a] = [, 'x']; sink(a); }
function v7() { let a = 'o'; [, a] = ['x', 'y']; sink(a); }
function v8() { let a = 'o'; [...a] = 'q'; sink(a[0]); }
function v9() { let a = 'o'; ({ ...a } = { z: 'q' }); sink(a.z); }
function v10() { let a = 'o'; ({ a } = new Proxy({}, { get: () => 'px' })); sink(a); }
function v11() { let a = 'o'; ({ a } = 'abc'); sink(a); }
function v12() { let a = 'o'; ({ length: a } = 'abc'); sink(a); }
function v13() { let a = 'o'; [a] = arguments; sink(a); }
function v14() { let a = 'o'; ({ 0: a } = ['i']); sink(a); }
function v15() { let a = 'o'; ({ ['k' + 1]: a } = { k1: 'c' }); sink(a); }
function v16() { let a = 'o'; ({ a = 'dflt' } = { a: undefined }); sink(a); }
function v17() { let a = 'o'; [a = 'dflt'] = []; sink(a); }
function v18() { let a = 'o'; let b = (a = 'p'); sink(a); sink(b); }
function v19() { let a = 'o'; a = a === 'o' ? 'p' : 'q'; sink(a); }
function v20() { let a = 'o'; a += 'z'; sink(a); }
function v21() { let a = 'o'; a ||= 'z'; sink(a); }
function v22() { let a = 'o'; a &&= 'z'; sink(a); }
function v23() { let a = null; a ??= 'z'; sink(a); }
function v24() { let a = 'o'; a ??= 'z'; sink(a); }
function v25() { let a = 0; a ||= 'z'; sink(a); }
function v26() { let a = 'o'; a++; sink(a); }
function v27() { let a = 'o'; const b = a++; sink(b); }
function v28() { let a = 5; a **= 2; sink(a); }
function v29() { let a = 'o'; a = (a, 'z'); sink(a); }
function v30() { let a = 'o'; [a] = [a + 'x']; sink(a); }
function v31() { let a = 'o'; for (a in { k: 1 }) {} sink(a); }
function v32() { let a = 'o'; for (a of 'ab') {} sink(a); }
function v33() { let a = 'o'; for (a of []) {} sink(a); }
function v34() { let a = 'o'; for (a of [1]) { break; } sink(a); }
function v35() { let a = 'o'; for (var i = (a = 'p'); false;) {} sink(a); }
function v36() { let a = 'o'; while ((a = 'w'), false) {} sink(a); }
function v37() { let a = 'o'; while (a === 'o') { a = 'x'; } sink(a); }
function v38() { let a = 'o'; do { a = 'd'; } while (false); sink(a); }
function v39() { let a = 'o'; if (a = 'c') {} sink(a); }
function v40() { let a = 'o'; (a = 'c') || (a = 'z'); sink(a); }
function v41() { let a = 'o'; false && (a = 'c'); sink(a); }
function v42() { let a = 'o'; true ? (a = 'c') : 0; sink(a); }
function v43() { let a = 'o'; const f = (b = (a = 'df')) => b; f(1); sink(a); }
function v44() { let a = 'o'; const f = (b = (a = 'df')) => b; sink(a); f(); }
function v45() { let a = 'o'; function f(b = (a = 'df')) {} f(1); sink(a); }
function v46() { let a = 'o'; [1].map(() => { a = 'm'; }); sink(a); }
function v47() { let a = 'o'; [].map(() => { a = 'm'; }); sink(a); }
function v48() { let a = 'o'; const t = { get q() { a = 'gq'; return 1; } }; t.q; sink(a); }
function v49() { let a = 'o'; `${(a = 'tl')}`; sink(a); }
function v50() { let a = 'o'; new (class { constructor() { a = 'ct'; } })(); sink(a); }
function v51() { let a = 'o'; ({ [(a = 'ck')]: 1 }); sink(a); }
function v52() { let a = 'o'; a = { toString() { return 'ts'; } } + ''; sink(a); }
function v53() { let a = 'o'; function g() { a = 'g'; } g(); g(); sink(a); }
function v54() { let a = 'o'; async function g() { a = 'g'; } g(); sink(a); }
function v55() { let a = 'o'; function* g() { a = 'g'; } g(); sink(a); }
function v56() { let a = 'o'; function g() { 'use strict'; a = 'g'; } g(); sink(a); }
function v57() { let a = 'o'; const g = function () { a = 'g'; }; g(); sink(a); }
function v58() { let a = 'o'; function g() { a = 'g'; } g.call(null); sink(a); }
function v59() { let a = 'o'; new (function () { a = 'g'; })(); sink(a); }
function v60() { let a = 'o'; (() => { a = 'ar'; })(); sink(a); }
function v61() { let a = 'o'; (function () { try { a = 'tt'; } catch (e) {} })(); sink(a); }
function v62() { let a = 'o'; (function g() { if (a === 'o') { a = 'rec'; } else { a = 'z'; } })(); sink(a); }
for (const f of [v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62]) { try { f(); } catch (e) {} }
