// the word after `_` in a throwing function's name says where its throw ends: `caught` by a try above,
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

function split_both(n: number) {
  if (n === 0) throw new Error("zero");
  return n;
}
export function safe() {
  try { return split_both(0); } catch { return -1; }
}
export function unsafe_out() {
  return split_both(1);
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

// a promise put into an object and read back: by the field, taken apart in the function it is handed to, kept in a field
// of a class, held under a name in a list
async function field_caught() { throw new Error('field'); }
export function viaField() { const o = { p: field_caught() }; o.p.catch(() => 0); }
async function pattern_caught() { throw new Error('pattern'); }
function themed({ css }: any) { css.then((t: string) => t.length).catch(() => 0); }
export function viaPattern() { themed({ css: pattern_caught() }); }
async function awaited_caught() { throw new Error('awaited'); }
async function settle(o: any) { try { await o.job; } catch { return 0; } }
export async function viaAwaited() { await settle({ job: awaited_caught() }); }
async function kept_caught() { throw new Error('kept'); }
class Task {
  private running: Promise<void>;
  constructor() { this.running = kept_caught(); }
  join() { return this.running.catch(() => undefined); }
}
export function viaKept() { return new Task().join(); }
// two objects with one field name: each promise ends at the handler of its own object
async function mine_out() { throw new Error('mine'); }
async function other_caught() { throw new Error('other'); }
export async function viaTwo() {
  const a = { q: mine_out() }, b = { q: other_caught() };
  b.q.catch(() => 0);
  await a.q;
}
// `Promise.reject(e)` rejects as `reject(e)` does
function refused_caught() { return Promise.reject(new Error('refused')); }
export function viaRefused() { return refused_caught().catch(() => 0); }
// what the handler itself throws goes on
function again_out() { throw new Error('again'); }
async function first_caught() { throw new Error('first'); }
export async function viaAgain() { await first_caught().catch(() => { again_out(); }); }
// two arguments of `then`: the second takes the rejection, one alone passes it on
async function second_caught() { throw new Error('second'); }
export function viaSecond() { return second_caught().then(() => 1, () => 2); }
async function onlyOne_out() { throw new Error('one'); }
export function viaOnlyOne() { onlyOne_out().then(() => 1); }
// a caught rejection inside a try: the handler takes it, not the try
async function inner_caught() { throw new Error('inner'); }
export async function viaInner() { try { await inner_caught().catch(() => 0); } catch { return 1; } }
// what a callback of `then` throws rejects the chain, and the chain's handler takes it
export function chained() {
  return Promise.resolve(1).then(function link_caught() { throw new Error('link'); }).catch(() => 0);
}
// an async executor: its own try turns the throw into `reject`; with no try the throw rejects a promise nobody holds,
// and the promise made is never settled
function executor_caught() {
  return new Promise(async (resolve, reject) => {
    try { await 0; throw new Error('executor'); } catch (e) { reject(new Error('relayed')); }
  });
}
export async function viaExecutor() { try { await executor_caught(); } catch { return 0; } }
function lost_out() { return new Promise(async () => { throw new Error('lost'); }); }
export async function viaLost() { try { await lost_out(); } catch { return 0; } }
// a generator throws where its elements are asked for, not where it is called
function* steps_caught() { yield 1; throw new Error('steps'); }
export function viaLoop() {
  const all = steps_caught();
  try { for (const x of all) x; } catch { return 0; }
}
async function* reads_out() { yield 1; throw new Error('reads'); }
export async function viaCall() {
  let all; try { all = reads_out(); } catch { return 0; }
  for await (const x of all) x;
}
function* deleg_caught() { throw new Error('inner'); }
function* outer() { yield* deleg_caught(); }
export function viaDelegate() { try { return outer().next(); } catch { return 0; } }
// `this[key] = value` runs the setter of a key nobody can name
function check_caught() { throw new Error('check'); }
class Settings {
  #limit = 0;
  set limit(v: number) { if (v < 0) check_caught(); this.#limit = v; }
  merge(o: any) { try { for (const key of Object.keys(o)) this[key] = o[key]; } catch { return 0; } }
}
export function viaKey() { new Settings().merge({ limit: -1 }); }
