// a branch is of the calls that take it
const isFn = (x) => typeof x === 'function';
class Pr { prod = (base, recipe, listen) => {
    if (isFn(base) && !isFn(recipe)) { const dflt = recipe; recipe = base; const self = this;
      return function curried(b = dflt, ...args) { return self.prod(b, (d) => recipe.call(this, d, ...args)); }; }
    return recipe(base); };
  both(base, recipe) { if (isFn(base)) { const dflt = recipe; const self = this; return function (s = dflt, ...args) { return self.both(s, (d) => base.call(this, d, ...args)); }; }
    return this.prod(base, recipe, (p) => { hit('ar.listen'); }); } }
const p = new Pr();
p.prod({ v: 'a1' }, (d) => { use('ar.1', d.v); }); p.prod({ v: 'a2' }, (d) => { use('ar.2', d.v); });
p.prod((d) => { use('ar.3', d.v); })({ v: 'a3' }); p.prod((d) => { use('ar.4', d.v); })({ v: 'a4' });
p.both({ v: 'a5' }, (d) => { use('ar.5', d.v); }); p.both((d) => { use('ar.6', d.v); })({ v: 'a6' });
function on(el, opts, cb) { if (typeof opts === 'function') { cb = opts; opts = {}; } return cb(el); }
on('e1', (x) => { use('ar.7', x); }); on('e2', { o: 1 }, (x) => { use('ar.8', x); });
function dispatch(kind, v) { if (kind === 'x') { return v.xx(); } if (kind === 'y') { return v.yy(); } return v.zz(); }
dispatch('x', { xx() { hit('ar.xx'); }, yy() { hit('ar.no1'); } }); dispatch('y', { yy() { hit('ar.yy'); }, xx() { hit('ar.no2'); } }); dispatch('z', { zz() { hit('ar.zz'); }, xx() { hit('ar.no3'); } });
function opt(v, cb) { if (cb) { cb(v); } else { v.plain(); } } opt({ plain() { hit('ar.no4'); } }, () => { hit('ar.cb'); }); opt({ plain() { hit('ar.plain'); } });
const isObj = (x) => typeof x === 'object';
function prodn(base, recipe) { if (base && isObj(base)) { return recipe({ v: base.v }); } else if (!base || !isObj(base)) { return recipe({ v: base }); } }
prodn({ v: 'e1' }, (d) => { use('ar.e1', d.v); }); prodn('e2', (d) => { use('ar.e2', d.v); });
function either(x, cb) { if (x === null || typeof x === 'string') { return cb(); } return x.go(); }
either('s', () => { hit('ar.e3'); }); either({ go() { hit('ar.e4'); } }, () => { hit('ar.no5'); });
// past a branch that returns, an object read by any name
const names = ['query', 'param'];
const isShape = (v) => (typeof v === 'object' || typeof v === 'function') && v !== null && '~shape' in v;
const toCheck = (at, v) => isShape(v) ? { at, shape: v['~shape'] } : { at, fn: v };
const define = (...args) => {
  if (typeof args[0] === 'function') { return (c) => args[0](c); }
  const options = args[0]; const checks = names.filter((t) => options[t]).map((t) => toCheck(t, options[t]));
  return (...args) => { const handler = args[args.length - 1]; return (c) => { for (const { shape, fn } of checks) { if (shape) { shape(c); } else { fn(c); } } handler(c); }; };
};
define({ query: (v) => { hit('ar.query'); } })(() => { hit('ar.handler'); })(1); define(() => { hit('ar.only'); })(1);
