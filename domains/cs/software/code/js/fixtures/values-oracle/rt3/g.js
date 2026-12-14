function al(p) {
  p = 'a';
  const x = arguments;
  x[0] = 'z';
  sink(p);
}
function al2(p) {
  p = 'a';
  [arguments[0]] = ['z'];
  sink(p);
}
function al3(p) {
  p = 'a';
  Object.assign(arguments, { 0: 'z' });
  sink(p);
}
function al4(p) {
  p = 'a';
  for (arguments[0] of ['z']) {
  }
  sink(p);
}
function al5(p) {
  p = 'a';
  arguments[0] += 'z';
  sink(p);
}
function al6(p) {
  p = 'a';
  Array.prototype.fill.call(arguments, 'z');
  sink(p);
}
function al7(p) {
  p = 'a';
  const f = () => { arguments[0] = 'z'; };
  f();
  sink(p);
}
function al8(p) {
  p = 'a';
  arguments[0] = 'z';
  const q = p;
  sink(q);
}
function rev(p) {
  p = 'a';
  arguments.length = 0;
  sink(p);
  arguments[0] = 'late';
  sink(p);
}
function lo(p) {
  let q = 'a';
  q ||= 'b';
  sink(q);
  q &&= 'c';
  sink(q);
  q ??= 'd';
  sink(q);
  p ||= 'e';
  sink(p);
}
function lo2(o) {
  let q = 'a';
  q = 'x';
  ({ q = 'y' } = o);
  sink(q);
  [q = 'z'] = o.arr;
  sink(q);
}
function inc() {
  let q = 'a';
  q++;
  sink(q);
  let r = 1;
  r += 'x';
  sink(r);
}
function fi(o) {
  let q = 'a';
  for (q in o) {
  }
  sink(q);
  for (q of 'ab') {
  }
  sink(q);
  for ({ length: q } of ['abc']) {
  }
  sink(q);
}
function ca() {
  let q = 'a';
  try {
    throw ['t'];
  } catch ([x]) {
    q = x;
  }
  sink(q);
}
al('i'); al2('i'); al3('i'); al4('i'); al5('i'); al6('i'); al7('i'); al8('i'); rev('i');
lo(0); lo('s'); lo2({ q: 'o', arr: [] }); lo2({ arr: ['v'] }); inc(); fi({ k: 1 }); fi({}); ca();
