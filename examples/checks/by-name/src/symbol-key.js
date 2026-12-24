// a member kept under a symbol another file made
const { kGo, kRun, kEnd } = require('./symbols');
class Base { open() { return this[kRun](); } }
class Client extends Base {
  constructor() { super(); this[kGo] = (x) => step(x); this[kEnd] = new Parser(); }
  [kRun]() { return 1; }
}
class Parser { finish() { return 2; } }
function step(x) { return x; }
function resume(client) { client[kGo](1); client[kEnd].finish(); }
module.exports = () => { const c = new Client(); c.open(); resume(c); };
