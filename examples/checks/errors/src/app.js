// Each exported function is a case: its name says what errors/ owes of it (js-errors-check.rofl).
const fs = require('fs');

function fail(msg) { throw new Error(msg); }
function parse(text) { return JSON.parse(text); }
async function load(path) { const t = await fs.promises.readFile(path, 'utf8'); return parse(t); }
async function loadSafe(path) { try { return await load(path); } catch (e) { return null; } }
function maybe(x) { if (x) fail('x'); return 1; }

// an error that leaves an exported function
export function escapes_throw(x) { if (!x) throw new TypeError('no x'); return x; }
export function escapes_builtin(text) { return JSON.parse(text); }
export function escapes_callee(text) { return parse(text) + 1; }
export function escapes_deep(x) { return maybe(x) + 2; }
export function escapes_url(s) { return new URL(s).host; }
export async function escapes_await(p) { return await load(p); }
export function escapes_io(p) { return fs.readFileSync(p, 'utf8').length; }
export async function escapes_fetch(u) { const r = await fetch(u); return r.status; }
export function escapes_each(xs) { [...xs].forEach((x) => fail(x)); }

// the same failures, caught before they leave
export function caught_throw(x) { try { if (!x) throw new TypeError('no x'); } catch (e) { return 0; } return x; }
export function caught_builtin(text) { try { return JSON.parse(text); } catch (e) { return undefined; } }
export function caught_callee(text) { try { return parse(text); } catch { return null; } }
export async function caught_await(p) { try { return await load(p); } catch (e) { return null; } }
export async function caught_safe(p) { return await loadSafe(p); }
export function caught_pure(a, b) { return a + b; }
export function caught_io(p) { try { return fs.readFileSync(p, 'utf8'); } catch (e) { return ''; } }
export async function caught_fetch(u) { try { return await fetch(u); } catch (e) { return null; } }
export function caught_later(x) { try { return () => fail(x); } catch (e) { return null; } }

// a catch that drops the error on the floor, and one that hands it on
export function swallowed_empty(text) { try { return parse(text); } catch (e) {} }
export function rethrown_same(text) { try { return parse(text); } catch (e) { console.error(e); throw e; } }
export function rethrown_wrapped(text) { try { return parse(text); } catch (e) { throw new Error('bad: ' + e.message); } }

// a promise that may reject and nobody is there when it does
export function unhandled_floating(p) { load(p); return 1; }
export function unhandled_then(p) { load(p).then((v) => console.log(v)); }
export function unhandled_timer(p) { setTimeout(async () => { await load(p); }, 10); }
export function unhandled_reject() { Promise.reject(new Error('no')); }
export function unhandled_finally(p) { load(p).finally(() => console.log('done')); }
export function unhandled_handler(p) { load(p).catch((e) => fail(e.message)); }

// the same promises, handled
export function handled_catch(p) { load(p).catch(() => null); }
export function handled_then2(p) { load(p).then((v) => v, () => null); }
export function handled_returned(p) { return load(p); }
export function handled_safe(p) { loadSafe(p); }

// what ends the process
export function ends_exit(code) { if (code) process.exit(code); }
