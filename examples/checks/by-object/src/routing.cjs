const kC = Symbol('c'), kL = Symbol('l');
class Log { say() { return 1; } }
function Context({ server, x = 1 }) { this.server = server; this.x = x; }
function routing() {
  return { prepare, other: () => 1 };
  function prepare({ url }) { return route.call(this, { url }); }
  function route({ url }) {
    add.call(this, { url }); return this;
    function add({ url }) { const context = new Context({ x: url, server: this }); handle(context); this.after(() => { last(context); }); }
  }
}
function handle(context) { context.server[kL].say(); const r = new Req(context); r.server[kL].say(); r.go(); }
function last(c) { c.server[kL].say(); }
function Req(context) { this[kC] = context; }
Object.defineProperties(Req.prototype, { server: { get() { return this[kC].server; } } });
Req.prototype.go = function () { return this.server[kL].say(); };
function build() {
  const router = routing();
  const it = { [kL]: new Log(), after(f) { f(); }, get: function _get(url) { return router.prepare.call(this, { url }); } };
  return it;
}
build().get('u');
const DEFS = { twice: { get() { return this.base(); } } };
for (const m of ['raw', 'fine']) DEFS[m] = { value: function (...a) { return this.context[m](...a); } };
const LIST = ['where', 'from'];
function mk(client) {
  function k() { return k.context; }
  for (let i = 0; i < LIST.length; i++) { const method = LIST[i]; k[method] = function () { const b = this.base(); return b[method](1); }; }
  Object.defineProperties(k, DEFS);
  const ctx = k.context || {};
  Object.assign(ctx, { raw() { return this.client.q(); }, fine() { return this.raw(); } });
  k.context = ctx; ctx.client = client; k.client = client; k.base = function () { return this.client.q(); };
  return k;
}
class Client { q() { return { where() { return 1; }, from() { return 2; } }; } }
const k = mk(new Client());
k.where(); k.from(); k.raw(); k.fine(); k.twice;
