---
world: js-walk
books: ast_oxc, code, flow, main, tree, value, walk
default: walk
---

# js-walk

> A USE WALKS BACK TO WHERE THE VALUE IS BORN, AND A FIELD BELONGS TO ITS OBJECT. Jobs: `run(C)` (call C runs it),
> `at(K, J)` (J is done to what it holds under K), `put(K, V)` (V is written there),
> `back(J)` (it is run, and J is done to what it gives back). `does(E, J)`: J is done to what E gives.

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global_prototype"></a>A name Name has the prototype P (`lib_global_prototype(Name, P)`)
- from js-ambient, in the main: [primitive_prototype](js-ambient.rofl.md#primitive_prototype)
- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs), [type_name_at](js-callgraph.rofl.md#type_name_at)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [member_type_at](js-callgraph.rofl.md#member_type_at), [names_lib](js-callgraph.rofl.md#names_lib)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-concurrency, in the task: [outside](js-concurrency.rofl.md#outside), [own_run](js-concurrency.rofl.md#own_run)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [guarded](js-controlflow.rofl.md#guarded), [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [assigned](js-dataflow.rofl.md#assigned), [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in), [imports_name](js-dataflow.rofl.md#imports_name), [symbol_key](js-dataflow.rofl.md#symbol_key)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [ctor_of](js-dataflow.rofl.md#ctor_of), [lands](js-dataflow.rofl.md#lands), [lit_of](js-dataflow.rofl.md#lit_of), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [node_of](js-dataflow.rofl.md#node_of), [param_member](js-dataflow.rofl.md#param_member), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects_c](js-dataflow.rofl.md#selects_c), [super_of](js-dataflow.rofl.md#super_of)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-effect-under, in the effect: [each_of](js-effect-under.rofl.md#each_of)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [new](js-jsx.rofl.md#new), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result), [runs_plain](js-jsx.rofl.md#runs_plain), [settled](js-jsx.rofl.md#settled)
- from js-libraries: [hands_q](js-libraries.rofl.md#hands_q), [jobs](js-libraries.rofl.md#jobs), [same](js-libraries.rofl.md#same), [x_cb](js-libraries.rofl.md#x_cb)
- from js-modules, in the code: [module_target](js-modules.rofl.md#module_target)
- from js-named-calls: [asker](js-named-calls.rofl.md#asker), [at_obj](js-named-calls.rofl.md#at_obj), [could_enter](js-named-calls.rofl.md#could_enter), [fed](js-named-calls.rofl.md#fed), [free](js-named-calls.rofl.md#free), [getter](js-named-calls.rofl.md#getter), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [field](js-prototypes.rofl.md#field)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-text, in the code: [typeof_test](js-text.rofl.md#typeof_test)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [dead](js-text.rofl.md#dead), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [modm](js-text.rofl.md#modm), [of_primitive](js-text.rofl.md#of_primitive), [setter](js-text.rofl.md#setter), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of), [under_key](js-text.rofl.md#under_key), [x_pdef](js-text.rofl.md#x_pdef), [x_then](js-text.rofl.md#x_then)
- from js-walk-arms: [armed](js-walk-arms.rofl.md#armed), [else_itself](js-walk-arms.rofl.md#else_itself), [handed_by](js-walk-arms.rofl.md#handed_by), [in_arm](js-walk-arms.rofl.md#in_arm), [no_call](js-walk-arms.rofl.md#no_call), [socket](js-walk-arms.rofl.md#socket)
- from js-walk-closures: [by_path](js-walk-closures.rofl.md#by_path), [captures](js-walk-closures.rofl.md#captures), [captures_this](js-walk-closures.rofl.md#captures_this), [hangs](js-walk-closures.rofl.md#hangs), [loose](js-walk-closures.rofl.md#loose)
- from js-walk-copies: [is_host](js-walk-copies.rofl.md#is_host), [renamed](js-walk-copies.rofl.md#renamed)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said), [class_by_call](js-walk-derived.rofl.md#class_by_call)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy), [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language, in the main: [strict](js-walk-language.rofl.md#strict)
- from js-walk-language: [framed](js-walk-language.rofl.md#framed), [of](js-walk-language.rofl.md#of), [returns_own](js-walk-language.rofl.md#returns_own), [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [asks_nth](js-walk-lists.rofl.md#asks_nth), [el_mem](js-walk-lists.rofl.md#el_mem), [on_list](js-walk-lists.rofl.md#on_list), [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-literals: [by_fn_kind](js-walk-literals.rofl.md#by_fn_kind), [length_test](js-walk-literals.rofl.md#length_test)
- from js-walk-objects: [above](js-walk-objects.rofl.md#above), [asked_again](js-walk-objects.rofl.md#asked_again), [filled_call](js-walk-objects.rofl.md#filled_call), [keeper_fn](js-walk-objects.rofl.md#keeper_fn), [kept_fn](js-walk-objects.rofl.md#kept_fn), [meets](js-walk-objects.rofl.md#meets), [met](js-walk-objects.rofl.md#met), [of_scope](js-walk-objects.rofl.md#of_scope), [out](js-walk-objects.rofl.md#out), [owned](js-walk-objects.rofl.md#owned)
- from js-walk-origins: [of_step](js-walk-origins.rofl.md#of_step), [over_call](js-walk-origins.rofl.md#over_call)
- from js-walk-paths: [at_path](js-walk-paths.rofl.md#at_path)
- from js-walk-promises: [of_promise](js-walk-promises.rofl.md#of_promise), [on_promise](js-walk-promises.rofl.md#on_promise)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [does_full](js-walk-questions.rofl.md#does_full), [doors_in](js-walk-questions.rofl.md#doors_in), [jobs_few](js-walk-questions.rofl.md#jobs_few), [jobs_in](js-walk-questions.rofl.md#jobs_in), [reader](js-walk-questions.rofl.md#reader), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-rows: [told_was](js-walk-rows.rofl.md#told_was)
- from js-walk-sources: [back_door](js-walk-sources.rofl.md#back_door), [from_call](js-walk-sources.rofl.md#from_call), [host_ret](js-walk-sources.rofl.md#host_ret), [inner](js-walk-sources.rofl.md#inner), [tail](js-walk-sources.rofl.md#tail)
- from js-walk-tables: [off_its_test](js-walk-tables.rofl.md#off_its_test)
- from js-walk-throws: [k_catch](js-walk-throws.rofl.md#k_catch), [sets](js-walk-throws.rofl.md#sets), [settler](js-walk-throws.rofl.md#settler)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="edge"></a>`edge`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="extends"></a>`extends`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="mark"></a>`mark`
  - <a id="target"></a>`target`
  - <a id="unary"></a>`unary`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- `assigned`(L), in the walk if [`assign`](#assign)(something, L, something).
- `guarded`(U), in the walk if [`guard`](js-concurrency.rofl.md#guard)(U, something, something) in the walk.
- A job is a job of its own if it [is a door](js-walk-lists.rofl.md#tok_b).

A node

- is asked run(an invocation C) if all of:
  - C [calls what is at](js-jsx.rofl.md#callee) it;
  - unless [`dead`](js-text.rofl.md#dead)(C);
  - unless [`of_primitive`](js-text.rofl.md#of_primitive)(C);
  - unless [`on_list`](js-walk-lists.rofl.md#on_list)(C).
- is asked put(a key K, V) if all of:
  - [`puts`](js-bundles.rofl.md#puts)(it, K, V);
  - K [is asked for](js-jsx.rofl.md#known);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope);
  - unless [`on_promise`](js-walk-promises.rofl.md#on_promise)(it, K).
- is asked at(a key K, to(a node N)) if all of:
  - N [reads the key](js-bundles.rofl.md#mem) of it K;
  - K [is asked for](js-jsx.rofl.md#known);
  - N [is asked something](js-walk-effects.rofl.md#busy);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope);
  - unless [`of_promise`](js-walk-promises.rofl.md#of_promise)(N).
- is asked at(a key K, to(a node E)) if all of:
  - [`el_mem`](js-walk-lists.rofl.md#el_mem)(E, it, K);
  - K [is asked for](js-jsx.rofl.md#known);
  - E [is asked something](js-walk-effects.rofl.md#busy);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope).

A node N is asked something either:

1. if [`asker`](js-named-calls.rofl.md#asker)(N) and N [is asked](js-bundles.rofl.md#does) some job;
2. if [`guarded`](js-controlflow.rofl.md#guarded)(N) in the walk and [`does_few`](js-walk-questions.rofl.md#does_few)(N, something);
3. if [`back_door`](js-walk-sources.rofl.md#back_door)(something, something, N, something) and [`does_few`](js-walk-questions.rofl.md#does_few)(N, something).

`asker`(N) either:

1. if a node N [reads the key](js-bundles.rofl.md#mem) of some node some key;
2. if [`el_mem`](js-walk-lists.rofl.md#el_mem)(N, something, something);
3. if a node N [is an element of](js-text.rofl.md#elof) some node;
4. if [`hangs`](js-walk-closures.rofl.md#hangs)(N, something, something).

A job E hands on a job J either:

1. if all of:
   - a node N [is asked](js-bundles.rofl.md#does) J;
   - [`asker`](js-named-calls.rofl.md#asker)(N);
   - E is to(N);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(N) in the walk;
   - unless [`under_key`](js-text.rofl.md#under_key)(N, something);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(N);
2. if [`asker`](js-named-calls.rofl.md#asker)(N), [`past_guard`](#past_guard)(N, J), and E is to(N);
3. if all of:
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) J;
   - [`returns`](js-dataflow.rofl.md#returns)(C) in the walk;
   - E is rs(C);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(C).

`returns`(C), in the walk if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`returns_own`](js-walk-language.rofl.md#returns_own)(F).

A job N hands on a job J either:

1. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and J;
   - [`hangs`](js-walk-closures.rofl.md#hangs)(C, something, something);
   - N is fr(C);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(C);
2. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) W and J;
   - [`binds`](#binds)(B);
   - N is fm(B, W);
   - unless [`host_ret`](js-walk-sources.rofl.md#host_ret)(B);
3. if all of:
   - B [is asked with no call at hand](js-walk-closures.rofl.md#loose) J;
   - [`binds`](#binds)(B);
   - N is fm(B, `loose`);
   - unless [`host_ret`](js-walk-sources.rofl.md#host_ret)(B).

<a id="binds"></a>`binds`(B) either:

1. if [`captures`](js-walk-closures.rofl.md#captures)(B, something, something, something, something);
2. if [`captures_this`](js-walk-closures.rofl.md#captures_this)(B, something, something).

Ks(X, K) hands on a job J if [`lands_key`](#lands_key)(X, K, T) and [`jobs_to`](#jobs_to)(T, J).

> (the questions asked again by an own field, by a key and by the elements of a list, gone through once)

<a id="jobs_to"></a>`jobs_to`(T, J) if [`asked_again`](js-walk-objects.rofl.md#asked_again)(T) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J).

`asked_again`(T) either:

1. if [`lands_key`](#lands_key)(something, something, T);
2. if [`owned`](js-walk-objects.rofl.md#owned)(something, T);
3. if [`asks_nth`](js-walk-lists.rofl.md#asks_nth)(something, T).

<a id="lands_key"></a>`lands_key`(X, K, T) if all of:
  - [`keyed`](js-text.rofl.md#keyed)(key(X, K), T);
  - key(X, K) [comes from the call](js-walk-sources.rofl.md#from_call) some node;
  - unless [`prim_place`](#prim_place)(key(X, K)).

Ob(an object O, a place P) hands on back(T) if O [is asked of the object](js-walk-language.rofl.md#of) P and back(T).

> what is done where the job came from is done to what it landed on

A node E is asked a job J either:

1. if [`lands`](js-dataflow.rofl.md#lands)(E, T) in the walk and a job T [hands on](js-libraries.rofl.md#jobs) J;
2. if [`lands`](js-dataflow.rofl.md#lands)(E, back(T)) in the walk and J is back(T).

A job N hands on a job E either:

1. if all of:
   - [`meets`](js-walk-objects.rofl.md#meets)(something, something, back(T));
   - N is back(T);
   - E is back(T);
2. if [`keyed`](js-text.rofl.md#keyed)(something, back(T)), N is back(T), and E is back(T).

A key K is asked for either:

1. if [`has`](js-jsx.rofl.md#has)(something, K, something);
2. if some class [holds for its objects](js-prototypes.rofl.md#field) K and some node;
3. if [`modm`](js-text.rofl.md#modm)(something, K, something);
4. if [`puts`](js-bundles.rofl.md#puts)(something, K, something);
5. if [`ctorp`](js-text.rofl.md#ctorp)(something, K, something).

A node is asked at(`each`, to(a node U)) if all of:
  - U [is an element of](js-text.rofl.md#elof) it;
  - U [is asked something](js-walk-effects.rofl.md#busy);
  - unless [`elof_at`](js-text.rofl.md#elof_at)(U, something).

> `xs[0]` is the first, not any

A node is asked at(nth(K), to(a node U)) if all of:
  - U [is an element of](js-text.rofl.md#elof) it;
  - U [is asked something](js-walk-effects.rofl.md#busy);
  - [`elof_at`](js-text.rofl.md#elof_at)(U, K).

`hands_q`(U, V) if all of:
  - [`each_of`](js-effect-under.rofl.md#each_of)(U, F, I) in the walk;
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - [`elem`](js-jsx.rofl.md#elem)(X, V).

> `hands_q(E, X)`: whatever is asked of E is asked of X. Every way of handing on that asks nothing of the question is said here, so that a question looks once
> where it goes and not once for each way

A node X is asked a job J either:

1. if [`hands_q`](js-libraries.rofl.md#hands_q)(E, X) and a node E [is asked](js-bundles.rofl.md#does) J;
2. if all of:
   - a node E [is the value of](js-bundles.rofl.md#takes) X;
   - E [is asked](js-bundles.rofl.md#does) J;
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
3. if a node E [is the value of](js-bundles.rofl.md#takes) X and [`past_guard`](#past_guard)(E, J).

`hands_q`(E, X) if [`brings`](#brings)(E, X).

<a id="brings"></a>`brings`(E, X) if [`imp`](js-text.rofl.md#imp)(E, X) and [`whole`](js-callgraph.rofl.md#whole)(X) in the walk.

`hands_q`(C, R) if [`same`](js-libraries.rofl.md#same)(C, R), unless [`k_catch`](js-walk-throws.rofl.md#k_catch)(C).

`whole`(X), in the walk either:

1. if X [is a function](js-text.rofl.md#is_fn);
2. if X [stands as a class](js-prototypes.rofl.md#cls);
3. if [`modm`](js-text.rofl.md#modm)(X, something, something);
4. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(X);
5. if [`new_at`](js-jsx.rofl.md#new_at)(X).

> THE ARGUMENT

F is asked of its argument at an index I a job J if all of:
  - [`free_at`](#free_at)(E, F, I);
  - a node E [is asked](js-bundles.rofl.md#does) J;
  - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
  - unless [`turned_past`](#turned_past)(E).

<a id="free_at"></a>`free_at`(E, F, I) if all of:
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless [`keeper_fn`](js-walk-objects.rofl.md#keeper_fn)(F);
  - unless a node E [is no object](#no_object);
  - unless [`in_arm`](js-walk-arms.rofl.md#in_arm)(E).

<a id="keeper_at"></a>`keeper_at`(E, F, I) if all of:
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`keeper_fn`](js-walk-objects.rofl.md#keeper_fn)(F);
  - unless a node E [is no object](#no_object);
  - unless [`in_arm`](js-walk-arms.rofl.md#in_arm)(E).

<a id="branch_at"></a>`branch_at`(E) if [`in_arm`](js-walk-arms.rofl.md#in_arm)(E), unless a node E [is no object](#no_object).

> (what a branch does is asked of the calls that take it, js-walk-arms.rofl)

F is asked of its argument at ar(E) a job J if all of:
  - [`armed`](js-walk-arms.rofl.md#armed)(F, E, something);
  - [`at_arm`](#at_arm)(E, J);
  - unless [`keeper_fn`](js-walk-objects.rofl.md#keeper_fn)(F).

<a id="at_arm"></a>`at_arm`(E, J) either:

1. if all of:
   - [`branch_at`](#branch_at)(E);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(E, J);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
2. if [`branch_at`](#branch_at)(E) and [`past_guard`](#past_guard)(E, J);
3. if all of:
   - [`in_arm`](js-walk-arms.rofl.md#in_arm)(E);
   - E [is no object](#no_object);
   - E [is asked](js-bundles.rofl.md#does) what(A);
   - J is what(A).

> `typeof x === 'function' ? x(el) : use(x)`: there x is any thing but a function: no call runs it, and what is asked of it further on
> is behind a door no function goes through

`guard`(U, `falsy`, `fn`), in the walk if [`no_call`](js-walk-arms.rofl.md#no_call)(U), unless a node U [is no object](#no_object).

`shut`(gd(U)), in the walk if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, `fn`) in the walk.

`typeof_shuts` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "function" | `yes` | `falsy` |
| "function" | `no` | `truthy` |
| "object" | `yes` | `truthy` |
| "object" | `no` | `falsy` |

`no_call`(U) if all of:
  - [`typeof_shuts`](#typeof_shuts)(Type, Same, Truth);
  - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, Type, Same);
  - [`holds_at`](#holds_at)(N, G, Truth);
  - [`still_named`](#still_named)(U, N, Name, File).

F is asked of its argument at an index I a job J if all of:
  - [`free_at`](#free_at)(E, F, I);
  - [`past_guard`](#past_guard)(E, J);
  - unless [`turned_past`](#turned_past)(E).

Declared as facts:

- <a id="typeof_shuts"></a>`typeof_shuts` — rows in this file

> `(next) => { if (typeof next === 'function') next = next(was); keep(next) }`: past that line a function handed as `next` is gone. The door stands
> before the argument alone, `turned_past(E)`, for what the function gave back may be a function too

F is asked of its argument at an index I a job J if all of:
  - [`free_at`](#free_at)(E, F, I);
  - [`turned_past`](#turned_past)(E);
  - [`past_guard`](#past_guard)(turned_past(E), J).

<a id="turned_past"></a>`turned_past`(U) if all of:
  - [`param`](js-named-calls.rofl.md#param)(U, F, I);
  - [`turned_over`](#turned_over)(S, F, I);
  - [`nth`](#nth)(P, K, S);
  - [`nth`](#nth)(P, L, N);
  - L > K;
  - [`inside`](#inside)(N, U).

<a id="turned_over"></a>`turned_over`(S, F, I) if all of:
  - [`asks_fn`](#asks_fn)(S, G);
  - [`executes_if`](#executes_if)(B, G, `truthy`);
  - [`made_over`](#made_over)(B, F, I).

<a id="asks_fn"></a>`asks_fn`(S, G) if [`typeof_test`](js-text.rofl.md#typeof_test)(G, something, something, "function", `yes`) and [`edge`](#edge)(S, G).

<a id="made_over"></a>`made_over`(B, F, I) if all of:
  - [`assign`](#assign)(X, L, something);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - [`param`](js-named-calls.rofl.md#param)(L, F, I);
  - [`right_in`](#right_in)(X, B).

<a id="right_in"></a>`right_in`(X, B) either:

1. if [`assign`](#assign)(X, something, something) and [`edge`](#edge)(B, X);
2. if [`assign`](#assign)(X, something, something), [`edge`](#edge)(B, S), and [`edge`](#edge)(S, X).

`no_call`(turned_past(E)) if [`turned_past`](#turned_past)(E).

Turned_past(E) is asked a job J if [`turned_past`](#turned_past)(E) and [`does_few`](js-walk-questions.rofl.md#does_few)(E, J).

F is asked of its argument at an index I what(A) if all of:
  - a node E [is no object](#no_object);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - E [is asked](js-bundles.rofl.md#does) what(A);
  - unless [`keeper_fn`](js-walk-objects.rofl.md#keeper_fn)(F);
  - unless [`in_arm`](js-walk-arms.rofl.md#in_arm)(E).

> `if (typeof x === 'object') .. else use(x)`, `typeof x === 'string' ? use(x) : ..`: at such a read x is no object, whatever
> objects the callers hand; only which string or number it is is asked of them

<a id="no_object"></a>A node U is no object either:

1. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, T, `yes`);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
   - unless [`has_methods`](#has_methods)(T);
2. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `yes`);
   - [`holds_at`](#holds_at)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File);
3. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, T, `no`);
   - [`holds_at`](#holds_at)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File);
   - unless [`has_methods`](#has_methods)(T);
4. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `no`);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File).

> `typeof x === 'string' || typeof x === 'number' ? x.toString() : ..`

A node is no object if all of:
  - [`any_plain`](#any_plain)(G, Name, File);
  - [`executes_if`](#executes_if)(N, G, `truthy`);
  - [`named_within`](#named_within)(it, N, Name, File).

<a id="any_plain"></a>`any_plain`(G, Name, File) if all of:
  - [`logical`](#logical)(G, "||", X, Y);
  - [`one_plain`](#one_plain)(X, Name, File);
  - [`one_plain`](#one_plain)(Y, Name, File).

<a id="one_plain"></a>`one_plain`(G, Name, File) either:

1. if [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, T, `yes`), unless [`has_methods`](#has_methods)(T);
2. if [`any_plain`](#any_plain)(G, Name, File).

<a id="guards_name"></a>`guards_name`(N, Name, File) if [`any_plain`](#any_plain)(G, Name, File) and [`executes_if`](#executes_if)(N, G, `truthy`).

<a id="named_within"></a>`named_within`(U, N, Name, File) either:

1. if all of:
   - [`guards_name`](#guards_name)(N, Name, File);
   - U [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`inside`](#inside)(N, U);
2. if all of:
   - [`guards_name`](#guards_name)(U, Name, File);
   - U [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - N is U.

> (`else if (fn instanceof RegExp) { fn = (v) => ..; use(fn) }`: the name was given another thing there)

<a id="still_named"></a>`still_named`(U, N, Name, File) if [`named_within`](#named_within)(U, N, Name, File), unless [`renamed`](js-walk-copies.rofl.md#renamed)(N, Name, File).

`renamed`(N, Name, File) if [`named_within`](#named_within)(L, N, Name, File) and [`assigned`](js-dataflow.rofl.md#assigned)(L) in the walk.

`guards_name`(N, Name, File) either:

1. if [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, something, something) and [`holds_at`](#holds_at)(N, G, something);
2. if [`length_test`](js-walk-literals.rofl.md#length_test)(G, Name, File, something, something) and [`holds_at`](#holds_at)(N, G, something).

> ...in the arm of the test, or past it where the arm leaves: `if (typeof x === 'function') return x(el)`

<a id="holds_at"></a>`holds_at`(N, G, How) either:

1. if [`a_test`](#a_test)(G) and [`executes_if`](#executes_if)(N, G, How);
2. if all of:
   - [`a_test`](#a_test)(G);
   - [`executes_if`](#executes_if)(X, G, `truthy`);
   - a node X [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
   - [`parent`](#parent)(S, X);
   - [`nth`](#nth)(B, J, S);
   - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
   - [`nth`](#nth)(B, I, N);
   - I > J;
   - How is `falsy`.

> `if (f.length === 0 || f.length === 1) .. else f(a, b)`, `if (ok && typeof x === 'string') use(x)`: what the whole says of its part

`holds_at`(N, X, How) if [`cond_says`](#cond_says)(X, How, G, HG) and [`executes_if`](#executes_if)(N, G, HG).

<a id="cond_says"></a>`cond_says`(X, N, G, E) either:

1. if all of:
   - [`a_test`](#a_test)(X);
   - [`logical`](#logical)(G, "||", X, something);
   - N is `falsy`;
   - E is `falsy`;
2. if all of:
   - [`a_test`](#a_test)(X);
   - [`logical`](#logical)(G, "||", something, X);
   - N is `falsy`;
   - E is `falsy`;
3. if all of:
   - [`a_test`](#a_test)(X);
   - [`logical`](#logical)(G, "&&", X, something);
   - N is `truthy`;
   - E is `truthy`;
4. if all of:
   - [`a_test`](#a_test)(X);
   - [`logical`](#logical)(G, "&&", something, X);
   - N is `truthy`;
   - E is `truthy`;
5. if all of:
   - [`cond_says`](#cond_says)(X, N, Y, `falsy`);
   - [`logical`](#logical)(G, "||", Y, something);
   - E is `falsy`;
6. if all of:
   - [`cond_says`](#cond_says)(X, N, Y, `falsy`);
   - [`logical`](#logical)(G, "||", something, Y);
   - E is `falsy`;
7. if all of:
   - [`cond_says`](#cond_says)(X, N, Y, `truthy`);
   - [`logical`](#logical)(G, "&&", Y, something);
   - E is `truthy`;
8. if all of:
   - [`cond_says`](#cond_says)(X, N, Y, `truthy`);
   - [`logical`](#logical)(G, "&&", something, Y);
   - E is `truthy`.

<a id="a_test"></a>`a_test`(G) either:

1. if [`typeof_test`](js-text.rofl.md#typeof_test)(G, something, something, something, something);
2. if [`length_test`](js-walk-literals.rofl.md#length_test)(G, something, something, something, something).

> `if (x instanceof C) { use(x) }`, `if (x instanceof C) return; use(x)`: at such a read x is an object of C, or none of C; so
> `Array.isArray(this.raw) ? this.raw : [this.raw]`. What is done there is one job behind a door, `gd(U)`; an object goes through
> it, to `gu(U)`, by the class it was made of, a list by being one.

`guard`(U, How, Kind), in the walk if all of:
  - [`tested_at`](#tested_at)(N, G, How);
  - [`kind_test`](#kind_test)(G, O, Kind);
  - [`test_ref`](#test_ref)(O, B, K, File);
  - [`ref_within`](#ref_within)(U, N, B, K, File);
  - unless [`set_within`](#set_within)(N, B, K, File).

<a id="kind_test"></a>`kind_test`(G, O, CD) either:

1. if all of:
   - [`binary`](#binary)(G, "instanceof", O, C);
   - a node C [holds the node](js-dataflow.rofl.md#node_of) CD;
   - CD [stands as a class](js-prototypes.rofl.md#cls);
2. if all of:
   - [`binary`](#binary)(G, "instanceof", O, C);
   - a node C [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
   - CD is host(Name);
   - unless [`of_all`](#of_all)(Name);
3. if all of:
   - [`binary`](#binary)(G, "instanceof", O, C);
   - a node C [refers to the free](js-dataflow.rofl.md#free_global) "Array" in some file;
   - CD is `list`;
4. if all of:
   - G [is a callback site](js-callgraph.rofl.md#callback_site) of "Array" at "isArray";
   - G [passes](js-dataflow.rofl.md#arg_at) O at 0;
   - CD is `list`.

> `isAsync(f) ? asyncify(f) : f`, where `isAsync` reads `f[Symbol.toStringTag] === 'AsyncFunction'`: whether a function is `async` its
> text says, so each function that comes goes one way

`kind_test`(G, O, N) either:

1. if all of:
   - a call G [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`says_async`](#says_async)(F);
   - [`nth`](#nth)(G, I, O);
   - I is 0;
   - N is `async_fn`;
2. if [`tag_test`](#tag_test)(G, O) and N is `async_fn`.

<a id="says_async"></a>`says_async`(F) if all of:
  - F [returns](js-dataflow.rofl.md#returns) a node G;
  - [`tag_test`](#tag_test)(G, O);
  - [`param`](js-named-calls.rofl.md#param)(O, F, 0).

<a id="tag_test"></a>`tag_test`(G, O) if all of:
  - [`binary`](#binary)(G, "===", N, X);
  - [`literal`](#literal)(X, "AsyncFunction");
  - [`selects_c`](js-dataflow.rofl.md#selects_c)(N, `symbol_to_string_tag`);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O.

`by_fn_kind`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, something, `async_fn`) in the walk.

<a id="by_own_door"></a>`by_own_door`(U) either:

1. if [`by_fn_kind`](js-walk-literals.rofl.md#by_fn_kind)(U);
2. if [`else_itself`](js-walk-arms.rofl.md#else_itself)(U, something).

> `if (x[SIGNAL]) use(x)`, SIGNAL a symbol the program made: a mark it puts on things of its own, so at such a read x is one of
> those that hold the mark, and nothing else that comes to x

<a id="mark_test"></a>`mark_test`(G, O, K) if a node G [reads the key](js-bundles.rofl.md#mem) of a node O a key K and [`own_mark`](#own_mark)(K).

`mark_test`(G, X, K) if [`mark_test`](#mark_test)(G, O, K) and [`passes`](js-fields.rofl.md#passes)(O, X) in the value.

<a id="own_mark"></a>`own_mark`(K) if [`symbol_key`](js-dataflow.rofl.md#symbol_key)(something, K).

`guard`(U, `truthy`, marked(K)), in the walk if all of:
  - [`tested_at`](#tested_at)(N, G, `truthy`);
  - [`mark_test`](#mark_test)(G, O, K);
  - [`test_ref`](#test_ref)(O, B, P, File);
  - [`ref_within`](#ref_within)(U, N, B, P, File);
  - unless [`set_within`](#set_within)(N, B, P, File).

<a id="marks"></a>`marks`(U, K) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, marked(K)) in the walk.

> what is tested, by how it is written: `x`, `x.k`, `this.k`

<a id="kind_of"></a>`kind_of`(O) either:

1. if [`kind_test`](#kind_test)(something, O, something);
2. if [`mark_test`](#mark_test)(something, O, something).

<a id="test_ref"></a>`test_ref`(O, Name, N, File) either:

1. if [`kind_of`](#kind_of)(O), O [reads](js-dataflow.rofl.md#ident_in) Name in File, and N is `none`;
2. if all of:
   - [`kind_of`](#kind_of)(O);
   - O [reads the key](js-bundles.rofl.md#mem) of a node X N;
   - X [reads](js-dataflow.rofl.md#ident_in) Name in File;
3. if all of:
   - [`kind_of`](#kind_of)(O);
   - O [reads the key](js-bundles.rofl.md#mem) of a node X N;
   - X [is the this of](js-text.rofl.md#this_of) some function;
   - [`at`](#at)(O, File, something);
   - Name is "this";
4. if all of:
   - [`kind_of`](#kind_of)(O);
   - O [reads the key](js-bundles.rofl.md#mem) of a node X N;
   - [`tcls`](js-text.rofl.md#tcls)(X, something);
   - [`at`](#at)(O, File, something);
   - Name is "this".

> ...and every read of what some test names in the file

<a id="name_tested"></a>`name_tested`(B, File) if [`test_ref`](#test_ref)(something, B, something, File).

<a id="ref_of"></a>`ref_of`(O, Name, N, File) either:

1. if all of:
   - [`name_tested`](#name_tested)(Name, File);
   - O [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - N is `none`;
2. if all of:
   - [`name_tested`](#name_tested)(Name, File);
   - a node X [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - O [reads the key](js-bundles.rofl.md#mem) of X N;
3. if all of:
   - O [reads the key](js-bundles.rofl.md#mem) of a node X N;
   - X [is the this of](js-text.rofl.md#this_of) some function;
   - [`at`](#at)(O, File, something);
   - [`name_tested`](#name_tested)("this", File);
   - Name is "this";
4. if all of:
   - O [reads the key](js-bundles.rofl.md#mem) of a node X N;
   - [`tcls`](js-text.rofl.md#tcls)(X, something);
   - [`at`](#at)(O, File, something);
   - [`name_tested`](#name_tested)("this", File);
   - Name is "this".

<a id="tests_ref"></a>`tests_ref`(N, B, K, File) either:

1. if all of:
   - [`tested_at`](#tested_at)(N, G, something);
   - [`kind_test`](#kind_test)(G, O, something);
   - [`test_ref`](#test_ref)(O, B, K, File);
2. if all of:
   - [`tested_at`](#tested_at)(N, G, `truthy`);
   - [`mark_test`](#mark_test)(G, O, something);
   - [`test_ref`](#test_ref)(O, B, K, File).

<a id="ref_within"></a>`ref_within`(U, N, B, K, File) if all of:
  - [`tests_ref`](#tests_ref)(N, B, K, File);
  - [`ref_of`](#ref_of)(U, B, K, File);
  - [`inside`](#inside)(N, U).

> (the arm may be the read itself: `Array.isArray(x) ? x : [x]`)

`ref_within`(N, N, B, K, File) if [`tests_ref`](#tests_ref)(N, B, K, File) and [`ref_of`](#ref_of)(N, B, K, File).

<a id="set_within"></a>`set_within`(N, B, K, File) if [`ref_within`](#ref_within)(L, N, B, K, File) and [`assigned`](js-dataflow.rofl.md#assigned)(L) in the walk.

<a id="tested_at"></a>`tested_at`(N, G, E) either:

1. if [`executes_if`](#executes_if)(N, G, `truthy`) and E is `truthy`;
2. if [`executes_if`](#executes_if)(N, G, `falsy`) and E is `falsy`;
3. if all of:
   - [`way_out`](#way_out)(S, G);
   - [`nth`](#nth)(P, I, S);
   - [`nth`](#nth)(P, J, N);
   - J > I;
   - E is `falsy`.

<a id="way_out"></a>`way_out`(S, G) if all of:
  - [`oxc_k`](#oxc_k)(S, `if_statement`);
  - [`oxc_c`](#oxc_c)(S, `test`, 0, G);
  - [`executes_if`](#executes_if)(B, G, `truthy`);
  - [`leaves`](#leaves)(B).

<a id="leaves"></a>`leaves`(B) either:

1. if [`exits`](#exits)(B, something);
2. if [`nth`](#nth)(B, something, X) and [`exits`](#exits)(X, something).

`tested_at`(N, X, E) either:

1. if all of:
   - [`tested_at`](#tested_at)(N, G, `truthy`);
   - [`logical`](#logical)(G, "&&", X, something);
   - E is `truthy`;
2. if all of:
   - [`tested_at`](#tested_at)(N, G, `truthy`);
   - [`logical`](#logical)(G, "&&", something, X);
   - E is `truthy`;
3. if all of:
   - [`tested_at`](#tested_at)(N, G, `falsy`);
   - [`logical`](#logical)(G, "||", X, something);
   - E is `falsy`;
4. if all of:
   - [`tested_at`](#tested_at)(N, G, `falsy`);
   - [`logical`](#logical)(G, "||", something, X);
   - E is `falsy`;
5. if [`tested_at`](#tested_at)(N, G, `truthy`), [`unary`](#unary)(G, "!", X), and E is `falsy`;
6. if [`tested_at`](#tested_at)(N, G, `falsy`), [`unary`](#unary)(G, "!", X), and E is `truthy`.

<a id="of_a_kind"></a>`of_a_kind`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, something) in the walk.

<a id="no_list"></a>`no_list`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, `list`) in the walk.

<a id="past_guard"></a>`past_guard`(U, N) either:

1. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - a node U [is asked something](js-walk-effects.rofl.md#busy);
   - N is gd(U);
2. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does_few`](js-walk-questions.rofl.md#does_few)(U, run(C));
   - N is run(C);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`by_own_door`](#by_own_door)(U);
   - unless [`no_call`](js-walk-arms.rofl.md#no_call)(U);
3. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does_few`](js-walk-questions.rofl.md#does_few)(U, run_on(O, C));
   - N is run_on(O, C);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`by_own_door`](#by_own_door)(U);
   - unless [`no_call`](js-walk-arms.rofl.md#no_call)(U);
4. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does_few`](js-walk-questions.rofl.md#does_few)(U, own(O, T));
   - N is own(O, T).

A job N is a door either:

1. if [`past_guard`](#past_guard)(U, gd(U)) and N is gd(U);
2. if [`past_guard`](#past_guard)(U, gd(U)) and N is gu(U).

A job N hands on a job E either:

1. if [`past_guard`](#past_guard)(U, gd(U)), N is gd(U), and E is gu(U);
2. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does_few`](js-walk-questions.rofl.md#does_few)(U, E);
   - N is gu(U).

<a id="door"></a>`door`(gd(U), gu(U), U) if [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk.

> (`const options = args[0]` past `typeof args[0] === 'function'`, then `options[name]`: any name of what went through)

`holds`(O, at(`each`, J)) if all of:
  - a node O [meets](js-named-calls.rofl.md#at_obj) gu(U);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
  - [`does_few`](js-walk-questions.rofl.md#does_few)(U, at(`each`, J)).

<a id="let_in"></a>`let_in`(CD, U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, X) in the walk and a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X.

<a id="kept_out"></a>`kept_out`(CD, U) if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, X) in the walk and a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X.

> a class of the host, `e instanceof Error`: a class of the code is one where it stands on a class the code does not hold

`of_all` includes "Object", "Function", "Array".

<a id="host_door"></a>`host_door`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, host(something)) in the walk.

Declared as facts:

- <a id="of_all"></a>`of_all` — rows in this file

> (`if (res instanceof Promise) res.then(use)`: an `async` function gives back a promise of what it returns, so that goes through)

Rt(F) hands on gu(a node U) if all of:
  - rt(F) [holds the door](js-walk-questions.rofl.md#doors_in) U;
  - [`promise_door`](#promise_door)(U);
  - [`mark`](#mark)(F, `async`).

<a id="promise_door"></a>`promise_door`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, host("Promise")) in the walk.

<a id="not_host"></a>`not_host`(U, Name) if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, host(Name)) in the walk.

<a id="host_class"></a>`host_class`(CD) if all of:
  - a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - [`extends`](#extends)(X, something);
  - unless [the super](js-dataflow.rofl.md#super_of) of X is some class.

`kept_out`(CD, U) if all of:
  - [`not_host`](#not_host)(U, Name);
  - a node X [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`extends`](#extends)(Y, X);
  - a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class Y.

`has_methods` includes "object", "function".

F is asked of its argument at an index I a job J if [`at_keeper`](#at_keeper)(F, I, J) and [`outside`](js-concurrency.rofl.md#outside)(J) in the walk.

<a id="at_keeper"></a>`at_keeper`(F, I, J) either:

1. if all of:
   - [`keeper_at`](#keeper_at)(E, F, I);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(E, J);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
2. if all of:
   - [`armed`](js-walk-arms.rofl.md#armed)(F, E, something);
   - [`at_arm`](#at_arm)(E, J);
   - [`keeper_fn`](js-walk-objects.rofl.md#keeper_fn)(F);
   - I is ar(E);
3. if [`keeper_at`](#keeper_at)(E, F, I) and [`past_guard`](#past_guard)(E, J).

`outside`(T), in the walk if [`at_keeper`](#at_keeper)(something, something, T) and a job T [is a door](js-walk-lists.rofl.md#tok_b).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `outside` | `run` |
| `outside` | `run_on` |
| `outside` | `at` |
| `outside` | `back` |
| `outside` | `put` |

`outside`(J), in the walk if all of:
  - [`at_keeper`](#at_keeper)(something, something, J);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`outside`, Kind).

A node X is asked a job N either:

1. if all of:
   - as(F, I) [is a job of its own](js-walk-questions.rofl.md#tok);
   - [`handed_by`](js-walk-arms.rofl.md#handed_by)(F, I, X);
   - N is as(F, I);
   - unless F [is kept](js-walk-objects.rofl.md#kept_fn);
   - unless [`at_path`](js-walk-paths.rofl.md#at_path)(X, F, I);
   - unless [`told_was`](js-walk-rows.rofl.md#told_was)(F, I);
2. if all of:
   - [`passes`](js-fields.rofl.md#passes)(F, I, N) in the walk;
   - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I X;
   - unless [`told_was`](js-walk-rows.rofl.md#told_was)(F, I).

`passes`(F, I, run(C)), in the walk if all of:
  - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(C);
  - F [is kept](js-walk-objects.rofl.md#kept_fn);
  - unless [`own_run`](js-concurrency.rofl.md#own_run)(F, C) in the walk.

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `passes` | `run_on` |
| `passes` | `at` |
| `passes` | `back` |
| `passes` | `put` |

`passes`(F, I, J), in the walk if all of:
  - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I a job J;
  - F [is kept](js-walk-objects.rofl.md#kept_fn);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`passes`, Kind).

Declared as facts:

- <a id="has_methods"></a>`has_methods` — rows in this file

> A FUNCTION IS ASKED ONCE. All that is asked of its result is one job, `rt(F)`; of its parameter I, `as(F, I)`.
> The job travels as one and is opened only where a value is born, and there only the keys the value
> has are taken: so the askers of a function are not multiplied by the places on the way.

A job N is a door either:

1. if rt(F) [hands on](js-libraries.rofl.md#jobs) some job and N is rt(F);
2. if all of:
   - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I some job;
   - N is as(F, I);
   - unless F [is kept](js-walk-objects.rofl.md#kept_fn).

As(F, an index I) hands on a job J if all of:
  - F [is asked of its argument](js-walk-arms.rofl.md#socket) at I J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - unless F [is kept](js-walk-objects.rofl.md#kept_fn).

> a job that belongs to one object, `own(O, T)`, and a run travel by themselves: they are few

A node X is asked a job N either:

1. if all of:
   - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(C);
   - [`handed_by`](js-walk-arms.rofl.md#handed_by)(F, I, X);
   - N is run(C);
   - unless F [is kept](js-walk-objects.rofl.md#kept_fn);
2. if all of:
   - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run_on(O, C);
   - [`handed_by`](js-walk-arms.rofl.md#handed_by)(F, I, X);
   - N is run_on(O, C);
   - unless F [is kept](js-walk-objects.rofl.md#kept_fn);
3. if all of:
   - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I own(O, T);
   - [`handed_by`](js-walk-arms.rofl.md#handed_by)(F, I, X);
   - N is own(O, T);
   - unless F [is kept](js-walk-objects.rofl.md#kept_fn).

F hands out a job N either:

1. if all of:
   - an invocation X [is asked of its result](js-jsx.rofl.md#result) run(C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(X);
   - unless [`over_call`](js-walk-origins.rofl.md#over_call)(X, F);
   - unless [`of_step`](js-walk-origins.rofl.md#of_step)(X, C);
2. if all of:
   - a node X [is asked within](js-walk-sources.rofl.md#inner) some frame and run(C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(X);
   - unless [`over_call`](js-walk-origins.rofl.md#over_call)(X, F);
   - unless [`of_step`](js-walk-origins.rofl.md#of_step)(X, C);
3. if F [is asked with no call at hand](js-walk-closures.rofl.md#loose) run(C) and N is run(C);
4. if all of:
   - an invocation X [is asked of its result](js-jsx.rofl.md#result) run_on(O, C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(X);
   - unless [`over_call`](js-walk-origins.rofl.md#over_call)(X, F);
5. if all of:
   - a node X [is asked within](js-walk-sources.rofl.md#inner) some frame and run_on(O, C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(X);
   - unless [`over_call`](js-walk-origins.rofl.md#over_call)(X, F);
6. if F [is asked with no call at hand](js-walk-closures.rofl.md#loose) run_on(O, C) and N is run_on(O, C).

A node E is asked within a frame N and X either:

1. if all of:
   - [`tail`](js-walk-sources.rofl.md#tail)(F, E);
   - F [hands out](js-walk-objects.rofl.md#out) run(C);
   - N is `none`;
   - X is run(C);
2. if all of:
   - [`tail`](js-walk-sources.rofl.md#tail)(F, E);
   - F [hands out](js-walk-objects.rofl.md#out) run_on(O, C);
   - N is `none`;
   - X is run_on(O, C).

F hands out a job N either:

1. if all of:
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) own(O, T);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(C);
   - unless [`over_call`](js-walk-origins.rofl.md#over_call)(C, F);
   - unless [`filled_call`](js-walk-objects.rofl.md#filled_call)(C);
2. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and own(O, T);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T);
   - unless [`by_path`](js-walk-closures.rofl.md#by_path)(C);
   - unless [`over_call`](js-walk-origins.rofl.md#over_call)(C, F);
   - unless [`filled_call`](js-walk-objects.rofl.md#filled_call)(C).

`free`(T) if a job T [is a job of its own](js-walk-questions.rofl.md#tok).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `free` | `at` |
| `free` | `back` |
| `free` | `put` |
| `free` | `hrun` |
| `free` | `wait` |

`free`(J) either:

1. if all of:
   - some node [is asked](js-bundles.rofl.md#does) a job J;
   - Kind is functor_of(J);
   - [`kind_at`](js-dataflow.rofl.md#kind_at)(`free`, Kind);
2. if some function [is asked of its argument](js-walk-arms.rofl.md#socket) at some index at(K, T) and J is at(K, T);
3. if some function [is asked of its argument](js-walk-arms.rofl.md#socket) at some index back(T) and J is back(T).

> opened at X: the jobs inside, one within another

A node opens a job T if all of:
  - [`does_full`](js-walk-questions.rofl.md#does_full)(it, T);
  - [`runs_out`](#runs_out)(it);
  - unless it [is a function](js-text.rofl.md#is_fn).

<a id="runs_out"></a>`runs_out`(E) either:

1. if [`is_host`](js-walk-copies.rofl.md#is_host)(E, something);
2. if [`settler`](js-walk-throws.rofl.md#settler)(E, something, something).

> WHAT A PLACE RUNS, over the calls the walk found: `enters(X, F)`, X a call, a `new`, a read of a getter. A class stands
> for the first values of its fields, which every `new` of it or of a class below it works out.
> (save a function of one test at a call that is not on the way of that test, js-walk-tables.rofl)

<a id="enters"></a>`enters`(C, F) if [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F), unless [`off_its_test`](js-walk-tables.rofl.md#off_its_test)(C, F).

`could_enter`(C, F) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if all of:
   - C [makes an object of](js-jsx.rofl.md#new) a class CD;
   - CD [stands on](js-walk-objects.rofl.md#above) F;
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(C);
3. if [`settled`](js-jsx.rofl.md#settled)(C, F) and F [is a getter](js-named-calls.rofl.md#getter).

> a getter found through the object: `rd(N)` asks only which one it is, nothing more is done with it

<a id="getkey"></a>`getkey`(K) either:

1. if some class [holds for its objects](js-prototypes.rofl.md#field) K and G, and G [is a getter](js-named-calls.rofl.md#getter);
2. if [`has`](js-jsx.rofl.md#has)(something, K, G) and G [is a getter](js-named-calls.rofl.md#getter).

`sure` of A is read through its rules and never stored.

<a id="sure"></a>`sure`(N) if [`settled`](js-jsx.rofl.md#settled)(N, something).

A node is asked something if all of:
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`getkey`](#getkey)(K);
  - unless [`sure`](#sure)(it).

> (a method that gives back what the read came for, `readonly x = this.keep(new X())`, ran where the field was filled)

`could_enter`(N, G) either:

1. if all of:
   - [`gives`](js-walk-effects.rofl.md#gives)(something, G, to(N));
   - G [is a getter](js-named-calls.rofl.md#getter);
   - unless a member N [is only written](js-controlflow.rofl.md#only_written);
2. if all of:
   - [`met`](js-walk-objects.rofl.md#met)(G, R);
   - G [is a getter](js-named-calls.rofl.md#getter);
   - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
   - unless a member N [is only written](js-controlflow.rofl.md#only_written).

> `o.k = v` where k is a setter runs it, and v is its argument

<a id="setkey"></a>`setkey`(K) if some class [holds for its objects](js-prototypes.rofl.md#field) K and S, and [`setter`](js-text.rofl.md#setter)(S).

A node is asked something if all of:
  - [`written`](js-guards.rofl.md#written)(it) in the walk;
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`setkey`](#setkey)(K).

`sets`(N, S) either:

1. if all of:
   - [`meets`](js-walk-objects.rofl.md#meets)(something, S, to(N));
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-guards.rofl.md#written)(N) in the walk;
2. if all of:
   - [`met`](js-walk-objects.rofl.md#met)(S, R);
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
   - [`written`](js-guards.rofl.md#written)(N) in the walk;
3. if all of:
   - [`settled`](js-jsx.rofl.md#settled)(N, S);
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-guards.rofl.md#written)(N) in the walk.

`runs_plain`(N, S) if [`sets`](js-walk-throws.rofl.md#sets)(N, S).

> a function handed to the host

A node X is asked a job N either:

1. if all of:
   - [`x_cb`](js-libraries.rofl.md#x_cb)(M, I, something);
   - an invocation M [gets](js-jsx.rofl.md#arg) at an index I X;
   - N is hrun(M, I);
2. if all of:
   - [`x_then`](js-text.rofl.md#x_then)(M, something, something);
   - an invocation M [gets](js-jsx.rofl.md#arg) at an index I X;
   - N is hrun(M, I).

<a id="hruns"></a>`hruns`(M, I, F) either:

1. if a node F [is asked](js-bundles.rofl.md#does) hrun(M, I) and F [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`met`](js-walk-objects.rofl.md#met)(F, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, hrun(M, I));
   - unless F [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(F).

> a parameter kept in a field may come from its default

`lands`(D, J), in the walk if [`fed`](js-named-calls.rofl.md#fed)(something, M, I, J) and [`x_pdef`](js-text.rofl.md#x_pdef)(M, I, D).

> WHAT IS DECLARED `string`, `number`, `boolean` OR AN ENUM HOLDS NO OBJECT, and only which literal it is is asked of it, WHERE NO
> CODE OF THE PROGRAM MAKES A STRING THAT IS ONE: `Object.assign('a', { run() {} })`, `new String('a')`, a class of them. Where
> some code does, the declaration is not believed anywhere and what is declared so is walked as any other value

<a id="prim_at"></a>A node is a plain value if [`prim_said`](#prim_said)(it), unless [`odd_strings`](#odd_strings)(`yes`).

<a id="odd_strings"></a>`odd_strings`(N) either:

1. if [`on_string`](#on_string)(something) and N is `yes`;
2. if [`odd_string`](#odd_string)(something) and N is `yes`.

<a id="odd_string"></a>`odd_string`(X) if all of:
  - X [is an instance](js-globals.rofl.md#es_instance) of Name from some release;
  - Name [has the prototype](#lib_global_prototype) P;
  - [`primitive_prototype`](js-ambient.rofl.md#primitive_prototype)(P).

`odd_string`(CD) if all of:
  - [`extends`](#extends)(CD, X);
  - a node X [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - Name [has the prototype](#lib_global_prototype) P;
  - [`primitive_prototype`](js-ambient.rofl.md#primitive_prototype)(P).

<a id="prim_value"></a>`prim_value`(T) either:

1. if all of:
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, something);
   - a node T [holds the literal](js-dataflow.rofl.md#lit_of) V;
   - V differs from `undefined`;
   - V differs from `null`;
2. if all of:
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, something);
   - [`prim_said`](#prim_said)(T);
   - unless T [is a function](js-text.rofl.md#is_fn);
3. if all of:
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, something);
   - [`param`](js-named-calls.rofl.md#param)(T, F, I);
   - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
   - [`prim_said`](#prim_said)(P).

> `Object.assign('a', { run() {} })` is an object of its own, with what is copied onto it

`born`(C) if [`on_string`](#on_string)(C).

`thing`(C) if [`on_string`](#on_string)(C).

`puts`(C, `copied`, S) if [`on_string`](#on_string)(C) and [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C).

`from_else`(P, C) if a place P [is filled from](js-walk-language.rofl.md#src) a node C and [`on_string`](#on_string)(C).

<a id="on_string"></a>`on_string`(C) if [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, C) and [`prim_value`](#prim_value)(T).

<a id="prim_said"></a>`prim_said`(X) either:

1. if [`names_lib`](js-callgraph.rofl.md#names_lib)(X, P) and [`primitive_prototype`](js-ambient.rofl.md#primitive_prototype)(P);
2. if X [names a type](js-callgraph.rofl.md#type_name_at) Name in File and [`enum_named`](#enum_named)(Name, File);
3. if all of:
   - X [names a type](js-callgraph.rofl.md#type_name_at) Name in File;
   - Name [imports](js-dataflow.rofl.md#imports_name) Orig at a site D in File;
   - D [means the file](js-modules.rofl.md#module_target) Target;
   - [`enum_named`](#enum_named)(Orig, Target).

<a id="enum_named"></a>`enum_named`(Name, File) if all of:
  - [`decl`](#decl)(E, `enum`);
  - [`target`](#target)(E, I);
  - [`binds`](#binds)(I, Name) in the value;
  - [`at`](#at)(E, File, something).

A node is no object if all of:
  - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
  - a node P [is a plain value](#prim_at);
  - [`param`](js-named-calls.rofl.md#param)(it, F, I).

<a id="prim_field"></a>`prim_field`(CD, K) either:

1. if [`member_type_at`](js-callgraph.rofl.md#member_type_at)(CD, K, S) and a node S [is a plain value](#prim_at);
2. if all of:
   - [`param_member`](js-dataflow.rofl.md#param_member)(CD, K, I);
   - [the constructor](js-dataflow.rofl.md#ctor_of) of CD is M;
   - [`param`](js-named-calls.rofl.md#param)(M, I, P) in the value;
   - a node P [is a plain value](#prim_at);
3. if [the super](js-dataflow.rofl.md#super_of) of CD is a class B and [`prim_field`](#prim_field)(B, K).

<a id="prim_place"></a>`prim_place`(N) either:

1. if [`prim_field`](#prim_field)(CD, K) and N is key(CD, K);
2. if [`prim_field`](#prim_field)(CD, K) and N is fk(CD, K).

