export function helper() { return "near"; }
export namespace Box {
  function inner() { return 1; }
  export function outer() { return inner(); }
}
