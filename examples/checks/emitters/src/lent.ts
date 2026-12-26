// what a function does with a thing that is not its own is said at the call: a thing that may not be there, one that a
// function of its own lends it, one that stands in a list it keeps, a method each heir says in its own way
class Timing { begin() { console.log(1); } }
export class Bell {
  private readonly timing?: Timing;
  constructor(options?: { name?: string }) { this.timing = options?.name ? new Timing() : undefined; }
  ring_open() { this.timing?.begin(); }
}
export function ringNamed_open() { new Bell({ name: 'a' }).ring_open(); }
export function ringPlain_open() { new Bell().ring_open(); }

interface Provider { remove(path: string): Promise<void>; }
class Remote implements Provider { async remove(path: string) { await fetch(path); } }
class Printed implements Provider { async remove(path: string) { console.log(path); } }
export class Files {
  private readonly providers = new Map<string, Provider>();
  register_none(scheme: string, p: Provider) { this.providers.set(scheme, p); }
  private async find_none(scheme: string) { const p = this.providers.get(scheme); if (!p) { throw new Error(scheme); } return p; }
  private writable_none(p: Provider) { return p; }
  async remove_open(scheme: string, path: string) {
    const p = this.writable_none(await this.find_none(scheme));
    await p.remove(path);
  }
}
export function startFiles_none() { const f = new Files(); f.register_none('r', new Remote()); f.register_none('p', new Printed()); return f; }
export async function removeOne_open() { await startFiles_none().remove_open('p', '/a'); }
// one it lends itself is known whole
export class Solo {
  private readonly remote = new Remote();
  private own_none() { return this.remote; }
  async remove_net() { await this.own_none().remove('/b'); }
}
export function removeSolo_net() { return new Solo().remove_net(); }

interface Logger { say(): void; }
let current: Logger | undefined;
export function setLogger_none(l: Logger) { current = l; }
function getLogger_none() { return current; }
export function startLoggers_none() { setLogger_none({ say() { fetch('/log'); } }); setLogger_none({ say() { console.log('said'); } }); }
export function change_open() { getLogger_none()?.say(); }

abstract class Shape { protected abstract paint(): void; draw_open() { this.paint(); } }
class Round extends Shape { protected paint() { fetch('/round'); } }
class Flat extends Shape { protected paint() { console.log('flat'); } }
export function drawBoth_open() { new Round().draw_open(); new Flat().draw_open(); }

interface Observer { end(): void; }
export class Turn {
  private readonly waiting: { observer: Observer; at: number }[] = [];
  add_none(observer: Observer) { this.waiting.push({ observer, at: 1 }); }
  finish_open() {
    const waiting = this.waiting;
    for (let i = 0; i < waiting.length; i++) { const { observer } = waiting[i]; observer.end(); }
  }
}
export function runTurn_open() {
  const t = new Turn(); t.add_none({ end() { fetch('/end'); } }); t.add_none({ end() { console.log('end'); } }); t.finish_open();
}

// where a field was filled through a method, a read of the field does not run it again
class Box { size() { return 1; } }
export class Keeps {
  private readonly box = this.keep_stdout(new Box());
  private keep_stdout<T>(x: T) { console.log('kept'); return x; }
  size_none() { return this.box.size(); }
}
export function sizeKept_none(k: Keeps) { return k.size_none(); }
export function makeKept_stdout() { return new Keeps(); }

// what is said of a function nobody would otherwise hear of: a setter, the fields a constructor works out, a function of
// another's, a promise nobody waits for here
export class Slot {
  private held?: { close(): void };
  set value(v: { close(): void } | undefined) { this.held?.close(); this.held = v; }
  clear_open() { this.value = undefined; }
}
export function fillSlot_open() { const s = new Slot(); s.value = { close() { fetch('/held'); } }; s.value = { close() { console.log('held'); } }; s.clear_open(); }
function stamp_net() { fetch('/stamp'); return 1; }
export class Stamped_net { readonly at = stamp_net(); constructor(readonly name: string) {} }
export function makeStamped_net() { return new Stamped_net('a'); }
export class Watch { constructor(private readonly clock: { now(): number }) {} read_handed() { return this.clock.now(); } }
export function makeWatch_none() { return new Watch({ now() { console.log('now'); return 1; } }); }
export function readWatch() { return makeWatch_none().read_handed(); }
export class Log {
  private written: Promise<void> = Promise.resolve();
  write_open() { this.written = this.written.then(() => { fetch('/written'); }); }
}
export function writeLog_open() { new Log().write_open(); }
export async function idle_open(log: { written: Promise<void> }) { await log.written; }
// what it was handed is not known whole either
export class Queue { constructor(private readonly delay: () => number) {} next_open() { return this.delay(); } }
export function startQueue(clock: { now(): number }) { return new Queue(() => clock.now()).next_open(); }
