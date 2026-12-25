// tables a function fills under names it is handed
function gather(names) {
  const made = {};
  names.forEach((n) => {
    made[n] = () => n;
  });
  return made;
}
gather(['x']).x();

function build(names) {
  const kept = { made: {} };
  const put = {
    add(n, f) { kept.made[n] = f; },
  };
  names.forEach((n) => {
    put.add(n, () => n);
  });
  return { made: kept.made };
}
const { made } = build(['y']);
made.y();

function assign(to, ...more) {
  return Object.assign(to, ...more);
}
const api = { inner: {}, ends: {} };
assign(api.inner, build(['z']).made);
api.inner.z();

function plug(name) {
  const spot = (api.ends[name] ??= {});
  assign(spot, { go: () => 1 }, {
    stop: () => 2,
  });
}
plug('one');
api.ends.one.go();
api.ends.one.stop();
