// Each call of `ran` says how often it runs when the function around it runs: `always`, `sometimes` or `never`.
const OFF = false;
let level = 3;
let turned = false;
for (turned of [1]) {}
function ran(word) { return word; }

function returns(x) { ran('always'); if (x) return; ran('sometimes'); }
function continues(xs) { for (const x of xs) { if (x) continue; ran('sometimes'); } ran('always'); }
function breaks(xs) { for (const x of xs) { if (x) break; } ran('always'); }
function returnsFromLoop(xs) { for (const x of xs) { if (x) return 1; } ran('sometimes'); }
function switches(x) { switch (x) { case 1: return 1; case 2: ran('sometimes'); break; default: ran('sometimes'); } ran('sometimes'); }
function caseBreaks(x) { switch (x) { case 1: { break; } default: break; } ran('always'); }
function caught(x) { try { if (x) throw 1; ran('sometimes'); } catch (e) { ran('sometimes'); } ran('always'); }
function finalized(x) { try { if (x) return 1; } finally { ran('always'); } ran('sometimes'); }
function labelled(x) { out: for (;;) { for (;;) { if (x) break out; ran('sometimes'); } } ran('always'); }
function ofItsOwn(x) { const f = () => { if (x) return 1; ran('sometimes'); }; ran('always'); return f; }
function decided() {
  if (OFF) ran('never');
  if (level > 4) ran('never');
  if (!OFF && level === 3) ran('always');
  if ((() => OFF)()) ran('never');
  if (OFF) return;
  ran('always');
  if (!OFF) return;
  ran('never');
}
function writtenInALoopHead() { if (turned) ran('sometimes'); }
function hoists() { return inner(); ran('never'); function inner() { return ran('always'); } }
