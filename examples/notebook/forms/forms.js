// each `ran_` function is handed on by one form of the language and run where it arrives; `idle_` stands beside one and is never run
function ran_tag(s, ...v) { v[0]() } function ran_tag_value() {}
ran_tag`a${ran_tag_value}b`
function ran_yield() {} function* g1() { yield ran_yield } for (const f of g1()) f()
function ran_yield_star() {} function* g2() { yield* [ran_yield_star] } for (const f of g2()) f()
function ran_next() {} const it = (function* () { yield ran_next })(); it.next().value()
function ran_sent() {} function* g3() { const f = yield 1; f() } const i3 = g3(); i3.next(); i3.next(ran_sent)
function ran_default() {} function d1(f = ran_default) { f() } d1()
function ran_pat_default() {} function d2({ f = ran_pat_default } = {}) { f() } d2()
function ran_arr_default() {} const [ad = ran_arr_default] = []; ad()
function ran_optional() {} const o1 = { m: ran_optional }; o1?.m?.()
function ran_nullish() {} let n1; n1 ??= ran_nullish; n1()
function ran_or() {} let n2 = null; n2 ||= ran_or; n2()
function ran_and() {} let n3 = 1; n3 &&= ran_and; n3()
function ran_comma() {} (0, ran_comma)()
function ran_cond() {} function ran_cond2() {} for (const c of [true, false]) (c ? ran_cond2 : ran_cond)()
function ran_static() {} class S1 { static m = ran_static; static { this.m() } }
function ran_block() {} class S2 { static { ran_block() } }
function ran_private() {} class P1 { #f = ran_private; go() { this.#f() } } new P1().go()
function ran_private_method() {} class P2 { #m() { ran_private_method() } go() { this.#m() } } new P2().go()
function ran_getter() {} const o2 = { get f() { return ran_getter } }; o2.f()
function ran_in_getter() {} const o3 = { get f() { ran_in_getter(); return 1 } }; o3.f
function ran_in_setter() {} const o4 = { set f(v) { ran_in_setter() } }; o4.f = 1
function ran_set_value() {} const o5 = { set f(v) { v() } }; o5.f = ran_set_value
function ran_iter() {} const o6 = { [Symbol.iterator]() { ran_iter(); return [][Symbol.iterator]() } }; for (const x of o6) x
function ran_iter_spread() {} const o7 = { *[Symbol.iterator]() { ran_iter_spread() } }; [...o7]
function ran_iter_value() {} const o8 = { *[Symbol.iterator]() { yield ran_iter_value } }; for (const f of o8) f()
function ran_iter_pat() {} const o9 = { *[Symbol.iterator]() { yield ran_iter_pat } }; const [ip] = o9; ip()
function ran_tostring() {} const o10 = { toString() { ran_tostring(); return 'a' } }; `${o10}`
function ran_tostring_plus() {} const o11 = { toString() { ran_tostring_plus(); return 'a' } }; o11 + ''
function ran_valueof() {} const o12 = { valueOf() { ran_valueof(); return 1 } }; o12 * 2
function ran_primitive() {} const o13 = { [Symbol.toPrimitive]() { ran_primitive(); return 1 } }; +o13
function ran_tojson() {} JSON.stringify({ toJSON() { ran_tojson() } })
function ran_hasinst() {} const H = { [Symbol.hasInstance]() { ran_hasinst(); return true } }; ({}) instanceof H
function ran_proxy() {} new Proxy({}, { get() { return ran_proxy } }).x()
function ran_proxy_trap() {} new Proxy({}, { get() { ran_proxy_trap() } }).x
function ran_reflect() {} Reflect.apply(ran_reflect, null, [])
function ran_in_ctor() {} class K1 { constructor() { ran_in_ctor() } } Reflect.construct(K1, [])
function ran_new_fn() {} new ran_new_fn()
function ran_call() {} ran_call.call(null)
function ran_apply() {} ran_apply.apply(null, [])
function ran_bind() {} ran_bind.bind(null)()
function ran_bind_arg() {} (function (f) { f() }).bind(null, ran_bind_arg)()
function ran_apply_arg() {} (function (f) { f() }).apply(null, [ran_apply_arg])
function ran_spread_arg() {} (function (f) { f() })(...[ran_spread_arg])
function ran_arguments() {} (function () { arguments[0]() })(ran_arguments)
function ran_closure() {} const cl = (f) => () => f(); cl(ran_closure)()
function ran_throw() {} try { throw ran_throw } catch (f) { f() }
function ran_throw_field() {} try { throw { f: ran_throw_field } } catch ({ f }) { f() }
function ran_finally() {} try { } finally { ran_finally() }
function ran_label() {} a: for (;;) { ran_label(); break a }
function ran_switch() {} switch (1) { case 1: ran_switch() }
function ran_case() { return 1 } switch (1) { case ran_case(): }
function ran_forin() {} const o14 = { k: ran_forin }; for (const k in o14) o14[k]()
function ran_keys() {} const o15 = { k: ran_keys }; Object.keys(o15).forEach((k) => o15[k]())
function ran_values() {} Object.values({ k: ran_values }).forEach((f) => f())
function ran_entries() {} for (const [k, f] of Object.entries({ k: ran_entries })) f()
function ran_from_entries() {} Object.fromEntries([['k', ran_from_entries]]).k()
function ran_assign() {} Object.assign({}, { k: ran_assign }).k()
function ran_define() {} const o16 = {}; Object.defineProperty(o16, 'k', { value: ran_define }); o16.k()
function ran_define_get() {} const o17 = {}; Object.defineProperty(o17, 'k', { get() { ran_define_get() } }); o17.k
function ran_create() {} Object.create({ k: ran_create }).k()
function ran_proto() {} function C1() {} C1.prototype.k = ran_proto; new C1().k()
function ran_setproto() {} const o18 = {}; Object.setPrototypeOf(o18, { k: ran_setproto }); o18.k()
function ran_dunder() {} const o19 = { __proto__: { k: ran_dunder } }; o19.k()
function ran_map() {} new Map([['k', ran_map]]).get('k')()
function ran_mapset() {} const m1 = new Map(); m1.set('k', ran_mapset); m1.forEach((f) => f())
function ran_set() {} for (const f of new Set([ran_set])) f()
function ran_weak() {} const w1 = new WeakMap(), wk = {}; w1.set(wk, ran_weak); w1.get(wk)()
function ran_symbol() {} const sy = Symbol(); ({ [sy]: ran_symbol })[sy]()
function ran_computed() {} const ck = 'a' + 'b'; ({ ab: ran_computed })[ck]()
function ran_then() {} Promise.resolve(ran_then).then((f) => f())
function ran_await() {} (async () => { const f = await ran_await; f() })()
function ran_await_all() {} (async () => { const [f] = await Promise.all([ran_await_all]); f() })()
function ran_thenable() {} (async () => { await { then(r) { ran_thenable(); r() } } })()
function ran_for_await() {} (async () => { for await (const f of [ran_for_await]) f() })()
function ran_async_gen() {} (async () => { async function* g() { yield ran_async_gen } for await (const f of g()) f() })()
function ran_reject() {} Promise.reject({ f: ran_reject }).catch((e) => e.f())
function ran_new_promise() {} new Promise((r) => r(ran_new_promise)).then((f) => f())
function ran_reduce() {} [ran_reduce].reduce((a, f) => f(), 0)
function ran_compose() {} const compose = (...fs) => () => fs.reduce((a, f) => f(a), 0); compose(ran_compose)()
function ran_sort() { return 0 } [2, 1].sort(ran_sort)
function ran_replace() { return '' } 'a'.replace(/a/, ran_replace)
function ran_from() {} Array.from([1], ran_from)
function ran_at() {} [ran_at].at(-1)()
function ran_pop() {} [ran_pop].pop()()
function ran_concat() {} [].concat([ran_concat])[0]()
function ran_flat() {} [[ran_flat]].flat()[0]()
function ran_super() {} class B1 { k() { ran_super() } } class B2 extends B1 { k() { super.k() } } new B2().k()
function ran_super_arg() {} class B3 { constructor(f) { f() } } class B4 extends B3 {} new B4(ran_super_arg)
function ran_mixin() {} const mix = (B) => class extends B { k() { ran_mixin() } }; new (mix(Object))().k()
function ran_ctor_ret() {} function C2() { return { k: ran_ctor_ret } } new C2().k()
function ran_iife() {} const mod = (function () { return { k: ran_iife } })(); mod.k()
function ran_newtarget() {} class N1 { constructor() { new.target.k() } static k() { ran_newtarget() } } new N1()
function ran_this_ctor() {} class N2 { constructor() { this.constructor.k() } static k() { ran_this_ctor() } } new N2()
function ran_swap() {} let s1 = 1, s2 = ran_swap; [s1, s2] = [s2, s1]; s1()
function ran_assign_pat() {} let s3; ({ f: s3 } = { f: ran_assign_pat }); s3()
function ran_assign_member() {} const o20 = {}; [o20.f] = [ran_assign_member]; o20.f()
function ran_forof_member() {} const o21 = {}; for (o21.f of [ran_forof_member]) o21.f()
function ran_global() {} globalThis.gg = ran_global; gg()
function ran_with_key() {} const tbl = { a: ran_with_key }; const kk = ['a'][0]; tbl[kk]()
function ran_structured() {} const cp = { ...{ a: { b: ran_structured } } }; cp.a.b()
function ran_callee_ret() {} (() => ran_callee_ret)()()
function ran_gen_return() {} function* g4() { return ran_gen_return } g4().next().value()
function ran_iter_return() {} const o22 = { [Symbol.iterator]() { return { next: () => ({ value: 1, done: false }), return() { ran_iter_return(); return {} } } } }; for (const x of o22) break
function ran_groupby() { return 'a' } Object.groupBy([1], ran_groupby)
function ran_timeout() {} setTimeout(ran_timeout, 0)
function ran_timeout_arg() {} setTimeout((f) => f(), 0, ran_timeout_arg)
function ran_micro() {} queueMicrotask(ran_micro)
