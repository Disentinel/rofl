// A test decided by what is written in sight, and beside each its twin, which looks the same and is not decided.
// Each call of `ran` says what is to be told of it, as in order.js: `sometimes` is owed where only a run could tell.
function ran(word) { return word; }
const flip = (o) => { o.on = !o.on; };

function reads() { const o = { on: false }; if (o.on) ran('never'); else ran('always'); }
function readsAGetter() { const o = { get on() { return false; } }; if (o.on) ran('never'); }
function readsByAText() { const o = { 'is-on': 0 }; if (o['is-on']) ran('never'); }
function readsUndefined() { const o = { on: undefined }; if (o.on) ran('never'); }
function writes(x) { const o = { on: false }; o.on = x; if (o.on) ran('sometimes'); }
function hands() { const o = { on: false }; flip(o); if (o.on) ran('sometimes'); }
function namesAgain(x) { const o = { on: false }, p = o; p.on = x; if (o.on) ran('sometimes'); }
function handsTheInner() { const o = { n: { on: false } }; flip(o.n); if (o.n.on) ran('sometimes'); }
function writesByACall() { const o = { on: false, flip() { this.on = !this.on; } }; o.flip(); if (o.on) ran('sometimes'); }
function writesByAPattern(x) { const o = { on: false }; [o.on] = [x]; if (o.on) ran('sometimes'); }
function spreads(x) { const o = { on: false, ...x }; if (o.on) ran('sometimes'); }
function saysTwice(x) { const o = { on: false, on: x }; if (o.on) ran('sometimes'); }
function saysByAKey(k) { const o = { on: false, [k]: 1 }; if (o.on) ran('sometimes'); }

function picks() { if ([true, false][1]) ran('never'); if ([1, 2].map((x) => false)[1]) ran('never'); }
function picksByTheElement() { if ([0, 1].map((x) => x)[1]) ran('sometimes'); }
function counts() { const xs = [1, 2]; if (xs.length > 2) ran('never'); if (!'on'.length) ran('never'); }
function grows() { const xs = [1, 2]; xs.push(3); if (xs.length > 2) ran('sometimes'); }
function spreadsAList(ys) { if ([1, ...ys].length > 2) ran('sometimes'); if ([...ys, false][0]) ran('sometimes'); }

function givesBack() { if ((() => { const t = false; return t; })()) ran('never'); }
function givesBackInTurn(x) { if ((() => { if (x) return true; return false; })()) ran('sometimes'); }
function givesAPromise() { if ((async () => { return false; })()) ran('sometimes'); }

function past() { var t = false; if (t) ran('never'); }
function beforeItsLine() { if (!t) ran('sometimes'); var t = true; if (!t) ran('never'); }
function byAHoistedOne() { early(); var t = true; function early() { if (!t) ran('sometimes'); } }
function saidTwice() { var t = false; { var t = true; } if (t) ran('sometimes'); }
function pastAStepThatMayNotRun(x) { if (x) { var t = true; } if (!t) ran('sometimes'); }
