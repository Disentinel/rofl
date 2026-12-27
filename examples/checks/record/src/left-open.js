// what a recorder must close by itself: a constructor below another, and a `for await`, whose waits no `await` says
const { EventEmitter } = require('node:events');
class Base extends EventEmitter { constructor(name) { super(); this.name = name; } }
class Fault extends Base { constructor() { super('fault'); this.on('later', heard); } }
class Refused extends Base { constructor() { super('refused'); throw new Error('refused'); } }
function heard() {}
async function* steps() { yield 1; yield 2; }
const sync = { *[Symbol.iterator]() { yield Promise.resolve(3); } };
async function reads(xs, seen) { for await (const x of xs) seen.push(note(x)); return seen; }
function note(x) { return x; }
function by_the_timer() { by_nobody(); }
function by_nobody() {}
module.exports = { Fault, Refused, steps, sync, reads, by_the_timer };
