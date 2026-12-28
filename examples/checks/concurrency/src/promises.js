// functions that are not async and give a promise, and calls that look like one and give none
import fs from 'node:fs';
import net from 'node:net';

// a promise given back by hand
function later(ms) {
  return new Promise((done) => setTimeout(done, ms));
}
function saved(p) {
  const work = fs.promises.writeFile(p, 'x');
  return work;
}
// a callback, or a promise where none is given
function read(p, done) {
  if (!done) return fs.promises.readFile(p);
  fs.readFile(p, done);
}
function push(...args) {
  if (typeof args[args.length - 1] === 'function') return args.pop()(null, args);
  return later(args.length);
}
function closes(job) {
  if (job.now) return job.count;
  return 0;
}
function signal(ms) {
  const { promise, resolve } = Promise.withResolvers();
  setTimeout(resolve, ms);
  return promise;
}
// a promise once, and a number another time
function near(n) {
  if (n > 5) return later(n);
  return n;
}
function opened(p) {
  try {
    return fs.promises.open(p);
  } catch (e) {
    return null;
  }
}
// a promise somebody else keeps
let ready = null;
function start() { ready = later(5); }
function whenReady() { return ready; }
export async function use() { await ready; }
// a `then` of its own, which gives nothing
class Steps {
  constructor() { this.list = []; }
  then(step) { this.list.push(step); }
}

export function floating_by_hand() {
  later(5);
}
export function floating_by_name(p) {
  saved(p);
}
export function floating_no_callback(p) {
  read(p);
}
export function floating_rest() {
  push(1, 2);
}
export function awaited_by_hand() {
  return later(5);
}
export function awaited_callback(p) {
  read(p, (err, text) => console.log(err, text));
}
export function awaited_rest() {
  push(1, 2, (err, all) => console.log(err, all));
}
export function awaited_number(job) {
  closes(job);
}
export function awaited_own_then() {
  const steps = new Steps();
  steps.then(() => 1);
}
export function awaited_socket(port) {
  const socket = net.connect(port);
  socket.write('hello');
}
export function awaited_map(paths) {
  paths.map(async (p) => fs.promises.unlink(p).catch(() => 0));
}
export function floating_resolvers() {
  signal(5);
}
export function some_near(n) {
  near(n);
}
export function some_opened(p) {
  opened(p);
}
export function awaited_near(n) {
  return near(n);
}
export function awaited_kept_outside() {
  start();
  whenReady();
}
// what the function handed over gives comes back
function invoke(fn) {
  const result = fn(1);
  return result;
}
// a promise with a `then` of its own that hands the promise's own back
function cancelable(p) {
  return { then: (ok, no) => p.then(ok, no), cancel() {} };
}
export function floating_invoke(p) {
  invoke(async () => fs.promises.unlink(p));
}
export function awaited_invoke() {
  invoke((n) => n + 1);
}
export function floating_own_then(ms) {
  cancelable(later(ms)).then(() => 1);
}
// one of the methods gives a promise, the other what it was given
const doors = { open: () => later(5), same: (n) => n };
export function some_door(name) {
  doors[name]();
}
