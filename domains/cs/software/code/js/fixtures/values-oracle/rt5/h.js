let F = false, T = true;
function s1() { const o = { k: 'a' }; sink(F && (o.k = 'b'), o.k); }
function s2() { const o = { k: 'a' }; sink([F && (o.k = 'b'), o.k][1]); }
function s3() { const o = { k: 'a' }; sink(F ? (o.k = 'b') : o.k); }
function s4() { const o = { k: 'a' }; sink((F || o.k) && (o.k = 'b'), o.k); }
function s5() { const o = { k: 'a' }; const r = [T ?? (o.k = 'b'), o.k]; sink(r[1]); }
function s6() { const o = { k: 'a' }; const r = { x: F && (o.k = 'b'), y: o.k }; sink(r.y); }
function s7() { const o = { k: 'a' }; const r = `${F && (o.k = 'b')}${o.k}`; sink(r); }
function s8() { const o = { k: 'a' }; F && (o.k = 'b'); sink(o.k); }
function s9() { const o = { k: 'a' }; F ? (o.k = 'b') : 0; sink(o.k); }
function s10() { const o = { k: 'a' }; if (F) o.k = 'b'; sink(o.k); }
function s11() { const o = { k: 'a' }; const f = (x = (o.k = 'b'), y = o.k) => y; sink(f(1)); }
function s12() { const o = { k: 'a' }; const f = (x, y = (o.k = 'b')) => 1; f(1); sink(o.k); }
function s13() { const o = { k: 'a' }; const { p = (o.k = 'b') } = { p: 1 }; sink(o.k); }
function s14() { const o = { k: 'a' }; const [p = (o.k = 'b')] = [1]; sink(o.k); }
function s15() { const o = { k: 'a' }; sink(F?.[(o.k = 'b')], o.k); }
function s16() { const o = { k: 'a' }; const n = null; sink(n?.m(o.k = 'b'), o.k); }
function s17() { const o = { k: 'a' }; const n = null; sink(n?.m[(o.k = 'b')], o.k); }
function s18() { const o = { k: 'a' }; try { throw 1; o.k = 'b'; } catch (e) { sink(o.k); } }
function s19() { const o = { k: 'a' }; try { o.k = 'b'; throw 1; } catch (e) { sink(o.k); } }
function s20() { const o = { k: 'a' }; try { (() => { throw 1; })(); o.k = 'b'; } catch (e) {} sink(o.k); }
function s21() { const o = { k: 'a' }; try { throw 1; } catch (e) { } finally { o.k = 'b'; } sink(o.k); }
function s22() { const o = { k: 'a' }; l: try { break l; } finally { } o.k = 'b'; sink(o.k); }
function s23() { const o = { k: 'a' }; for (const q of [1]) { if (q) continue; o.k = 'b'; } sink(o.k); }
function s24() { const o = { k: 'a' }; sw: switch (1) { case 1: break sw; case 2: o.k = 'b'; } sink(o.k); }
function s25() { const o = { k: 'a' }; o.k = F ? 'b' : 'c'; sink(o.k); }
function s26() { const o = { k: 'a' }; o.k = o.k + 'x'; sink(o.k); }
function s27() { const o = { k: 'a' }; o.k = [o.k][0]; sink(o.k); }
function s28() { const o = { k: 'a' }; o.k = o.k; sink(o.k); }
function s29() { const o = { k: 'a' }; o.k = F || o.k; sink(o.k); }
function s30() { const o = { k: 'a' }; o.k = (() => o.k)(); sink(o.k); }
function s31() { const o = { k: 'a' }; const p = o.k; o.k = 'b'; sink(p); }
function s32() { const o = { k: 'a' }; o.k = o.k ?? 'z'; sink(o.k); }
function s33() { const o = { k: 'a' }; { o.k = 'b'; } sink(o.k); }
function s34() { const o = { k: 'a' }; if (T) { o.k = 'b'; } else { o.k = 'c'; } sink(o.k); }
function s35() { const o = { k: 'a' }; o.k = 'b'; if (F) { o.k = 'c'; } sink(o.k); }
for (const f of [s1,s2,s3,s4,s5,s6,s7,s8,s9,s10,s11,s12,s13,s14,s15,s16,s17,s18,s19,s20,s21,s22,s23,s24,s25,s26,s27,s28,s29,s30,s31,s32,s33,s34,s35]) { try { f(); } catch (e) {} }
