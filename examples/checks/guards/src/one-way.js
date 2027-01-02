// Values read through: the only live return, an object inside a named one, a switch on a settled value, a name asked before, a
// text made of parts, a flag only turned where it is already turned; beside each its twin that does run.
function ran(word) { return word; }

const off = () => { if (false) return 1; return 0; };
const either = (x) => { if (x) return 1; return 0; };
const quiet = (x) => { if (x) return null; return ''; };
exports.calls = (x) => {
  if (off()) ran('never');
  if (quiet(x)) ran('never');
  if (either(x)) ran('sometimes');
};
exports.within = (x) => {
  const set = { log: { on: false, at: 1 }, seen: { on: false } };
  if (set.log.on) ran('never');
  const { seen } = set;
  seen.on = x;
  if (set.seen.on) ran('sometimes');
};
exports.put = (x) => {
  const set = { on: false, up: true };
  if (x) set.on = 0;
  if (set.on) ran('never');
  if (x) set.up = false;
  if (set.up) ran('sometimes');
};
exports.switched = (x) => {
  switch (1 + 1) {
    case 1: ran('never'); break;
    case 2: break;
    default: ran('never');
  }
  switch (1 + 1) {
    case 2: if (x) break;
    case 3: ran('sometimes');
  }
};
exports.texts = (x) => {
  if (!`Size: ${x}`) ran('never');
  if (!`${x}`) ran('sometimes');
};
exports.askedBefore = (x, y) => {
  if (!x) return;
  if (!x && y) ran('never');
  const z = y();
  if (z) { if (!z) ran('never'); }
  if (!z) ran('sometimes');
};
// the body of do..while runs before its test
exports.bodyFirst = (next, x) => {
  let m;
  do {
    m = next();
    if (m) ran('sometimes');
    if (!x) ran('sometimes');
  } while (m && x);
};
exports.turned = (xs) => {
  let done = false;
  for (const x of xs) {
    if (done) { ran('never'); done = x; }
  }
  let first = true;
  for (const x of xs) {
    if (!first) ran('sometimes');
    else first = false;
  }
};
// what is written back as it was, by key and through a choice
exports.putBack = (x) => {
  const set = { on: false, up: 0, at: '' };
  set.on = set.on;
  set['up'] = set['up'];
  set.at = x ? set.at : set.at;
  if (set.on) ran('never');
  if (set.up) ran('never');
  if (set.at) ran('never');
  let same = { on: false };
  same = same;
  if (same.on) ran('never');
  const other = { on: false, up: false };
  other.on = true && other.on;
  other.up = other.up && other.up;
  if (other.on) ran('never');
  if (other.up) ran('never');
};
exports.listed = (x) => {
  const one = [{ on: false }, { on: false }][0];
  if (one.on) ran('never');
  const made = [1, 2].map(() => ({ on: false }))[0];
  if (made.on) ran('never');
  const held = { 1: { on: false }, list: [{ on: false }] };
  held[1].on = x;
  held.list['0'].on = x;
  if (held[1].on) ran('sometimes');
  if (held.list[0].on) ran('sometimes');
  if ([1, 2].map(() => { if (x) return 0; return ''; })[0]) ran('never');
};
// a caller that never runs hands nothing
const shy = (flag) => {
  if (flag) ran('never');
  if (flag === 'loud') ran('never');
  if (flag > 1) ran('never');
};
exports.hands = (flagged) => {
  shy(0);
  if (false) shy('loud');
  return 1;
  if (flagged) { shy(2); }
};
// a return behind another never answers
const sure = (x) => { if (x) return 0; return ''; if (x) { return 1; } };
exports.behind = (x) => {
  if (sure(x)) ran('never');
  if ((() => { return 0; if (x) { return 1; } })()) ran('never');
};
exports.sizes = (x) => {
  if (`ab${String(8)}`.length !== 3) ran('never');
  if (!String(x + 'a')) ran('never');
  if ((true ? x : 0) < x) ran('never');
};
exports.madeAfter = () => {
  let muted = true;
  muted = false;
  return () => { if (muted) ran('never'); };
};
let swapped = () => { if (false) return 1; return 0; };
[swapped] = [() => 1];
exports.swapped = () => { if (swapped()) ran('sometimes'); };
const word = process.argv[2];
if (!word) throw new Error('say a word');
if (!word) ran('never');
