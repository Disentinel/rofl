class Cell {
  constructor(v) { this._v = v; }
  get() { return this._v; }
  map(fn) { return new Derived(() => fn(this.get())); }
}
class Derived extends Cell {
  constructor(c) { super(undefined); this._c = c; }
  get() { return this._c(); }
}
const a = new Cell({ go() { return 'A'; } });
const b = new Cell({ go() { return 'B'; } });
a.map(x =>
  x.go()).get();
b.map(y =>
  y.go()).get();
const token = { onCancel: subscribe };
function subscribe(f) { return f(); }
token.onCancel(() => a);
