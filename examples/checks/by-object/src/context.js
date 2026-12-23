class A { go() { return this.x; } }
class B { go() { return this.y; } }
class C { constructor(K) { this.K = K; } make() { return new this.K(); } }
export function mk(o) { const ctx = { Reply: A, Req: B }; const r = new ctx.Reply(); new ctx.Req().go(); return r; }
new C(A).make().go();
new C(B).make().go();
