// one place that keeps whatever object was put there last
let kept
export const keep = (x) => { kept = x }
export const taken = () => kept
export class One { close() { this.shut = true; return 'one' } }
export class Many { close() { this.shut = true; return 'many' } }
