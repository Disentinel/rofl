// Each exported function is a case: the word before `_` in its name says what concurrency/ owes of it
// (js-concurrency-check.rofl); a twin's word says what it must NOT be told.
const fs = require('fs');
const { Worker } = require('worker_threads');

let count = 0;
let cache = null;
let lastError = null;
let tally = 0;

async function load(p) { return fs.promises.readFile(p, 'utf8'); }
async function save(p, v) { await fs.promises.writeFile(p, v); }
async function size(p) { return (await load(p)).length; }
async function fetchPage(u) {
  const r = await fetch(u);
  return r.headers.get('next');
}

// a promise nobody waits for: what follows runs before it is done
export async function floating_call(p) {
  load(p);
  return 1;
}
export async function floating_io(p) {
  fs.promises.writeFile(p, 'x');
}
export function floating_chain(p) {
  load(p).then((t) => t.length);
}
export async function floating_new() {
  new Promise((r) => setTimeout(r, 10));
}
// the same promises, waited for, handed back, kept or dropped on purpose
export async function awaited_call(p) {
  await load(p);
  return 1;
}
export async function awaited_returned(p) {
  return load(p);
}
export async function awaited_kept(p) {
  const q = load(p);
  return await q;
}
export function awaited_void(p) {
  void load(p);
}
export function awaited_catch(p) {
  load(p).catch((e) => console.error(e));
}
export function awaited_then2(p) {
  load(p).then((t) => t.length, () => 0);
}
export async function awaited_all(a, b) {
  await Promise.all([load(a), load(b)]);
}

// a race: a value another task may write is read before an await and written after it
export async function race_add(p) {
  count += await size(p);
}
export async function race_lost(p) {
  const c = count;
  const t = await load(p);
  count = c + t.length;
}
export async function race_check(p) {
  if (!cache) {
    cache = await load(p);
  }
  return cache;
}
export async function race_inline(p) {
  count = count + await size(p);
}
// atomic: no await between the read and the write, or the value is the call's own
export async function atomic_after(p) {
  const t = await load(p);
  count = count + t.length;
}
export async function atomic_local(p) {
  let n = 0;
  n += await size(p);
  return n;
}
export async function atomic_sync(p) {
  count = count + 1;
  await load(p);
}

// a loop that waits on each turn: the turns could run together
export async function loop_each(ps) {
  for (const p of ps) {
    await load(p);
  }
}
export async function loop_while(ps) {
  let i = 0;
  while (i < ps.length) {
    await save(ps[i], 'x');
    i++;
  }
}
// carried: the next turn needs what this one gave
export async function carried_page(url) {
  let next = url;
  while (next) {
    next = await fetchPage(next);
  }
  return next;
}
export async function carried_stream(s) {
  for await (const x of s) {
    console.log(x);
  }
}

// serial: two awaits in a row, the second does not use what the first gave
export async function serial_two(a, b) {
  const x = await load(a);
  const y = await load(b);
  return x + y;
}
// dependent: the second needs the first; parallel: they already run together
export async function dependent_two(a) {
  const x = await load(a);
  const y = await load(x);
  return y;
}
export async function dependent_all(a, b) {
  const [x, y] = await Promise.all([load(a), load(b)]);
  return x + y;
}

// detached: an async callback whose caller does not wait for its promise
export function detached_each(ps) {
  ps.forEach(async (p) => {
    await load(p);
  });
}
export function detached_timer(p) {
  setTimeout(async () => {
    await save(p, 'x');
  }, 10);
}
export function detached_filter(ps) {
  return ps.filter(async (p) => (await load(p)).length > 0);
}
// waited: the callback's promises are kept, or the callback is not async
export async function waited_map(ps) {
  return Promise.all(ps.map(async (p) => load(p)));
}
export function waited_each(ps) {
  ps.forEach((p) => console.log(p));
}
export function waited_then(p) {
  return load(p).then(async (t) => save(p, t));
}

// shared: a value one task writes and another reads or writes
export async function shared_writer(p) {
  try {
    await load(p);
  } catch (e) {
    lastError = e;
  }
}
export async function shared_reader() {
  await null;
  return lastError;
}
// alone: a value only one task touches
export async function alone_tally() {
  tally += 1;
  await null;
  return tally;
}

// a thread: code that runs beside this one, not between its awaits
export function thread_worker(file) {
  return new Worker(file);
}

// what a race costs (concurrency/races.rofl): a value check gone stale, an act outside done twice, a read done twice
let balance = 100;
let sent = false;
let conf = null;
export async function race_stale(n) {
  if (balance >= n) {
    await load('a');
    balance -= n;
  }
}
export async function race_mail(p) {
  if (!sent) {
    await save(p, 'hi');
    sent = true;
  }
}
export async function race_conf(p) {
  if (conf === null) {
    conf = await load(p);
  }
  return conf;
}
