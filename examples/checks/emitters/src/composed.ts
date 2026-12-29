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
