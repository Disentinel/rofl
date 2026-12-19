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
