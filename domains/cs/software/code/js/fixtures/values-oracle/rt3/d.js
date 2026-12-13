function lab(k) {
  let p = 'a';
  outer: for (const i of [1, 2]) {
    for (const j of [1, 2]) {
      if (j === 1) {
        p = 'b';
        continue outer;
      } else {
        p = 'c';
      }
      p = 'd';
    }
  }
  sink(p);
}
function lab2() {
  let p = 'a';
  for (const i of [1, 2, 3]) {
    sink(p);
    if (i === 1) {
      p = 'b';
      continue;
    } else {
      p = 'c';
    }
  }
}
function swl() {
  let p = 'a';
  for (const i of [1, 2, 3]) {
    sink(p);
    switch (i) {
      case 1:
        p = 'b';
        continue;
      case 2:
        p = 'c';
        break;
      default:
        p = 'd';
    }
    sink(p);
  }
}
function wh(o) {
  let p = 'a';
  p = 'b';
  with (o) {
    p = 'c';
    return p;
  }
}
function ret(k) {
  let p = 'a';
  if (k) {
    p = 'b';
    return 1;
  }
  sink(p);
}
function ret2(k) {
  let p = 'a';
  try {
    p = 'b';
    return 1;
  } finally {
    sink(p);
    p = 'f';
  }
}
function ret3() {
  let p = 'a';
  do {
    p = 'b';
    if (p === 'b') {
      p = 'c';
      break;
    }
    p = 'd';
  } while (true);
  sink(p);
}
function later(p) {
  sink(p);
  p = 'l';
}
function later2(p) {
  for (let i = 0; i < 2; i++) {
    sink(p);
    p = 'l' + i;
  }
}
function later3(p) {
  const f = () => p;
  sink(f());
  p = 'l';
  sink(f());
}
lab(); lab2(); swl(); sink(wh({})); sink(wh({ p: 1 })); ret(0); ret(1); ret2(); ret3();
later('i'); later2('i'); later3('i');
