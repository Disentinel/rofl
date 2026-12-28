// A maker takes what another maker gave and lays its own methods over it: they lie on that one thing.
function plain(w) {
  const q = {
    items: [],
    wrap(x) { hit('plain-wrap'); return 'plain-wrap' },
    put(x) { hit('plain-put'); use('wrapped', q.wrap(x)); w(x); return 'plain-put' },
    twice(x) { return q.put(x) },
    note() { hit('plain-note'); return 'plain-note' }
  }
  return q
}
const between = (w) => plain((x) => w(x))
function ranked(w) {
  const q = between(w)
  const { put } = q
  q.wrap = () => { hit('ranked-wrap'); return 'ranked-wrap' }
  q.put = (x) => { hit('ranked-put'); use('under', put(x)); return 'ranked-put' }
  if (w.length > 5) q.note = () => 'never'
  return q
}
const p = plain((x) => { hit('p-worker') })
use('p', p.put('p'))
use('p-twice', p.twice('p'))
const r = ranked((x) => { hit('r-worker') })
use('r', r.put('r'))
use('r-twice', r.twice('r'))
use('r-note', r.note())
let either = ranked(() => {})
either = plain(() => {})
use('either', either.put('e'))
const late = plain(() => {})
late.put = () => { hit('late'); return 'late' }
use('late', late.put(1))
class Box { constructor() { this.q = ranked(() => {}); this.q.note = () => { hit('box-note'); return 'box-note' } } go() { return [this.q.put(1), this.q.note()] } }
use('box-put', new Box().go()[0])
use('box-note', new Box().go()[1])
use('handed', ((q) => q.put(2))(ranked(() => {})))
