// How many parameters a function takes is asked in one place, and it is called in another it is handed to.
function viaApply(f, args) { return f.apply(null, args) }
function timed(f, a, b, cb) {
  if (f.length === 2) return f(a, cb)
  return f(a, b, cb)
}
function run(f) {
  if (f.length === 0) {
    const r = viaApply(f, [])
    use('of-none', r)
    return r
  } else if (f.length === 1) {
    const r = viaApply(f, ['one'])
    use('of-one', r)
    return r
  }
  const r = timed.call(null, f, 'a', 'b', () => 'cb')
  use('of-more', r)
  return r
}
use('run-0', run(() => 'zero'))
run((a) => 'single')
run((a, cb) => 'pair')
run((a, b, cb) => 'triple')
run((a, ...rest) => 'rest')
run((a, b = 1) => 'default')
run(((x, a, cb) => 'bound').bind(null, 1))
run(function () { return 'arguments' + '' })
const later = []
function keep(f) {
  if (f.length > 1) { later.push(f); return }
  later.unshift({ f })
}
keep((a, b) => 'kept-two')
keep(() => 'kept-none')
use('kept-field', later[0].f())
use('kept-list', later[1]())
function nested(f) {
  if (f.length === 1) return () => viaApply(f, [1])
  return () => viaApply(f, [1, 2])
}
use('nested-one', nested((a) => 'n-one')())
use('nested-two', nested((a, b) => 'n-two')())
const text = (s) => { if (s.length === 1) return pass(s); return pass(s + s) }
const pass = (s) => s
use('text', text('q'))
