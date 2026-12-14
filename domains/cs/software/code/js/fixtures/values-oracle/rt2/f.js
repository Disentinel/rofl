function boom() {
  throw new Error('x');
}
function imp() {
  let p = 'a';
  try {
    p = 'b';
    boom();
    p = 'c';
  } catch (e) {
    sink(p);
  }
}
function loopw() {
  let p = 'a';
  for (let i = 0; i < 3; i++) {
    if (i > 0) {
      sink(p);
    }
    p = 'b' + i;
  }
}
function loopw2() {
  let p = 'a';
  for (const i of [1, 2]) {
    p = 'b';
    sink(p);
    if (i === 1) {
      p = 'c';
    } else {
      p = 'd';
    }
  }
}
function loopw3() {
  let p = 'a';
  let n = 0;
  while (n < 2) {
    n++;
    if (n === 2) {
      sink(p);
    }
    if (n === 1) {
      p = 'b';
    } else {
      p = 'c';
    }
  }
}
function lcont() {
  let p = 'a';
  for (const i of [1, 2]) {
    if (i === 1) {
      p = 'b';
      continue;
    } else {
      p = 'c';
    }
    sink(p);
  }
}
function hoistf() {
  let p = 'a';
  p = 'b';
  function h() {
    p = 'h';
  }
  h();
  sink(p);
}
function lazy() {
  let p = 'a';
  p = 'b';
  const f = () => {
    p = 'f';
  };
  setTimeout(() => sink(p), 0);
  f();
}
function vr() {
  var p = 'a';
  var p = 'b';
  sink(p);
}
function swf(k) {
  let p = 'a';
  p = 'b';
  switch (k) {
    case 1:
      p = 'c';
    case 2:
      sink(p);
  }
}
function swd(k) {
  let p;
  switch (k) {
    default:
      p = 'd';
    case 1:
      sink(p);
  }
}
function gtr() {
  let p = 'a';
  p = 'b';
  const o = { get x() { p = 'g'; return 1; } };
  const y = o.x;
  sink(p);
}
imp(); loopw(); loopw2(); loopw3(); lcont(); hoistf(); lazy(); vr(); swf(1); swf(2); swd(1); swd(2); gtr();
