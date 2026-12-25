// functions kept in lists, a list under each event
const on = { open: [], close: [] };
const listen = (event, f) => on[event].push(f);
const fire = (event, ...args) => on[event].forEach((f) => f(...args));
listen('open', () => 'opened');
fire('open', 1);
const later = {};
const after = (event, f) => (later[event] = later[event] || []).push(f);
const run = (event) => { for (const f of later[event]) f(); };
after('end', () => 'ended');
run('end');
class Bus {
  constructor() { this.kept = {}; }
  on(event, f) { if (!this.kept[event]) this.kept[event] = []; this.kept[event].push(f); }
  emit(event) { this.kept[event].forEach((f) => f()); }
}
const bus = new Bus();
bus.on('ready', () => 'is ready');
bus.emit('ready');
const all = (event) => { for (const f of on[event]) f(); };
all('open');
