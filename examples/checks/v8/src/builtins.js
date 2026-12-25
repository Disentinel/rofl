// classes over the engine's own
class Stack extends Array { top() { return this[this.length - 1]; } }
const st = new Stack(); st.push('s1'); st.push('s2');
use('arrTop', st.top()); use('arrLen', st.length); use('arrFirst', st[0]);
class Reg extends Map { must(k) { if (!this.has(k)) throw new Error('no ' + k); return this.get(k); } }
const rg = new Reg(); rg.set('k', 'rv'); use('mapMust', rg.must('k'));
try { rg.must('z'); } catch (e) { use('mapThrow', e.message); }
class HttpError extends Error { constructor(status, msg) { super(msg); this.status = status; this.name = 'HttpError'; } }
try { throw new HttpError(404, 'gone'); } catch (e) { use('errStatus', e.status); use('errMsg', e.message); use('errName', e.name); use('errIs', e instanceof HttpError); use('errIsBase', e instanceof Error); }
const wrap = new Error('outer', { cause: 'why' }); use('cause', wrap.cause);
class Emitter { constructor() { this.h = {}; } on(k, f) { (this.h[k] ||= []).push(f); return this; } emit(k, ...a) { for (const f of this.h[k] || []) f(...a); } }
const em = new Emitter(); em.on('a', (v) => use('emitA', v)).on('b', (v) => use('emitB', v)); em.emit('a', 'ea'); em.emit('b', 'eb');
class Temp { static #count = 0; static make() { Temp.#count++; return new Temp(); } #v = 'pv'; get v() { return this.#v; } set v(x) { this.#v = x; } static { this.ready = 'yes'; } has(o) { return #v in o; } }
const t = Temp.make(); use('privGet', t.v); t.v = 'pw'; use('privSet', t.v); use('staticBlock', Temp.ready); use('privIn', t.has(t));
class Node2 { constructor(v, next) { this.v = v; this.next = next; } *[Symbol.iterator]() { let n = this; while (n) { yield n.v; n = n.next; } } }
const ln = new Node2('n1', new Node2('n2', null)); use('nextV', ln.next.v); use('nextNull', ln.next.next);
for (const v of new Node2('only', null)) use('iterOwn', v);
const abs = { hello() { return 'h' + this.who(); } }; const conc = Object.assign(Object.create(abs), { who: () => 'w' }); use('template', conc.hello());
class A { who() { return 'A'; } say() { return this.who(); } } class B extends A { who() { return 'B'; } } class C extends A { }
use('dispatchB', new B().say()); use('dispatchC', new C().say());
class D extends B { who() { return super.who(); } } use('superUp', new D().say());
use('protoName', Object.getPrototypeOf(new B()) === B.prototype); use('ctorIs', new B().constructor === B);
use('symbolTag', Object.prototype.toString.call([]));
const bound = new A().say.bind({ who: () => 'bw' }); use('rebound', bound());
