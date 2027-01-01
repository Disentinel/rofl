// The setter of a pair handed on, `props.give(setK)`: what whoever calls it puts there is in this very pair, and in no other.
const stack = []
const useState = (init) => {
  const first = () => typeof init === 'function' ? init() : init
  const node = stack.at(-1)
  if (!node) return [first(), () => {}]
  const rows = (node.stash[0] ||= [])
  const i = node.n++
  return (rows[i] ||= [first(), (next) => {
    const own = rows[i]
    if (typeof next === 'function') next = next(own[0])
    if (!Object.is(next, own[0])) { own[0] = next }
  }])
}
let node
const again = (part) => { node.n = 0; stack.push(node); try { part() } finally { stack.pop() } }
const fresh = (part) => { node = { stash: [], n: 0 }; again(part); again(part) }

let given
const Three = (props) => { const [k, setK] = useState('k'); props.give(setK); use('k', k) }
const three = () => Three({ give: (set) => { given = set } })
fresh(three); given('other'); again(three)
// a pair whose setter is only called
const Alone = () => { const [a, setA] = useState('alone'); setA('alone still'); use('a', a) }
fresh(Alone)
// two pairs whose setters are handed to one function
const twice = (set, x) => set(x)
const One = () => { const [p, setP] = useState('p'); twice(setP, 'p2'); use('p', p) }
const Two = () => { const [q, setQ] = useState('q'); twice(setQ, 'q2'); use('q', q) }
fresh(One); fresh(Two)
// a hook of one's own gives the pair on
const useOwn = (init) => { const [v, setV] = useState(init); return { v, setV } }
const Three3 = () => { const o = useOwn('m'); o.setV('m2'); use('m', o.v) }
const Four = () => { const { v, setV } = useOwn('n'); setV('n2'); use('n', v) }
fresh(Three3); fresh(Four)
const useTwo = (init) => { const [v, setV] = useState(init); return [v, setV] }
const Five = () => { const [w, setW] = useTwo('w'); setW('w2'); use('w', w) }
fresh(Five)
// handed to a list and to the host
const Six = () => { const [l, setL] = useState('l'); ['l2'].forEach(setL); use('l', l) }
fresh(Six)
// a function of the old value, handed on
const call = (set) => set((was) => { use('was', was); return 'r2' })
const Seven = () => { const [r, setR] = useState('r'); call(setR); use('r', r) }
fresh(Seven)
// through props of a child, called in a handler
const Child = (props) => { props.onPick('c2') }
const Parent = () => { const [c, setC] = useState('c'); Child({ onPick: setC }); use('c', c) }
fresh(Parent)
// bound and called by call
const Eight = () => { const [b, setB] = useState('b'); setB.call(null, 'b2'); use('b', b) }
fresh(Eight)
// kept under an outer name, and in a list
let setG
const Nine = () => { const [g, _setG] = useState('g'); setG = _setG; use('g', g) }
fresh(Nine); setG('g2'); again(Nine); setG((old) => { use('old g', old); return 'g3' }); again(Nine)
const setters = []
const Ten = () => { const [h, setH] = useState('h'); setters.push(setH); use('h', h) }
fresh(Ten); setters[0]('h2'); again(Ten)
// never called by anyone the program shows
const Eleven = () => { const [z, setZ] = useState('z'); globalThis.keep?.(setZ); use('z', z) }
fresh(Eleven)
// the ways a function goes on its way
const give = (set) => () => set('a2')
const Closure = () => { const [a, setA] = useState('a'); give(setA)(); use('by a closure', a) }
fresh(Closure)
const pick = (x, set) => { const r = set(x); return r }
const Result = () => { const [b, setB] = useState('b'); pick('b2', setB); use('its result used', b) }
fresh(Result)
class Holder { constructor (set) { this.set = set } fire (x) { return this.set(x) } }
const Kept = () => { const [c, setC] = useState('c'); new Holder(setC).fire('c2'); use('by an object', c) }
fresh(Kept)
const Bound = () => { const [d, setD] = useState('d'); const go = setD.bind(null, 'd2'); go(); use('bound', d) }
fresh(Bound)
const Within = () => { const [e, setE] = useState('e'); const wrap = (x) => setE(x); [1].map(() => wrap('e2')); use('within', e) }
fresh(Within)
const Later = () => { const [f, setF] = useState('f'); Promise.resolve('f2').then(setF); use('by a promise', f) }
fresh(Later)
const Table = () => { const [g, setG] = useState('g'); const by = { one: setG, two: () => {} }; for (const k of ['one', 'two']) by[k]('g2'); use('by a table', g) }
fresh(Table)
const Or = (props) => { const [h, setH] = useState('h'); const f = props.on ?? setH; f('h2'); use('or another', h) }
fresh(() => Or({}))
const Reflected = () => { const [i, setI] = useState('i'); Reflect.apply(setI, null, ['i2']); use('by Reflect', i) }
fresh(Reflected)
const Spread = () => { const [j, setJ] = useState('j'); const args = ['j2']; const t = (s) => s(...args); t(setJ); use('from a list', j) }
fresh(Spread)
const Tested = () => { const [k, setK] = useState('k'); const t = (s) => { if (typeof s === 'function') s('k2') }; t(setK); use('past a test', k) }
fresh(Tested)
