class Log { say() { return 1; } }
const first = { log: new Log() }, second = { log: new Log() };
function Context({ server, x = 1 }) { this.server = server; this.x = x; }
function use(c) { c.server.log.say(); }
use(new Context({ x: 1, server: first }));
class Reply { constructor(o) { this.server = o.server; } }
const p = new Reply({ server: second });
p.server.log.say();
