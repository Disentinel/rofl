function q1() { const o = {}; o['1'] = 'b'; sink(o[1]); }
function q2() { const o = {}; o[1] = 'b'; sink(o['1']); }
function q3() { const o = {}; o[1.0] = 'b'; sink(o['1']); }
function q4() { const o = {}; o[true] = 'b'; sink(o.true); }
function q5() { const o = {}; o[null] = 'b'; sink(o.null); }
function q6() { const o = {}; o[undefined] = 'b'; sink(o.undefined); }
function q7() { const o = {}; o[0x1] = 'b'; sink(o[1]); }
function q8() { const o = {}; o[1e0] = 'b'; sink(o[1]); }
function q9() { const o = {}; o[`1`] = 'b'; sink(o[1]); }
function q10() { const o = {}; o[-1] = 'b'; sink(o['-1']); }
function q11() { const o = {}; o[false] = 'b'; sink(o['false']); }
function q12() { const o = {}; o[1n] = 'b'; sink(o[1]); }
function q13() { const o = {}; o[[1]] = 'b'; sink(o[1]); }
function q14() { const o = {}; o[[]] = 'b'; sink(o['']); }
function q15() { const o = {}; o[1] = 'b'; sink(o[1.0]); }
function q16() { const o = {}; o[0.5] = 'b'; sink(o['0.5']); }
function q17() { const o = {}; o[.5] = 'b'; sink(o['0.5']); }
function q18() { const o = {}; o[1_0] = 'b'; sink(o['10']); }
function q19() { const o = {}; o[1e21] = 'b'; sink(o['1e+21']); }
function q20() { const o = {}; o[0b11] = 'b'; sink(o[3]); }
function q21() { const o = {}; o[-0] = 'b'; sink(o[0]); }
function q22() { const o = {}; o[NaN] = 'b'; sink(o.NaN); }
function q23() { const o = {}; o[{}] = 'b'; sink(o['[object Object]']); }
function q24() { const o = {}; o['a' + 'b'] = 'b'; sink(o.ab); }
function q25() { const o = {}; o[`a${1}`] = 'b'; sink(o.a1); }
function q26() { const o = {}; o.k = 'b'; sink(o['k']); sink(o[`k`]); }
function q27() { const o = { 1: 'a' }; o[true] = 'b'; sink(o[1]); }
function q28() { const o = ['x']; o[1] = 'b'; sink(o['1']); }
function q29() { const o = ['x']; o['01'] = 'b'; sink(o[1]); }
function q30() { const o = {}; o[1] = 'b'; o['1'] = 'c'; sink(o[1]); }
function q31() { const o = {}; o['1'] = 'b'; o[1] = 'c'; sink(o['1']); }
function q32() { const o = {}; o[1] = 'b'; delete o['1']; sink(o[1]); }
function q33() { const o = { 1: 'a' }; delete o['1']; sink(o[1]); }
function q34() { const o = { 1: 'a' }; o[1] = 'b'; sink(o['1']); }
for (const f of [q1,q2,q3,q4,q5,q6,q7,q8,q9,q10,q11,q12,q13,q14,q15,q16,q17,q18,q19,q20,q21,q22,q23,q24,q25,q26,q27,q28,q29,q30,q31,q32,q33,q34]) { try { f(); } catch (e) {} }
