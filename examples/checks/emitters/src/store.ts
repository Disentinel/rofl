// a store runs what it was handed: which of them, only who filled this very store knows, so the store is said to do none of
// it, nor is who empties another one; the model names the call instead
interface Closes { close(): void; }
class Log implements Closes { close() { console.log('closed'); } }
class Link implements Closes { close() { fetch('/close'); } }
export class Store {
  private readonly kept: Closes[] = [];
  add(c: Closes) { this.kept.push(c); }
  empty_open() { for (const c of this.kept) { c.close(); } }
}
export function closeLog_open() { const s = new Store(); s.add(new Log()); s.empty_open(); }
export function closeLink_open() { const s = new Store(); s.add(new Link()); s.empty_open(); }
// the promises of others, waited for in one place
async function pushed() { await fetch('/pushed'); }
async function noted() { console.log('noted'); }
export async function settle_open(p: Promise<void>) { await p; }
export function start_both() { settle_open(pushed()); settle_open(noted()); }
