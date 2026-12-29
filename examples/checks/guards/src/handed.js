// A parameter of a function whose every call is in sight is what those calls hand it, and beside each its twin.
function ran(word) { return word; }

function trace(text, loud) { if (loud) ran('never'); else ran('always'); }
trace('a', false); trace('b', 0); trace('c');
function mixes(loud) { if (loud) ran('sometimes'); }
mixes(true); mixes(false);
function lent(loud) { if (loud) ran('sometimes'); }
lent(false); setTimeout(lent, 1);
function kept(loud) { if (loud) ran('sometimes'); }
kept(false); exports.kept = kept;
function short(loud) { if (loud) ran('sometimes'); }
short(false); exports.o = { short };
function applied(loud) { if (loud) ran('sometimes'); }
applied(false); applied.call(null, true);
function spread(loud) { if (loud) ran('sometimes'); }
spread(false); spread(...exports.args);
function rewritten(loud) { loud = exports.x; if (loud) ran('sometimes'); }
rewritten(false);
function byArguments(loud) { arguments[0] = 1; if (loud) ran('sometimes'); }
byArguments(false);
function theirs(x) { asks(x); }
function asks(x) { if (x) ran('sometimes'); }
exports.theirs = theirs;

function falls(loud = false) { if (loud) ran('never'); }
falls(); falls(undefined); falls(0);
function fallsToTrue(loud = true) { if (!loud) ran('never'); }
fallsToTrue();
function fallsOnUndefined(loud = true) { if (loud) ran('always'); }
fallsOnUndefined(undefined);
function walk(n, deep) { if (deep) ran('never'); if (n) walk(n - 1, deep); }
walk(3, false);
function kind(k) { if (k === 'b') ran('never'); if (k === 'a') ran('always'); }
kind('a'); kind('a');
const arrow = (loud) => { if (loud) ran('never'); };
arrow(null);
let swapped = (loud) => { if (loud) ran('sometimes'); };
swapped(false); swapped = exports.f; exports.g = () => swapped;

[1, 2].forEach((x) => { if (!x) ran('never'); });
[0, 1].forEach((x) => { if (x) ran('sometimes'); });
[1, 2].forEach((x, i, all) => { all[1] = 0; if (!x) ran('sometimes'); });
[1, , 3].forEach((x) => { if (!x) ran('never'); });
((loud) => { if (loud) ran('never'); })(false);
((loud) => { if (loud) ran('sometimes'); })(...exports.args);

function options(o) { if (o.loud) ran('never'); if (o.on) ran('always'); if (!o.toString) ran('sometimes'); }
options({ on: true }); options({ on: 1, loud: false });
function mixesOptions(o) { if (o.loud) ran('sometimes'); }
mixesOptions({}); mixesOptions({ loud: true });
function openOptions(o) { if (o.loud) ran('sometimes'); }
openOptions({}); openOptions({ ...exports.o });
function writesOptions(o) { o.loud = exports.x; if (o.loud) ran('sometimes'); }
writesOptions({});
function lendsOptions(o) { exports.f(o); if (o.loud) ran('sometimes'); }
lendsOptions({});
function keptOptions(o) { if (o.loud) ran('sometimes'); }
const held = {}; exports.held = held; keptOptions(held);
function takes({ loud, on = true, off = true }) { if (loud) ran('never'); if (on) ran('always'); if (off) ran('sometimes'); }
takes({ off: 0 }); takes({ loud: '', on: undefined });
function takesNothing({ loud = false } = {}) { if (loud) ran('never'); }
takesNothing(); takesNothing({});
function takesAndWrites({ loud }) { loud ||= exports.x; if (loud) ran('sometimes'); }
takesAndWrites({});
function takesDeep({ in: { loud } }) { if (loud) ran('sometimes'); }
takesDeep({ in: {} });
[{ on: 1 }, { on: 2 }].forEach((x) => { if (!x.on) ran('never'); if (x.on === 1) ran('sometimes'); });

class Wire { constructor(loud) { if (loud) ran('never'); } }
new Wire(false); new Wire(); if (exports.w instanceof Wire) ran('sometimes');
class Lent { constructor(loud) { if (loud) ran('sometimes'); } }
new Lent(false); exports.Lent = Lent;
class Base { constructor(loud) { if (loud) ran('sometimes'); } }
new Base(false); class Derived extends Base { } new Derived(true);

function mode(m) { if (m === 'c') ran('never'); if (m === 'a') ran('sometimes'); if (m !== null) ran('always'); if (m === 1) ran('never'); }
mode('a'); mode('b');
function modeOrNone(m) { if (m === undefined) ran('sometimes'); if (m == 1) ran('sometimes'); }
modeOrNone('1'); modeOrNone();
