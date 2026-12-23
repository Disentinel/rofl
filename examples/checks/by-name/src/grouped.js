// the name of a method travels in a record: through a list kept in a field, `groupBy`, small letters, a list of names
const groupBy = require('lodash/groupBy');
class Build {
  constructor() { this.list = []; this.kind = 'dateTime'; }
  add() {
    this.list.push({ grouping: 'a', type: 'one', args: [1] });
    this.list.push({ grouping: 'b', type: 'two', args: [2] });
    this.push('three');
    return this;
  }
  push(type) { this.list.push({ grouping: 'c', type, args: [3] }); }
}
class Comp {
  constructor(b) { this.by = groupBy(b.list, 'grouping'); this.parts = []; this.type = b.kind.toLowerCase(); }
  run() {
    const l = this.by.a;
    let i = -1;
    while (++i < l.length) { const s = l[i]; this[s.type](s); }
    const m = this.by.c || [];
    for (let j = 0; j < m.length; j++) { const s = m[j]; this[s.type].apply(this, s.args); }
    this.each();
    return this.kind();
  }
  each() {
    for (let i = 0; i < this.parts.length; i++) {
      const part = this.parts[i];
      this[part].apply(this, []);
    }
  }
  kind() {
    const type = this[this.type];
    return typeof type === 'function' ? type.apply(this, []) : type;
  }
  one() {}
  two() {}
  three() {}
  first() {}
  second() {}
  datetime() {}
}
class Sub extends Comp {
  constructor(b) { super(b); this.parts = ['first', 'second']; }
  first() {}
}
module.exports = () => new Sub(new Build().add()).run();
