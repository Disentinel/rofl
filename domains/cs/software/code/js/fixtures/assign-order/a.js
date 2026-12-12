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
