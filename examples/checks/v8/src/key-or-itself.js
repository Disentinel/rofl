// `tag[ON_PAGE] || tag`: a function that holds something under the key is never run by the second arm
const ON_PAGE = Symbol('page')
const wait = () => { hit('wait as text'); return 1 }
wait[ON_PAGE] = () => { hit('wait on a page'); return 2 }
const own = () => { hit('own'); return 3 }
const made = (f) => { const g = () => { hit('made as text'); return f() }; g[ON_PAGE] = f; return g }
const draw = (node) => { const f = node.tag[ON_PAGE] || node.tag; return f.call(null) }
use('waits', draw({ tag: wait }))
use('its own', draw({ tag: own }))
use('made', draw({ tag: made(() => { hit('inner'); return 4 }) }))
const late = () => { hit('late as text'); return 5 }
if (globalThis.never) late[ON_PAGE] = () => 6
use('late', draw({ tag: late }))

// a number or a string has no method of the program
class Node { constructor() { this.n = 1 } toString() { hit('node as text'); return 'node' } }
const text = (x) => { if (typeof x === 'string' || typeof x === 'number') { return x.toString() + '!' } return 'node' }
const size = (v) => (typeof v === 'number' ? `${v}px` : 'none')
use('a node', text(new Node()))
use('px', size(new Node()))
size(1)
