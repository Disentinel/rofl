export function save(x: number) { return x; }
export class Store { save(x: number) { return x; } }
export function run(store: Store) {
  save(1);
  store.save(2);
  [1, 2].forEach((n) => { save(n); });
}
save(3);
export function remember(v: string) { window.localStorage.setItem("k", v); }
export function later(v: string) { remember(v); }
