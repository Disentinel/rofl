// a table of functions, a list grown by hand, a promise settled elsewhere: how programs keep what they will run
function ran_table() {} const tb = { a: ran_table }
function pick(k) { tb[k]() } pick('a')
function ran_table2() {} const tb2 = { a: ran_table2 }
for (let k in tb2) { const f = tb2[k]; f() }
function ran_awrej() {} (async () => { try { await Promise.reject({ f: ran_awrej }) } catch (e) { e.f() } })()
function ran_deferred() {} class D { constructor() { this.p = new Promise((c) => { this.done = c }) } complete(v) { this.done(v) } }
const d = new D(); d.p.then((f) => f()); d.complete(ran_deferred)
function ran_rejparam() {} new Promise((_, no) => no({ f: ran_rejparam })).then(() => 1, (e) => e.f())
function ran_chain() {} new Promise((_, no) => no({ f: ran_chain })).then(() => 1).catch((e) => e.f())
function ran_obj_pat() {} const q = {}; ({ a: q.g } = { a: ran_obj_pat }); q.g()
function ran_untyped() {} function un(p) { p.then(() => ({ f: ran_untyped })).then((o) => o.f()) } un(Promise.resolve())
function ran_retprom() {} function un2(p) { p.then(() => Promise.resolve(ran_retprom)).then((o) => o()) } un2(Promise.resolve())
function ran_thenarg() {} function un3(p) { return p.then((o) => o) } un3(Promise.resolve(ran_thenarg)).then((f) => f())
function ran_event() {} class Em { on(k, f) { (this.h ??= {})[k] = f } emit(k) { this.h[k]() } } const em = new Em(); em.on('a', ran_event); em.emit('a')
function ran_cbs() {} const cbs = {}; function reg(k, f) { cbs[k] = f } reg('a', ran_cbs); for (const k in cbs) cbs[k]()
function ran_cat() {} [1].concat(ran_cat)[1]() 
function ran_cat2() {} const base = []; const all = base.concat([ran_cat2]); for (const f of all) f()
class App { mws = []; use(f) { this.mws = this.mws.concat(f) } go() { for (const f of this.mws) f() } } function ran_app() {} const ap = new App(); ap.use(ran_app); ap.go()
class App2 { h = {}; use(f) { this.h.s = (this.h.s || []).concat(f) } go() { for (const f of this.h.s) f() } } function ran_app2() {} const ap2 = new App2(); ap2.use(ran_app2); ap2.go()
class App3 { mws = []; use(f) { this.mws = [...this.mws, f] } go() { let i = 0; const next = () => { const f = this.mws[i++]; f(next) }; next() } } function ran_app3() {} const ap3 = new App3(); ap3.use(ran_app3); ap3.go()
function ran_e1() {} class E1 { constructor() { this.h = {} } on(k, f) { this.h[k] = f } emit(k) { this.h[k]() } } const e1 = new E1(); e1.on('a', ran_e1); e1.emit('a')
function ran_e2() {} class E2 { h = {}; on(k, f) { this.h[k] = f } emit(k) { this.h[k]() } } const e2 = new E2(); e2.on('a', ran_e2); e2.emit('a')
function ran_e3() {} class E3 { on(k, f) { this.h ??= {}; this.h[k] = f } emit(k) { this.h[k]() } } const e3 = new E3(); e3.on('a', ran_e3); e3.emit('a')
function ran_e4() {} class E4 { on(k, f) { (this.h ??= {}).x = f } emit() { this.h.x() } } const e4 = new E4(); e4.on('a', ran_e4); e4.emit()
function ran_e5() {} class E5 { on(k, f) { (this.h || (this.h = {}))[k] = f } emit(k) { this.h[k]() } } const e5 = new E5(); e5.on('a', ran_e5); e5.emit('a')
function ran_e6() {} class E6 { h = {}; on(k, f) { (this.h[k] ||= []).push(f) } emit(k) { this.h[k].forEach((f) => f()) } } const e6 = new E6(); e6.on('a', ran_e6); e6.emit('a')
function ran_e7() {} class E7 { h = {}; on(k, f) { if (!this.h[k]) this.h[k] = []; this.h[k].push(f) } emit(k) { for (const f of this.h[k]) f() } } const e7 = new E7(); e7.on('a', ran_e7); e7.emit('a')
function ran_e8() {} class E8 { h = new Map(); on(k, f) { if (!this.h.has(k)) this.h.set(k, []); this.h.get(k).push(f) } emit(k) { for (const f of this.h.get(k)) f() } } const e8 = new E8(); e8.on('a', ran_e8); e8.emit('a')
function ran_e9() {} class E9 { h = Object.create(null); on(k, f) { const l = this.h[k] = this.h[k] || []; l.push(f) } emit(k, ...a) { const l = this.h[k]; if (l) l.slice().map((f) => f.apply(null, a)) } } const e9 = new E9(); e9.on('a', ran_e9); e9.emit('a')
function ran_ea() {} class EA { h = {}; use(f) { this.h.stack = (this.h.stack || []).concat(f) } run() { let i = 0; const next = () => { const f = this.h.stack[i++]; if (f) f(next) }; next() } } const ea = new EA(); ea.use(ran_ea); ea.run()
function ran_e0() {} class E0 { on(k, f) { (this.h ??= {})[k] = f } emit(k) { this.h[k]() } } const e0 = new E0(); e0.on('a', ran_e0); e0.emit('a')
// what stands beside, and is not run
function idle_thrown() {} try { throw { f() {}, g: idle_thrown } } catch (e) { e.f() }
function idle_rejected() {} Promise.reject({ f() {}, g: idle_rejected }).catch((e) => e.f())
function idle_resolved() {} new Promise((yes, no) => no({ f: idle_resolved })).then((o) => o.f(), () => 1)
function idle_place() {} const o30 = {}; [o30.f, o30.g] = [() => 1, idle_place]; o30.f()
function idle_kept() {} const tb3 = { a: idle_kept }; Object.keys(tb3).length
function idle_tagged() {} ((s, f, g) => f())`${() => 1}${idle_tagged}`
function idle_joined() {} const l30 = [() => 1].concat([idle_joined]); l30.length
function idle_proto() {} ({ __proto__: { k() {}, l: idle_proto } }).k()
