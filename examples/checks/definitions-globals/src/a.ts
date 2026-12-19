export function save(x: number) { return x; }
export class Store {
  save(x: number) {
    return x;
  }
}
export interface Shape {
  w: number;
  h: number;
}
export type Pt = { x: number; y: number };
export const getBounds = (
  a: number,
  b: number,
): [number, number] => {
  return [a, b];
};
export function run(store: Store) {
  save(1);
  store.save(2);
  setTimeout(() => save(3), 10);
  window.requestAnimationFrame(() => {});
  fetch("/x");
}
export const promiseTry = async (fn: () => unknown) => {
  return new Promise((resolve) => { resolve(fn()); });
};
export function loadRemote() { return fetch("/data"); }
export function pure() { return 1; }
export function a1() { return promiseTry(loadRemote); }
export function a2() { return promiseTry(pure); }
export function wrap(fn: () => unknown) { return promiseTry(fn); }
export function b1() { return wrap(loadRemote); }
export function b2() { return wrap(pure); }
export const executeAction = (action: { perform: () => unknown }) => action.perform();
export function c1() { return executeAction({ perform() { return fetch("/a"); } }); }
export function c2() { return executeAction({ perform() { return 2; } }); }
