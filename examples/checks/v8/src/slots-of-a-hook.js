// A hook keeps what it was handed at a place numbered by a counter that starts again at every render: what lies there is of this very call.
const stack = []
const changed = (was, now) => !was || was.some((x, i) => x !== now[i])
const useState = (init) => {
  const node = stack.at(-1)
  if (!node) return [init, () => {}]
  const kept = (node.stash[0] ||= [])
  const at = node.n++
  return (kept[at] ||= [init, (next) => { const own = kept[at]; own[0] = typeof next === 'function' ? next(own[0]) : next }])
}
const useCallback = (callback, deps) => {
  const node = stack.at(-1)
  if (!node) return callback
  const kept = (node.stash[1] ||= [])
  const at = node.n++
  const before = kept[at]
  if (changed(before?.[1], deps)) kept[at] = [callback, deps]
  else callback = kept[at][0]
  return callback
}
const useOwn = (make, arg) => {
  const node = stack.at(-1)
  if (!node) return make(() => arg)
  const index = node.n++
  const slot = (node.own[index] ||= [undefined, undefined])
  slot[1] = arg
  return (slot[0] ||= make(() => slot[1]))
}
const render = (part, node) => { node.n = 0; stack.push(node); try { return part() } finally { stack.pop() } }
const node = () => ({ stash: [], own: [], n: 0 })

const One = () => {
  const [a, setA] = useState('a')
  const f = useCallback(() => { hit('f of one'); return 'one' }, [])
  const g = useOwn((get) => () => get()(), () => 'own one')
  setA((was) => { use('state of one', was); return 'a' })
  return () => { use('called in one', f()); use('own of one', g()); use('a', a) }
}
const Two = () => {
  const [b, setB] = useState('b')
  const f = useCallback(() => { hit('f of two'); return 'two' }, [])
  const g = useOwn((get) => () => get()(), () => 'own two')
  setB((was) => { use('state of two', was); return 'b' })
  return () => { use('called in two', f()); use('own of two', g()); use('b', b) }
}
const n1 = node(), n2 = node()
render(One, n1)(); render(One, n1)()
render(Two, n2)(); render(Two, n2)()
