// a function kept in a list of pairs and taken out by its place; `idle_` ones stand at another place and are never run
function ran_said() {} function ran_given() {} function ran_pushed() {} function ran_mapped() {}
function ran_kept() {} function ran_routed() {} function ran_rest() {}
function idle_said() {} function idle_pushed() {} function idle_kept() {}

const [a, b] = [idle_said, ran_said]
b()
function pair(f: () => void) { return ['k', f] as const }
const [, given] = pair(ran_given)
given()
const rows: any[] = []
rows.push([idle_pushed, ran_pushed])
for (const [k, f] of rows) f()
;[['k', ran_mapped]].forEach(([k, f]: any) => f())
class Table {
  rows: any[] = []
  add(k: any, f: any) { this.rows.push([k, f]) }
  run() { for (const [k, f] of this.rows) f() }
}
const t = new Table()
t.add(idle_kept, ran_kept)
t.run()
class Router {
  routes: any[] = []
  on(path: string, f: any) { this.routes.push([path, [f, {}]]) }
  match(path: string) {
    const found: any[] = []
    for (let i = 0; i < this.routes.length; i++) {
      const [p, handler] = this.routes[i]
      if (p === path) found.push([handler, 1])
    }
    return [found]
  }
}
const r = new Router()
r.on('/', ran_routed)
r.match('/')[0][0][0][0]()
const [first, ...others] = [idle_said, ran_rest]
others[0]()
// the rest of a list that a parameter took apart; gone through whole it is asked as the whole list, so `head` is not said idle
function ran_place() {} function ran_each() {} function idle_first() {} function head() {}
function place([first, ...others]: any) { others[0]() }
place([idle_first, ran_place])
function each([first, ...others]: any) { others.forEach((f: any) => f()) }
each([head, ran_each])
