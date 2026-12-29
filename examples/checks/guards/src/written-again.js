// A name written more than once: a test is decided when every write that may reach it decides it one way, and beside each its twin.
function ran(word) { return word; }

exports.before = (x) => {
  let done = false;
  if (done) ran('never');
  done = x;
  if (done) ran('sometimes');
};
exports.allOneWay = (x) => {
  let tunnel;
  if (x) tunnel = undefined;
  if (tunnel) ran('never');
  let port;
  if (x) port = 1;
  if (port) ran('sometimes');
};
exports.anew = (x) => {
  let v = x;
  v = 0;
  if (v) ran('never');
  v = v;
  if (v) ran('never');
  v++;
  if (v) ran('sometimes');
};
exports.turns = (xs) => {
  for (let i = 0; i < xs.length; i++) {
    if (i) ran('sometimes');
  }
  let first = true;
  for (const x of xs) {
    if (first) ran('sometimes');
    first = false;
  }
};
// `finally` and a handler run when the block threw too, before its write
exports.threw = (may) => {
  let fine = false;
  try {
    may();
    fine = true;
  } finally {
    if (!fine) ran('sometimes');
  }
  if (!fine) ran('never');
};
exports.caught = (may) => {
  let fine = false;
  try {
    may();
    fine = true;
  } catch {
    if (!fine) ran('sometimes');
  }
  if (!fine) ran('sometimes');
};
// a function made here may be called after any write, and one written in it before any read
exports.byAnother = () => {
  let muted = false;
  const listen = () => { if (muted) ran('never'); muted = false; };
  let shut = false;
  const close = () => { shut = true; };
  close();
  if (shut) ran('sometimes');
  return listen;
};
