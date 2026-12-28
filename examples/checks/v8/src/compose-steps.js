// A client that composes: each step wraps the go before it, and what comes out is a proxy whose `go` is the last one.
class Client {
  go(x) { hit('base'); return 'base' }
  send(x) { return this.go(x) }
  sends(xs) { return xs.map((x) => this.go(x)) }
  compose(...args) {
    const steps = Array.isArray(args[0]) ? args[0] : args
    let go = this.go.bind(this)
    for (const step of steps) {
      if (step == null) continue
      go = step(go)
    }
    const all = go
    const self = this
    go = function (x) { hit('door'); return all(x, self) }
    return new Proxy(this, { get: (target, key) => key === 'go' ? go : target[key] })
  }
}
const loud = () => (go) => (x) => { hit('loud'); use('loud-over', go(x)); return 'loud' }
const twice = () => function make(go) { return function (x) { hit('twice'); use('twice-over', go(x)); return 'twice' } }
const quiet = () => (go) => (x) => { hit('quiet'); use('quiet-over', go(x)); return 'quiet' }
const a = new Client().compose(loud())
use('one', a.go(11))
const b = new Client().compose(quiet(), twice())
use('two', b.go(22))
const list = 1 > 0 ? [loud(), quiet()] : [quiet()]
new Client().compose(list).go(33)
new Client().compose(...[twice(), loud()]).go(44)
const c = new Client().compose(twice()).compose(quiet())
use('chained', c.go(55))
use('sent', a.send(66))
use('sends', a.sends([77])[0])

// the closure reads the last value and none of the ones before
function lay(first) {
  let at = first
  at = at + '-mid'
  at = 'end'
  return () => { use('last', at) }
}
lay('early')()
