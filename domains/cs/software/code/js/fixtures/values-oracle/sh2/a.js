function ifelse (k) {
  let p = 'a'
  if (k) {
    p = 'b'
  } else {
    p = 'c'
  }
  sink(p)
}
function early (k) {
  let p = 'a'
  if (k) {
    p = 'b'
    return
  }
  sink(p)
}
function earlyLoop (xs) {
  let p = 'a'
  for (const x of xs) {
    sink(p)
    if (x) {
      p = 'b'
      continue
    }
  }
}
function tryRet () {
  let p = 'a'
  try {
    p = 'b'
    return
  } finally {
    sink(p)
  }
}
function opt (o) {
  o = o || 'dflt'
  sink(o)
}
function onlyIf (k) {
  let p = 'a'
  if (k) {
    p = 'b'
  }
  sink(p)
}
ifelse(1); ifelse(0); early(1); early(0); earlyLoop([1, 0]); tryRet(); opt(); opt('x'); onlyIf(1); onlyIf(0)
