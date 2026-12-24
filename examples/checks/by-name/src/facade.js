// methods made in a loop over names another file holds; arguments handed on whole
const names = require('./names');
class Q {
  alpha() {}
  beta() {}
}
const k = { q() { return new Q(); } };
for (let i = 0; i < names.length; i++) {
  const m = names[i];
  k[m] = function () {
    const b = this.q();
    return b[m].apply(b, arguments);
  };
}
class In {
  constructor(a, b) { this.b = b; }
  go() { return this.b.hit(); }
}
class Hit { hit() {} }
const mk = { make(b) { return new In(this, ...arguments); } };
module.exports = () => {
  k.alpha(1);
  k.beta(2);
  mk.make(new Hit()).go();
};
