// an object walked by its own names: every function it holds is run
{
// every function a table handed over holds
function eIn(t) { let r; for (const k in t) { const f = t[k]; r = f(1); } return r; }
use('evIn', eIn({ one: () => { hit('evIn'); return 'in'; } }));
function eKeys(t) { let r; Object.keys(t).forEach((k) => { r = t[k](1); }); return r; }
use('evKeys', eKeys({ one: () => { hit('evKeys'); return 'keys'; } }));
function eOf(t) { let r; for (const k of Object.keys(t)) { r = t[k](1); } return r; }
use('evOf', eOf({ one: () => { hit('evOf'); return 'of'; } }));
function eVals(t) { let r; for (const f of Object.values(t)) r = f(1); return r; }
use('evVals', eVals({ one: () => { hit('evVals'); return 'vals'; } }));
function eEnts(t) { let r; for (const [k, f] of Object.entries(t)) r = f(1); return r; }
use('evEnts', eEnts({ one: () => { hit('evEnts'); return 'ents'; } }));
function eEach(t) { let r; Object.entries(t).forEach(([k, f]) => { r = f(k); }); return r; }
use('evEach', eEach({ one: () => { hit('evEach'); return 'each'; } }));
const near = { one: () => { hit('evNear'); return 'near'; } }; let nr; for (const k in near) nr = near[k](); use('evNear', nr);
function copied(t) { const out = {}; for (const k in t) out[k] = wrapOne(t[k]); return out; }
function wrapOne(f) { return () => { hit('evWrap'); return f(); }; }
use('evCopied', copied({ one: () => { hit('evCopied'); return 'copied'; }, two: () => { hit('evNo'); return 'no'; } }).one());
function keysCopied(t) { const out = {}; Object.keys(t).forEach((k) => { let g = t[k]; out[k] = wrapOne(g); }); return out; }
use('evKeysCopied', keysCopied({ one: () => { hit('evKeysCopied'); return 'kc'; } }).one());
function apart(t) { let r; for (const k in t) { if (k !== 'other') r = t[k](1); } return r; }
use('evApart', apart({ one: () => { hit('evApart'); return 'apart'; } }));
}
{
// functions kept under names each call says, then walked and wrapped
function guard(helper, change) { let w = function () { const options = arguments[arguments.length - 1]; arguments[arguments.length - 1] = change(options); return helper.apply(this, arguments); }; return w; }
function addAll(merged, helpers) { if (!helpers) return; Object.keys(helpers).forEach((name) => { let helper = helpers[name]; merged[name] = guard(helper, (o) => o); }); }
function Env(helpers) { this.helpers = helpers || {}; }
Env.prototype.register = function (name, fn) { this.helpers[name] = fn; return this; };
Env.prototype.start = function (options) { const box = {}, merged = {}; addAll(merged, this.helpers); addAll(merged, options.helpers); box.helpers = merged; return box; };
function Bench() { this.helpers = {}; }
Bench.prototype.withHelper = function (name, f) { this.helpers[name] = f; return this; };
Bench.prototype.withAll = function (fs) { var self = this; Object.keys(fs).forEach(function (n) { self.withHelper(n, fs[n]); }); return this; };
Bench.prototype.go = function (env) { const o = {}; o.helpers = this.helpers; return env.start(o); };
const env = new Env(); env.register('up', () => { hit('hbUp'); return 'up'; });
const box = new Bench().withHelper('one', () => { hit('hbOne'); return 'one'; }).withAll({ two: () => { hit('hbTwo'); return 'two'; } }).go(env);
use('hbUp', box.helpers.up({})); use('hbOne', box.helpers.one({})); use('hbTwo', box.helpers.two({}));
const kept = { a: 1 }; class Reg { constructor() { this.map = {}; } set(k, v) { this.map[k] = v; } all() { let r; for (const k in this.map) r = this.map[k](1); return r; } }
const reg = new Reg(); reg.set('x', () => { hit('hbReg'); return 'reg'; }); use('hbReg', reg.all());
}
