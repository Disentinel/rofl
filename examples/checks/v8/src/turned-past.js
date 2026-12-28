// A function handed where a value may be is called and gone: what is kept is what it gave back.
const cell = () => { let v; return { set(next) { if (typeof next === 'function') { next = next(v) } v = next; use('kept', next) }, get: () => v } }
const c = cell()
c.set(() => { hit('asked'); return 'made' })
c.set('plain')
c.set(() => () => 'a function it gave')
use('of a function given back', c.get()())
