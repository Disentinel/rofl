function l1() { const o = { k: 'a' }; for (let i = 0; i < 2; i++) { sink(o.k);
  o.k = 'b'; } }
function l2() { const o = { k: 'a' }; for (const i in [1, 2]) { sink(o.k);
  o.k = 'b'; } }
function l3() { const o = { k: 'a' }; for (const i of [1, 2]) { sink(o.k);
  o.k = 'b'; } }
function l4() { const o = { k: 'a' }; let i = 0; do { sink(o.k);
  o.k = 'b'; } while (++i < 2); }
function l5() { const o = { k: 'a' }; let i = 0; while (i++ < 2) { sink(o.k);
  o.k = 'b'; } }
function l6() { const o = { k: 'a' }; let i = 0; lab: while (i++ < 3) { for (;;) { sink(o.k);
  o.k = 'b'; continue lab; } } }
function l7() { const o = { k: 'a' }; for (let i = 0; sink(o.k), i < 2; i++) {
  o.k = 'b'; } }
function l8() { const o = { k: 'a' }; for (let i = 0; i < 2; sink(o.k), i++) {
  o.k = 'b'; } }
async function l9() { const o = { k: 'a' }; for await (const i of [1, 2]) { sink(o.k);
  o.k = 'b'; } }
function* l10() { const o = { k: 'a' }; for (const i of [1, 2]) { yield; sink(o.k);
  o.k = 'b'; } }
function l11() { const o = { k: 'a' }; [1, 2].forEach(() => { sink(o.k);
  o.k = 'b'; }); }
function l12() { const o = { k: 'a' }; const f = (n) => { if (n > 2) return; sink(o.k);
  o.k = 'b'; f(n + 1); }; f(1); }
function l13() { const o = { k: 'a' }; let i = 0; again: { sink(o.k);
  o.k = 'b'; if (i++ < 1) { continue_ = 1; } } }
function l14() { const o = { k: 'a' }; let i = 0; for (;;) { if (i++ > 1) break; sink(o.k);
  o.k = 'b'; } }
function l15() { const o = { k: 'a' }; let i = 0; for (;;) { try { if (i++ > 1) break; sink(o.k);
  o.k = 'b'; } finally { } } }
function l16() { const o = { k: 'a' }; sink(o.k);
  o.k = 'b'; sink(o.k); o.k = 'a'; }
function l17() { const o = { k: 'a' }; let i = 0; function* g() {} const it = (function* () { while (true) { yield o.k; o.k = 'b'; } })(); sink(it.next().value); sink(it.next().value); }
for (const f of [l1,l2,l3,l4,l5,l6,l7,l8,l11,l12,l13,l14,l15,l16,l17]) { try { f(); } catch (e) {} }
l9(); const it = l10(); it.next(); it.next(); it.next();
