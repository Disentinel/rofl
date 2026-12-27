// who hears an `emit`: the listeners given to that very object under that name, however the name and the listener came there
const { EventEmitter } = require('node:events');
// the name is a constant; a helper hands the name and the listener on together, to what it was handed or to a member of it
const names = { START: 'start', END: 'end' };
class Wire extends EventEmitter {
  open() { this.emit(names.START, 1); }
  shut() { this.emit('end', 2); }
}
function listen(o, name, f) { o.on(name, f); }
function listenIn(app, name, f) { app.wire.on(name, f); }
function onOpen(n) { return this.mark(n); }
const one = new Wire(), two = new Wire();
one.mark = (n) => n;
listen(one, 'start', onOpen);
listen(one, 'end', () => 3);
listen(two, 'start', () => 4);
listenIn({ wire: two }, 'end', () => 5);
one.open();
one.shut();
two.open();
two.shut();
// an object made on the prototype of another's class hears for itself, and tells the other
class Client extends EventEmitter {
  constructor() { super(); this.made = true; }
  run(q) { this.emit('query', q); }
}
class Dialect extends Client {}
function within(client) {
  const c = Object.create(client.constructor.prototype);
  c.on('query', function (q) { client.emit('query', q); });
  return c;
}
const base = new Dialect();
base.on('query', (q) => q + 1);
within(base).run(1);
base.run(2);
// a listener with its first arguments said
class Pool extends EventEmitter {
  drained(client, n) { return client.id() + n; }
  add(client) { client.on('drain', this.drained.bind(this, client)); }
}
class Conn extends EventEmitter {
  id() { return 1; }
  free() { this.emit('drain', 5); }
}
const conn = new Conn();
new Pool().add(conn);
conn.free();
// the names walked off a list
function forward(from, to, events) {
  for (const e of events) {
    from.on(e, (...a) => {
      to.emit(e, ...a);
    });
  }
}
const far = new EventEmitter(), near = new EventEmitter();
near.on('red', () => 1);
near.on('blue', () => 2);
near.on('green', () => 3);
forward(far, near, ['red', 'blue']);
far.emit('red', 1);
far.emit('blue', 1);
// each name with a listener of its own
class Target extends EventEmitter {
  addEventListener(type, handler) {
    let wrapper;
    if (type === 'open') {
      wrapper = function () { handler('open'); };
    } else if (type === 'close') {
      wrapper = function () { handler('close'); };
    }
    this.on(type, wrapper);
  }
}
const target = new Target();
target.addEventListener('open', (e) => e);
target.addEventListener('close', (e) => e);
target.emit('open');
target.emit('close');
