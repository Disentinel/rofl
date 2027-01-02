// Whoever waits for an app waits for one of the handlers put into some app, not for each of them.
import { writeSync } from 'node:fs';

type Handler = () => unknown;

class App {
  handlers: Handler[] = [];
  use(h: Handler) {
    this.handlers.push(h);
  }
  request(i: number) {
    const h = this.handlers[i];
    return h();
  }
}

const guard = (opts: { check: () => void }) => () => {
  opts.check();
};

export async function waitsOwn_net() {
  const app = new App();
  app.use(() => new Promise((resolve) => { fetch('http://a').then(resolve); }));
  await app.request(0);
}

export async function waitsQuiet_none() {
  const app = new App();
  app.use(() => 'text');
  await app.request(0);
}

export async function waitsGuarded_stdout() {
  const app = new App();
  app.use(guard({ check: () => { writeSync(1, 'x'); } }));
  await app.request(0);
}

const ask = (app: App) => app.request(0);

export async function lendsIt_stdout() {
  const app = new App();
  app.use(() => { writeSync(1, 'y'); });
  await ask(app);
}

// `next` gives back `done()` on its last turn, and does more on every other: it is no `done()`.
class Runner {
  hook(fn: () => void) {
    writeSync(1, 'z');
    fn();
  }
  hooks(names: string[], done: () => void) {
    const next = (name?: string): void => {
      if (!name) return done();
      this.hook(() => next(names.pop()));
    };
    next(names.pop());
  }
}

export function runsHooks_stdout() {
  new Runner().hooks(['a', 'b'], () => {});
}

// What others left with an object, called there under a name or a cast: which of them it is, nobody says.
class Jobs {
  jobs: Handler[] = [];
  found: unknown;
  add(job: Handler) {
    this.jobs.push(job);
  }
  onFound(f: unknown) {
    this.found = f;
  }
  next_handed() {
    const job = this.jobs.shift()!;
    job();
  }
  tell_handed() {
    (this.found as Handler)();
  }
}

const jobs = new Jobs();

export function leavesTwo_none() {
  jobs.add(() => { fetch('http://b'); });
  jobs.add(() => { writeSync(1, 'j'); });
  jobs.onFound(() => { fetch('http://c'); });
  jobs.onFound(() => { writeSync(1, 'f'); });
}

export function runsNext_none() {
  jobs.next_handed();
}

export function tellsFound_none() {
  jobs.tell_handed();
}

// An arrow that gets ready and then gives back what its function was handed is that function, by each caller its own.
let turn = '';
const hold = <T>(f: () => T) => f();

function inTurn<T>(name: string, task: () => T): T {
  return hold(() => {
    if (!name) {
      turn = String(Object.keys(turn));
    }
    turn = name.trim();
    return task();
  });
}

export function turnAsks_net() {
  return inTurn('a', () => fetch('http://turn'));
}

export function turnSays_stdout() {
  return inTurn('b', () => { writeSync(1, 't'); });
}

export async function turnFails_none() {
  await inTurn('c', async () => { throw new Error('mine'); });
}

export async function turnFine_none() {
  try {
    return await inTurn('d', async () => 1);
  } catch (e) {
    return e;
  }
}
