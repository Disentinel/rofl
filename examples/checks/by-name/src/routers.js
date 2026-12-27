// a handler handed to a router, kept there, and run where the router's match gives it back: lists in fields and in tables
class Rows {
  rows = { all: [] };
  add(m, p, h) {
    if (!this.rows[m]) this.rows[m] = [];
    this.rows[m].push([p, h]);
  }
  match(m, p) {
    const own = this.rows[m], all = this.rows.all;
    return [...own, ...all].filter(([q]) => q === p).map(([, h]) => h);
  }
}
const rows = new Rows();
rows.add('get', '/', () => 1);
for (const h of rows.match('get', '/')) h();
// the list under a name, given back whole
class Table {
  on = {};
  add(m, h) { (this.on[m] ??= []).push(h); }
  get(m) { return this.on[m]; }
}
const table = new Table();
table.add('get', () => 2);
table.get('get')[0]();
// a part of each record
class Parts {
  list = [];
  add(h) { this.list.push({ h }); }
  get() { return this.list.map(({ h }) => [h]); }
}
const parts = new Parts();
parts.add(() => 3);
parts.get()[0][0]();
// the arguments, given back as a list
const all = (...hs) => hs.filter((h) => !!h);
all(() => 4)[0]();
// made when first asked for
class Req {
  constructor(raw) { this.raw = raw; }
  path() { return this.raw; }
}
class Ctx {
  #req;
  constructor(raw) { this.raw = raw; }
  get req() { return (this.#req ??= new Req(this.raw)); }
}
new Ctx('/a').req.path();
