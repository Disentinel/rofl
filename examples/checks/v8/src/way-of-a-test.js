// Two that draw run what a test handed them; a function of one test is run only from where that test comes.
class Text { constructor(f) { this.f = f } draw() { return this.f.call(null, 1) } }
const each = (xs, f) => xs.forEach((x) => f(x))
const make = (f) => new Text(f)
const asText = (node) => node.draw()
const onPage = (node) => { let n = 0; each([1], (x) => { n += x }); return node.f.call(null, n) }
const later = (f) => { const run = () => f(); return { run } }
test('text', () => { asText(make(() => { hit('of text'); use('text', 1) })) })
test('page', () => { onPage(make(() => { hit('of page'); use('page', 2) })) })
test('both', () => { const node = make((n) => { hit('of both'); use('both', n) }); asText(node); onPage(node) })
test('by a name', () => { const go = asText; go(make(() => { hit('by a name') })) })
test('kept and run later', () => { const it = later(() => asText(make(() => { hit('run later') }))); it.run() })
const group = (name, f) => { f() }
group('in a group', () => {
  const draw = (f) => onPage(make(f))
  test('by a helper of the group', () => { draw(() => { hit('by a helper') }) })
})
