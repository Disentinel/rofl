// classes that a call makes, as zod makes its schemas: a maker runs an initialiser over the new object and lays a table of members on its prototype
function make(name, initializer, proto) {
  function init(inst, def) {
    if (!inst._in) Object.defineProperty(inst, '_in', { value: { def, constr: Made } });
    initializer(inst, def);
    if (proto) members(Object.getPrototypeOf(inst), proto);
  }
  function Made(def) {
    const inst = this;
    init(inst, def);
    const inner = inst._in;
    inner.run ??= inner.parse;
    return inst;
  }
  Object.defineProperty(Made, 'init', { value: init });
  return Made;
}
function members(proto, table) {
  for (const key in table) Object.defineProperty(proto, key, { configurable: true, value: table[key] });
}
const Type = make('Type', (inst, def) => { inst.def = def; }, {
  clone() { hit('clone'); return new this._in.constr(this.def); },
  read(x) { hit('read'); return this._in.run(x); },
});
const Text = make('Text', (inst, def) => {
  Type.init(inst, def);
  inst._in.parse = (x) => { hit('textParse'); return 'text'; };
}, { short() { hit('short'); return 's'; } });
const Count = make('Count', (inst, def) => {
  Type.init(inst, def);
  inst._in.parse = (x) => { hit('countParse'); return 7; };
});
const Maybe = make('Maybe', (inst, def) => {
  Type.init(inst, def);
  inst._in.parse = (x) => { hit('maybeParse'); return def.inner._in.run(x); };
});
const Short = make('Short', (inst, def) => {
  Text.init(inst, def);
  inst.tail = () => { hit('tail'); return 't'; };
});
const text = new Text({ kind: 'text' });
use('mdText', text._in.parse('a')); use('mdShort', text.short());
use('mdCount', new Count({ kind: 'count' })._in.run('a'));
use('mdMaybe', new Maybe({ inner: new Text({}) })._in.run('a'));
const heir = new Short({});
use('mdHeir', heir._in.parse('a')); use('mdHeirShort', heir.short()); use('mdHeirTail', heir.tail());
use('mdClone', text.clone().short()); use('mdRead', new Count({}).read('a'));
