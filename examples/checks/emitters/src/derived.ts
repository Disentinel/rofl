// a value worked out by a function it was made with, through a maker: `derived(f)`
class Derived {
  private value: any;
  constructor(public readonly compute: () => any) {}
  get() { if (!this.value) { this._again(); } return this.value; }
  private _again() { this.value = this.compute(); }
}
export function derived(compute: () => any) { return new Derived(compute); }
class Auto { constructor(private readonly run: () => void) { this.again(); } again() { this.run(); } }
export function autorun(run: () => void) { return new Auto(run); }
export function watch_stdout() { autorun(() => { console.log('w'); }); }
export function watchName_none() { autorun(() => { 1 + 1; }); }
class Sequencer {
  private current: Promise<any> = Promise.resolve();
  queue(task: () => Promise<any>): Promise<any> { return this.current = this.current.then(() => task(), () => task()); }
  then(task: () => Promise<any>): Promise<any> { return this.current.catch(() => {}).then(task); }
}
async function push_net() { await fetch('/push'); }
async function note_stdout() { console.log('n'); }
export class View {
  private readonly size = derived(() => { console.log('size'); return 1; });
  private readonly name = derived(() => 'name');
  private readonly jobs = new Sequencer();
  size_stdout() { return this.size.get(); }
  name_none() { return this.name.get(); }
  async send_net() { await this.jobs.queue(() => push_net()); }
  async say_stdout() { await this.jobs.queue(() => note_stdout()); }
  async sendThen_net() { await this.jobs.then(() => push_net()); }
}
export function build_none() { const v = new View(); v.name_none(); return v; }
export async function both() { const v = build_none(); v.size_stdout(); await v.send_net(); await v.say_stdout(); await v.sendThen_net(); }

// a function made around the one it was handed runs it for whoever calls that function, not for every other so made
function onceOf<T>(f: () => T): () => T { let v: T | undefined; return () => v ??= f(); }
const savedOnce = onceOf(() => fetch('/once'));
const notedOnce = onceOf(() => console.log('once'));
const quietOnce = onceOf(() => 1);
export function saveOnce_net() { savedOnce(); }
export function noteOnce_stdout() { notedOnce(); }
export function quiet_none() { quietOnce(); }
export function makeOnce_none() { return onceOf(() => fetch('/unused')); }
function produceOf(recipe: (d: any) => void) {
  return function curried(base: any) { return runWith(base, (d) => recipe.call(null, d)); };
}
function runWith(base: any, f: (d: any) => void) { f(base); return base; }
const drawn = produceOf(() => { console.log('drawn'); });
const still = produceOf((d) => { d.x = 1; });
export function draw_stdout() { drawn({}); }
export function still_none() { still({}); }
export function each_stdout() { [1, 2].forEach(drawn); }
function useStore(load: () => Promise<any>) { const again = () => { load(); }; return { again, size: () => 1 }; }
export function pull_net() { const { again } = useStore(() => fetch('/pull')); again(); }
export function pullQuiet_none() { const s = useStore(async () => 1); s.again(); }
export function sizeOnly_none() { const s = useStore(() => fetch('/size')); s.size(); }

// a method taken off its object, bound to it and run from a queue
class Effect { constructor(public fn: () => void) {} run() { return this.fn(); } }
const queue: (() => void)[] = [];
export function plan_none() { const e = new Effect(() => { console.log('planned'); }); queue.push(e.run.bind(e)); }
export function flush_stdout() { for (const job of queue) job(); }
export function direct_net() { const e = new Effect(() => { fetch('/direct'); }); const run = e.run.bind(e); run(); }

// a getter runs it for the object it is read of
class Lazy<T> {
  private _value?: T; private _did = false;
  constructor(private readonly executor: () => T) {}
  get value(): T { if (!this._did) { this._value = this.executor(); this._did = true; } return this._value!; }
}
export class Lines {
  private readonly page = new Lazy(() => fetch('/page'));
  private readonly title = new Lazy(() => 'title');
  readonly log = new Lazy(() => { console.log('log'); return 1; });
  readonly size = derived(() => { console.log('size'); return 1; });
  page_net() { return this.page.value; }
  title_none() { return this.title.value; }
}
export function size_stdout() { return new Lines().size.get(); }
export function log_stdout() { return new Lines().log.value; }
class Spare { readonly kept = new Lazy(() => { process.exit(1); }); }
