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
export function always_maybe() { maybe({ mode: 'r' }); }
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
