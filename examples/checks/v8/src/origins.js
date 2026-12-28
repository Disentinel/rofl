// where the object a method is called on came from
{
// methods laid on a function by another function
const DEFS = { client: { get() { hit('fnGet'); return this.context.client; }, configurable: true }, plain: { value: function () { hit('fnValue'); return this.context.raw(); }, configurable: true } };
function lay(f, client) { Object.defineProperties(f, DEFS); ctx(f); f.context.client = client; f.other = function () { hit('fnOther'); return this.plain(); }; }
function ctx(f) { const c = f.context || {}; Object.assign(c, { raw() { hit('fnRaw'); return this.client.run(); } }); if (!f.context) f.context = c; }
class Client { run() { hit('fnRun'); return 'r'; } }
function make(client) { function main(t) { hit('fnMain'); return main.context.raw(); } lay(main, client); return main; }
const k = make(new Client());
use('fnCall', k(1)); use('fnPlain', k.plain()); use('fnOther', k.other()); use('fnClient', k.client.run());
}
{
// a class whose prototype is set by hand
function Base() {}
Base.prototype.code = function () { hit('spCode'); return this; };
Base.prototype.send = function () { hit('spSend'); return 's'; };
function build(R) { function Sub(x) { this.x = x; } Object.setPrototypeOf(Sub.prototype, R.prototype); Object.setPrototypeOf(Sub, R); return Sub; }
const Made = build(Base);
const holder = { Reply: Made };
const r = new holder.Reply(1);
use('spSend', r.code().send());
class Own { constructor(s) { this.Reply = s.made; } go() { const x = new this.Reply(2); return x.send(); } }
use('spField', new Own({ made: build(Base) }).go());
}
{
// a list filtered, pushed to and handed on
class Cmd { constructor(n) { this.n = n; this.commands = []; } name() { hit('liName'); return this.n; } add(c) { this.commands.push(c); return this; } extra() { return this._h ??= new Cmd('help'); } }
class Help { visible(cmd) { const v = cmd.commands.filter((c) => c.n); const h = cmd.extra(); if (h) v.push(h); if (this.sort) v.sort((a, b) => a.name().localeCompare(b.name())); return v; } }
const top = new Cmd('top').add(new Cmd('a'));
new Help().visible(top).forEach((c) => { use('liEach', c.name()); });
}
{
// the first of two that is there
const e1 = {};
function bdd(c) { c.describe = c.context = function () { hit('orDescribe'); return 'd'; }; c.it = function () { hit('orIt'); return 'i'; }; }
let cur;
function set(c) { cur = c; }
bdd(e1); set(e1);
use('orFirst', (cur.describe || cur.suite)());
use('orApply', (cur.it || cur.test).apply(null, []));
}
{
// a table by a number told in words
class P12 { v() { hit('tn12'); return 12; } } class P13 { v() { hit('tn13'); return 13; } }
function producer(ver) { const all = { 12: new P12(), 13: new P13() }; const p = all[ver]; if (!p) throw Error('no'); return p; }
class Rep { constructor(o) { let ver = '12'; if (o && o.ver) ver = o.ver.toString(); this.p = producer(ver); } go() { return this.p.v(); } }
use('tnNone', new Rep().go()); use('tnSaid', new Rep({ ver: 13 }).go());
}
{
// the keys of a Map walked
class Cl { destroy() { hit('mkDestroy'); return 'd'; } }
class Pool { constructor() { this.m = new Map(); } add(c) { this.m.set(c, 1); } end() { let r; for (const c of this.m.keys()) r = c.destroy(); return r; } each() { let r; this.m.forEach((v, c) => { r = c.destroy(); }); return r; } }
const p = new Pool(); p.add(new Cl()); use('mkEnd', p.end()); use('mkEach', p.each());
}
{
// a method named by a symbol of the language
class Boot {}
Boot.prototype[Symbol.asyncDispose] = function () { hit('wkDispose'); return 'disposed'; };
Boot.prototype.close = function () { hit('wkClose'); return 'c'; };
function B2() { if (!(this instanceof B2)) return new B2(); }
B2.prototype[Symbol.asyncDispose] = function () { hit('wkB2'); return this.close(); };
B2.prototype.close = function () { hit('wkB2Close'); return 'c2'; };
use('wkCall', new Boot()[Symbol.asyncDispose]());
use('wkB2', B2()[Symbol.asyncDispose]());
}
{
// a field of the object that holds it
class Node1 { constructor() { this.kids = []; } add(k) { k.parent = this; this.kids.push(k); return this; } path() { hit('paPath'); return this.parent ? this.parent.path() + '/' : ''; } }
const root = new Node1(), kid = new Node1(); root.add(kid);
use('paPath', kid.path());
const fns = [kid];
fns.forEach(function (fn) { fn.mount = 'x'; fn.up = root; }); use('paUp', kid.up.path());
}
{
// one object laid over the one that made it
const base = { app: undefined, get(n) { hit('ocGet'); return n; } };
const res = Object.create(base, { app: { value: { render() { hit('ocRender'); return 'r'; } } } });
use('ocApp', res.app.render()); use('ocGet', res.get('x'));
class Log { write(x) { hit('ocWrite'); return x; } log(x) { return this.write(x); } child() { const logger = this; return Object.create(logger, { write: { value: function (i) { hit('ocChild'); return logger.write(i); } } }); } }
use('ocLog', new Log().child().log('m'));
}
{
// a variable that is reassigned in a loop and closed over
function compose(self, list) { let run = self.run.bind(self); for (const one of list) run = one(run); const before = run; run = function (x) { hit('raOuter'); return before(x); }; return new Proxy(self, { get: (t, k) => k === 'run' ? run : t[k] }); }
class D { run(x) { hit('raRun'); return x; } go(x) { hit('raGo'); return this.run(x); } }
const twice = (n) => (x) => { hit('raTwice'); return n(x); };
use('raCall', compose(new D(), [twice]).run('z')); use('raGo', compose(new D(), [twice]).go('y'));
}
{
// what a queue gives back
class It { go() { hit('quGo'); return 'q'; } }
class Seg { constructor() { this.list = new Array(4); this.top = 0; } push(d) { this.list[this.top] = d; this.top = (this.top + 1) & 3; } shift() { const n = this.list[0]; if (n === undefined) return null; this.list[0] = undefined; return n; } }
class Ring { constructor() { this.head = this.tail = new Seg(); } push(d) { this.head.push(d); } shift() { const t = this.tail; const n = t.shift(); return n; } }
const rg = new Ring(); rg.push(new It()); use('quRing', rg.shift().go());
}
{
// a member whose name is a parameter of the function that lays it
class W { listeners(k) { return []; } add(t, h) { hit('dpAdd'); return h; } }
['open', 'close'].forEach((m) => { Object.defineProperty(W.prototype, `on${m}`, { get() { hit('dpGet'); return 'g'; }, set(h) { hit('dpSet'); use('dpAdd', this.add(m, h)()); } }); });
const w = new W(); w.onopen = () => { hit('dpHandler'); return 'h'; }; use('dpGet', w.onclose);
}
{
// a member under a symbol, taken by a pattern
const kRun = Symbol('run'), kNext = Symbol('next');
class Sy { constructor() { this[kRun] = () => { hit('syRun'); return 'sy'; }; this[kNext] = { [kRun]: () => { hit('syNext'); return 'next'; } }; } one() { const { [kRun]: f } = this; return f(); } two({ [kNext]: n }) { return n[kRun](); } }
use('syOne', new Sy().one()); use('syTwo', new Sy().two(new Sy()));
}
{
// a proxy over the object itself, and one whose trap says it by a return; members laid under names a loop glues
class Sender { send(x) { hit('pxSend'); return x; } go(x) { hit('pxGo'); return this.send(x); } over(f) { const send = f(this.send.bind(this)); return new Proxy(this, { get: (t, k) => k === 'send' ? send : t[k] }); } }
use('pxOver', new Sender().over((n) => (x) => { hit('pxThen'); return n(x); }).go('p'));
function shut(o) { const close = () => { hit('pxClose'); return 'shut'; }; return new Proxy(o, { get(t, k) { if (k === 'close') return close; return t[k]; } }); }
use('pxShut', shut({ close() { return 'open'; } }).close());
const api = {};
for (const w of ['read', 'write']) { Object.defineProperty(api, w + 'Now', { value: () => { hit('pxNow'); return 'now'; } }); }
use('pxGlued', api.readNow());
}
