class A { hit() { return 1; } } class A2 extends A { hit() { return 2; } } class B { hit() { return 3; } }
function early(x: any) { if (x instanceof A) { return x; }
  x.hit(); }
function inside(x: any) { if (x instanceof A) {
  x.hit(); } else {
  x.hit(); } }
function both(x: any, y: boolean) { if (x instanceof B && y) {
  x.hit(); } }
function neg(x: any) { if (!(x instanceof A)) { throw 1; }
  x.hit(); }
function other(x: any) { if (x instanceof A2) { return; }
  sink(x); }
function sink(z: any) { z.hit(); }
for (const v of [new A(), new A2(), new B()]) { early(v); inside(v); both(v, true); neg(v); other(v); }
class Box { constructor(readonly v: any) { } }
function first(p: any) { if (p.v instanceof B) {
  p.v.hit(); } }
first(new Box(new A())); first(new Box(new B()));
class Raw { constructor(readonly raw: any) { }
  all() { return (Array.isArray(this.raw) ? this.raw : [this.raw]).map((r: any) => {
    if (Array.isArray(r)) { return r[0].hit(); }
    return r.hit(); }); } }
new Raw([new A()]).all(); new Raw(new B()).all();
