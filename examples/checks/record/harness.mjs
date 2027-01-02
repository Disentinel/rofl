// not recorded, as a package that runs tests is not
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url), lib = require('./src/auth.js'), test = require('./src/auth.test.js');
const req = {}; test.dress(req); lib.authenticate(req);
const log = console.log; test.silent(); lib.report('x'); console.log = log;
lib.go(); lib.make('plain').succeed(); lib.meet(lib.wear({}));
// after each of these nothing recorded may be left open: `by_the_timer` is run by this file and by nobody else
const open = require('./src/left-open.js'), xs = [];
const emitter = new open.Fault(); emitter.emit('later'); open.by_the_timer();
try { new open.Refused(); } catch {}
open.by_the_timer();
const read = open.reads(open.steps(), xs); open.by_the_timer(); await read;
open.by_the_timer(); await open.reads(open.sync, xs);
if (xs.join() !== '1,2,3') throw new Error(`for await read ${xs}`);
// the host, some of it with a test's own in its place, as tests put it there
const host = require('./src/host.js'), error = console.error, now = Date.now, put = process.stdout.write;
console.error = () => {}; host.say(); console.error = error;
Date.now = () => 0; host.stamp(); Date.now = now;
process.stdout.write = () => true; host.write(); process.stdout.write = put;
for (const f of ['clock', 'a_day', 'whole', 'dice', 'bytes', 'here']) host[f]();
for (const f of ['rest', 'key', 'start']) await host[f]();
const hear = () => {}; host.hear(hear); process.off('SIGUSR2', hear);
const server = require('node:http').createServer((_, res) => res.end()).listen(0, '127.0.0.1');
await new Promise((yes) => server.once('listening', yes));
await new Promise((yes) => host.ask(server.address().port, yes)); server.close();
