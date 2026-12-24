const kS = Symbol('s'), kH = Symbol('h');
class Sch { add() { return 1; } get() { return 2; } }
class Hooks { on() { return 1; } }
function build() {
  const it = { [kS]: new Sch(), [kH]: null, start, addHook, stop: function () { return this[kS].get(); } };
  Object.defineProperties(it, { lucky: { get() { return this[kS].get(); } }, sad: { get: function () { return this.stop(); } } });
  Object.defineProperty(it, 'one', { get() { return this[kS].add(); } });
  it[kH] = new Hooks();
  function addHook() { this[kH].on(); return this; }
  return it;
  function start() { this[kS].add(); this.addHook(); return this; }
}
const app = build();
app.sad; app.one;
const more = exports = module.exports = { app };
more.init = function init() { this.boot(); };
more.boot = function boot() { return 5; };
more.init();
more.app.start();
