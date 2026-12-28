// a container makes what its descriptor says
class Bind { constructor(ctor, args = []) { this.ctor = ctor; this.args = args; } }
class Factory {
  make(c, ...rest) { return c instanceof Bind ? this.build(c.ctor, c.args.concat(rest)) : this.build(c, rest); }
  build(c, args) { return Reflect.construct(c, args); } }
class Plain { constructor(x, y) { this.x = x; this.y = y; } go() { return this.x(); } end() { return this.y; } }
class Other { constructor(x) { this.x = x; } go() { return this.x(); } }
const f = new Factory();
use('bx.1', f.make(Plain, () => 'b1', 1).go());
const p2 = f.make(new Bind(Plain, [() => 'b2']), 7); use('bx.2', p2.go()); use('bx.y', p2.end());
use('bx.3', f.make(new Bind(Other), () => 'b3').go());
const parts = [{ c: Plain }, { c: Other }]; for (const p of parts) use('bx.4', f.make(p.c, () => 'b4').go());
