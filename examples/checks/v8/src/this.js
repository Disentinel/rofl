// what `this` is: a method, call/apply/bind, an arrow, a static, a callback handed its receiver, a getter
function who() { return this.name; }
const ann = { name: 'ann', who, arrow: () => 'none', nested() { return [1].map(() => this.name)[0]; } };
const bob = { name: 'bob' };
use('method', ann.who());
use('call', who.call(bob));
use('apply', who.apply(ann, []));
use('bind', who.bind(bob)());
const bound = who.bind(ann);
use('boundLater', bound());
use('boundTwice', who.bind(ann).bind(bob)());
use('arrowThis', ann.nested());
use('thisArg', [1].map(function () { return this.name; }, bob)[0]);
[1].forEach(function () { use('forEachThis', this.name); }, ann);
use('borrowed', ann.who.call(bob));
class Shape {
  static kind = 'shape';
  static make() { return new this(); }
  static label() { return this.kind; }
  constructor() { this.side = 4; this.say = this.say.bind(this); this.arrow = () => this.side; }
  say() { return this.side; }
  get twice() { return this.side + 0; }
  chain() { return this; }
}
class Round extends Shape { static kind = 'round'; constructor() { super(); this.side = 0; } onlyRound() { return 'round!'; } }
use('staticThis', Shape.label());
use('staticThisSub', Round.label());
use('newThis', Round.make().onlyRound());
use('newThisBase', Shape.make().side);
const { say } = new Shape();
use('ctorBound', say());
const { arrow } = new Shape();
use('fieldArrow', arrow());
use('chain', new Shape().chain().chain().side);
function Old(v) { this.v = v; }
Old.prototype.get = function () { return this.v; };
use('protoMethod', new Old('old').get());
function OldKid(v) { Old.call(this, v); }
OldKid.prototype = Object.create(Old.prototype);
use('protoKid', new OldKid('kid').get());
use('reflectApply', Reflect.apply(who, bob, []));
function add(a, b) { return this[a] ?? b; }
use('callArgs', add.call({ k: 'kv' }, 'k', 'z'));
use('applyArgs', add.apply({}, ['k', 'zz']));
use('bindArgs', add.bind({ k: 'kb' }, 'k')('q'));
