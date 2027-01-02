// What a function throws that was handed to a helper comes out at the call that handed it, and at no other caller of that
// helper (w_js_a_throw_on_the_spot_goes_to_every_caller). A caller named `_lets` lets an error out, one named `_calm` none.
function w(f: any) { return f() }
function spot_both() { throw new Error('spot') }
export function spot1_calm() { try { w(spot_both) } catch { return 0 } }
export function spot2_calm() { return w(() => 1) }
export function spot3_lets() { return w(spot_both) }
// through two helpers, by a promise, the function in an object, shorthand or member
async function aw(f: any) { const r = await f(); return r }
async function deep(f: any) { return aw(async () => { return f() }) }
function keyed({ task }: any) { return deep(() => task()) }
function member(p: any) { return keyed({ task: p.task }) }
const scoped = (task: any) => keyed({ id: 1, task })
async function far_both() { throw new Error('far') }
export async function far1_calm() { try { await member({ task: () => far_both() }) } catch { return 0 } }
export async function far2_calm() { return await member({ task: () => 1 }) }
export async function far3_calm() { return await scoped(async () => 1) }
export async function far4_lets() { return scoped(far_both) }
// `return g()` of an async function rejects with what g does; no try around the `return` takes it, and an await in it does
async function given_out() { throw new Error('given') }
export async function given1_lets() { return given_out() }
async function past_out() { throw new Error('past') }
export async function past1_lets() { try { return past_out() } catch { return 0 } }
async function taken_caught() { throw new Error('taken') }
export async function taken1_calm() { try { return await taken_caught() } catch { return 0 } }
// the helper itself catches: nothing comes out at who handed it
function held_caught() { throw new Error('held') }
function keeps(f: any) { try { return f() } catch { return 0 } }
export function held1_calm() { return keeps(held_caught) }
function held2_caught() { throw new Error('held2') }
function keeps_far(f: any) { try { return w(f) } catch { return 0 } }
export function held2_calm() { return keeps_far(held2_caught) }
function held3_caught() { throw new Error('held3') }
function keeps_each(xs: any[], f: any) { try { xs.forEach(f) } catch { return 0 } }
export function held3_calm() { return keeps_each([1], held3_caught) }
function held4_caught() { throw new Error('held4') }
function keeps_arrow(xs: any[], f: any) { try { xs.forEach((x) => f(x)) } catch { return 0 } }
export function held4_calm() { return keeps_arrow([1], held4_caught) }
async function held5_caught() { throw new Error('held5') }
async function keeps_late(f: any) { try { return await aw(f) } catch { return 0 } }
export async function held5_calm() { return keeps_late(held5_caught) }
// a promise kept under a name and given back, and one kept in a field
function named<T>(f: () => T) { const r = f(); if (r instanceof Promise) { return r.finally(() => 1) } return r }
async function named_both() { throw new Error('named') }
export async function named1_calm() { try { await named(async () => named_both()) } catch { return 0 } }
export async function named2_calm() { return named(() => 1) }
export async function named3_lets() { const q = named(() => named_both()); return q }
async function chain_out() { throw new Error('chain') }
export async function chain1_lets() { const p = chain_out().then(() => 1); if (!p) return 0; return p }
async function field_caught() { throw new Error('field') }
class Kept {
  p: any = null
  start() { this.p = field_caught() }
  async w() { try { await this.p } catch { return 0 } }
}
export async function field1_calm() { const k = new Kept(); k.start(); await k.w() }
// the row of a table gave the function; the try of who runs a function handed on takes it
async function row_caught() { throw new Error('row') }
it.each([['a', () => row_caught()]] as const)('%s', async (_n: any, read: any) => { try { await aw(read) } catch { return 0 } })
function pass(x: any, iter: any, done: any) { iter(x, (v: any) => done(v)) }
function done_caught() { throw new Error('done') }
export function done1_calm() { pass(1, (x: any, next: any) => { try { next(x) } catch { return 0 } }, () => done_caught()) }
export function done2_calm() { pass(1, (x: any, next: any) => { try { next(x) } catch { return 0 } }, () => 1) }
