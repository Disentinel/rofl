class Kept {
  static all = new Map();
  constructor(k) { this.k = k; }
  static at(k) { this.all.set(k, new this(k)); return this.all.get(k); }
  static make(k) { return new this(k); }
  static twice(k) { return this.make(k + k); }
  go() { return this.k; }
}
Kept.make(1).go();
Kept.twice(2).go();
Kept.at(3).go();
