// The same library in many tests: what one test makes is met by that test alone, but for what it leaves behind.
const make = (server) => ({ server, use(f) { f(this.server) } })
test('one', () => { make({ after() { hit('one-after') } }).use((s) => { use('one', s.after) ; s.after() }) })
test('two', () => { make({ after() { hit('two-after') } }).use((s) => { use('two', s.after) ; s.after() }) })

// left in a name around, on an object around, in a list around, and by a function that keeps it
let left
const shelf = {}
const row = []
const kept = []
const keep = (f) => { kept.push(f) }
test('leaves a name', () => { left = () => { hit('left') } })
test('takes the name', () => { left() })
test('leaves a member', () => { shelf.run = () => { hit('shelf') } })
test('takes the member', () => { shelf.run() })
test('leaves in a list', () => { row.push(() => { hit('row') }) })
test('takes from the list', () => { row[0]() })
test('hands it over', () => { const f = () => { hit('kept') }; keep(f) })
test('takes what was handed', () => { kept.forEach((f) => f()) })
