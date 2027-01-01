// what a class keeps or lends reaches the one who runs it: a list a method gives out and another function reads by place, a helper lent `this`,
// a callback handed the object, a private method that gives out a field, a method named by its prototype, a stream's own `_final`, assert.throws
const assert = require('node:assert');
const { Writable, Duplex } = require('node:stream');

class ByPlace { list = []; add(x) { this.list.push(x); return this; } all() { return this.list; } }
const first = (l) => { if (l.length === 1) { const q = l[0]; if (!q.make) return 0; return q.make(); } return 0; };
first(new ByPlace().add({ make() { hit('by place'); } }).all());

class PastTest { list = []; add(x) { this.list.push(x); return this; } all() { return this.list; } }
const each = (l) => { for (const q of l) q.make(); };
const tested = (b) => { const s = b.all(); if (Array.isArray(s)) return each(s); return 1; };
tested(new PastTest().add({ make() { hit('each past isArray'); } }));

class Lent { list = []; fill() { build.call(this); return this; } all() { return this.list; } }
function build() { this.list.push({ make() { hit('lent this'); } }); }
new Lent().fill().all()[0].make();

class Runner { own() { hit('handed the object'); } through() { return this.ensure(ready); } ensure(cb) { return cb(this); } }
function ready(runner) { return runner.own(); }
new Runner().through();

const KEPT = Symbol('kept');
class Agent { go() { hit('private gives a field'); return 'gone'; } }
class Env { constructor() { this[KEPT] = new Agent(); } #pick() { return this[KEPT]; } go() { const a = this.#pick(); return a.go(); } }
use('private gives a field', new Env().go());

class Model {} Model.prototype.save = function () { hit('prototype apply'); return this; };
class User {} User.prototype.save = function () { return Model.prototype.save.apply(this, arguments); };
new User().save();

const { assign } = Object;
const target = {}; assign(target, { late() { hit('taken assign'); } }); target.late();

function duplex() { const d = new Duplex(); d._final = function (done) { hit('_final put on'); done(); }; return d; }
duplex().end();
new Writable({ final(done) { hit('final in options'); done(); } }).end();

assert.throws(() => { hit('assert.throws'); throw new Error('x'); });
assert.doesNotThrow(() => { hit('assert.doesNotThrow'); });
