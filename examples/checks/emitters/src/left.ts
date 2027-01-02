// Who leaves a handler with an object he made, and has the object run what was left, does what the handler does; the object,
// which takes it out under another name, runs one of many. The object comes from a call and goes along a chain.
import { writeSync } from 'node:fs';

type Step = (shop: Shop) => unknown;

class Checks {
  list: Step[] = [];
  constructor(public shop: Shop) {}
  add(steps: Step | Step[]): Shop {
    this.list.push(...[steps].flat());
    return this.shop;
  }
  run() {
    const check = this.list.shift();
    check?.(this.shop);
  }
}

class Desk {
  orders: Record<string, { step: Step; before: Step[] }> = {};
  put(name: string, step: Step, before: Step[]) {
    this.orders[name] = { step, before };
  }
  take(name: string, shop: Shop) {
    const order = this.orders[name];
    for (const b of order.before) b(shop);
    const step = order.step;
    return step(shop);
  }
}

class Shop {
  desk = new Desk();
  checks = new Checks(this);
  order(name: string, step: Step, before: Step[] = []): this {
    this.desk.put(name, step, before);
    return this;
  }
  check(steps: Step | Step[]): Shop {
    return this.checks.add(steps);
  }
  open(name: string) {
    this.checks.run();
    return this.desk.take(name, this);
  }
}

const shop = () => {
  const made = new Shop();
  return made;
};
const says = (word: string) => () => { writeSync(1, word); };

export function leftOne_net() {
  return shop().order('a', () => fetch('http://left')).open('a');
}

export function leftNamed_stdout() {
  const s = shop();
  s.order('b', () => { writeSync(1, 'b'); });
  return s.open('b');
}

export function leftListed_both() {
  return shop().order('c', () => 1, [says('c'), () => fetch('http://listed')]).open('c');
}

export function leftByHelper_both() {
  return shop().check([() => fetch('http://check')]).order('d', () => { writeSync(1, 'd'); }).open('d');
}

export function leftInTurn_net() {
  return shop().order('e', (s) => { s.check(() => fetch('http://turn')); }).open('e');
}

export function leftNothing_none() {
  return shop().order('f', () => 2).open('f');
}

export function leftUnopened_none() {
  return shop().order('g', () => fetch('http://never'));
}
