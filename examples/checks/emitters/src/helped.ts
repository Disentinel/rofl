// What others left lies in a list of a helper, `this.checks.list`: who takes it out and runs it runs one of many, and only
// the one who left it there and had it run does what it does.
import { writeSync } from 'node:fs';

type Step = (shop: Shop) => unknown;
type Job = { run: Step; word: string };

class Checks {
  list: Step[] = [];
  jobs: Job[] = [];
  named = new Map<string, Step>();
  add(step: Step) {
    this.list.push(step);
  }
  name(word: string, step: Step) {
    this.named.set(word, step);
  }
  put(job: Job) {
    this.jobs.push(job);
  }
  take(): Step | undefined {
    return this.list.shift();
  }
}

class Shop {
  checks = new Checks();
  check(step: Step): this {
    this.checks.add(step);
    return this;
  }
  name(word: string, step: Step): this {
    this.checks.name(word, step);
    return this;
  }
  job(word: string, run: Step): this {
    this.checks.put({ word, run });
    return this;
  }
  each() {
    for (const c of this.checks.list) c(this);
  }
  first() {
    this.checks.list.shift()?.(this);
  }
  held() {
    const list = this.checks.list;
    const c = list.pop();
    c?.(this);
  }
  taken() {
    const c = this.checks.take();
    c?.(this);
  }
  jobFirst() {
    const job = this.checks.jobs.shift();
    job?.run(this);
  }
  jobParts() {
    const { run } = this.checks.jobs.pop()!;
    run(this);
  }
  jobEach() {
    for (const job of this.checks.jobs) job.run(this);
  }
  called(word: string) {
    const c = this.checks.named.get(word);
    c?.(this);
  }
}

const shop = () => new Shop();

export function helpedEach_net() {
  shop().check(() => fetch('http://each')).each();
}

export function helpedEach_stdout() {
  shop().check(() => { writeSync(1, 'each'); }).each();
}

export function helpedFirst_net() {
  shop().check(() => fetch('http://first')).first();
}

export function helpedFirst_stdout() {
  shop().check(() => { writeSync(1, 'first'); }).first();
}

export function helpedHeld_net() {
  shop().check(() => fetch('http://held')).held();
}

// (what a method of the helper takes out is not followed yet, and said to be unknown: w_js_a_list_of_a_helper_filled_or_emptied_across_it)
export function helpedTaken_open() {
  shop().check(() => { writeSync(1, 'taken'); }).taken();
}

export function helpedCalled_net() {
  shop().name('a', () => fetch('http://called')).called('a');
}

export function helpedCalled_stdout() {
  shop().name('b', () => { writeSync(1, 'called'); }).called('b');
}

export function jobFirst_net() {
  shop().job('a', () => fetch('http://job-first')).jobFirst();
}

export function jobParts_stdout() {
  shop().job('b', () => { writeSync(1, 'parts'); }).jobParts();
}

export function jobEach_net() {
  shop().job('c', () => fetch('http://job-each')).jobEach();
}

export function helpedNothing_none() {
  const s = shop();
  s.check(() => 1);
  s.each(); s.first(); s.held(); s.taken(); s.called('c');
  s.job('d', () => 2); s.jobFirst(); s.jobParts(); s.jobEach();
}

// nobody runs it: leaving is not doing
export function helpedLeft_none() {
  return shop().check(() => fetch('http://never'));
}
