function ifs(k) {
  let p = 'a';
  if (k) p = 'b'; else p = 'c';
  sink(p);
}
function chain(k) {
  let p = 'a';
  if (k === 1) {
    p = 'b';
  } else if (k === 2) {
    p = 'c';
  } else {
    p = 'd';
  }
  sink(p);
}
function chainno(k) {
  let p = 'a';
  if (k === 1) {
    p = 'b';
  } else if (k === 2) {
    p = 'c';
  }
  sink(p);
}
function dw() {
  let p = 'a';
  do {
    p = 'b';
    sink(p);
    p = 'c';
  } while (p === 'x');
}
function fu() {
  let p = 'a';
  for (let i = 0; i < 2; i++, p = 'u') {
    p = 'b';
    if (i === 0) continue;
    sink(p);
  }
}
function sloppy(a) {
  a = 'x';
  sink(arguments[0]);
  arguments[0] = 'y';
  sink(a);
}
function dflt(a, b = (a = 'z')) {
  sink(a);
}
function dst(o) {
  let p = 'a';
  p = 'b';
  ({ p } = o);
  sink(p);
}
function dst2(o) {
  let p = 'a';
  p = 'b';
  [p = 'dd'] = o;
  sink(p);
}
function la(k) {
  let p = 'a';
  p = 'b';
  if (k) {
    p ||= 'c';
  }
  sink(p);
}
function ret(k) {
  let p = 'a';
  if (k) {
    p = 'b';
    return;
  }
  p = 'c';
  sink(p);
}
function retn(k) {
  let p = 'a';
  {
    p = 'b';
    if (k) {
      return;
    }
  }
  sink(p);
}
ifs(1); ifs(0); chain(1); chain(2); chain(3); chainno(1); chainno(2); chainno(3);
dw(); fu(); sloppy('s'); dflt('q'); dflt('q', 1); dst({ p: 'o' }); dst2([]); dst2(['e']);
la(1); la(0); ret(1); ret(0); retn(1); retn(0);
