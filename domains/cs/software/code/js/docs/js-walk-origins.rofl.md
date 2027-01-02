---
world: js-walk-origins
books: code, effect, flow, main, tree, value, walk
default: walk
---

# js-walk-origins

> js-walk-origins.rofl — WHERE A THING CAME FROM BY A WAY THAT IS NOT WRITTEN AS A VALUE HANDED ON: a thing of the host with names of the
> program's own laid on it, an object made with descriptors, a key of a Map. A part of the walk (js-walk.rofl says what a job is).

> A THING OF THE HOST WITH NAMES OF THE PROGRAM'S OWN LAID ON IT: `this.z = zlib.createGzip(); this.z[kDone] = f`, `const s =
> session.request(headers); s[kState] = state`. What makes it is the call: `from_host`, a value of the host or what a method of
> one gives back, of which the model knows only what the program lays on it

Reads:

- from js-api-effects, in the effect: [api_root](js-api-effects.rofl.md#api_root)
- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [handed_in](js-callgraph.rofl.md#handed_in), [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-controlflow, in the code: [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [dead_site](js-dataflow.rofl.md#dead_site), [destructures_at](js-dataflow.rofl.md#destructures_at), [name_scope](js-dataflow.rofl.md#name_scope), [own_symbol](js-dataflow.rofl.md#own_symbol), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [lit_of](js-dataflow.rofl.md#lit_of), [node_of](js-dataflow.rofl.md#node_of), [own_key](js-dataflow.rofl.md#own_key), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-guards, in the gate: [under_test](js-guards.rofl.md#under_test), [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [result](js-jsx.rofl.md#result)
- from js-named-calls: [by_description](js-named-calls.rofl.md#by_description), [gives_fn](js-named-calls.rofl.md#gives_fn), [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in), [reads_by](js-named-calls.rofl.md#reads_by), [reads_name](js-named-calls.rofl.md#reads_name)
- from js-prototypes: [created_from](js-prototypes.rofl.md#created_from), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [is_descriptor](js-prototypes.rofl.md#is_descriptor), [walks_all](js-prototypes.rofl.md#walks_all), [wants_name](js-prototypes.rofl.md#wants_name)
- from js-search, in the fixpointplan: [asked_over](js-search.rofl.md#asked_over)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [key_index](js-structure.rofl.md#key_index), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint, in the main: [puts_in](js-taint.rofl.md#puts_in)
- from js-text: [elof](js-text.rofl.md#elof), [keyed](js-text.rofl.md#keyed), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of)
- from js-walk: [binds](js-walk.rofl.md#binds)
- from js-walk-arms: [socket](js-walk-arms.rofl.md#socket)
- from js-walk-copies: [is_host](js-walk-copies.rofl.md#is_host)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [a_list](js-walk-lists.rofl.md#a_list), [in_bag](js-walk-lists.rofl.md#in_bag), [list_op](js-walk-lists.rofl.md#list_op), [list_use](js-walk-lists.rofl.md#list_use)
- from js-walk-objects: [out](js-walk-objects.rofl.md#out), [put_over](js-walk-objects.rofl.md#put_over)
- from js-walk-proxy: [lets_whole](js-walk-proxy.rofl.md#lets_whole), [named_true](js-walk-proxy.rofl.md#named_true), [proxied](js-walk-proxy.rofl.md#proxied), [ret_holds](js-walk-proxy.rofl.md#ret_holds), [trap_of](js-walk-proxy.rofl.md#trap_of)
- from js-walk-questions: [asks_by](js-walk-questions.rofl.md#asks_by), [does_few](js-walk-questions.rofl.md#does_few), [jobs_in](js-walk-questions.rofl.md#jobs_in), [reader](js-walk-questions.rofl.md#reader)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="construct"></a>`construct`
  - <a id="executes_if"></a>`executes_if`
  - <a id="literal"></a>`literal`
  - <a id="spread_args"></a>`spread_args`
  - <a id="template_part"></a>`template_part`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- A node reads the key of a node X `keyed` if [`of_map`](#of_map)(it, X).

<a id="from_host"></a>`from_host`(X) either:

1. if [`is_host`](js-walk-copies.rofl.md#is_host)(X, something);
2. if [`host_gives`](#host_gives)(X).

<a id="host_gives"></a>`host_gives`(C) if all of:
  - [`is_host`](js-walk-copies.rofl.md#is_host)(X, something);
  - a node X [is asked](js-bundles.rofl.md#does) at(something, to(a node N));
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N.

`born`(C) if [`host_gives`](#host_gives)(C).

> (under a symbol of the program: a plain name, `x.next = y`, is written to whatever a function is handed, and every thing of the host that
> comes there would hold it)

`lands`(V, J), in the walk if [`laid_on_host`](#laid_on_host)(X, K, V) and [`does_few`](js-walk-questions.rofl.md#does_few)(X, at(K, J)).

<a id="laid_on_host"></a>`laid_on_host`(X, K, V) if all of:
  - [`from_host`](#from_host)(X);
  - a node X [is asked](js-bundles.rofl.md#does) put(K, V);
  - [`own_symbol`](js-dataflow.rofl.md#own_symbol)(something, K).

> kept in a field, or given back by a function (of what it was handed too, `open(session) { return session.request() }`). Only what is
> laid and asked under such a symbol: `session.request()` may as well be a method of the program, and its `dispose` one of any class

A node E is asked a job N either:

1. if all of:
   - [`out_host`](#out_host)(T, E);
   - [`puts_in`](js-taint.rofl.md#puts_in)(T, K, V) in the walk;
   - [`own_symbol`](js-dataflow.rofl.md#own_symbol)(something, K);
   - N is put(K, V);
2. if all of:
   - [`out_host`](#out_host)(T, E);
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, J);
   - [`own_symbol`](js-dataflow.rofl.md#own_symbol)(something, K);
   - N is at(K, J).

<a id="out_host"></a>`out_host`(T, E) either:

1. if all of:
   - F [hands out](js-walk-objects.rofl.md#out) a job T;
   - [`from_host`](#from_host)(E);
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
2. if all of:
   - [`keyed`](js-text.rofl.md#keyed)(P, something);
   - [`from_host`](#from_host)(E);
   - a place P [is filled from](js-walk-language.rofl.md#src) a node E;
   - T is fd(P).

> `resource.runInAsyncScope(f, o, a, b)` of Node's AsyncResource is `f.call(o, a, b)`

<a id="in_scope"></a>`in_scope`(C, F) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "runInAsyncScope";
  - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - unless C [resolves to](js-callgraph.rofl.md#resolves) some function.

An invocation calls what is at a node F if [`in_scope`](#in_scope)(it, F).

An invocation C gets at an index N a node O either:

1. if [`in_scope`](#in_scope)(C, something), C [passes](js-dataflow.rofl.md#arg_at) O at 1, and N is -1;
2. if all of:
   - [`in_scope`](#in_scope)(C, something);
   - C [passes](js-dataflow.rofl.md#arg_at) O at an index I;
   - I > 1;
   - N is I - 2.

> `storage.run(store, f, a, b)` of Node's AsyncLocalStorage is `f(a, b)`, what it throws and gives back too; so is `storage.exit(f, a, b)`

`store_runs` lists:

| arg 1 | arg 2 |
|---|---|
| "run" | 1 |
| "exit" | 0 |

<a id="a_store"></a>`a_store`(V) if all of:
  - [`api_root`](js-api-effects.rofl.md#api_root)(N, "async_hooks", "AsyncLocalStorage");
  - [`callee`](js-jsx.rofl.md#callee)(V, N) in the value;
  - [`construct`](#construct)(V).

<a id="in_store"></a>`in_store`(C, I) if all of:
  - [`a_store`](#a_store)(V);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) V;
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of X a key K;
  - [`store_runs`](#store_runs)(K, I).

An invocation

- calls what is at a node F if all of:
  - [`in_store`](#in_store)(it, I);
  - it [passes](js-dataflow.rofl.md#arg_at) F at an index I;
  - unless [`only_passes`](#only_passes)(F).
- gets at an index J a node X if all of:
  - [`in_store`](#in_store)(it, I);
  - it [passes](js-dataflow.rofl.md#arg_at) X at an index N;
  - N > I;
  - J is N - I - 1.

Declared as facts:

- <a id="store_runs"></a>`store_runs` — rows in this file

> `(() => f())()`, `const g = () => f(); g()`, `storage.run(store, () => f())` where f is what the function around was handed:
> the call is `f()`, by each caller its own f. (With a frame for each call of the arrow instead, the whole of Budibase did not end.)

<a id="passes_on"></a>`passes_on`(B, F, N) if all of:
  - B [returns](js-dataflow.rofl.md#returns) a node K;
  - [`callee`](js-jsx.rofl.md#callee)(K, N) in the value;
  - F [uses](js-dataflow.rofl.md#param_use) some name at a node N;
  - F differs from B;
  - unless [`has_arg`](#has_arg)(K);
  - unless [`more_in`](#more_in)(B).

> (one that gives back `f()` on one way and something else, or nothing, on another is no `f()`:
> `function next(s) { if (!s) { return f(); } hook(next); }`; `() => { this.id = id; return f(); }` is, and so is
> `() => { if (within()) { return f(); } return doIn(id, () => f()); }`)

<a id="more_in"></a>`more_in`(B) either:

1. if [`maybe_f`](#maybe_f)(B, K, something), unless [`ways_beside`](#ways_beside)(B, K);
2. if all of:
   - [`maybe_f`](#maybe_f)(B, K, N);
   - B [returns](js-dataflow.rofl.md#returns) a node X;
   - X differs from K;
   - unless [`of_f`](#of_f)(B, X, N).

<a id="maybe_f"></a>`maybe_f`(B, K, N) if all of:
  - B [returns](js-dataflow.rofl.md#returns) a node K;
  - [`callee`](js-jsx.rofl.md#callee)(K, N) in the value;
  - some function [uses](js-dataflow.rofl.md#param_use) some name at a node N;
  - [`on_one_way`](#on_one_way)(B, K);
  - unless [`has_arg`](#has_arg)(K).

<a id="ways_beside"></a>`ways_beside`(B, K) if all of:
  - [`maybe_f`](#maybe_f)(B, K, something);
  - B [returns](js-dataflow.rofl.md#returns) a node X;
  - X differs from K.

<a id="of_f"></a>`of_f`(B, X, N) if all of:
  - [`maybe_f`](#maybe_f)(B, K, N);
  - B [returns](js-dataflow.rofl.md#returns) a node X;
  - X differs from K;
  - F [uses](js-dataflow.rofl.md#param_use) P at a node N;
  - F [uses](js-dataflow.rofl.md#param_use) P at a node M;
  - [`inside`](#inside)(X, M).

<a id="on_one_way"></a>`on_one_way`(B, K) either:

1. if B [returns](js-dataflow.rofl.md#returns) a node K and [`under_test`](js-guards.rofl.md#under_test)(K) in the walk;
2. if all of:
   - B [returns](js-dataflow.rofl.md#returns) a node K;
   - [`inside`](#inside)(X, K);
   - [`under_test`](js-guards.rofl.md#under_test)(X) in the walk;
   - [`inside`](#inside)(B, X).

<a id="only_passes"></a>`only_passes`(X) if a node X [holds the node](js-dataflow.rofl.md#node_of) B and [`passes_on`](#passes_on)(B, something, something).

`has_arg` of A is read through its rules and never stored.

<a id="has_arg"></a>`has_arg`(K) if an invocation K [passes](js-dataflow.rofl.md#arg_at) some node at some index.

An invocation C calls what is at a node N either:

1. if all of:
   - [`passes_on`](#passes_on)(B, F, N);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) B;
   - [`callee`](js-jsx.rofl.md#callee)(C, X) in the value;
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
2. if all of:
   - [`in_store`](#in_store)(C, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - X [holds the node](js-dataflow.rofl.md#node_of) B;
   - [`passes_on`](#passes_on)(B, F, N);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C.

> ...and handed on, `doInTenant(id, () => f())` hands f: by each caller its own, where the arrow would mix what all of them hand

An invocation gets at an index I a node N if all of:
  - it [passes](js-dataflow.rofl.md#arg_at) a node X at I;
  - X [holds the node](js-dataflow.rofl.md#node_of) B;
  - [`passes_on`](#passes_on)(B, F, N);
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) it;
  - unless [`in_store`](#in_store)(it, something).

<a id="handed_as"></a>`handed_as`(B, N) if all of:
  - [`passes_on`](#passes_on)(B, F, N);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) B;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) X at some index;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C.

> (an arrow in that arrow gives back the same)

`handed_as`(X, M) if all of:
  - [`handed_in`](js-callgraph.rofl.md#handed_in)(F, B) in the walk;
  - [`passes_on`](#passes_on)(X, F, M);
  - [`inside`](#inside)(B, X).

`handed_in`(F, B), in the walk if [`handed_as`](#handed_as)(B, N) and [`passes_on`](#passes_on)(B, F, N).

> WHAT IS PUT IN A MAP AS A KEY: `m.set(client, n)`, and `for (const c of m.keys()) c.close()`, `for (const [c] of m)`,
> `m.forEach((n, c) => c.close())`. `of_map(U, X)`: U is a key of the Map X

<a id="map_key"></a>`map_key`(X, Y) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "set";
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) some node at 1;
  - unless Y [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

<a id="of_map"></a>`of_map`(U, X) either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, C) and an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "keys";
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "forEach";
   - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`param`](js-named-calls.rofl.md#param)(U, F, 1);
3. if all of:
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, X);
   - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at U;
4. if all of:
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, C);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "entries";
   - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at U;
   - unless C [calls the static](js-globals.rofl.md#es_static_call) some key of some name from some release.

`puts`(O, mk(K), Y) if [`map_key`](#map_key)(X, Y) and [`list_use`](js-walk-lists.rofl.md#list_use)(X, O, K).

`el_mem`(U, O, mk(K)) if [`of_map`](#of_map)(U, X) and [`list_use`](js-walk-lists.rofl.md#list_use)(X, O, K).

`puts`(X, `keyed`, Y) if [`map_key`](#map_key)(X, Y) and [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, something).

> `const all = { 12: new A(), 13: new B() }; return all[version]`: asked for "12" it is the row 12, and where that name was put again by
> something no text says (`if (o.version) version = o.version.toString()`), any row

`reads_name`(X, I, C) if all of:
  - [`reads_by`](js-named-calls.rofl.md#reads_by)(C, B, X);
  - a node B [holds the literal](js-dataflow.rofl.md#lit_of) S;
  - [`key_index`](js-structure.rofl.md#key_index)(S, I);
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) some job.

`reads_any`(X, C) if [`unsaid_row`](#unsaid_row)(X, something, C) and an invocation C [is asked of its result](js-jsx.rofl.md#result) some job.

`lands`(V, rs(C)), in the walk if all of:
  - [`unsaid_row`](#unsaid_row)(something, K, C);
  - [`asked`](js-concurrency.rofl.md#asked)(O, `each`, rs(C)) in the walk;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - [`has`](js-jsx.rofl.md#has)(O, K, something);
  - [`has`](js-jsx.rofl.md#has)(O, something, V).

<a id="unsaid_row"></a>`unsaid_row`(X, K, C) if all of:
  - [`reads_name`](js-named-calls.rofl.md#reads_name)(X, K, C);
  - [`reads_by`](js-named-calls.rofl.md#reads_by)(C, B, X);
  - a node B [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node L [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`assign`](#assign)(something, L, V);
  - unless a node V [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

> `child() { return Object.create(this, { write: { value: f } }) }`: a method of the class run on what is made from its own object finds
> the member laid on that one. `over_own(CD, K, V)`: on something made from an object of CD lies V under K

<a id="over_own"></a>`over_own`(CD, K, V) either:

1. if [`made_from_own`](#made_from_own)(H, CD) and [`has`](js-jsx.rofl.md#has)(H, K, V);
2. if all of:
   - [`made_from_own`](#made_from_own)(H, CD);
   - a node X [is the value of](js-bundles.rofl.md#takes) a node H;
   - [`puts`](js-bundles.rofl.md#puts)(X, K, V).

<a id="made_from_own"></a>`made_from_own`(H, CD) either:

1. if [`created_from`](js-prototypes.rofl.md#created_from)(H, P) and a node P [is the this of the class](js-prototypes.rofl.md#in_class) CD;
2. if all of:
   - [`created_from`](js-prototypes.rofl.md#created_from)(H, P);
   - a node P [is the value of](js-bundles.rofl.md#takes) a node T;
   - T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

`lands`(V, J), in the walk if [`over_own`](#over_own)(CD, K, V) and [`need`](js-named-calls.rofl.md#need)(any(CD), K, J).

> A PROXY A FUNCTION GIVES BACK, `return new Proxy(o, { get: (t, k) => k === 'run' ? run : t[k] })`: under the name the trap tests lies
> what it gives for it, and the rest is the target's own

<a id="far_proxy"></a>`far_proxy`(P) either:

1. if [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, something) and some function [gives back](js-text.rofl.md#ret) a node P;
2. if all of:
   - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, something);
   - some function [gives back](js-text.rofl.md#ret) a node E;
   - E [is the value of](js-bundles.rofl.md#takes) a node P.

A node is asked at("get", tg(P)) if [`far_proxy`](#far_proxy)(P) and [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, it).

<a id="for_name"></a>`for_name`(far(P), F, 1) if [`far_proxy`](#far_proxy)(P) and [`trap_of`](js-walk-proxy.rofl.md#trap_of)(P, F).

`thing`(P) if [`far_proxy`](#far_proxy)(P).

`born`(P) if [`far_proxy`](#far_proxy)(P).

`has_k`(P, K) if [`far_trap`](#far_trap)(P, F) and [`given_for`](#given_for)(F, K, something).

`lands`(V, J), in the walk if all of:
  - [`far_trap`](#far_trap)(P, F);
  - [`given_for`](#given_for)(F, K, V);
  - [`asked`](js-concurrency.rofl.md#asked)(P, K, J) in the walk.

<a id="far_trap"></a>`far_trap`(P, F) if all of:
  - [`far_proxy`](#far_proxy)(P);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, H);
  - a node H [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`has`](js-jsx.rofl.md#has)(O, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F.

<a id="given_for"></a>`given_for`(F, K, E) if all of:
  - [`far_trap`](#far_trap)(something, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`ret_holds`](js-walk-proxy.rofl.md#ret_holds)(E, T, `truthy`);
  - [`named_true`](js-walk-proxy.rofl.md#named_true)(T, K).

`given_for`(F, K, V) if all of:
  - [`far_trap`](#far_trap)(something, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`executes_if`](#executes_if)(V, T, `truthy`);
  - E [is the value of](js-bundles.rofl.md#takes) a node V;
  - [`named_true`](js-walk-proxy.rofl.md#named_true)(T, K).

> (and a method of the target's class, run on the proxy, reads there too: `compose() { return new Proxy(this, ..) }`)

`over_own`(CD, K, V) if all of:
  - [`far_trap`](#far_trap)(P, F);
  - [`given_for`](#given_for)(F, K, V);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, T, something);
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

`hands_q`(P, T) if all of:
  - [`far_proxy`](#far_proxy)(P);
  - [`lets_whole`](js-walk-proxy.rofl.md#lets_whole)(P);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, T, something);
  - a node T [is the this of](js-text.rofl.md#this_of) some function.

> `const shown = c.commands.filter(..); shown.push(help); return shown`: the list the host made is the one given back, with what was put in it.
> (only of `filter`: with `map` and `concat` too, every list a function gives back would hold what is put in any, and whole src/vs of vscode
> does not end)

`a_list`(C) if all of:
  - [`list_op`](js-walk-lists.rofl.md#list_op)(C, something, "filter");
  - some function [gives back](js-text.rofl.md#ret) a node V;
  - V [is the value of](js-bundles.rofl.md#takes) a node C.

`puts`(X, `each`, V) if all of:
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - a node X [is the value of](js-bundles.rofl.md#takes) a node C;
  - [`a_list`](js-walk-lists.rofl.md#a_list)(C).

`thing`(C) if [`a_list`](js-walk-lists.rofl.md#a_list)(C) and a node C [is asked](js-bundles.rofl.md#does) put(`each`, something).

> `['open', 'close'].forEach((m) => Object.defineProperty(P, `on${m}`, { get() { .. }, set(f) { .. } }))`: a name glued of a text and
> one of a list walked there, and the function a description gives for a write

`key_text_of`(E, K) if [`name_glued`](#name_glued)(E, K).

<a id="name_glued"></a>`name_glued`(E, K) if all of:
  - [`glued_key`](#glued_key)(E, Y, X, B);
  - [`walks_words`](#walks_words)(X, L);
  - [`nth`](#nth)(L, something, S);
  - [`literal`](#literal)(S, N);
  - `string` is type_of(N);
  - K is concat(Y, concat(N, B)).

<a id="walks_words"></a>`walks_words`(X, L) either:

1. if all of:
   - [`glued_key`](#glued_key)(something, something, X, something);
   - [`loop_use`](js-text.rofl.md#loop_use)(X, L);
   - [`array`](#array)(L);
2. if all of:
   - [`glued_key`](#glued_key)(something, something, X, something);
   - X [finds its name in](js-dataflow.rofl.md#name_scope) Name in some file a node F;
   - [`param`](js-named-calls.rofl.md#param)(F, 0, P) in the value;
   - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
   - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 F;
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [names the key](js-structure.rofl.md#prop_name) of L a key W;
   - [`walks_all`](js-prototypes.rofl.md#walks_all)(W);
   - [`array`](#array)(L).

<a id="glued_key"></a>`glued_key`(E, Y, X, B) either:

1. if all of:
   - [`wants_name`](js-prototypes.rofl.md#wants_name)(E);
   - [`template_part`](#template_part)(E, 0, S);
   - [`literal`](#literal)(S, Y);
   - [`template_part`](#template_part)(E, 1, X);
   - [`template_part`](#template_part)(E, 2, T);
   - [`literal`](#literal)(T, B);
   - unless [`template_part`](#template_part)(E, 3, something);
2. if all of:
   - [`wants_name`](js-prototypes.rofl.md#wants_name)(E);
   - [`binary`](#binary)(E, "+", S, X);
   - [`literal`](#literal)(S, A);
   - `string` is type_of(A);
   - B is "";
3. if all of:
   - [`wants_name`](js-prototypes.rofl.md#wants_name)(E);
   - [`binary`](#binary)(E, "+", X, S);
   - [`literal`](#literal)(S, B);
   - `string` is type_of(B);
   - Y is "".

`described`(D, V) if [`has`](js-jsx.rofl.md#has)(D, "set", V) and [`is_descriptor`](js-prototypes.rofl.md#is_descriptor)(D).

`setter`(F) if [`laid_setter`](#laid_setter)(F).

<a id="laid_setter"></a>`laid_setter`(F) if all of:
  - [`is_descriptor`](js-prototypes.rofl.md#is_descriptor)(D);
  - [`has`](js-jsx.rofl.md#has)(D, "set", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> (what is written is what such a setter is handed. Of a setter of a class, `set value(v) { this._v = v }`, it is not carried: every object of
> the class would hold what is written to any)

An invocation gets at 0 a node V if all of:
  - [`written`](js-guards.rofl.md#written)(it) in the walk;
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`laid_key`](#laid_key)(K);
  - [`assign`](#assign)(X, it, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign).

<a id="laid_key"></a>`laid_key`(K) if some class [holds for its objects](js-prototypes.rofl.md#field) K and S, and [`laid_setter`](#laid_setter)(S).

> A GETTER LAID BY A DESCRIPTION, `Object.defineProperties(f, { client: { get() { .. } } })`, runs where the name is read

<a id="got_asked"></a>`got_asked`(G, rd(T, K)) if all of:
  - [`by_description`](js-named-calls.rofl.md#by_description)(something, K, D);
  - [`has`](js-jsx.rofl.md#has)(D, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is asked](js-bundles.rofl.md#does) rd(T, K).

<a id="read_by"></a>`read_by`(R) if [`got_asked`](#got_asked)(something, R).

`could_enter`(N, G) if all of:
  - [`got_asked`](#got_asked)(G, R);
  - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
  - unless a member N [is only written](js-controlflow.rofl.md#only_written).

> WHAT IS COMPOSED IS OF THE CALL THAT COMPOSED IT. `compose(...steps) { let go = this.go; for (const s of steps) go = s(go); const all = go;
> return new Proxy(this, { get: (t, k) => k === 'go' ? (x) => all(x) : t[k] }) }`: on `client.compose(a).go(x)`, `all` is what `a` gave back
> and not what the steps of every other `compose` did. `folds_in(F, P, K, G, D)`: F gives back a thing under whose name K lies G, and in G the
> call D runs what one of F's own arguments, from the place P on, gave back

<a id="folds_in"></a>`folds_in`(F, P, K, G, D) if all of:
  - [`lays_fn`](#lays_fn)(F, K, G);
  - [`calls_in_member`](#calls_in_member)(G, D, N);
  - [`folds_steps`](#folds_steps)(N, F, P).

<a id="lays_fn"></a>`lays_fn`(F, K, G) either:

1. if all of:
   - F [gives back](js-text.rofl.md#ret) a node X;
   - [`far_trap`](#far_trap)(X, T);
   - [`given_for`](#given_for)(T, K, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
   - G is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - F [gives back](js-text.rofl.md#ret) a node X;
   - [`far_trap`](#far_trap)(X, T);
   - [`given_for`](#given_for)(T, K, V);
   - a node V [is the value of](js-bundles.rofl.md#takes) G;
   - G is a [function](js-callgraph.rofl.md#fn_node).

<a id="calls_in_member"></a>`calls_in_member`(G, D, N) if all of:
  - [`lays_fn`](#lays_fn)(something, something, G);
  - G [is nearest to](#nearest_v) a node D;
  - D [calls what is at](js-jsx.rofl.md#callee) a node N.

<a id="folds_steps"></a>`folds_steps`(N, F, P) if all of:
  - [`goes_back`](#goes_back)(N, Z);
  - an invocation Z [calls what is at](js-jsx.rofl.md#callee) a node U;
  - U [is an element of](js-text.rofl.md#elof) a node L;
  - [`goes_back`](#goes_back)(L, R);
  - [`rest`](js-text.rofl.md#rest)(R, F, P).

<a id="goes_back"></a>`goes_back`(N, E) either:

1. if [`calls_in_member`](#calls_in_member)(something, something, N) and E is N;
2. if all of:
   - [`goes_back`](#goes_back)(something, Z);
   - an invocation Z [calls what is at](js-jsx.rofl.md#callee) a node U;
   - U [is an element of](js-text.rofl.md#elof) N;
   - E is N;
3. if [`goes_back`](#goes_back)(N, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) E.

> the call X is of what S composed

<a id="folded_by"></a>`folded_by`(S, F) if [`folds_in`](#folds_in)(F, something, something, something, something) and [`runs`](js-callgraph.rofl.md#runs)(S, F) in the walk.

<a id="composed_asks"></a>`composed_asks`(S, K, J) either:

1. if all of:
   - [`folded_by`](#folded_by)(S, something);
   - an invocation S [is asked of its result](js-jsx.rofl.md#result) T;
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, J);
2. if [`folded_by`](#folded_by)(S, something) and an invocation S [is asked of its result](js-jsx.rofl.md#result) at(K, J).

`looked`(J) if [`composed_asks`](#composed_asks)(something, something, J).

<a id="composed_run"></a>`composed_run`(X, S, K) either:

1. if [`composed_asks`](#composed_asks)(S, K, run(X)) and an invocation X [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - [`composed_asks`](#composed_asks)(S, K, J);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(J, run(X));
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) some node.

> (in a method of the class it is not told which: of each. `this.go` of `compose` itself is what that very call was made on)

`composed_run`(X, S, K) if [`asks_folded`](#asks_folded)(X, F, K) and [`folded_by`](#folded_by)(S, F).

<a id="asks_folded"></a>`asks_folded`(X, F, K) if all of:
  - [`reads_folded`](#reads_folded)(N, F, K);
  - [`does_few`](js-walk-questions.rofl.md#does_few)(N, run(X));
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) some node.

`looked`(J) if [`reads_folded`](#reads_folded)(N, something, something) and [`does_few`](js-walk-questions.rofl.md#does_few)(N, J).

<a id="reads_folded"></a>`reads_folded`(N, F, K) if all of:
  - [`own_folded`](#own_folded)(F, CD);
  - [`folds_in`](#folds_in)(F, something, K, something, something);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
  - unless [`inside`](#inside)(F, N).

`composed_run`(X, S, K) if all of:
  - [`twice_folded`](#twice_folded)(S, F);
  - [`folds_in`](#folds_in)(F, something, K, something, something);
  - [`own_folded`](#own_folded)(F, CD);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
  - [`inside`](#inside)(F, N);
  - a node N [is asked](js-bundles.rofl.md#does) run(an invocation X);
  - X [calls what is at](js-jsx.rofl.md#callee) some node.

> `client.compose(a).compose(b)`

<a id="twice_folded"></a>`twice_folded`(S, F) if all of:
  - [`named_folder`](#named_folder)(S);
  - [`named_folder`](#named_folder)(Z);
  - an invocation Z [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
  - [`made_for_it`](#made_for_it)(R, S);
  - [`folded_by`](#folded_by)(S, F).

`looked`(J) if [`folds_key`](#folds_key)(something, N) and [`does_few`](js-walk-questions.rofl.md#does_few)(N, J).

<a id="folds_key"></a>`folds_key`(F, N) if all of:
  - [`own_folded`](#own_folded)(F, CD);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, something) in the walk;
  - [`inside`](#inside)(F, N).

<a id="own_folded"></a>`own_folded`(F, CD) if all of:
  - [`folds_in`](#folds_in)(F, something, K, something, something);
  - F [gives back](js-text.rofl.md#ret) a node X;
  - [`far_trap`](#far_trap)(X, something);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(X, T, something);
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

<a id="step_run"></a>`step_run`(X, S, D, P) if all of:
  - [`composed_run`](#composed_run)(X, S, K);
  - [`runs`](js-callgraph.rofl.md#runs)(S, F) in the walk;
  - [`folds_in`](#folds_in)(F, P, K, something, D).

A node Y is asked a job N either:

1. if all of:
   - [`step_run`](#step_run)(X, S, D, P);
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) Y at an index I;
   - I >= P;
   - N is back(st(X, D));
2. if all of:
   - [`step_run`](#step_run)(X, S, D, P);
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) Y at an index P;
   - N is at(`each`, back(st(X, D))).

`by_closure`(X, D, G) if [`step_run`](#step_run)(X, S, D, something) and [`folds_in`](#folds_in)(something, something, something, G, D).

<a id="of_step"></a>`of_step`(Z, D) if all of:
  - [`folds_in`](#folds_in)(F, P, something, something, D);
  - an invocation D [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`goes_back`](#goes_back)(N, Z);
  - an invocation Z [calls what is at](js-jsx.rofl.md#callee) a node U;
  - U [is an element of](js-text.rofl.md#elof) a node L;
  - [`goes_back`](#goes_back)(L, R);
  - [`rest`](js-text.rofl.md#rest)(R, F, P).

`could_enter`(D, F) if [`step_run`](#step_run)(X, something, D, something) and [`runs`](js-callgraph.rofl.md#runs)(cl(X, D), F) in the walk.

In the code:

`walked`(D, F) if all of:
  - [`step_run`](#step_run)(X, something, D, something);
  - [`runs`](js-callgraph.rofl.md#runs)(cl(X, D), F) in the walk;
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(D).

> what the step gives back is what is asked of X, where G gives back what D does

In the walk:

Cl(an invocation X, D) is asked of its result J if all of:
  - [`step_run`](#step_run)(X, something, D, something);
  - [`folds_out`](#folds_out)(D);
  - X [is asked of its result](js-jsx.rofl.md#result) J.

> (of a method that hands it on, `send(x) { return this.go(x) }`, whose call is asked in its place: what is asked of any)

Cl(X, a node D) is asked of its result J if all of:
  - [`asks_folded`](#asks_folded)(X, something, something);
  - [`step_run`](#step_run)(X, something, D, something);
  - [`folds_out`](#folds_out)(D);
  - D [is asked within](js-walk-sources.rofl.md#inner) some frame and J.

<a id="folds_out"></a>`folds_out`(D) if [`folds_in`](#folds_in)(something, something, something, G, D) and G [returns](js-dataflow.rofl.md#returns) a node D.

St(X, D) hands on run(cl(X, D)) if [`step_run`](#step_run)(X, something, D, something).

`plain_t`(st(X, D)) if [`step_run`](#step_run)(X, something, D, something).

<a id="made_for_it"></a>`made_for_it`(R, W) either:

1. if all of:
   - [`named_folder`](#named_folder)(Z);
   - an invocation Z [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
   - W is R;
2. if [`made_for_it`](#made_for_it)(R, X) and a node X [is the value of](js-bundles.rofl.md#takes) W.

<a id="named_folder"></a>`named_folder`(S) if all of:
  - [`folds_in`](#folds_in)(F, something, something, something, something);
  - some class [holds for its objects](js-prototypes.rofl.md#field) M and F;
  - an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of some node M.

> WHAT A STEP IS PUT OVER: `for (const s of steps) go = s(go)`: in `compose(a, b)` the go that b is handed is what a gave back, and a's is
> the one before the loop. `step_at(S, I, A, M)`: the I-th of what S composes is A, a function M or a call that gives M

<a id="fold_call"></a>`fold_call`(Z, J, F, P) if all of:
  - [`folds_in`](#folds_in)(F, P, something, something, D);
  - [`of_step`](#of_step)(Z, D);
  - an invocation Z [gets](js-jsx.rofl.md#arg) at an index J a node X;
  - X [is the value of](js-bundles.rofl.md#takes) Z.

<a id="folder_arg"></a>`folder_arg`(S, I, X) either:

1. if all of:
   - [`named_folder`](#named_folder)(S);
   - [`folds_in`](#folds_in)(something, P, something, something, something);
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - I >= P;
2. if all of:
   - [`named_folder`](#named_folder)(S);
   - [`folds_in`](#folds_in)(something, P, something, something, something);
   - [`spread_args`](#spread_args)(S, I, X);
   - I >= P.

<a id="folder_lays"></a>`folder_lays`(S, I, X) if [`folder_arg`](#folder_arg)(S, I, X).

`folder_lays`(S, I, B) if [`folder_lays`](#folder_lays)(S, I, X) and a node X [is the value of](js-bundles.rofl.md#takes) a node B.

<a id="step_of"></a>`step_of`(S, I, X) either:

1. if all of:
   - [`folder_arg`](#folder_arg)(S, I, X);
   - unless [`spread_args`](#spread_args)(S, I, X);
   - unless [`array`](#array)(X);
2. if all of:
   - [`folder_lays`](#folder_lays)(S, P, L);
   - [`array`](#array)(L);
   - a node L [has the element](js-dataflow.rofl.md#array_elem) at an index J X;
   - I is P + J.

<a id="step_is"></a>`step_is`(X, N) either:

1. if [`step_of`](#step_of)(something, something, X) and N is X;
2. if [`step_is`](#step_is)(X, V) and a node V [is the value of](js-bundles.rofl.md#takes) N.

<a id="step_at"></a>`step_at`(S, I, X, M) either:

1. if all of:
   - [`step_of`](#step_of)(S, I, X);
   - [`step_is`](#step_is)(X, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) M;
   - M is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`step_of`](#step_of)(S, I, X);
   - [`step_is`](#step_is)(X, V);
   - a call V [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`gives_fn`](js-named-calls.rofl.md#gives_fn)(G, M).

<a id="known_step"></a>`known_step`(Z, J, M) if [`fold_call`](#fold_call)(Z, J, something, something) and [`step_at`](#step_at)(something, something, something, M).

`put_over`(M, J, B) if all of:
  - [`step_at`](#step_at)(S, I, something, M);
  - [`folded_by`](#folded_by)(S, F);
  - [`fold_call`](#fold_call)(something, J, F, something);
  - K is I - 1;
  - [`step_of`](#step_of)(S, K, B).

<a id="put_first"></a>`put_first`(S, M) if all of:
  - [`step_at`](#step_at)(S, I, something, M);
  - K is I - 1;
  - unless [`step_of`](#step_of)(S, K, something).

A node is asked back(sp(M, J)) if [`put_over`](js-walk-objects.rofl.md#put_over)(M, J, it).

Sp(M, an index J) hands on a job T if [`put_over`](js-walk-objects.rofl.md#put_over)(M, J, something) and M [is asked of its argument](js-walk-arms.rofl.md#socket) at J T.

`plain_t`(sp(M, J)) if [`put_over`](js-walk-objects.rofl.md#put_over)(M, J, something).

`handed_by`(M, J, B) if all of:
  - [`put_first`](#put_first)(S, M);
  - [`folded_by`](#folded_by)(S, F);
  - [`fold_call`](#fold_call)(Z, J, F, something);
  - an invocation Z [gets](js-jsx.rofl.md#arg) at an index J a node X;
  - X [is the value of](js-bundles.rofl.md#takes) a node B;
  - B differs from Z;
  - unless [`own_start`](#own_start)(F, B, something).

> WHAT IS COMPOSED IS THE OBJECT IT WAS COMPOSED ON, but for what the trap gives: `new Client().compose(a).close()` is the `close` of Client
> and not of every heir of the class `compose` is written in; and the go the first step is put over, `this.go.bind(this)`, is that object's.
>   over_self(S, R)       the call S gives back R under a trap;  own_start(F, B, K): in F, B is `this.K`, or that bound

<a id="self_proxy"></a>`self_proxy`(F, T) if all of:
  - F [gives back](js-text.rofl.md#ret) a node X;
  - [`far_trap`](#far_trap)(X, T);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(X, O, something);
  - a node O [is the this of](js-text.rofl.md#this_of) F.

<a id="self_says"></a>`self_says`(K) if [`self_proxy`](#self_proxy)(F, something), and some class [holds for its objects](js-prototypes.rofl.md#field) K and F.

<a id="over_self"></a>`over_self`(S, R) if all of:
  - [`self_says`](#self_says)(K);
  - an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node R a key K.

<a id="trap_gives"></a>`trap_gives`(F, K) if [`self_gives`](#self_gives)(F, K, something).

<a id="self_gives"></a>`self_gives`(F, K, V) if [`self_proxy`](#self_proxy)(F, T) and [`given_for`](#given_for)(T, K, V).

<a id="over_call"></a>`over_call`(S, F) if [`over_self`](#over_self)(S, something) and [`self_proxy`](#self_proxy)(F, something).

`asked_over`(R, F, J), in the walk either:

1. if all of:
   - [`over_self`](#over_self)(S, R);
   - [`over_call`](#over_call)(S, F);
   - [`runs`](js-callgraph.rofl.md#runs)(S, F) in the walk;
   - an invocation S [is asked of its result](js-jsx.rofl.md#result) J;
2. if all of:
   - [`over_self`](#over_self)(S, R);
   - [`over_call`](#over_call)(S, F);
   - [`runs`](js-callgraph.rofl.md#runs)(S, F) in the walk;
   - a node S [is asked within](js-walk-sources.rofl.md#inner) some frame and J.

A node R is asked a job N either:

1. if all of:
   - [`asked_over`](js-search.rofl.md#asked_over)(R, F, at(K, J)) in the walk;
   - N is at(K, J);
   - unless [`trap_gives`](#trap_gives)(F, K);
2. if all of:
   - [`asked_over`](js-search.rofl.md#asked_over)(R, F, T) in the walk;
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, J);
   - N is at(K, J);
   - unless [`trap_gives`](#trap_gives)(F, K);
3. if [`asked_over`](js-search.rofl.md#asked_over)(R, something, put(K, V)) in the walk and N is put(K, V).

`lands`(V, J), in the walk either:

1. if [`asked_over`](js-search.rofl.md#asked_over)(something, F, at(K, J)) in the walk and [`self_gives`](#self_gives)(F, K, V);
2. if all of:
   - [`asked_over`](js-search.rofl.md#asked_over)(something, F, T) in the walk;
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, J);
   - [`self_gives`](#self_gives)(F, K, V).

A node is asked what(A) if [`asked_over`](js-search.rofl.md#asked_over)(it, something, what(A)) in the walk.

<a id="own_start"></a>`own_start`(F, B, K) either:

1. if all of:
   - [`fold_call`](#fold_call)(Z, something, F, something);
   - an invocation Z [gets](js-jsx.rofl.md#arg) at some index a node X;
   - X [is the value of](js-bundles.rofl.md#takes) a node B;
   - B [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) F;
2. if all of:
   - [`fold_call`](#fold_call)(Z, something, F, something);
   - an invocation Z [gets](js-jsx.rofl.md#arg) at some index a node X;
   - X [is the value of](js-bundles.rofl.md#takes) a node B;
   - B [is the value of](js-bundles.rofl.md#takes) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) F.

<a id="own_first"></a>`own_first`(S, M, J, K) if all of:
  - [`put_first`](#put_first)(S, M);
  - [`folded_by`](#folded_by)(S, F);
  - [`fold_call`](#fold_call)(something, J, F, something);
  - [`own_start`](#own_start)(F, something, K).

A node is asked at(K, sp(M, J)) if [`own_first`](#own_first)(S, M, J, K) and [`over_self`](#over_self)(S, it).

Sp(M, an index J) hands on a job T if [`own_first`](#own_first)(something, M, J, something) and M [is asked of its argument](js-walk-arms.rofl.md#socket) at J T.

`plain_t`(sp(M, J)) if [`own_first`](#own_first)(something, M, J, something).

