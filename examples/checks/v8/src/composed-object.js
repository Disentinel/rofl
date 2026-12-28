class Base {
  go() { throw new Error('none') }
  close() { throw new Error('none') }
  send(x) { return this.go(x) }
  compose(...steps) {
    let go = this.go.bind(this)
    for (const step of steps) { if (step == null) continue; go = step(go) }
    const all = go
    go = function (x) { return all(x) }
    return new Proxy(this, { get: (target, key) => key === 'go' ? go : target[key] })
  }
}
class Near extends Base {
  go(x) { hit('near-go'); return 'near' }
  close() { hit('near-close'); return 'nc' }
}
class Far extends Base {
  go(x) { hit('far-go'); return 'far' }
  close() { hit('far-close'); return 'fc' }
}
const loud = () => (go) => (x) => { hit('loud'); use('loud-over', go(x)); return 'loud' }
const calm = () => (go) => (x) => { hit('calm'); use('calm-over', go(x)); return 'calm' }
const near = new Near().compose(loud())
use('near', near.go(1))
use('nearClose', near.close())
const far = new Far().compose(calm()).compose(null)
use('far', far.go(2))
use('farClose', far.close())
use('farSend', far.send(3))
const box = { it: new Near().compose(calm(), loud()) }
use('kept', box.it.close())
const give = (c) => c.close()
use('given', give(new Far().compose(loud())))
const mk = () => new Near().compose()
use('made', mk().close())
