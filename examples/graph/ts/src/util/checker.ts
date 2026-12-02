export class Checker {
  check(s: string): boolean { return true; }
  static make(): Checker { return new Checker(); }
}
export function helper() { return 1; }
