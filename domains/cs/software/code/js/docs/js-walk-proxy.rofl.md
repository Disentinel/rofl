---
world: js-walk-proxy
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-proxy

> js-walk-proxy.rofl — WHAT IS READ THROUGH `new Proxy(target, handler)`, for the walk of values (js-walk.rofl): the member of a proxy is what
> the handler's `get` gives back for its name, and the target's own where the trap lets the read through or there is none.
> 
>   proxied(P, T, H)     P is a proxy before T, H its handler; `rv(C)` the one that `Proxy.revocable` at C gives in its pair
>   asked_by(P, N)       the member N is read of the proxy P
>   for_name(N, F, J)    F, the trap or a function it hands the name on to in its place J, is run for the name N reads
>   comes_of(N, V)       what N is then: a function, another proxy or an object of a class
>   behind(C, F)         the call C runs F, which came from behind a proxy. A function it is handed is run, and what it gives back is
>                        followed where it is a function, a proxy or an object of a class; nothing else is carried, as one trap answers
>                        for every proxy of the library
>   calls_proxy(C, P, K)   the call C is of the proxy P itself: K is the trap, `apply` or `construct`

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [behind](js-concurrency.rofl.md#behind)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly)
- from js-dataflow, in the code: [bin_op](js-dataflow.rofl.md#bin_op), [free_global](js-dataflow.rofl.md#free_global), [un_op](js-dataflow.rofl.md#un_op)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [elem_at](js-dataflow.rofl.md#elem_at), [from_value](js-dataflow.rofl.md#from_value), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key)
- from js-effects, in the flow: [acts](js-effects.rofl.md#acts)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [new](js-jsx.rofl.md#new)
- from js-libraries: [jobs](js-libraries.rofl.md#jobs)
- from js-named-calls: [gives_self](js-named-calls.rofl.md#gives_self), [param](js-named-calls.rofl.md#param), [under_param](js-named-calls.rofl.md#under_param), [value_of](js-named-calls.rofl.md#value_of)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-text: [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [is_fn](js-text.rofl.md#is_fn), [ret](js-text.rofl.md#ret)
- from js-walk-arms: [by_wrapper](js-walk-arms.rofl.md#by_wrapper), [laid](js-walk-arms.rofl.md#laid), [socket](js-walk-arms.rofl.md#socket), [stem](js-walk-arms.rofl.md#stem)
- from js-walk-closures: [handed_at](js-walk-closures.rofl.md#handed_at), [inner_call](js-walk-closures.rofl.md#inner_call), [runs_any](js-walk-closures.rofl.md#runs_any)
- from js-walk-language, in the main: [strict](js-walk-language.rofl.md#strict)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param), [class_of](js-walk-objects.rofl.md#class_of), [look](js-walk-objects.rofl.md#look), [of_scope](js-walk-objects.rofl.md#of_scope), [out](js-walk-objects.rofl.md#out)
- from js-walk-origins: [for_name](js-walk-origins.rofl.md#for_name)
- from js-walk-questions: [j_at](js-walk-questions.rofl.md#j_at), [j_tok](js-walk-questions.rofl.md#j_tok)
- from js-walk-sources: [a_mem](js-walk-sources.rofl.md#a_mem)
- from js-walk-values, in the flow: [node_at](js-walk-values.rofl.md#node_at)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="executes_if"></a>`executes_if`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="spread_elems"></a>`spread_elems`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- An invocation may run F if [`behind`](js-concurrency.rofl.md#behind)(it, F) in the walk.
- Rv(C) may be as `node` rv(C) if [`proxied`](#proxied)(rv(C), something, something).

In the code:

An invocation

- runs before it returns F if [`behind`](js-concurrency.rofl.md#behind)(it, F) in the walk.
- runs before it returns F if [`asked_by`](#asked_by)(P, it) and [`trap_of`](#trap_of)(P, F).

In the walk:

<a id="proxied"></a>`proxied`(P, T, H) either:

1. if all of:
   - [`construct`](#construct)(P);
   - [`callee`](js-jsx.rofl.md#callee)(P, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) "Proxy" in some file;
   - an invocation P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
   - P [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
2. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "revocable" of "Proxy" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
   - P is rv(C).

`has`(C, "proxy", rv(C)) if [`proxied`](#proxied)(rv(C), something, something).

In the flow:

In the walk:

<a id="own_get"></a>`own_get`(H) if [`proxied`](#proxied)(something, something, H) and [`has_trap`](#has_trap)(H).

<a id="has_trap"></a>`has_trap`(X) either:

1. if [`has`](js-jsx.rofl.md#has)(X, "get", something);
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`has_trap`](#has_trap)(Y).

<a id="lets_whole"></a>`lets_whole`(P) if [`proxied`](#proxied)(P, something, H), unless [`own_get`](#own_get)(H).

> (the target in sight; one that lies in a field, `new Proxy(instance.ctx, traps)`, is that of every instance, and is not asked)

A node is asked a job J if all of:
  - [`lets_whole`](#lets_whole)(P);
  - [`proxied`](#proxied)(P, it, something);
  - [`one_target`](#one_target)(it);
  - a node P [is asked](js-bundles.rofl.md#does) J.

<a id="one_target"></a>`one_target`(T) if all of:
  - [`proxied`](#proxied)(something, T, something);
  - a node T [holds the node](js-dataflow.rofl.md#node_of) some node;
  - unless [`a_param`](js-walk-objects.rofl.md#a_param)(T).

> (`function reactive(o) { return new Proxy(o, traps) }`: each call's own argument, and not the arguments of all the calls)

A node is asked a job J if [`given_proxy`](#given_proxy)(C, it) and a node C [is asked](js-bundles.rofl.md#does) J.

<a id="given_proxy"></a>`given_proxy`(C, X) if all of:
  - [`proxy_of`](#proxy_of)(F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`hands_up`](#hands_up)(C, X).

<a id="proxy_of"></a>`proxy_of`(F, I) if all of:
  - [`lets_whole`](#lets_whole)(P);
  - [`proxied`](#proxied)(P, T, something);
  - [`param`](js-named-calls.rofl.md#param)(T, F, I);
  - [`is_it`](#is_it)(E, P);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E.

`proxy_of`(G, N) if all of:
  - [`proxy_of`](#proxy_of)(F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - [`hands_up`](#hands_up)(C, X);
  - [`param`](js-named-calls.rofl.md#param)(X, G, N);
  - [`is_it`](#is_it)(E, C);
  - ret(G) [is filled from](js-walk-language.rofl.md#src) a node E.

<a id="hands_up"></a>`hands_up`(C, X) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`param`](js-named-calls.rofl.md#param)(X, G, something);
  - [`is_it`](#is_it)(E, C);
  - G [gives back](js-text.rofl.md#ret) a node E.

<a id="is_it"></a>`is_it`(P, N) either:

1. if [`proxied`](#proxied)(P, something, something) and N is P;
2. if all of:
   - P [calls what is at](js-jsx.rofl.md#callee) some node;
   - P [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - [`a_param`](js-walk-objects.rofl.md#a_param)(X);
   - N is P;
3. if [`is_it`](#is_it)(X, N) and P [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="asked_by"></a>`asked_by`(P, N) if all of:
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
  - X [holds the node](js-dataflow.rofl.md#node_of) P;
  - [`proxied`](#proxied)(P, something, something).

> the members read of what a proxy's member gives, in sight of it: a proxy made in one place stands for all that place makes, and
> followed through what a library's functions share it would be asked for the members of every other object

<a id="reads_of"></a>`reads_of`(N, M) either:

1. if [`asked_by`](#asked_by)(something, N) and a node M [reads the key](js-bundles.rofl.md#mem) of a node N some key;
2. if all of:
   - [`asked_by`](#asked_by)(something, N);
   - [`from_value`](js-dataflow.rofl.md#from_value)(X, N);
   - a node M [reads the key](js-bundles.rofl.md#mem) of a node X some key.

> THE TRAP IS ASKED ONCE WHAT IT GIVES BACK, `tc(P)`, and not once for each read. Of what comes a function is run, a proxy is read on, an
> object of a class has its methods run. Handed all that is done to every member of every proxy, the objects a library keeps behind its
> proxies would each hold what every user of it writes and reads: immer with its tests did not end

A node is asked at("get", tg(P)) if [`proxied`](#proxied)(P, something, it) and [`asked_by`](#asked_by)(P, something).

Tg(P) hands on run(tc(P)) if [`proxied`](#proxied)(P, something, something).

<a id="trap_call"></a>`trap_call`(P, tc(P)) if [`proxied`](#proxied)(P, something, something).

<a id="trap_of"></a>`trap_of`(P, F) if [`trap_call`](#trap_call)(P, C) and [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

> (of the target it is asked only what the trap calls on it, `state.scope.plugin.make(state, k)`: asked for all the trap reads there,
> the target would give every reader of a proxy the data of every other)

In the flow:

`value_asked`(T) if [`proxied`](#proxied)(something, T, H) and [`own_get`](#own_get)(H).

In the walk:

<a id="trap_has"></a>`trap_has`(F, 0, V) if all of:
  - [`proxied`](#proxied)(P, T, something);
  - [`trap_of`](#trap_of)(P, F);
  - a node T [is found to point to](js-walk-values.rofl.md#node_at) a node V.

`trap_has`(G, J, V) if [`trap_has`](#trap_has)(F, I, V) and [`hands_target`](#hands_target)(F, I, G, J, `whole`).

`trap_has`(G, J, E) if all of:
  - [`trap_has`](#trap_has)(F, I, V);
  - [`hands_target`](#hands_target)(F, I, G, J, K);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(V, K, E0) in the walk;
  - a node E0 [holds the node](js-dataflow.rofl.md#node_of) E.

<a id="hands_target"></a>`hands_target`(F, I, G, J, N) either:

1. if all of:
   - [`trap_has`](#trap_has)(F, I, something);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node C;
   - [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk;
   - C [gets](js-jsx.rofl.md#arg) at an index J a node X;
   - N is `whole`;
2. if all of:
   - [`trap_has`](#trap_has)(F, I, something);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
   - a node Y [is an element of](js-text.rofl.md#elof) a node X;
   - [`elof_at`](js-text.rofl.md#elof_at)(Y, N);
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node C;
   - [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk;
   - C [gets](js-jsx.rofl.md#arg) at an index J Y.

A node is asked at(a key K, to(a node N)) if all of:
  - [`trap_has`](#trap_has)(F, I, it);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I);
  - N [reads the key](js-bundles.rofl.md#mem) of a node X K;
  - [`for_a_run`](#for_a_run)(N);
  - K [is asked for](js-jsx.rofl.md#known).

<a id="maybe_run"></a>`maybe_run`(N) if all of:
  - [`trap_has`](#trap_has)(F, I, something);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X some key.

`maybe_run`(M) if [`maybe_run`](#maybe_run)(N) and a node M [reads the key](js-bundles.rofl.md#mem) of a node N some key.

`maybe_run`(M) if [`maybe_run`](#maybe_run)(N) and a node M [is the value of](js-bundles.rofl.md#takes) a node N.

<a id="for_a_run"></a>`for_a_run`(N) either:

1. if [`maybe_run`](#maybe_run)(N) and some invocation [calls what is at](js-jsx.rofl.md#callee) a node N;
2. if all of:
   - [`maybe_run`](#maybe_run)(N);
   - a node M [reads the key](js-bundles.rofl.md#mem) of a node N some key;
   - [`for_a_run`](#for_a_run)(M);
3. if all of:
   - [`maybe_run`](#maybe_run)(N);
   - a node M [is the value of](js-bundles.rofl.md#takes) a node N;
   - [`for_a_run`](#for_a_run)(M).

> What comes under the name N reads: the trap's returns that N's name gets to, and those of the functions it hands the name on to

`for_name`(N, F, 1) if [`asked_by`](#asked_by)(P, N) and [`trap_of`](#trap_of)(P, F).

`for_name`(N, G, L) if all of:
  - [`for_name`](js-walk-origins.rofl.md#for_name)(N, F, J);
  - [`name_on`](#name_on)(F, J, E, L);
  - [`gets_to`](#gets_to)(N, E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk.

<a id="name_on"></a>`name_on`(F, J, E, L) if all of:
  - F [gives back](js-text.rofl.md#ret) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) some node;
  - E [passes](js-dataflow.rofl.md#arg_at) a node X at an index L;
  - [`param`](js-named-calls.rofl.md#param)(X, F, J).

<a id="trap_return"></a>`trap_return`(F, J, E) if all of:
  - [`for_name`](js-walk-origins.rofl.md#for_name)(something, F, J);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - unless [`name_on`](#name_on)(F, J, E, something);
  - unless [`by_the_name`](#by_the_name)(E, J).

> (`return t[k]`, `return getters[k](t)` give what lies under the name, and not all that lies in the table)

<a id="by_the_name"></a>`by_the_name`(E, J) either:

1. if [`under_param`](js-named-calls.rofl.md#under_param)(E, F, J);
2. if E [calls what is at](js-jsx.rofl.md#callee) a node X and [`by_the_name`](#by_the_name)(X, J);
3. if E [is the value of](js-bundles.rofl.md#takes) a node X and [`by_the_name`](#by_the_name)(X, J);
4. if [`from_value`](js-dataflow.rofl.md#from_value)(E, X) and [`by_the_name`](#by_the_name)(X, J).

In the flow:

`value_asked`(E) if [`trap_return`](#trap_return)(something, something, E).

In the walk:

<a id="comes_of"></a>`comes_of`(N, V) if [`let_out`](#let_out)(E, V) and [`gets_to`](#gets_to)(N, E).

<a id="let_out"></a>`let_out`(E, V) if all of:
  - [`trap_return`](#trap_return)(something, something, E);
  - [`value_of`](js-named-calls.rofl.md#value_of)(E, `node`, V);
  - [`acts`](js-effects.rofl.md#acts)(V) in the walk.

> (`return state.child = make(..)`, where `make` gives back the first of a pair: what that place of the pair is)

`let_out`(E, V) if all of:
  - [`pair_out`](#pair_out)(E, C);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`part_is`](#part_is)(F, V).

<a id="pair_out"></a>`pair_out`(E, N) either:

1. if [`trap_return`](#trap_return)(something, something, E) and N is E;
2. if [`pair_out`](#pair_out)(E, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) N.

<a id="gets_to"></a>`gets_to`(N, E) either:

1. if all of:
   - [`for_name`](js-walk-origins.rofl.md#for_name)(N, F, J);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - a node N [reads the key](js-bundles.rofl.md#mem) of some node a key K;
   - unless [`named_only`](#named_only)(E, J);
   - unless [`named_out`](#named_out)(E, J, K);
2. if all of:
   - [`for_name`](js-walk-origins.rofl.md#for_name)(N, F, J);
   - [`name_test`](#name_test)(T, F, J);
   - [`ret_holds`](#ret_holds)(E, T, `truthy`);
   - [`names_true`](#names_true)(T, K);
   - a node N [reads the key](js-bundles.rofl.md#mem) of some node a key K;
   - unless [`named_out`](#named_out)(E, J, K).

<a id="named_only"></a>`named_only`(E, J) if [`ret_holds`](#ret_holds)(E, T, `truthy`) and [`name_test`](#name_test)(T, something, J).

<a id="named_out"></a>`named_out`(E, J, K) if all of:
  - [`ret_holds`](#ret_holds)(E, T, `falsy`);
  - [`name_test`](#name_test)(T, something, J);
  - [`named_true`](#named_true)(T, K).

`acts`(V), in the walk either:

1. if V [is a function](js-text.rofl.md#is_fn);
2. if [`proxied`](#proxied)(V, something, something);
3. if [`thing_of`](#thing_of)(V, something).

<a id="thing_of"></a>`thing_of`(V, CD) either:

1. if an object V [is made of](js-walk-objects.rofl.md#class_of) a class CD;
2. if a node E [makes an object of](js-jsx.rofl.md#new) a class CD and V is made(E, CD);
3. if a node V [makes an object of](js-jsx.rofl.md#new) a class CD.

`behind`(C, V), in the walk if all of:
  - [`comes_of`](#comes_of)(N, V);
  - V [is a function](js-text.rofl.md#is_fn);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N.

`asked_by`(V, M) if all of:
  - [`comes_of`](#comes_of)(N, V);
  - [`proxied`](#proxied)(V, something, something);
  - [`reads_of`](#reads_of)(N, M).

`behind`(C, F), in the walk if [`behind_of`](#behind_of)(C, something, F).

<a id="behind_of"></a>`behind_of`(C, V, F) if all of:
  - [`comes_of`](#comes_of)(N, V);
  - [`reads_of`](#reads_of)(N, M);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node M;
  - M [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`method_of`](#method_of)(V, K, F).

> WHAT THE CALL GIVES BACK, `d.get('a').set(..)`: the object itself where the method gives back its `this`, or what its returns hold

`comes_of`(C, V) either:

1. if [`behind_of`](#behind_of)(C, V, F) and [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
2. if [`behind`](js-concurrency.rofl.md#behind)(C, F) in the walk and [`drafted_by`](#drafted_by)(F, V).

<a id="drafted_by"></a>`drafted_by`(F, V) if [`behind_ret`](#behind_ret)(F, E) and [`let_out`](#let_out)(E, V).

<a id="behind_ret"></a>`behind_ret`(F, E) if [`behind`](js-concurrency.rofl.md#behind)(something, F) in the walk and F [gives back](js-text.rofl.md#ret) a node E.

In the flow:

`value_asked`(E) if [`behind_ret`](#behind_ret)(something, E).

In the walk:

`let_out`(E, V) if all of:
  - [`behind_ret`](#behind_ret)(something, E);
  - [`value_of`](js-named-calls.rofl.md#value_of)(E, `node`, V);
  - [`acts`](js-effects.rofl.md#acts)(V) in the walk.

`pair_out`(E, E) if [`behind_ret`](#behind_ret)(something, E).

`reads_of`(C, M) either:

1. if [`behind`](js-concurrency.rofl.md#behind)(C, something) in the walk and a node M [reads the key](js-bundles.rofl.md#mem) of a node C some key;
2. if all of:
   - [`behind`](js-concurrency.rofl.md#behind)(C, something) in the walk;
   - [`from_value`](js-dataflow.rofl.md#from_value)(X, C);
   - a node M [reads the key](js-bundles.rofl.md#mem) of a node X some key.

<a id="method_of"></a>`method_of`(V, K, F) if all of:
  - [`trap_gave`](#trap_gave)(V);
  - [`thing_of`](#thing_of)(V, CD);
  - [`look`](js-walk-objects.rofl.md#look)(CD, K, F);
  - F [is a function](js-text.rofl.md#is_fn);
  - K differs from "constructor".

<a id="trap_gave"></a>`trap_gave`(V) either:

1. if [`comes_of`](#comes_of)(something, V);
2. if [`part_is`](#part_is)(something, V).

> A PROXY BEFORE AN OBJECT THAT ONLY HOLDS WHAT IT STANDS FOR, `new Proxy({ base }, traps)`, handed to a function that the same call was
> given: `produce(state, (draft) => draft.sync())`. What that function does with `draft` is done to the `state` beside it

<a id="over"></a>`over`(P, G, I) either:

1. if all of:
   - [`proxied`](#proxied)(P, T, something);
   - [`lets_whole`](#lets_whole)(P);
   - a node T [is found to point to](js-walk-values.rofl.md#node_at) a node B;
   - [`has`](js-jsx.rofl.md#has)(B, something, V);
   - [`param`](js-named-calls.rofl.md#param)(V, G, I);
2. if all of:
   - [`over`](#over)(P, H, J);
   - [`part_is`](#part_is)(G, P);
   - [`hands_param`](#hands_param)(G, I, H, J, something).

<a id="hands_param"></a>`hands_param`(G, I, H, J, C) if all of:
  - [`over`](#over)(something, H, J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, H) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node X;
  - [`param`](js-named-calls.rofl.md#param)(X, G, I).

<a id="stood_by"></a>`stood_by`(C, I, M, L) if all of:
  - [`hands_param`](#hands_param)(M, L, something, something, Y);
  - an invocation C [runs the parameter](js-walk-closures.rofl.md#inner_call) of M at some index;
  - C [gets](js-jsx.rofl.md#arg) at an index I a node E;
  - E [is the value of](js-bundles.rofl.md#takes) a node Y.

`onward`(Y, N, E) either:

1. if all of:
   - [`stood_by`](#stood_by)(C, I, M, L);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`handed_at`](js-walk-closures.rofl.md#handed_at)(F, X);
   - [`runs_any`](js-walk-closures.rofl.md#runs_any)(X, M);
   - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index L a node Y;
   - N is `it`;
   - E is cp(F, I);
   - unless Y [is the this of some class](js-walk-objects.rofl.md#of_scope);
2. if all of:
   - [`stood_by`](#stood_by)(C, I, M, L);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`handed_at`](js-walk-closures.rofl.md#handed_at)(F, X);
   - [`stem`](js-walk-arms.rofl.md#stem)(S, X);
   - [`by_wrapper`](js-walk-arms.rofl.md#by_wrapper)(S, D, something);
   - [`runs`](js-callgraph.rofl.md#runs)(D, M) in the walk;
   - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
   - [`laid`](js-walk-arms.rofl.md#laid)(S, D, L, Y);
   - N is `it`;
   - E is cp(F, I);
   - unless a node Y [is the this of some class](js-walk-objects.rofl.md#of_scope).

> WHERE THE TRAP LETS THE READ THROUGH, `return t[k]`, `return Reflect.get(t, k)`, `return own[k]`: the target, or that table, is asked
> for the member itself

<a id="lets_by"></a>`lets_by`(F, J, R, E) if all of:
  - [`for_name`](js-walk-origins.rofl.md#for_name)(something, F, J);
  - F [gives back](js-text.rofl.md#ret) a node R;
  - [`giving`](#giving)(R, E);
  - [`under_param`](js-named-calls.rofl.md#under_param)(E, F, J).

<a id="giving"></a>`giving`(R, N) either:

1. if all of:
   - [`for_name`](js-walk-origins.rofl.md#for_name)(something, F, something);
   - F [gives back](js-text.rofl.md#ret) a node R;
   - N is R;
2. if [`giving`](#giving)(R, X) and a node X [is the value of](js-bundles.rofl.md#takes) N;
3. if [`giving`](#giving)(R, X) and [`from_value`](js-dataflow.rofl.md#from_value)(X, N).

`lets_whole`(P) if all of:
  - [`lets_by`](#lets_by)(F, 1, R, E);
  - a node E [is an element of](js-text.rofl.md#elof) a node X;
  - [`param`](js-named-calls.rofl.md#param)(X, F, 0);
  - [`trap_of`](#trap_of)(P, F);
  - unless [`named_only`](#named_only)(R, 1).

> (a table that is no name in sight, `const { ctx } = t; return ctx[k]`, may be the target or what it stands for)

`lets_whole`(P) if all of:
  - [`lets_by`](#lets_by)(F, 1, R, E);
  - a node E [is an element of](js-text.rofl.md#elof) a node X;
  - [`trap_of`](#trap_of)(P, F);
  - unless [`told_table`](#told_table)(X, F);
  - unless [`named_only`](#named_only)(R, 1).

<a id="told_table"></a>`told_table`(X, F) either:

1. if [`param`](js-named-calls.rofl.md#param)(X, F, something);
2. if all of:
   - [`under_param`](js-named-calls.rofl.md#under_param)(E, F, something);
   - a node E [is an element of](js-text.rofl.md#elof) X;
   - X [holds the node](js-dataflow.rofl.md#node_of) some node.

A node is asked at(a key K, to(a node N)) if all of:
  - [`lets_by`](#lets_by)(F, J, R, E);
  - a node E [is an element of](js-text.rofl.md#elof) a node X;
  - X [holds the node](js-dataflow.rofl.md#node_of) it;
  - [`for_name`](js-walk-origins.rofl.md#for_name)(N, F, J);
  - [`gets_to`](#gets_to)(N, R);
  - N [reads the key](js-bundles.rofl.md#mem) of some node K;
  - [`has`](js-jsx.rofl.md#has)(it, K, something).

`under_param`(C, F, J) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "get" of "Reflect" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node Q at 1;
  - [`param`](js-named-calls.rofl.md#param)(Q, F, J).

A node is an element of a node O if all of:
  - it [calls the static](js-globals.rofl.md#es_static_call) "get" of "Reflect" from some release;
  - it [passes](js-dataflow.rofl.md#arg_at) O at 0;
  - it [passes](js-dataflow.rofl.md#arg_at) a node Q at 1;
  - [`param`](js-named-calls.rofl.md#param)(Q, something, something).

> WHICH NAMES A RETURN IS FOR: `if (k === 'size') return ..`, `if (METHODS.has(k)) return ..`, `if (!own(k)) return ..; return ..`

<a id="name_test"></a>`name_test`(T, F, J) either:

1. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, "===", X, Y);
   - [`literal`](#literal)(Y, something);
   - [`param`](js-named-calls.rofl.md#param)(X, F, J);
2. if all of:
   - T [calls what is at](js-jsx.rofl.md#callee) some node;
   - T [has the number of arguments](js-surface.rofl.md#arg_count) 1;
   - T [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`param`](js-named-calls.rofl.md#param)(X, F, J);
3. if all of:
   - T [calls what is at](js-jsx.rofl.md#callee) some node;
   - T [has the number of arguments](js-surface.rofl.md#arg_count) 1;
   - T [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
   - [`param`](js-named-calls.rofl.md#param)(Y, F, J).

<a id="named_true"></a>`named_true`(T, K) either:

1. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, "===", X, Y);
   - [`literal`](#literal)(Y, K);
   - [`param`](js-named-calls.rofl.md#param)(X, something, something);
2. if all of:
   - T [calls a member](js-callgraph.rofl.md#member_call) of a node R "has";
   - [`name_test`](#name_test)(T, something, something);
   - R [holds the node](js-dataflow.rofl.md#node_of) S;
   - [`set_names`](#set_names)(S, K);
3. if all of:
   - [`name_test`](#name_test)(T, something, something);
   - T [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [holds the node](js-dataflow.rofl.md#node_of) G;
   - [`name_true_in`](#name_true_in)(G, 0, K).

<a id="name_true_in"></a>`name_true_in`(G, L, K) if all of:
  - G [gives back](js-text.rofl.md#ret) a node E;
  - [`ored`](#ored)(E, T);
  - [`name_test`](#name_test)(T, G, L);
  - [`named_true`](#named_true)(T, K).

<a id="ored"></a>`ored`(E, N) either:

1. if all of:
   - some function [gives back](js-text.rofl.md#ret) a node E;
   - [`name_test`](#name_test)(E, something, something);
   - N is E;
2. if some function [gives back](js-text.rofl.md#ret) a node E and [`either_of`](#either_of)(E, N).

<a id="either_of"></a>`either_of`(E, X) either:

1. if [`logical`](#logical)(E, "||", X, something);
2. if [`logical`](#logical)(E, "||", something, X);
3. if [`either_of`](#either_of)(E, M) and [`logical`](#logical)(M, "||", X, something).

<a id="set_names"></a>`set_names`(S, K) either:

1. if all of:
   - an invocation S [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
   - S [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [has the element](js-dataflow.rofl.md#array_elem) at some index a node E;
   - [`literal`](#literal)(E, K);
2. if all of:
   - an invocation S [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
   - S [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [is past a spread](js-dataflow.rofl.md#after_spread) at an index E;
   - [`literal`](#literal)(E, K);
3. if all of:
   - an invocation S [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
   - S [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`spread_elems`](#spread_elems)(X, something, E);
   - a node E [holds the node](js-dataflow.rofl.md#node_of) B;
   - [`set_names`](#set_names)(B, K).

<a id="names_true"></a>`names_true`(T, K) either:

1. if [`named_true`](#named_true)(T, K);
2. if all of:
   - [`ret_holds`](#ret_holds)(something, T, `truthy`);
   - [`runs`](js-callgraph.rofl.md#runs)(T, G) in the walk;
   - [`name_true_in`](#name_true_in)(G, 0, K).

<a id="implies"></a>`implies`(T, H, N, E) either:

1. if all of:
   - [`name_test`](#name_test)(T, something, something);
   - [`either_way`](#either_way)(H, something);
   - N is T;
   - E is H;
2. if all of:
   - [`un_op`](js-dataflow.rofl.md#un_op)(T, "!", X);
   - [`implies`](#implies)(X, B, N, E);
   - [`either_way`](#either_way)(B, H);
3. if all of:
   - [`logical`](#logical)(T, "&&", X, something);
   - [`implies`](#implies)(X, `truthy`, N, E);
   - H is `truthy`;
4. if all of:
   - [`logical`](#logical)(T, "&&", something, X);
   - [`implies`](#implies)(X, `truthy`, N, E);
   - H is `truthy`;
5. if all of:
   - [`logical`](#logical)(T, "||", X, something);
   - [`implies`](#implies)(X, `falsy`, N, E);
   - H is `falsy`;
6. if all of:
   - [`logical`](#logical)(T, "||", something, X);
   - [`implies`](#implies)(X, `falsy`, N, E);
   - H is `falsy`.

`either_way` lists:

| arg 1 | arg 2 |
|---|---|
| `truthy` | `falsy` |
| `falsy` | `truthy` |

<a id="holds_for"></a>`holds_for`(N, T, W) either:

1. if [`implies`](#implies)(G, H, T, W) and [`executes_if`](#executes_if)(N, G, H);
2. if all of:
   - [`implies`](#implies)(G, H, T, W);
   - [`either_way`](#either_way)(O, H);
   - [`executes_if`](#executes_if)(X, G, O);
   - a node X [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
   - [`parent`](#parent)(S, X);
   - [`nth`](#nth)(B, J, S);
   - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
   - [`nth`](#nth)(B, I, N);
   - I > J.

<a id="ret_holds"></a>`ret_holds`(E, T, W) either:

1. if [`holds_for`](#holds_for)(E, T, W) and some function [gives back](js-text.rofl.md#ret) a node E;
2. if all of:
   - [`holds_for`](#holds_for)(N, T, W);
   - [`inside`](#inside)(N, E);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`name_test`](#name_test)(T, F, something).

Declared as facts:

- <a id="either_way"></a>`either_way` — rows in this file

> `const [draft, state] = cond ? forMap(v) : forObject(v); return draft`: the same of a function that gives back a part of a pair

<a id="part_given"></a>`part_given`(F, E) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [is the value of](js-bundles.rofl.md#takes) E;
  - [`pattern_elem`](#pattern_elem)(something, something, E).

In the flow:

`value_asked`(E) if [`part_given`](#part_given)(F, E) and F [hands out](js-walk-objects.rofl.md#out) some job.

In the walk:

<a id="part_is"></a>`part_is`(F, V) if all of:
  - [`part_given`](#part_given)(F, E);
  - [`value_of`](js-named-calls.rofl.md#value_of)(E, `node`, V);
  - [`acts`](js-effects.rofl.md#acts)(V) in the walk.

> (`const [get] = pair(v); return get`: a function that is part of a pair is run by the call of what comes back)

A node is asked run(C) if [`part_given`](#part_given)(F, it) and F [hands out](js-walk-objects.rofl.md#out) run(C).

`asked_by`(V, M) if all of:
  - [`part_is`](#part_is)(F, V);
  - [`proxied`](#proxied)(V, something, something);
  - [`reads_in`](#reads_in)(rt(F), M).

`behind_of`(C, V, G) if all of:
  - [`part_is`](#part_is)(F, V);
  - [`reads_in`](#reads_in)(rt(F), M);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node M;
  - M [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`method_of`](#method_of)(V, K, G).

> which members are read by a job that holds others

<a id="opened"></a>`opened`(N) either:

1. if [`part_is`](#part_is)(F, something) and N is rt(F);
2. if [`opened`](#opened)(T) and [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, N).

<a id="reads_in"></a>`reads_in`(T, N) either:

1. if all of:
   - [`opened`](#opened)(T);
   - a job T [asks the key](js-walk-questions.rofl.md#j_at) some key and to(N);
   - [`a_mem`](js-walk-sources.rofl.md#a_mem)(N);
2. if all of:
   - [`opened`](#opened)(T);
   - [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U);
   - [`reads_in`](#reads_in)(U, N).

> (`recipe(draft)` in a method: the parameter of the recipe that one object was given)

<a id="by_owner"></a>`by_owner`(F, T) if [`part_is`](#part_is)(F, something) and F [hands out](js-walk-objects.rofl.md#out) own(something, T).

`opened`(U) if all of:
  - [`by_owner`](#by_owner)(something, T);
  - a job T [hands on](js-libraries.rofl.md#jobs) a job U;
  - U [is a door](js-walk-lists.rofl.md#tok_b).

`reads_in`(E, N) either:

1. if all of:
   - [`by_owner`](#by_owner)(F, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) at(something, to(N));
   - [`a_mem`](js-walk-sources.rofl.md#a_mem)(N);
   - E is rt(F);
2. if all of:
   - [`by_owner`](#by_owner)(F, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) a job U;
   - [`reads_in`](#reads_in)(U, N);
   - E is rt(F).

> WHAT A FUNCTION FROM BEHIND A PROXY IS HANDED: a function is run by its body, `draft.items.find((x) => ..)`; of anything else nothing is carried

A node is asked run(X) if all of:
  - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(X);
  - [`behind`](js-concurrency.rofl.md#behind)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at I it.

> A PROXY THAT IS CALLED, `client.posts.$get()`: the call runs the handler's `apply`, `new P()` its `construct`, asked once for the proxy as
> `get` is; with no such trap it runs the target

`call_trap` includes "apply", "construct".

<a id="calls_proxy"></a>`calls_proxy`(C, P, E) either:

1. if all of:
   - [`proxy_at`](#proxy_at)(N, P);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`call`](#call)(C);
   - E is "apply";
2. if all of:
   - [`proxy_at`](#proxy_at)(N, P);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - [`construct`](#construct)(C);
   - E is "construct".

A node is asked at(K, tq(P, K)) if [`calls_proxy`](#calls_proxy)(something, P, K) and [`proxied`](#proxied)(P, something, it).

Tq(P, K) hands on run(tr(P, K)) if [`calls_proxy`](#calls_proxy)(something, P, K).

`behind`(C, F), in the walk either:

1. if [`calls_proxy`](#calls_proxy)(C, P, K) and [`runs`](js-callgraph.rofl.md#runs)(tr(P, K), F) in the walk;
2. if all of:
   - [`calls_proxy`](#calls_proxy)(C, P, K);
   - [`proxied`](#proxied)(P, T, H);
   - a node T [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function](js-text.rofl.md#is_fn);
   - unless [`traps`](#traps)(H, K).

<a id="traps"></a>`traps`(X, K) either:

1. if [`call_trap`](#call_trap)(K) and [`has`](js-jsx.rofl.md#has)(X, K, something);
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`traps`](#traps)(Y, K).

Declared as facts:

- <a id="call_trap"></a>`call_trap` — rows in this file

> (`apply(t, self, args) { return t(..args) }`: the target, run by the trap)

`trap_has`(F, 0, V) if all of:
  - [`trap_fn`](#trap_fn)(P, F);
  - [`proxied`](#proxied)(P, T, something);
  - a node T [is found to point to](js-walk-values.rofl.md#node_at) a node V.

<a id="trap_fn"></a>`trap_fn`(P, F) if [`runs`](js-callgraph.rofl.md#runs)(tr(P, something), F) in the walk.

In the flow:

`value_asked`(T) if [`calls_proxy`](#calls_proxy)(something, P, something) and [`proxied`](#proxied)(P, T, something).

In the walk:

A node is asked run(an invocation X) if all of:
  - [`trap_has`](#trap_has)(F, I, it);
  - [`param`](js-named-calls.rofl.md#param)(N, F, I);
  - X [calls what is at](js-jsx.rofl.md#callee) a node N;
  - it [is a function](js-text.rofl.md#is_fn).

<a id="proxy_at"></a>`proxy_at`(N, P) either:

1. if [`comes_of`](#comes_of)(N, P) and [`proxied`](#proxied)(P, something, something);
2. if [`proxied`](#proxied)(P, something, something) and N [holds the node](js-dataflow.rofl.md#node_of) P;
3. if [`proxy_in`](#proxy_in)(N, P).

> where a proxy that a function makes is, `const client = hc(url)`, `return createProxy(..)`: forward from the `new Proxy`, by names and by
> what is given back. Only one that is there to be called: one made for its members stands beside the object it covers, and all that is
> done to that object would be told the trap, 667 calls of hono for the `new Proxy(response, ..)` of one test

<a id="proxy_in"></a>`proxy_in`(P, N) either:

1. if all of:
   - [`proxied`](#proxied)(P, something, H);
   - [`construct`](#construct)(P);
   - [`traps`](#traps)(H, something);
   - N is P;
2. if [`proxy_in`](#proxy_in)(X, N) and P [is the value of](js-bundles.rofl.md#takes) a node X;
3. if all of:
   - [`proxy_in`](#proxy_in)(E, N);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`runs`](js-callgraph.rofl.md#runs)(P, F) in the walk.

`asked_by`(P, N) if [`proxy_in`](#proxy_in)(X, P) and a node N [reads a key of](js-structure.rofl.md#object_of) a node X.

`let_out`(E, P) if [`trap_return`](#trap_return)(something, something, E) and [`proxy_in`](#proxy_in)(E, P).

`reads_of`(N, M) if [`asked_by`](#asked_by)(something, N) and a node M [reads a key of](js-structure.rofl.md#object_of) a node N.

> (`client.posts[cmd]()`: any name, so any return but those for one name)

`gets_to`(N, E) if all of:
  - [`for_name`](js-walk-origins.rofl.md#for_name)(N, F, J);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`open_key`](js-dataflow.rofl.md#open_key)(N) in the walk;
  - unless [`named_only`](#named_only)(E, J).

