// an object made for one call is handed what that call hands, or the default of the parameter
class It { constructor(a, b) { this.a = a; this.b = b; } go() { return this.a() + this.b(); } }
class Tree { constructor(it) { this.it = it; } run() { return this.it.go(); } static of(a = () => { hit('df.a'); return 1; }, b = () => { hit('df.b'); return 2; }) { return new Tree(new It(a, b)); } }
Tree.of().run();
Tree.of(() => { hit('df.c'); return 3; }).run();
class Keyed { constructor(vs, key) { this.key = key; for (const v of vs) this.add(v); } add(v) { use('df.k', this.key(v)); } }
class Hist { constructor(h, key = (t) => { hit('df.h'); return t; }) { this.set = new Keyed(h, key); } add(v) { this.set.add(v); } }
new Hist([1]).add(2);
class Lone { constructor(h, key = (t) => { hit('df.l'); return t; }) { this.set = new Keyed(h, key); } add(v) { this.set.add(v); } }
globalThis['mk' + 'L'] = (h) => { const l = new Lone(h); l.add(3); return l; }; globalThis['mk' + 'L']([4]);
class Paths { constructor(at) { this.at = at; } of(k) { return this.at(k); } }
class Data { constructor(at) { this.p = new Paths(at ?? ((k) => { hit('df.q'); return k; })); } get(k) { return this.p.of(k); } }
new Data().get('x'); new Data((k) => { hit('df.r'); return k; }).get('y');
use('df.w', 'w');
// a method written over right after new
class Im { constructor() { this.q = 1; } prod(x) { hit('im.cls'); use('im.x', x); return x; } }
const mk2 = () => { const im = new Im(); const { prod } = im; im.prod = (x) => { hit('im.over'); return prod('in-' + 1); }; return im; };
const { prod } = mk2(); prod('p1'); new Im().prod('p2');
