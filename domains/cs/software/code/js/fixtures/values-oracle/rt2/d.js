function sw(k) {
  let p = 'a';
  p = 'b';
  switch (k) {
    case 1:
      p = 'c';
      break;
    case 2:
      p = 'd';
  }
  sink(p);
}
function fin(k) {
  let p = 'a';
  p = 'b';
  try {
    if (k) {
      p = 'c';
      return;
    }
  } finally {
    sink(p);
  }
}
function retfin(k) {
  let p = 'a';
  try {
    p = 'c';
    return;
  } finally {
    sink(p);
  }
}
function retfin2() {
  let p = 'a';
  try {
    p = 'c';
    return sink(p);
  } finally {
    p = 'z';
    sink(p);
  }
}
async function asy() {
  let p = 'a';
  p = 'b';
  const q = (async () => { p = 'c'; })();
  await q;
  sink(p);
}
function thrarm(k) {
  let p = 'a';
  p = 'b';
  try {
    if (k) {
      throw 1;
    } else {
      p = 'c';
    }
    p = 'd';
  } catch (e) {
    p = 'e';
  }
  sink(p);
}
function thrarm2(k) {
  let p = 'a';
  try {
    if (k) {
      p = 'b';
    } else {
      throw 1;
    }
    sink(p);
  } catch (e) {
    sink(p);
  }
}
function lop(x) {
  let p = x;
  p = p || 'd';
  sink(p);
}
function lop2() {
  let p = NaN;
  p = p || 'd';
  sink(p);
}
function lop3() {
  let p = 0;
  p = p && 'd';
  sink(p);
}
function lop4() {
  let p = '0';
  p = p || 'd';
  sink(p);
}
function lop5() {
  let p = 0n;
  p = p || 'd';
  sink(p);
}
function lop6() {
  let p = -0;
  p = p || 'd';
  sink(p);
}
sw(1); sw(2); sw(3); fin(1); fin(0); retfin(); retfin2(); asy(); thrarm(1); thrarm(0); thrarm2(1); thrarm2(0);
lop(0); lop(''); lop('x'); lop2(); lop3(); lop4(); lop5(); lop6();
