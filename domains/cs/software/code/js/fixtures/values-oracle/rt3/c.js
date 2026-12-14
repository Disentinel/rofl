function lo(x) {
  sink(x || 'y');
  sink(x && 'y');
  sink(x ?? 'y');
}
function lo2(x, y) {
  const r = x || y;
  sink(r);
  const s = (x && y) || 'z';
  sink(s);
  const t = x ?? y ?? 'u';
  sink(t);
}
function lo3() {
  const f = function () {};
  sink(f || 'a');
  sink(f && 'b');
  const o = {};
  sink(o || 'a');
  sink(o && 'b');
  sink(true || 'a');
  sink('s' || 'a');
  sink('' || 'a');
  sink(0 && 'a');
  sink(NaN || 'a');
  sink(-0 || 'a');
  sink(0n || 'a');
  sink(null ?? 'a');
  sink(0 ?? 'a');
  sink('' ?? 'a');
}
function comma() {
  let p = 'a';
  const q = (p = 'b', 'c');
  sink(q);
  sink(p);
  sink((p = 'd', p));
}
function chain(x) {
  let p = 'a';
  x?.y;
  sink(x?.y ?? 'n');
  sink(x?.[0] || 'e');
}
lo(0); lo(''); lo(null); lo(undefined); lo('s'); lo(1); lo(false); lo(NaN);
lo2(0, 'p'); lo2('x', 'p'); lo2(null, 'p'); lo2(undefined, 'p'); lo2('', 'p');
lo3(); comma(); chain(null); chain({ y: 'v' }); chain(['q']); chain([0]);
