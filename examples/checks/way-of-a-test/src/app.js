// what is put here is run only once somebody asks
export class App {
  kept = []
  put(f) { this.kept.push(f); return this }
  ask() { return this.kept.length === 1 ? this.kept[0](11) : this.all() }
  all() { return this.kept.map((f) => f(12)) }
}
export class Told {
  kept = []
  constructor() { globalThis.$told?.(this) }
  put(f) { this.kept.push(f); return this }
  ask() { return this.kept.length === 1 ? this.kept[0](13) : this.all() }
  all() { return this.kept.map((f) => f(14)) }
}
