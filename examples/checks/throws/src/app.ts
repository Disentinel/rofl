// the word before `_` in a throwing function's name says where its throw ends: `caught` by a try above,
// `out` of the module or of a callback the event loop runs with nobody to catch it, `both` one caller catches it and another lets it out, `none` neither: handed to a
// call the model cannot see into, it claims nothing
function deep_caught(x: number) {
  if (x < 0) throw new Error("negative");
  return x;
}
function middle(x: number) {
  return deep_caught(x) + 1;
}
export function top(x: number) {
  try {
    return middle(x);
  } catch (e) {
    return 0;
  }
}

function invariant_out(ok: boolean, msg: string) {
  if (!ok) throw new Error(msg);
}
export function check(n: number) {
  invariant_out(n > 0, "n");
  return n;
}

function local_caught() {
  try {
    throw new Error("inner");
  } catch {
    return 1;
  }
}
export function useLocal() { return local_caught(); }

async function load_caught(url: string) {
  if (!url) throw new Error("no url");
  return url;
}
export async function main() {
  try {
    await load_caught("");
  } catch (e) {
    console.error(e);
  }
}

function both_split(n: number) {
  if (n === 0) throw new Error("zero");
  return n;
}
export function safe() {
  try { return both_split(0); } catch { return -1; }
}
export function unsafe_out() {
  return both_split(1);
}

export function mapped(n: number) {
  try {
    return [1, n].map(function big_caught(x) { if (x > 9) throw new Error("big"); return x; });
  } catch {
    return [];
  }
}

export function later() {
  setTimeout(function tick_out() { throw new Error("late"); }, 10);
}

export function handed(xs: any) {
  return xs.each(function seen_none() { throw new Error("each"); });
}

async function passed_caught(n: number) {
  if (n < 0) throw new Error("passed");
  return n;
}
async function relay(n: number) {
  return passed_caught(n);
}
export async function outer() {
  try {
    return await relay(-1);
  } catch {
    return 0;
  }
}

// a promise that rejects: `reject(e)` in the executor of `new Promise`, or a throw there, is said in the function that
// makes the promise, and is caught where the promise is awaited in a try, by `.catch(h)` or by `.then(f, h)`
function buffer_caught(b: any): Promise<number> {
  return new Promise((resolve, reject) => {
    b.onload = (e: any) => {
      if (!e) return reject(new Error("empty"));
      resolve(1);
    };
  });
}
export async function digest(b: any) {
  try {
    return await buffer_caught(b);
  } catch {
    return 0;
  }
}

async function dataUrl_caught(f: any): Promise<string> {
  return new Promise((resolve, reject) => {
    f.onerror = (err: any) => reject(err);
  });
}
export function readIt(f: any) {
  return dataUrl_caught(f).then((u) => u.length).catch(() => 0);
}

export function useExec() {
  return new Promise(function exec_caught(resolve) {
    throw new Error("in executor");
  }).then(null, () => 0);
}

function dropped_out() {
  return new Promise((_, reject) => reject());
}
export function fire() {
  dropped_out();
}

// a try in an executor that hands what it caught to `reject`: caught there, and passed on to the promise's `.catch`
export function relayed_caught() {
  return new Promise(async (resolve, reject) => {
    try {
      resolve(await load_caught(""));
    } catch (e) {
      reject(e);
    }
  }).catch(() => 0);
}

// a promise read through a name: kept in a constant, put there later, handed to a function that awaits it
async function constant_caught() { throw new Error('constant'); }
export function viaConstant() { const p = constant_caught(); p.catch(() => 0); }
async function later_caught() { throw new Error('later'); }
export function viaLater() { let q; q = later_caught(); q.catch(() => 0); }
async function handed_caught() { throw new Error('handed'); }
async function awaits(css) { try { await css; } catch (e) { return e; } }
export function viaArgument() { awaits(handed_caught()); }

// `why_top` finds no effect below `why_mid`, but a call there goes where the model does not see
declare const outside: any;
function why_deep() { outside.launch(); }
function why_mid() { why_deep(); }
export function why_top() { why_mid(); }
