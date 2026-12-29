// `if (x[MARK])`: only what was marked is there. `const [v, set] = useState(..)`: v is of this call and of this `set`.
const MARK = Symbol('mark')
class Box { constructor (read) { this[MARK] = true; this.read = read } }
const literal = (read) => ({ [MARK]: true, read })
const plain = { read () { hit('read of what has no mark'); return 'plain' } }
const node = (x) => {
  if (x === null) return undefined
  if (x[MARK]) return { g: x }
  return { t: x }
}
const open = (x) => { const n = node(x); return n.g ? n.g.read() : 'closed' }
use('a box', open(new Box(() => 'boxed')))
use('a literal', open(literal(() => 'laid')))
use('no mark', open(plain))
const late = (x) => (x[MARK] ? x.read() : 'none')
const put = { read: () => 'put later' }
put[MARK] = true
use('put later', late(put))
use('not put', late(plain))
const asIs = Object.assign(() => 'f', { [MARK]: 1, read: () => 'on a function' })
use('a function', late(asIs))

const rows = []
let at = 0
const useState = (init) => {
  const first = () => typeof init === 'function' ? init() : init
  const i = at++
  return (rows[i] ||= [first(), (next) => {
    if (typeof next === 'function') next = next(rows[i][0])
    rows[i][0] = next
  }])
}
const again = (part) => { at = 0; part() }
const seen = { toString () { hit('text of what lies in another pair'); return 'seen' } }
const One = () => {
  const [n, setN] = useState(1)
  const [o] = useState({ run: () => 'the object' })
  const [f, setF] = useState(() => ({ run: () => 'made at first' }))
  use('n', n + 1)
  use('o', o.run())
  use('f', f.run())
  setN((was) => { use('was', was); return 7 })
  setF({ run: () => 'set later' })
}
const Two = () => { const [s, setS] = useState(seen); setS(seen); use('s', typeof s) }
const Three = (props) => { const [k, setK] = useState('k'); props.give(setK); use('k', k) }
again(One); again(One)
rows.length = 0
again(Two)
rows.length = 0
let given
again(() => Three({ give: (set) => { given = set } })); given('k')
again(() => Three({ give: () => {} }))

const make = async () => ({ run: () => 'out of a promise' })
const run = (it) => { for (const x of it) use('awaited', x.run()) }
const settle = (r) => (r instanceof Promise ? r.then((v) => run([v])) : 'at once')
settle(make())
