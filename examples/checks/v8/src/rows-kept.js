// A ROW KEPT IN A LIST OF AN OBJECT IS THAT OBJECT'S: what is run out of `app.routes` was handed to `app` and to no other app.

class App {
  routes = []
  constructor() {
    for (const m of ['get', 'post']) this[m] = (path, ...handlers) => { handlers.forEach((h) => { this.#add(path, h) }); return this }
    this.use = (...handlers) => { for (const h of handlers) this.#add('*', h); return this }
  }
  base = (path) => { const sub = this.clone(); sub.at = path; return sub }
  named = (name) => { this.name = name; return this }
  clone() { const c = new App(); c.routes = this.routes; return c }
  #add(path, handler) { const r = { path, handler }; this.routes.push(r) }
  mount(app) { const sub = this.clone(); app.routes.map((r) => { const run = () => r.handler(); sub.#add('/m', run); run() }); return this }
}

const a = new App()
const b = new App().named('b')
const c = new App()
a.get('/', function rkA() { hit('rk.a') })
b.get('/',
  function rkB() { hit('rk.b') },
  function rkBB() { hit('rk.bb') })
b.use(function rkU() { hit('rk.u') })
c.get('/', function rkNever() { hit('rk.never') })
new App().mount(a)
new App().mount(b)

// the last of what came is run by itself, the rest is handed on
const seq = (...fs) => { for (const f of fs) f() }
const all = (...args) => { seq(...args.slice(0, -1), function rkEnd() { hit('rk.end') }) }
all(function rkFirst() { hit('rk.first') }, function rkLast() { hit('rk.last') })

// a row whose part is written on later, by who took it out
class Agent {
  queue = []
  ask(options) { const entry = { options }; this.queue.push(entry); this.go() }
  go() { const entry = this.queue.shift(); entry.options.cancel = function rkCancel() { hit('rk.cancel') } }
}
const options = {}
new Agent().ask(options)
options.cancel()

// a part that is made later and laid on the row in place of what was handed
class Car {
  items = []
  add(part, make) { const item = { part, make }; this.items.push(item); this.show() }
  show() { const item = this.items[0]; if (!item.part) item.part = item.make() }
  accept() { this.items[0]?.part?.accept() }
}
const car = new Car()
car.add(undefined, function rkMake() { return { accept: function rkAccept() { hit('rk.accept') } } })
car.accept()
