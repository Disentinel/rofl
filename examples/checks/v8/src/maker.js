// a closure made of what the maker was handed
const withLast = (f) => (...a) => f(...a);
const wrap = (f) => withLast(f);
const w1 = wrap((x) => { use('mk.1', x); }); const w2 = wrap((x) => { use('mk.2', x); }); w1('w1'); w2('w2');
const once = (f) => { let d = false; return (x) => { if (!d) { d = true; f(x); } }; };
const o1 = once((x) => { use('mk.3', x); }); const o2 = once((x) => { use('mk.4', x); }); o1('o1'); o2('o2');
const deep = (f) => once(withLast(f)); const d1 = deep((x) => { use('mk.5', x); }); const d2 = deep((x) => { use('mk.6', x); }); d1('d1'); d2('d2');
