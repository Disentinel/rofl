import { leaf } from './a';
export class Store {
  get size() { return leaf(0); }
  save(x: number) { return this.size + x; }
}
export function batched<T>(f: (x: T) => void) {
  return (x: T) => { f(x); };
}
