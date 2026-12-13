const fs = require('fs')

function isValid (v) { return !v.includes('\n') }

// undici's responseLocationURL: a string, checked, THEN made a URL
function locationOf (headers, base) {
  let location = headers.get('location')
  if (location !== null && isValid(location)) {
    location = new URL(location, base)
  }
  return location
}

// written before the read: the read sees only the second value
function second () {
  let p = 'a.txt'
  p = 'b.txt'
  return fs.readFileSync(p)
}

// a loop carries the later write back to the read: both values
function loop (xs) {
  let p = 'a.txt'
  for (const x of xs) {
    fs.readFileSync(p)
    p = x
  }
}

// a closure may write between: both values
function closure () {
  let p = 'a.txt'
  const set = () => { p = 'c.txt' }
  p = 'b.txt'
  set()
  return fs.readFileSync(p)
}
module.exports = { locationOf, second, loop, closure }

// `+=` makes a new value of the old one: the old literal is gone
function grow () {
  let p = 'a.txt'
  p += '.bak'
  return fs.readFileSync(p)
}

// the block and the handler of a try both write: the first value is gone
function tried (load) {
  let p = 'a.txt'
  try { p = load() } catch (e) { p = 'c.txt' }
  return fs.readFileSync(p)
}

// the handler is entered only after the block's first write
function caught (risky) {
  let p = 'a.txt'
  try {
    p = 'b.txt'
    risky()
  } catch (e) {
    return fs.readFileSync(p)
  }
}

// every case of a switch with a default writes: no undefined
function cases (k) {
  let p
  switch (k) {
    case 1: p = 'a.txt'; break
    default: p = 'd.txt'
  }
  return fs.readFileSync(p)
}

// a declared function called before the read writes it
function helper () {
  let p = 'a.txt'
  function reset () { p = 'r.txt' }
  reset()
  return fs.readFileSync(p)
}

// `||` after a value that is always truthy: the default is never taken
function always () {
  const o = { path: 'o.txt' }
  const p = o || 'x.txt'
  return fs.readFileSync(p)
}

// a key is its text: `o['1']` is `o[1]`, `o.true` is `o[true]`
function keys () {
  const o = { 1: 'a.txt' }
  o['1'] = 'k.txt'
  o.true = 't.txt'
  const p = o[1]
  const q = o[true]
  fs.readFileSync(q)
  return fs.readFileSync(p)
}
