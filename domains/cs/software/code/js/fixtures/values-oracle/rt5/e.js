const src = { k: 'a', j: 'q' };
function sp1() { const o = { ...src, k: 'b' }; sink(o.k); }
function sp2() { const o = { k: 'b', ...src }; sink(o.k); }
function sp3() { const o = { ...src, k: 'b', ...src }; sink(o.k); }
function sp4() { const o = { ...src, ['k']: 'b' }; sink(o.k); }
function sp5() { const k = 'k'; const o = { ...src, [k]: 'b' }; sink(o.k); }
function sp6() { const o = { ...src, get k() { return 'b'; } }; sink(o.k); }
function sp7() { const o = { ...src, k() {} }; sink(o.j); }
function sp8() { const o = { ...src, __proto__: { k: 'p' } }; sink(o.k); }
function sp9() { const o = { ...{ ...src }, k: 'b' }; sink(o.k); }
function sp10() { const o = { ...src, k: 'b', ...{ k: 'z' } }; sink(o.k); }
function sp11() { const o = { ...src, k: 'b' }; delete o.k; sink(o.k); }
function sp12() { const o = { ...src, k: 'b' }; o.__proto__ = { k: 'p' }; delete o.k; sink(o.k); }
function sp13() { const o = { ...src, k: 'b', ...src }; sink(o.k); }
function sp14() { const o = { ...src, k: 'b' }; sink(o.j); }
function sp15() { const s2 = { get k() { return 'g'; } }; const o = { ...s2, k: 'b' }; sink(o.k); }
function sp16() { const o = { ...src, 'k': 'b' }; sink(o.k); }
function sp17() { const o = { ...src, k: 'b' }; sink(o['k']); }
function sp18() { const o = { ...[ 'x', 'y' ], 0: 'b' }; sink(o[0]); }
function sp19() { const o = { ...'xy', 1: 'b' }; sink(o[1]); }
function sp20() { const o = { ...src, k: 'b' }; sink(o.k); sink(o.j); }
function ar1() { const o = [ ...['x', 'y'], 'b' ]; sink(o[0]); sink(o[2]); }
function ar2() { const o = [ ...['x', 'y'], 'b' ]; o[1] = 'w'; sink(o[1]); sink(o[2]); }
function ar3() { const o = [ , 'b' ]; o[1] = 'w'; sink(o[1]); }
function ar4() { const o = [ ...['x', 'y'], 'b' ]; o[2] = 'w'; sink(o[1]); }
function ar5() { const o = [ ...['x', 'y'], 'b' ]; o[1] = 'w'; sink(o[1]); }
function ar6() { const o = [ ...['x', 'y'], 'b' ]; o[0] = 'w'; sink(o[2]); sink(o[0]); }
function ar7() { const o = [ , 'b' ]; o[0] = 'w'; sink(o[1]); }
function ar8() { const o = [ ...['x', 'y'], 'b' ]; delete o[1]; sink(o[2]); sink(o[1]); }
function ar9() { const o = [ ...['x', 'y'], 'b' ]; o[2] = 'w'; sink(o[2]); }
function ar10() { const o = [ ...['x', 'y'], 'b' ]; delete o[2]; sink(o[2]); }
function ar11() { const o = ['a', 'b']; o[0] = 'w'; sink(o[1]); }
for (const f of [sp1,sp2,sp3,sp4,sp5,sp6,sp7,sp8,sp9,sp10,sp11,sp12,sp13,sp14,sp15,sp16,sp17,sp18,sp19,sp20,ar1,ar2,ar3,ar4,ar5,ar6,ar7,ar8,ar9,ar10,ar11]) { try { f(); } catch (e) {} }
