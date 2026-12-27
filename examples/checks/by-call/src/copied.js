// a copy the program makes itself: what is written on it is written on that copy, and what it held is the original's
function copyOf(o) {
  if (typeof o !== 'object') return o;
  const made = {};
  for (const k of Object.keys(o)) made[k] = copyOf(o[k]);
  return made;
}
const base = () => 'base';
const red = () => 'red';
const blue = () => 'blue';
const warm = Object.assign(copyOf({ base }), { paint: red });
const cold = Object.assign(copyOf({ base }), { paint: blue });
warm.paint();
cold.paint();
cold.base();
