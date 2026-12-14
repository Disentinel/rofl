function r1() { const o = { 1: 'a' }; o['01'] = 'b'; sink(o[1]); sink(o['01']); }
function r2() { const o = { 0: 'a' }; o['-0'] = 'b'; sink(o[0]); sink(o[-0]); }
function r3() { const o = { 1: 'a' }; o['1.0'] = 'b'; sink(o[1]); }
function r4() { const o = { 1: 'a' }; o[' 1'] = 'b'; sink(o[1]); }
function r5() { const o = { 1: 'a' }; o['1e0'] = 'b'; sink(o[1]); }
function r6() { const o = { '-1': 'a' }; o[-1] = 'b'; sink(o['-1']); }
function r7() { const o = { 10: 'a' }; o['10'] = 'b'; sink(o[10]); sink(o[1_0]); }
function r8() { const o = { true: 'a' }; o[true] = 'b'; sink(o.true); }
function r9() { const o = { null: 'a' }; o[null] = 'b'; sink(o['null']); }
function r10() { const o = ['a', 'b']; o['1'] = 'c'; sink(o[1]); sink(o.length); }
function r11() { const o = ['a', 'b']; o['01'] = 'c'; sink(o[1]); }
function r12() { const o = { 1: 'a' }; delete o['1']; sink(o[1]); }
function r13() { const o = { 1: 'a' }; o[1n] = 'b'; sink(o['1']); }
function r14() { const o = { 123456789012: 'a' }; o['123456789012'] = 'b'; sink(o[123456789012]); }
function r15() { const k = '2'; const o = { 2: 'a' }; o[k] = 'b'; sink(o[2]); }
function r16() { const o = { 1: 'a' }; o[0.1 + 0.9] = 'b'; sink(o[1]); }
function r17() { const o = { undefined: 'a' }; o[undefined] = 'b'; sink(o.undefined); }
function r18() { const o = { 1: 'a' }; if (Math.random() > 2) o['1'] = 'b'; sink(o[1]); }
for (const f of [r1,r2,r3,r4,r5,r6,r7,r8,r9,r10,r11,r12,r13,r14,r15,r16,r17,r18]) { try { f(); } catch (e) {} }
