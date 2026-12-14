// One function per surface of the language's own globals: what each does outside the program.
export function mathPure(xs) { return Math.max(...xs) + Math.round(Math.abs(xs[0])); }
export function mathRandom() { return Math.random(); }
export function json(text) { return JSON.stringify(JSON.parse(text)); }
export function objectKeys(o) { return Object.keys(o).sort().join(","); }
export function promises(ps) { return Promise.all(ps).then((v) => v.length); }
export function reflect(o) { return Reflect.ownKeys(o).length + Symbol.for("k").toString().length; }
export function bigint(n) { return BigInt(n).toString(16); }
export function error(m) { return new Error(m).message; }
export function mapSet(k) { const m = new Map(); m.set(k, 1); return m.get(k); }
export function arrayMutate(n) { const a = new Array(n); a.fill(0); a.push(1); return a; }
export function typed(n) { return new Uint8Array(n).subarray(1).length; }
export function globalFns(s) { return parseInt(s, 10) + encodeURIComponent(s).length; }
export function dateNow() { return new Date().getTime(); }
export function dateOf(t) { return new Date(t).toISOString(); }
export function dateZone(t) { return new Date(t).getHours() + new Date(t).getTimezoneOffset(); }
export function dateParse(s) { return Date.parse(s); }
export function dateFields(y, m) { return new Date(y, m, 1).getTime(); }
export function locale(n) { return n.toFixed(2) + new Intl.NumberFormat().format(n) + [n].toLocaleString(); }
export function evaluated(src) { return eval(src); }
export function logs(x) { console.table(x); process.cwd(); }
