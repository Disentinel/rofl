// what a function handed on gives back is the argument beside it, of the same call
let kept
const once = (make, arg) => {
  if (!kept) return make(() => arg)
  const n = kept.i++
  const slot = (kept.h[n] ||= [undefined, undefined])
  slot[1] = arg
  return (slot[0] ||= make(() => slot[1]))
}
const lazy = (fn) => once((get) => ({ run: () => get()() }), fn)
const watch = (fn) => once((get) => { get()(); return get }, fn)
const plain = (v) => once((get) => ({ value: get() }), v)

lazy(() => hit('lazy')).run()
watch(() => hit('watched'))
use('plain', plain('a').value)
kept = { i: 0, h: [] }
lazy(() => hit('lazy in turn')).run()
watch(() => hit('watched in turn'))
use('plain in turn', plain('b').value)
