import { batched, Store } from './b';
export function leaf(x: number) { return x; }
function mid(x: number) { return leaf(x) + 1; }
function ring(n: number): number { return n ? turn(n - 1) : mid(n); }
function turn(n: number): number { return ring(n); }
export function put(s: number) {
  const store = new Store();
  store.save(s);
}
function tick() { mid(2); }
export function start() { setTimeout(tick, 10); }
export const update = batched((x: number) => { mid(x); });
export function click() { update(3); }
function save(x: number) { return x; }
export function other() { save(1); }
start();
