// Each exported function is a case: the word before `_` in its name says what guards/ owes of it
// (js-guards-check.rofl): `off` a call whose arguments turn its callee's effect off, `on` one that lets it through,
// `if` a function whose effect hangs on its own parameter or the environment, `open` one under an argument the model
// cannot read, `always` one under a test the model cannot read, `dead` an effect under a literal test.
const fs = require('fs');
const { execSync } = require('child_process');

// THE CALLEES: an effect under an option field, a flag and an early return, the environment, a literal, a test the
// model cannot read, `&&`, `!`
function save(path, data, opts) {
  if (opts.write) fs.writeFileSync(path, data);
  return data;
}
function clean(dir, dry) {
  if (dry) return;
  fs.rmSync(dir, { recursive: true });
}
function debugLog(msg) {
  if (process.env.DEBUG) fs.appendFileSync('debug.log', msg);
}
function legacy() {
  if (false) {
    execSync('make');
  }
  return 1;
}
function maybe(opts) {
  if (opts.mode === 'w') fs.writeFileSync('x', '');
}
function asked(opts) {
  if (pick(opts.mode)) fs.writeFileSync('x', '');
}
function unless(level) {
  if (level !== 'quiet') fs.appendFileSync('log', level);
}
function does(what) {
  switch (what) {
    case 'look': return 1;
    case 'reset': what.trim();
    case 'wipe': fs.rmSync('d'); break;
    default: fs.rmSync('e');
  }
}
function only(what) {
  switch (what) {
    case 'log': fs.appendFileSync('log', what); break;
    case 'nothing': break;
  }
}
function traced(on) {
  if (on === 1 || on === 2) debugLog('m');
}
function middle(what) {
  switch (what) {
    case 'a': return 1;
    default: fs.rmSync('e'); break;
    case 'b': return 2;
  }
}
const NOW = 'now';
function named(what) {
  switch (what) {
    case NOW: fs.rmSync('n'); break;
    case 'never': break;
  }
}
function loosely(n) {
  if (n == 1) fs.rmSync('1');
}
function guessed(x, y) {
  if (typeof x === 'string' && y) fs.rmSync('g');
}
function deeper(n, x) {
  if (n === 1 || n === 2) clean('d', pick(x));
}
function both(o) {
  if (o.force) { if (o.mode === 'w') fs.writeFileSync('x', ''); }
}
function either(now, later) {
  if (now || later) fs.writeFileSync('x', '');
}
function dryly(dry = true) {
  if (!dry) fs.rmSync('d');
}
function readIf(opts) {
  if (opts && opts.sync) fs.readFileSync('a');
}
function greet(o) {
  if (!o.silent) process.stdout.write('hi');
}
function pick(x) { return x * 2; }

// an option written as a literal decides
export function off_save() { return save('a', 'b', { write: false }); }
export function off_save_unset() { return save('a', 'b', {}); }
export function on_save() { return save('a', 'b', { write: true }); }
// a flag, and the statements after `if (dry) return`
export function off_clean() { clean('d', true); }
export function on_clean() { clean('d', false); }
export function off_clean_truthy() { clean('d', 1); }
// what `&&` and `!` ask
export function off_read() { readIf(); }
export function on_read() { readIf({ sync: true }); }
export function on_greet() { greet({}); }
export function off_greet() { greet({ silent: true }); }
// the caller's own parameter carries the condition up
export function if_save(o) { return save('a', 'b', o); }
export function if_save_flag(force) { return save('a', 'b', { write: force }); }
export function if_save_field(o) { return save('a', 'b', { write: o.force }); }
export function if_clean(dry) { clean('d', dry); }
// the environment
export function if_debug() { debugLog('m'); }
// an argument the model cannot read
export function open_clean(x) { clean('d', pick(x)); }
// a test the model cannot read is no condition
export function always_asked() { asked({ mode: 'r' }); }
// a test against a literal, `===` and `!==`
export function off_maybe() { maybe({ mode: 'r' }); }
export function on_maybe() { maybe({ mode: 'w' }); }
export function off_unless() { unless('quiet'); }
export function on_unless() { unless('loud'); }
export function if_maybe(o) { maybe(o); }
// a `switch`, its cases falling into one another, its default
export function off_does() { does('look'); }
export function on_does() { does('wipe'); }
export function on_does_fallen() { does('reset'); }
export function on_does_default() { does('other'); }
export function if_only(what) { only(what); }
export function off_only() { only('nothing'); }
export function if_traced() { traced(2); }
export function off_traced() { traced(3); }
// two tests at once, `||`, a parameter with a default
export function off_both() { both({ force: true, mode: 'r' }); }
export function on_both() { both({ force: true, mode: 'w' }); }
export function off_either() { either(false, 0); }
export function on_either() { either(false, 1); }
export function off_dry() { dryly(); }
export function on_dry() { dryly(false); }
export function on_either_first() { either(1, 0); }
export function on_object() { save('a', 'b', { write: {} }); }
export function off_unlike_object() { both({ force: true, mode: {} }); }
// a default between the cases, a case the model cannot read, `==`, `typeof`, an argument written as `c ? a : b`
export function off_middle() { middle('b'); }
export function on_middle() { middle('c'); }
export function on_named() { named('now'); }
export function on_loosely() { loosely('1'); }
export function on_guessed() { guessed('s', 1); }
export function on_deeper() { deeper(1, 0); }
export function off_deeper() { deeper(3, 0); }
export function on_ternary(t) { does(t ? 'look' : 'wipe'); }
export function off_ternary(t) { does(t ? 'look' : 'look'); }
// a function handed to another one is given its arguments there
export function on_handed() { ['w'].forEach((m) => { if (m === 'w' && m) fs.rmSync(m); }); }
// what a call hides from the eye turns nothing off
export function on_through_call() { maybe.call(null, { mode: 'w' }); }
export function on_spread() { maybe({ mode: 'r', ...{ mode: 'w' } }); }
export function on_reassigned() { let m = 'r'; m = pick('w'); maybe({ mode: m }); }
// a literal test: nothing under it runs
export function dead_legacy() { return legacy(); }

// AN OUTSIDE CALL whose argument says what it does: `lib` cases, checked effect by effect
export function lib_open_read() { return fs.openSync('a', 'r'); }
export function lib_open_write() { return fs.openSync('a', 'w'); }
export function lib_open_both() { return fs.openSync('a', 'a+'); }
export function lib_open_default() { return fs.openSync('a'); }
export function lib_open_unread(flags) { return fs.openSync('a', flags); }
export function lib_stdout() { fs.writeSync(1, 'x'); }
export function lib_stderr() { fs.writeFileSync('/dev/stderr', 'x'); }
export function lib_file() { fs.writeSync(7, 'x'); }
export function lib_stdin() { return fs.readFileSync(0, 'utf8'); }
export function lib_ping(pid) { return process.kill(pid, 0); }
export function lib_kill(pid) { return process.kill(pid); }
