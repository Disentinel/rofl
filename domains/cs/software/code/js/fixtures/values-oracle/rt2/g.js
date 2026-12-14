function brk(k, j) {
  let p = 'a';
  L: {
    if (k) {
      if (j) break L;
      p = 'b';
    } else {
      p = 'c';
    }
  }
  sink(p);
}
function brk2(k, j) {
  let p = 'a';
  L: {
    if (k) {
      if (j) break L;
      p = 'b';
    } else {
      p = 'c';
    }
    sink(p);
  }
}
function swbrk(k, j) {
  let p = 'a';
  switch (k) {
    case 1:
      if (j) {
        break;
      }
      p = 'b';
      break;
    default:
      p = 'c';
  }
  sink(p);
}
function swbrk2(k, j) {
  let p = 'a';
  switch (k) {
    case 1:
      if (j) {
        break;
      }
      p = 'b';
    case 2:
      if (k) {
        p = 'c';
      } else {
        p = 'd';
      }
  }
  sink(p);
}
function lp(k) {
  let p = 'a';
  for (const i of [0, 1]) {
    if (k) {
      if (i === 0) continue;
      p = 'b';
    } else {
      p = 'c';
    }
    sink(p);
  }
}
function tr(k) {
  let p = 'a';
  if (k) {
    try {
      boom();
      p = 'b';
    } catch (e) {
    }
  } else {
    p = 'c';
  }
  sink(p);
}
function boom() {
  throw 1;
}
function tr2(k) {
  let p = 'a';
  try {
    if (k) {
      boom();
      p = 'b';
    } else {
      p = 'c';
    }
  } catch (e) {
  }
  sink(p);
}
function rt(k) {
  let p = 'a';
  if (k) {
    if (k > 1) {
      return;
    }
    p = 'b';
  } else {
    p = 'c';
  }
  sink(p);
}
function lbl(k) {
  let p = 'a';
  x: if (k) {
    p = 'b';
  } else {
    p = 'c';
    break x;
  }
  sink(p);
}
brk(1, 1); brk(1, 0); brk(0, 0); brk2(1, 1); brk2(1, 0); brk2(0, 0); swbrk(1, 1); swbrk(1, 0); swbrk(2, 0); swbrk2(1, 1); swbrk2(1, 0); swbrk2(2, 0);
lp(1); lp(0); tr(1); tr(0); tr2(1); tr2(0); rt(1); rt(2); rt(0); lbl(1); lbl(0);
