// what a store of Node runs, `storage.run(store, f)`, throws where it was run, each function handed through the same helpers
// at the place of its own caller. (A promise goes by its caller; a throw on the spot goes to every caller of the helper,
// w_js_a_throw_on_the_spot_goes_to_every_caller, so those stand in helpers of their own)
import { AsyncLocalStorage } from 'node:async_hooks'

const held = new AsyncLocalStorage<number>()
async function within(n: number, f: () => unknown) { return held.run(n, () => f()) }
async function twice(n: number, f: () => unknown) {
  return within(n, () => {
    if (n > 1) return within(n - 1, async () => { return f() })
    return f()
  })
}

async function stored_out() { throw new Error('out') }
export async function runs() { return await twice(2, async () => { await stored_out() }) }

async function stored_caught() { throw new Error('caught') }
export async function guards() { try { return await twice(1, async () => { await stored_caught() }) } catch { return 0 } }
export async function harmless() { return twice(1, async () => 1) }

function outside_caught() { throw new Error('exit') }
export function leaves() { try { held.exit(outside_caught) } catch { return 0 } }

function here_caught() { throw new Error('here') }
function at_once(f: () => unknown) { return (() => f())() }
export function calls() { try { at_once(here_caught) } catch { return 0 } }
