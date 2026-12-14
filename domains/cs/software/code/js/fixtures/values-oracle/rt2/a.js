function sw(k) {
  let p = 'a';
  switch (k) {
    case 1:
      if (k) {
        p = 'b';
      } else {
        p = 'c';
      }
    case 2:
      sink(p);
      break;
  }
}
function lab(k) {
  let p = 'a';
  p = 'b';
  blk: {
    if (k) {
      p = 'c';
      break blk;
    }
    p = 'd';
  }
  sink(p);
}
function cont() {
  let p = 'a';
  for (const i of [1, 2]) {
    p = 'b';
    if (i === 1) {
      p = 'c';
      continue;
    }
    sink(p);
  }
}
function thr(k) {
  let p = 'a';
  try {
    p = 'b';
    if (k) {
      p = 'c';
      throw 1;
    }
    p = 'd';
  } catch (e) {
    sink(p);
  }
}
function thr2(k) {
  let p = 'a';
  p = 'b';
  try {
    if (k) {
      p = 'c';
      throw 1;
    }
  } catch (e) {
  }
  sink(p);
}
function* gen() {
  let p = 'a';
  p = 'b';
  yield 1;
  sink(p);
}
function cb() {
  let p = 'a';
  p = 'b';
  [1].forEach(() => { p = 'c'; });
  sink(p);
}
function cb2() {
  let p = 'a';
  p = 'b';
  const o = { valueOf() { p = 'v'; return 1; } };
  const z = o + 1;
  sink(p);
}
sw(1); sw(2); lab(1); lab(0); cont(); thr(1); thr(0); thr2(1); thr2(0);
for (const x of gen()) {}
cb(); cb2();
