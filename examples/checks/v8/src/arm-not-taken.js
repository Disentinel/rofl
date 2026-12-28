// A test that hands no server and no timeout enters no arm that wants one: neither the function written behind `if (server)`,
// nor the one behind `if (this.opts.timeout === 0) .. else`. A field `server || this` is the object itself where nothing was handed.
function Boot(server, opts) {
  opts = opts || {}
  opts.timeout = Number(opts.timeout) || 0
  if (!new.target) return new Boot(server, opts)
  this.opts = opts
  this.server = server || this
  if (server) this.lay()
}
Boot.prototype.lay = function () {
  this.server.use = function (f) { hit('laid use'); return f() }
}
Boot.prototype.use = function (f) { hit('own use'); return f() }
Boot.prototype.load = function (plugin) { return plugin(this.server) }
Boot.prototype.run = function (f) {
  if (this.opts.timeout === 0) return f('plain')
  else return timed(f)
}
function timed(f) { return f('timed') }

test('nothing handed', () => {
  const app = Boot()
  app.load((s) => s.use(() => use('through itself', 'itself')))
  app.run((how) => use('no timeout', how))
})
test('a server', () => {
  const app = Boot({})
  app.load((s) => s.use(() => use('through the server', 'server')))
})
test('a timeout', () => {
  const app = Boot(null, { timeout: 5 })
  app.run((how) => use('a timeout', how))
})
test('nothing under timeout', () => {
  const app = Boot(null, { other: 5 })
  app.run((how) => use('another option', how))
})

// the field alone, in no test
class Node { constructor(root) { this.root = root || this } name() { hit('name of a node'); return 'node' } }
use('its own root', new Node().root.name())
use('the root of another', new Node(new Node()).root.name())

// what keeps the arm open: the option in a variable, written later, handed by a function that is given the maker; a function of the arm named elsewhere
test('an option in a variable', () => {
  const how = { timeout: 7 }
  const app = Boot(null, how)
  app.run((x) => use('in a variable', x))
})
function Lent(opts) {
  opts.pause = opts.pause || 0
  this.o = opts
}
Lent.prototype.go = function (f) { if (this.o.pause === 0) f('at once'); else f('after a pause') }
test('given to another', () => {
  const by = (Make) => new Make({ pause: 7 })
  const l = by(Lent)
  new Lent({})
  l.go((x) => use('given to another', x))
})
function Late(at) { if (at) this.open(() => use('in the arm', 'arm')) }
Late.prototype.open = function (f) { this.go = f; this.go() }
test('the arm is named elsewhere', () => {
  const l = new Late()
  l.open(() => hit('named elsewhere'))
})
function Slow(opts) {
  opts = opts || {}
  opts.gap = opts.gap || 0
  this.o = opts
}
Slow.prototype.go = function (f) { if (this.o.gap === 0) f('at once'); else f('after a gap') }
test('written later', () => {
  const s = new Slow()
  s.o.gap = 3
  s.go((x) => use('written later', x))
})
