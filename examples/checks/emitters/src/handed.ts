import { clock } from 'nowhere-known';
import { mystery } from 'mystery-pkg';

export class Later {
  constructor(private f: () => unknown) { this.f = f; }
  next() { return this.f(); }
}
class Lost extends Error {}
class Told extends Error { constructor(m: string) { super(m); } }

function runs(f: () => unknown) { return f(); }
function once(f: () => unknown) { let d: unknown; return () => { if (!d) d = f(); return d; }; }

export function handsNew_open() { return new Later(() => clock.now()).next(); }
export function handsArg_open() { return runs(() => mystery()); }
export function handsMade_open() { const g = once(() => mystery()); return g(); }
export function callsThat_open() { return handsArg_open(); }
export async function waits_open() { await runs(async () => mystery()); }
export function handsPure_none() { return runs(() => 1); }
export function handsNewPure_none() { return new Later(() => 1).next(); }

export function builtins_none(rows: Map<string, string[]>, n: number) {
  return rows.get('a')!.map((x) => x.trim()).join(',') + (n >>> 0).toString(16);
}
export function throws_none(): never { throw new Lost('gone'); }
export function tells_none(): never { throw new Told('gone'); }
export function eachIsHanded_open(xs: string[], f: (x: string) => string) { return xs.map(f); }

export function asksParam(x: any) { return x.go(); }
export function asksBare(f: any) { return f(); }
export function asksResult(x: any) { return x.make()(); }
export function asksNothing(xs: string[]) { return xs.join(','); }
