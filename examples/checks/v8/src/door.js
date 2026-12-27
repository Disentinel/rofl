// past `typeof x === 'function' ? .. : use(x)` no function goes on
class Sel { constructor(el) { this.el = el; } parent() { return this.el.parent; } }
const deepen = (x) => ({ at: x }); const back = (o) => o.at.go();
function wrapAll(w) { const inner = typeof w === 'function' ? w('i') : w; return back(deepen(inner)); }
function wfn(x) { hit('dr.fn'); return { go() { hit('dr.made'); } }; } wfn.go = function () { hit('dr.never'); };
wrapAll(wfn); wrapAll({ go() { hit('dr.obj'); } });
const callAll = (x) => x(); const thru = (w) => callAll({ f: typeof w === 'function' ? () => { hit('dr.arrow'); w(); } : w }.f);
thru(() => { hit('dr.thru'); });
