import utils from './utils.cjs';
import { castArray } from './utils.cjs';
import K from './keep.cjs';
const { isNum } = utils;
const table = { one: () => 1, two: () => 2 };
const frozen = Object.freeze({ red: () => 3, blue: () => 4 });
class Base { copy() { return new this.constructor(this.x); } }
class Kid extends Base { constructor(x) { super(); this.x = x; } go() { return this.x; } }
export function main(k) {
  castArray(1);
  isNum(2);
  utils.isNum(3);
  new K(1).run();
  const t = table[k];
  t();
  table[k]();
  frozen[k === 'one' ? 'red' : k]();
  new Kid(2).copy().go();
}
main('one');
