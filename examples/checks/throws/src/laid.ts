// a promise put into the list a function was handed, and waited for by who holds the list
async function late_caught() { throw new Error('late') }
const lay = (list: unknown[]) => { list.unshift('', late_caught()) }
const all = async (list: unknown[]) => { const got = await Promise.all(list); return got.join() }
export async function page() { const list: unknown[] = ['']; lay(list); try { return await all(list) } catch { return '' } }
