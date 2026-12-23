// functions kept in a list and run from it
const anyOf = (...ms) => (a) => ms.some((m) => check(m, a));
const check = (m, a) => (m.match ? m.match(a) : m(a));
const even = (x) => x % 2 === 0, big = (x) => x > 9;
module.exports = () => { anyOf(even, big)(11); };
