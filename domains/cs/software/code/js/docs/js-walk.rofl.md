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

- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-concurrency, in the task: [outside](js-concurrency.rofl.md#outside)
- from js-controlflow, in the code: [guarded](js-controlflow.rofl.md#guarded), [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [assigned](js-dataflow.rofl.md#assigned), [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [entry_write](js-dataflow.rofl.md#entry_write), [ident_in](js-dataflow.rofl.md#ident_in), [private_member](js-dataflow.rofl.md#private_member), [private_method](js-dataflow.rofl.md#private_method), [rest_at](js-dataflow.rofl.md#rest_at), [symbol_key](js-dataflow.rofl.md#symbol_key)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [class_method_of](js-dataflow.rofl.md#class_method_of), [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lands](js-dataflow.rofl.md#lands), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [own_key](js-dataflow.rofl.md#own_key), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [super_of](js-dataflow.rofl.md#super_of), [super_read](js-dataflow.rofl.md#super_read)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-named-calls: [arg](js-named-calls.rofl.md#arg), [asker](js-named-calls.rofl.md#asker), [born](js-named-calls.rofl.md#born), [bound](js-named-calls.rofl.md#bound), [callee](js-named-calls.rofl.md#callee), [copies](js-named-calls.rofl.md#copies), [describes](js-named-calls.rofl.md#describes), [does](js-named-calls.rofl.md#does), [fed](js-named-calls.rofl.md#fed), [free](js-named-calls.rofl.md#free), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [handed_by](js-named-calls.rofl.md#handed_by), [jobs](js-named-calls.rofl.md#jobs), [known](js-named-calls.rofl.md#known), [mem](js-named-calls.rofl.md#mem), [need](js-named-calls.rofl.md#need), [new](js-named-calls.rofl.md#new), [new_at](js-named-calls.rofl.md#new_at), [open](js-named-calls.rofl.md#open), [param](js-named-calls.rofl.md#param), [puts](js-named-calls.rofl.md#puts), [result](js-named-calls.rofl.md#result), [takes](js-named-calls.rofl.md#takes), [th](js-named-calls.rofl.md#th), [thing](js-named-calls.rofl.md#thing)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn), [new_said](js-prototypes.rofl.md#new_said), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [store_sym](js-surface.rofl.md#store_sym)
- from js-taint, in the taint: [carries](js-taint.rofl.md#carries)
- from js-text, in the code: [typeof_test](js-text.rofl.md#typeof_test)
- from js-text, in the main: [adds](js-text.rofl.md#adds), [gives_el](js-text.rofl.md#gives_el)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [dead](js-text.rofl.md#dead), [each_of](js-text.rofl.md#each_of), [elem](js-text.rofl.md#elem), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [hands](js-text.rofl.md#hands), [has](js-text.rofl.md#has), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [listed_cb](js-text.rofl.md#listed_cb), [literal_obj](js-text.rofl.md#literal_obj), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [modm](js-text.rofl.md#modm), [of_primitive](js-text.rofl.md#of_primitive), [own_body_call](js-text.rofl.md#own_body_call), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [runs_plain](js-text.rofl.md#runs_plain), [same](js-text.rofl.md#same), [sets_this](js-text.rofl.md#sets_this), [setter](js-text.rofl.md#setter), [settled](js-text.rofl.md#settled), [spread](js-text.rofl.md#spread), [sup](js-text.rofl.md#sup), [supm](js-text.rofl.md#supm), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written), [x_cb](js-text.rofl.md#x_cb), [x_pdef](js-text.rofl.md#x_pdef), [x_then](js-text.rofl.md#x_then), [yielded](js-text.rofl.md#yielded)
- from js-types, in the typed: [given](js-types.rofl.md#given), [place](js-types.rofl.md#place)
- from js-walk-values: [busy](js-walk-values.rofl.md#busy), [plain_t](js-walk-values.rofl.md#plain_t)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="logical"></a>`logical`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="unary"></a>`unary`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- `assigned`(L), in the walk if [`assign`](#assign)(something, L, something).
- `guarded`(U), in the walk if [`guard`](js-concurrency.rofl.md#guard)(U, something, something) in the walk.

`does`(N, run(C)) if all of:
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - unless [`dead`](js-text.rofl.md#dead)(C);
  - unless [`of_primitive`](js-text.rofl.md#of_primitive)(C);
  - unless [`on_list`](#on_list)(C).

`does`(O, put(K, V)) if all of:
  - [`puts`](js-named-calls.rofl.md#puts)(O, K, V);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - unless [`of_scope`](#of_scope)(O).

`does`(O, at(K, to(N))) if all of:
  - [`mem`](js-named-calls.rofl.md#mem)(N, O, K);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - [`busy`](js-walk-values.rofl.md#busy)(N);
  - unless [`of_scope`](#of_scope)(O).

`does`(O, at(K, to(E))) if all of:
  - [`el_mem`](#el_mem)(E, O, K);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - [`busy`](js-walk-values.rofl.md#busy)(E);
  - unless [`of_scope`](#of_scope)(O).

`busy`(N) if [`does`](js-named-calls.rofl.md#does)(N, something).

`asker`(N) either:

1. if [`mem`](js-named-calls.rofl.md#mem)(N, something, something);
2. if [`el_mem`](#el_mem)(N, something, something);
3. if [`elof`](js-text.rofl.md#elof)(N, something);
4. if [`hangs`](#hangs)(N, something, something).

`jobs`(E, J) either:

1. if all of:
   - [`does`](js-named-calls.rofl.md#does)(N, J);
   - [`asker`](js-named-calls.rofl.md#asker)(N);
   - E is to(N);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(N) in the walk;
2. if [`asker`](js-named-calls.rofl.md#asker)(N), [`past_guard`](#past_guard)(N, J), and E is to(N);
3. if all of:
   - [`result`](js-named-calls.rofl.md#result)(C, J);
   - [`returns`](js-dataflow.rofl.md#returns)(C) in the walk;
   - E is rs(C).

`returns`(C), in the walk if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`returns_own`](#returns_own)(F).

`jobs`(N, J) either:

1. if [`inner`](#inner)(C, something, J), [`hangs`](#hangs)(C, something, something), and N is fr(C);
2. if [`framed`](#framed)(B, W, J), [`binds`](#binds)(B), and N is fm(B, W);
3. if [`loose`](#loose)(B, J), [`binds`](#binds)(B), and N is fm(B, `loose`).

<a id="binds"></a>`binds`(B) either:

1. if [`captures`](#captures)(B, something, something, something, something);
2. if [`captures_this`](#captures_this)(B, something, something).

`jobs`(ks(X, K), J) if [`lands_key`](#lands_key)(X, K, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

<a id="lands_key"></a>`lands_key`(X, K, T) if [`keyed`](js-text.rofl.md#keyed)(key(X, K), T) and [`from_call`](#from_call)(key(X, K), something).

`jobs`(ob(O, P), back(T)) if [`of`](#of)(O, P, back(T)).

> what is done where the job came from is done to what it landed on

`does`(E, J) either:

1. if [`lands`](js-dataflow.rofl.md#lands)(E, T) in the walk and [`jobs`](js-named-calls.rofl.md#jobs)(T, J);
2. if [`lands`](js-dataflow.rofl.md#lands)(E, back(T)) in the walk and J is back(T).

`jobs`(N, E) either:

1. if [`meets`](#meets)(something, something, back(T)), N is back(T), and E is back(T);
2. if [`keyed`](js-text.rofl.md#keyed)(something, back(T)), N is back(T), and E is back(T).

`known`(K) either:

1. if [`has`](js-text.rofl.md#has)(something, K, something);
2. if [`field`](js-prototypes.rofl.md#field)(something, K, something);
3. if [`modm`](js-text.rofl.md#modm)(something, K, something);
4. if [`puts`](js-named-calls.rofl.md#puts)(something, K, something);
5. if [`ctorp`](js-text.rofl.md#ctorp)(something, K, something).

`does`(X, at(`each`, to(U))) if all of:
  - [`elof`](js-text.rofl.md#elof)(U, X);
  - [`busy`](js-walk-values.rofl.md#busy)(U);
  - unless [`elof_at`](js-text.rofl.md#elof_at)(U, something).

> `xs[0]` is the first, not any

`does`(X, N) either:

1. if all of:
   - [`elof`](js-text.rofl.md#elof)(U, X);
   - [`busy`](js-walk-values.rofl.md#busy)(U);
   - [`elof_at`](js-text.rofl.md#elof_at)(U, K);
   - N is at(nth(K), to(U));
2. if all of:
   - [`each_of`](js-text.rofl.md#each_of)(U, F, I);
   - [`does`](js-named-calls.rofl.md#does)(U, N);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - [`elem`](js-text.rofl.md#elem)(Y, X);
3. if all of:
   - [`takes`](js-named-calls.rofl.md#takes)(E, X);
   - [`does`](js-named-calls.rofl.md#does)(E, N);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
4. if [`takes`](js-named-calls.rofl.md#takes)(E, X) and [`past_guard`](#past_guard)(E, N);
5. if [`brings`](#brings)(E, X) and [`does`](js-named-calls.rofl.md#does)(E, N).

<a id="brings"></a>`brings`(E, X) if [`imp`](js-text.rofl.md#imp)(E, X) and [`whole`](js-callgraph.rofl.md#whole)(X) in the walk.

`does`(R, J) if [`same`](js-text.rofl.md#same)(C, R) and [`does`](js-named-calls.rofl.md#does)(C, J).

`whole`(X), in the walk either:

1. if [`is_fn`](js-text.rofl.md#is_fn)(X);
2. if [`cls`](js-prototypes.rofl.md#cls)(X);
3. if [`modm`](js-text.rofl.md#modm)(X, something, something);
4. if [`literal_obj`](js-text.rofl.md#literal_obj)(X);
5. if [`new_at`](js-named-calls.rofl.md#new_at)(X).

> THE ARGUMENT

<a id="socket"></a>`socket`(F, I, J) either:

1. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`does`](js-named-calls.rofl.md#does)(E, J);
   - unless [`keeper_fn`](#keeper_fn)(F);
   - unless [`no_object`](#no_object)(E);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
2. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`past_guard`](#past_guard)(E, J);
   - unless [`keeper_fn`](#keeper_fn)(F);
   - unless [`no_object`](#no_object)(E);
3. if all of:
   - [`no_object`](#no_object)(E);
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`does`](js-named-calls.rofl.md#does)(E, what(A));
   - J is what(A);
   - unless [`keeper_fn`](#keeper_fn)(F).

> `if (typeof x === 'object') .. else use(x)`, `typeof x === 'string' ? use(x) : ..`: at such a read x is no object, whatever
> objects the callers hand; only which string or number it is is asked of them

<a id="no_object"></a>`no_object`(U) either:

1. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, T, `yes`);
   - [`executes_if`](#executes_if)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
   - unless [`has_methods`](#has_methods)(T);
2. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `yes`);
   - [`executes_if`](#executes_if)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File);
3. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, T, `no`);
   - [`executes_if`](#executes_if)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File);
   - unless [`has_methods`](#has_methods)(T);
4. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `no`);
   - [`executes_if`](#executes_if)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File).

<a id="named_within"></a>`named_within`(U, N, Name, File) if all of:
  - [`guards_name`](#guards_name)(N, Name, File);
  - [`inside`](#inside)(N, U);
  - U [reads](js-dataflow.rofl.md#ident_in) Name in File.

<a id="guards_name"></a>`guards_name`(N, Name, File) if [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, something, something) and [`executes_if`](#executes_if)(N, G, something).

> `if (x instanceof C) { use(x) }`, `if (x instanceof C) return; use(x)`: at such a read x is an object of C, or none of C; so
> `Array.isArray(this.raw) ? this.raw : [this.raw]`. What is done there is one job behind a door, `gd(U)`; an object goes through
> it, to `gu(U)`, by the class it was made of, a list by being one.

`guard`(U, How, Kind), in the walk if all of:
  - [`tested_at`](#tested_at)(N, G, How);
  - [`kind_test`](#kind_test)(G, O, Kind);
  - [`ref_of`](#ref_of)(O, B, K, File);
  - [`ref_within`](#ref_within)(U, N, B, K, File);
  - unless [`set_within`](#set_within)(N, B, K, File).

<a id="kind_test"></a>`kind_test`(G, O, CD) either:

1. if all of:
   - [`binary`](#binary)(G, "instanceof", O, C);
   - [`node_of`](js-dataflow.rofl.md#node_of)(C, CD);
   - [`cls`](js-prototypes.rofl.md#cls)(CD);
2. if all of:
   - G [is a callback site](js-callgraph.rofl.md#callback_site) of "Array" at "isArray";
   - G [passes](js-dataflow.rofl.md#arg_at) O at 0;
   - CD is `list`.

> what is tested, by how it is written: `x`, `x.k`, `this.k`

<a id="ref_of"></a>`ref_of`(O, Name, N, File) either:

1. if O [reads](js-dataflow.rofl.md#ident_in) Name in File and N is `none`;
2. if [`mem`](js-named-calls.rofl.md#mem)(O, X, N) and X [reads](js-dataflow.rofl.md#ident_in) Name in File;
3. if all of:
   - [`mem`](js-named-calls.rofl.md#mem)(O, X, N);
   - [`this_of`](js-text.rofl.md#this_of)(X, something);
   - [`at`](#at)(O, File, something);
   - Name is "this";
4. if all of:
   - [`mem`](js-named-calls.rofl.md#mem)(O, X, N);
   - [`tcls`](js-text.rofl.md#tcls)(X, something);
   - [`at`](#at)(O, File, something);
   - Name is "this".

<a id="tests_ref"></a>`tests_ref`(N, B, K, File) if all of:
  - [`tested_at`](#tested_at)(N, G, something);
  - [`kind_test`](#kind_test)(G, O, something);
  - [`ref_of`](#ref_of)(O, B, K, File).

<a id="ref_within"></a>`ref_within`(U, N, B, K, File) if all of:
  - [`tests_ref`](#tests_ref)(N, B, K, File);
  - [`inside`](#inside)(N, U);
  - [`ref_of`](#ref_of)(U, B, K, File).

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
   - [`busy`](js-walk-values.rofl.md#busy)(U);
   - N is gd(U);
2. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does`](js-named-calls.rofl.md#does)(U, run(C));
   - N is run(C);
   - unless [`of_a_kind`](#of_a_kind)(U);
3. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does`](js-named-calls.rofl.md#does)(U, run_on(O, C));
   - N is run_on(O, C);
   - unless [`of_a_kind`](#of_a_kind)(U);
4. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does`](js-named-calls.rofl.md#does)(U, own(O, T));
   - N is own(O, T).

<a id="tok"></a>`tok`(N) either:

1. if [`past_guard`](#past_guard)(U, gd(U)) and N is gd(U);
2. if [`past_guard`](#past_guard)(U, gd(U)) and N is gu(U).

`jobs`(N, E) either:

1. if [`past_guard`](#past_guard)(U, gd(U)), N is gd(U), and E is gu(U);
2. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - [`does`](js-named-calls.rofl.md#does)(U, E);
   - N is gu(U).

<a id="door"></a>`door`(gd(U), gu(U), U) if [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk.

<a id="let_in"></a>`let_in`(CD, U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, X) in the walk and [`above_said`](#above_said)(CD, X).

<a id="kept_out"></a>`kept_out`(CD, U) if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, X) in the walk and [`above_said`](#above_said)(CD, X).

`has_methods` includes "object", "function".

`socket`(F, I, J) if [`at_keeper`](#at_keeper)(F, I, J) and [`outside`](js-concurrency.rofl.md#outside)(J) in the walk.

<a id="at_keeper"></a>`at_keeper`(F, I, J) either:

1. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`does`](js-named-calls.rofl.md#does)(E, J);
   - [`keeper_fn`](#keeper_fn)(F);
   - unless [`no_object`](#no_object)(E);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
2. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`past_guard`](#past_guard)(E, J);
   - [`keeper_fn`](#keeper_fn)(F);
   - unless [`no_object`](#no_object)(E).

`outside`(T), in the walk if [`at_keeper`](#at_keeper)(something, something, T) and [`tok`](#tok)(T).

`outside`(run(C)), in the walk if [`at_keeper`](#at_keeper)(something, something, run(C)).

`outside`(run_on(O, C)), in the walk if [`at_keeper`](#at_keeper)(something, something, run_on(O, C)).

`outside`(at(K, T)), in the walk if [`at_keeper`](#at_keeper)(something, something, at(K, T)).

`outside`(back(T)), in the walk if [`at_keeper`](#at_keeper)(something, something, back(T)).

`outside`(put(K, V)), in the walk if [`at_keeper`](#at_keeper)(something, something, put(K, V)).

`does`(X, N) either:

1. if all of:
   - [`tok`](#tok)(as(F, I));
   - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
   - N is as(F, I);
   - unless [`kept_fn`](#kept_fn)(F);
2. if all of:
   - [`passes`](js-fields.rofl.md#passes)(F, I, N) in the walk;
   - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

`passes`(F, I, N), in the walk either:

1. if all of:
   - [`socket`](#socket)(F, I, run(C));
   - [`kept_fn`](#kept_fn)(F);
   - N is run(C);
   - unless [`own_run`](#own_run)(F, C);
2. if [`socket`](#socket)(F, I, run_on(O, C)), [`kept_fn`](#kept_fn)(F), and N is run_on(O, C);
3. if [`socket`](#socket)(F, I, at(K, T)), [`kept_fn`](#kept_fn)(F), and N is at(K, T);
4. if [`socket`](#socket)(F, I, back(T)), [`kept_fn`](#kept_fn)(F), and N is back(T);
5. if [`socket`](#socket)(F, I, put(K, V)), [`kept_fn`](#kept_fn)(F), and N is put(K, V).

Declared as facts:

- <a id="has_methods"></a>`has_methods` — rows in this file

> A FUNCTION HANDED TO AN OBJECT AND RUN BY ITS BODY. The class keeps a function of its own in a field (`this._event = cb => ..`).
> What is handed to that function on the object O is run, inside the body, by O: `run_on(O, C)`.

<a id="kept_in"></a>`kept_in`(X, F) if [`kept`](#kept)(X, something, F) and [`is_fn`](js-text.rofl.md#is_fn)(F).

<a id="kept_fn"></a>`kept_fn`(F) if [`kept_in`](#kept_in)(something, F).

<a id="in_own_body"></a>`in_own_body`(C, CD) either:

1. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, something) in the walk;
   - [`field`](js-prototypes.rofl.md#field)(CD, something, M);
2. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, something);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, something) in the walk;
   - [`field`](js-prototypes.rofl.md#field)(CD, something, M);
3. if [`own_body_call`](js-text.rofl.md#own_body_call)(C, CD);
4. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`elof`](js-text.rofl.md#elof)(N, X);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk;
5. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`takes`](js-named-calls.rofl.md#takes)(N, X);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk.

<a id="own_run"></a>`own_run`(F, C) if [`kept_in`](#kept_in)(CD, F) and [`in_own_body`](#in_own_body)(C, CD).

<a id="ran"></a>`ran`(O, X, F) if all of:
  - [`of`](#of)(O, key(Y, K), T);
  - [`kept`](#kept)(Y, K, F);
  - [`kept_fn`](#kept_fn)(F);
  - [`jobs`](js-named-calls.rofl.md#jobs)(T, run(X)).

`does`(Y, run_on(O, C)) if all of:
  - [`socket`](#socket)(F, I, run(C));
  - [`own_run`](#own_run)(F, C);
  - [`ran`](#ran)(O, X, F);
  - [`arg`](js-named-calls.rofl.md#arg)(X, I, Y).

<a id="ran_on"></a>`ran_on`(O, C, B) either:

1. if [`does`](js-named-calls.rofl.md#does)(B, run_on(O, C)) and [`is_fn`](js-text.rofl.md#is_fn)(B);
2. if all of:
   - [`met`](#met)(B, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, run_on(O, C));
   - unless [`getter`](js-named-calls.rofl.md#getter)(B);
   - unless [`setter`](js-text.rofl.md#setter)(B).

`runs`(C, B), in the walk if [`ran_on`](#ran_on)(something, C, B).

> and what the body hands it comes from the calls made on O

<a id="enter"></a>`enter`(O, X, par(B, I)) if all of:
  - [`socket`](#socket)(B, I, something);
  - [`ran_on`](#ran_on)(O, C, B);
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

`jobs`(N, J) either:

1. if all of:
   - [`socket`](#socket)(B, I, J);
   - [`run_by_object`](#run_by_object)(B);
   - [`kept_fn`](#kept_fn)(B);
   - N is par(B, I);
2. if all of:
   - [`asked_param`](#asked_param)(B, I);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is as(B, I);
3. if all of:
   - [`socket`](#socket)(B, I, run(C));
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is run(C);
   - unless [`kept_fn`](#kept_fn)(B);
4. if all of:
   - [`socket`](#socket)(B, I, run_on(O, C));
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is run_on(O, C);
   - unless [`kept_fn`](#kept_fn)(B).

<a id="run_by_object"></a>`run_by_object`(B) if [`ran_on`](#ran_on)(something, something, B).

<a id="asked_param"></a>`asked_param`(B, I) if [`socket`](#socket)(B, I, something), unless [`kept_fn`](#kept_fn)(B).

`plain_t`(par(B, I)) if [`enter`](#enter)(something, something, par(B, I)).

<a id="into"></a>`into`(O, M, I, T) if [`enter`](#enter)(O, X, T) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

`into`(O, N, L, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_inside`](#hands_inside)(M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

> inside the body the job stays with the object, `own(O, T)`, till it comes to a parameter of one of the object's methods

<a id="keeper_fn"></a>`keeper_fn`(M) either:

1. if all of:
   - [`kept_in`](#kept_in)(X, something);
   - [`field`](js-prototypes.rofl.md#field)(X, something, M);
   - [`is_fn`](js-text.rofl.md#is_fn)(M);
2. if all of:
   - [`kept_in`](#kept_in)(X, something);
   - [`above_said`](#above_said)(B, X);
   - [`field`](js-prototypes.rofl.md#field)(B, something, M);
   - [`is_fn`](js-text.rofl.md#is_fn)(M).

> (`super.fire(e)` of one class below is not what another class below, or the base itself, was handed: the object is of the
> class the call stands in)

<a id="hands_super"></a>`hands_super`(M, I, X, CD) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk;
  - [`keeper_fn`](#keeper_fn)(M);
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X);
  - [`super_in`](#super_in)(N, CD).

<a id="super_in"></a>`super_in`(N, CD) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - [`object_of`](js-structure.rofl.md#object_of)(N, S);
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M.

`into`(O, N, L, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_super`](#hands_super)(M, I, X, CD);
  - [`may_hold`](#may_hold)(O, CD);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

`does`(X, N) either:

1. if all of:
   - [`into`](#into)(O, M, I, T);
   - [`hands_super`](#hands_super)(M, I, X, CD);
   - [`may_hold`](#may_hold)(O, CD);
   - N is own(O, T);
   - unless [`a_param`](#a_param)(X);
2. if [`enter`](#enter)(O, X, T) and N is own(O, T), unless [`a_param`](#a_param)(X);
3. if all of:
   - [`into`](#into)(O, M, I, T);
   - [`hands_inside`](#hands_inside)(M, I, X);
   - N is own(O, T);
   - unless [`a_param`](#a_param)(X).

`into`(O, M, I, T) if [`at_keeper`](#at_keeper)(M, I, own(O, T)).

<a id="owned"></a>`owned`(E, T) if [`does`](js-named-calls.rofl.md#does)(E, own(something, T)) and [`born`](js-named-calls.rofl.md#born)(E).

`does`(E, J) if [`owned`](#owned)(E, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

`born`(E) either:

1. if [`new_at`](js-named-calls.rofl.md#new_at)(E);
2. if [`has`](js-text.rofl.md#has)(E, something, something);
3. if [`elem`](js-text.rofl.md#elem)(E, something);
4. if [`literal_obj`](js-text.rofl.md#literal_obj)(E);
5. if [`is_fn`](js-text.rofl.md#is_fn)(E);
6. if [`cls`](js-prototypes.rofl.md#cls)(E);
7. if [`spread`](js-text.rofl.md#spread)(E, something).

<a id="a_param"></a>`a_param`(X) if [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk.

`fed`(o(X, W, E), M, I, T) if [`into`](#into)(o(X, W, E), M, I, T).

`carries`(M), in the walk if [`into`](#into)(something, M, something, something).

`bound`(M) if [`carries`](js-taint.rofl.md#carries)(M) in the walk.

`does`(E, J) if [`socket`](#socket)(F, I, J) and [`hands`](js-text.rofl.md#hands)(F, I, E).

`lands`(X, T), in the walk either:

1. if all of:
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`does`](js-named-calls.rofl.md#does)(U, at(`each`, T));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, X);
   - I >= P;
2. if all of:
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`does`](js-named-calls.rofl.md#does)(U, at(nth(K), T));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - I is P + K;
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

> WHERE A PLACE TAKES ITS VALUE FROM, inside the class: a place is what a function gives back, or a key of a class

<a id="src"></a>`src`(ret(F), E) if [`ret`](js-text.rofl.md#ret)(F, E).

`src`(key(Y, K), V) if [`kept`](#kept)(Y, K, V).

`src`(P, X) if [`src`](#src)(P, E) and [`takes`](js-named-calls.rofl.md#takes)(E, X).

`src`(P, Y) if [`src`](#src)(P, E) and [`back_to`](#back_to)(E, Y).

> a method called on `this`, or `super(..)`: its parameter is what that call hands

`src`(key(K, L), X) if all of:
  - [`src`](#src)(key(K, L), E);
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - [`member_fn`](js-prototypes.rofl.md#member_fn)(M);
  - [`hands_inside`](#hands_inside)(M, I, X).

<a id="hands_inside"></a>`hands_inside`(M, I, X) if all of:
  - [`on_this`](#on_this)(S);
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(S, I, X).

<a id="on_this"></a>`on_this`(S) either:

1. if [`sup`](js-text.rofl.md#sup)(S);
2. if [`callee`](js-named-calls.rofl.md#callee)(S, N) and [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

<a id="kept"></a>`kept`(X, K, V) either:

1. if [`in_class`](js-prototypes.rofl.md#in_class)(T, X) and [`puts`](js-named-calls.rofl.md#puts)(T, K, V);
2. if [`field`](js-prototypes.rofl.md#field)(X, K, V), unless [`is_fn`](js-text.rofl.md#is_fn)(V);
3. if all of:
   - [`field`](js-prototypes.rofl.md#field)(X, K, V);
   - [`is_fn`](js-text.rofl.md#is_fn)(V);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(V).

`member_fn`(M) either:

1. if [`this_of`](js-text.rofl.md#this_of)(something, M) and [`field`](js-prototypes.rofl.md#field)(something, something, M);
2. if [`a_ctor`](#a_ctor)(M).

<a id="a_ctor"></a>`a_ctor`(M) if [`ctor`](js-prototypes.rofl.md#ctor)(something, M).

`member_fn`(M) if [`class_method`](js-dataflow.rofl.md#class_method)(something, M).

<a id="back_to"></a>`back_to`(C, X) either:

1. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_back`](#gives_back)(F, I);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, X);
2. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_self`](#gives_self)(F);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, something).

<a id="gives_back"></a>`gives_back`(F, I) if all of:
  - [`src`](#src)(ret(F), E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless [`no_object`](#no_object)(E).

> `append(parent, ...children)` that gives back `children[0]`: each call its own argument

`gives_back`(F, I) if [`src`](#src)(ret(F), E) and [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, I) in the walk.

`rest_at`(E, F, I), in the walk if all of:
  - [`elof_at`](js-text.rofl.md#elof_at)(E, K);
  - [`object_of`](js-structure.rofl.md#object_of)(E, U);
  - [`rest`](js-text.rofl.md#rest)(U, F, P);
  - I is P + K.

<a id="gives_self"></a>`gives_self`(F) if [`src`](#src)(ret(F), T) and [`this_of`](js-text.rofl.md#this_of)(T, F).

> what such a source is: a field of `this`, a run of a field of `this`, a parameter, another call, or a thing by itself

<a id="from_field"></a>`from_field`(P, K) if [`src`](#src)(P, E) and [`own_key`](js-dataflow.rofl.md#own_key)(something, E, K) in the walk.

<a id="from_run"></a>`from_run`(P, K) if all of:
  - [`src`](#src)(P, E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, N);
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, K) in the walk.

<a id="from_param"></a>`from_param`(N, M, I) either:

1. if all of:
   - [`src`](#src)(key(A, K), E);
   - [`param`](js-named-calls.rofl.md#param)(E, M, I);
   - [`member_fn`](js-prototypes.rofl.md#member_fn)(M);
   - N is key(A, K);
   - unless [`no_object`](#no_object)(E);
2. if all of:
   - [`ctorp`](js-text.rofl.md#ctorp)(X, K, I);
   - [`ctor`](js-prototypes.rofl.md#ctor)(X, M);
   - N is key(X, K).

<a id="from_call"></a>`from_call`(X, E) either:

1. if all of:
   - [`src`](#src)(key(A, K), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - X is key(A, K);
   - unless [`of_own`](#of_own)(N);
2. if all of:
   - [`src`](#src)(ret(F), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - X is ret(F);
   - unless [`of_own`](#of_own)(N);
   - unless [`of_own`](#of_own)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E).

> what a function gives back may hang on its parameter: `return p.x`, `return p()`, `return p.k()`, straight or through a call

`is_param`(X, F, I), in the walk either:

1. if [`param`](js-named-calls.rofl.md#param)(X, F, I);
2. if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

<a id="by_param"></a>`by_param`(E, F) either:

1. if [`inner_call`](#inner_call)(E, F, something);
2. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, something);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
3. if [`mem`](js-named-calls.rofl.md#mem)(E, X, something) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

<a id="via"></a>`via`(F, I, Y) either:

1. if all of:
   - [`src`](#src)(ret(F), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
   - Y is `run`;
2. if all of:
   - [`src`](#src)(ret(F), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K);
   - [`known`](js-named-calls.rofl.md#known)(K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is call(K);
3. if all of:
   - [`src`](#src)(ret(F), E);
   - [`mem`](js-named-calls.rofl.md#mem)(E, X, K);
   - [`known`](js-named-calls.rofl.md#known)(K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is read(K);
4. if all of:
   - [`src`](#src)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`via`](#via)(G, L, Y);
   - [`arg`](js-named-calls.rofl.md#arg)(E, L, X);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> the same where the method hands `this` on: `return reader.readObservable(this)`

<a id="own_via"></a>`own_via`(M, W) if all of:
  - [`src`](#src)(ret(M), E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
  - [`via`](#via)(G, L, W);
  - [`arg`](js-named-calls.rofl.md#arg)(E, L, T);
  - [`this_of`](js-text.rofl.md#this_of)(T, M).

> the same where it is a method of what a field of `this` holds: `return this.inner.path()`, `return this.inner.size`

<a id="own_thru"></a>`own_thru`(M, K, Y) either:

1. if all of:
   - [`src`](#src)(ret(M), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K2);
   - [`known`](js-named-calls.rofl.md#known)(K2);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is call(K2);
2. if all of:
   - [`src`](#src)(ret(M), E);
   - [`mem`](js-named-calls.rofl.md#mem)(E, X, K2);
   - [`known`](js-named-calls.rofl.md#known)(K2);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is read(K2);
   - unless [`own_in`](#own_in)(something, E, something, something).

<a id="thru"></a>`thru`(E) either:

1. if [`mem`](js-named-calls.rofl.md#mem)(E, X, something) and [`own_key`](js-dataflow.rofl.md#own_key)(something, X, something) in the walk;
2. if [`callee`](js-named-calls.rofl.md#callee)(E, N) and [`thru`](#thru)(N).

<a id="from_new"></a>`from_new`(P, E) if [`src`](#src)(P, E) and [`new_at`](js-named-calls.rofl.md#new_at)(E).

<a id="from_else"></a>`from_else`(N, E) either:

1. if all of:
   - [`src`](#src)(key(A, K), E);
   - N is key(A, K);
   - unless [`goes_on`](#goes_on)(E);
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
2. if all of:
   - [`src`](#src)(ret(F), E);
   - N is ret(F);
   - unless [`goes_on`](#goes_on)(E);
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E);
   - unless [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, something) in the walk;
3. if all of:
   - [`src`](#src)(ret(F), E);
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - G differs from F;
   - N is ret(F);
4. if all of:
   - [`src`](#src)(key(A, K), E);
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - N is key(A, K);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(G);
5. if [`src`](#src)(N, E) and [`no_object`](#no_object)(E).

<a id="of_param"></a>`of_param`(E) if [`param`](js-named-calls.rofl.md#param)(E, something, something).

<a id="of_own"></a>`of_own`(N) if [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

<a id="goes_on"></a>`goes_on`(E) either:

1. if [`takes`](js-named-calls.rofl.md#takes)(E, something);
2. if [`callee`](js-named-calls.rofl.md#callee)(E, something);
3. if [`new_at`](js-named-calls.rofl.md#new_at)(E);
4. if [`this_of`](js-text.rofl.md#this_of)(E, something).

> A GENERATOR GIVES BACK A LIST: what is done with an element of it is done with what is yielded, `gv(M)`, and where that is a
> field of its object, with the field of the very object it is run on: `for (const e of this.map.values()) yield e.value`

`src`(gv(F), E) if [`yielded`](js-text.rofl.md#yielded)(F, E).

`bound`(F) if [`from_field`](#from_field)(gv(F), something).

<a id="returns_own"></a>`returns_own`(F) if [`from_field`](#from_field)(gv(F), something).

<a id="of"></a>`of`(O, gv(F), ea(J)) if all of:
  - [`of`](#of)(O, ret(F), J);
  - [`yielded`](js-text.rofl.md#yielded)(F, something);
  - [`asks_el`](#asks_el)(J).

<a id="yields_free"></a>`yields_free`(F, E) if all of:
  - [`yielded`](js-text.rofl.md#yielded)(F, E);
  - unless [`goes_on`](#goes_on)(E);
  - unless [`of_own`](#of_own)(E);
  - unless [`of_param`](#of_param)(E);
  - unless [`by_param`](#by_param)(E, something);
  - unless [`thru`](#thru)(E).

`does`(E, ea(J)) if [`yields_free`](#yields_free)(F, E), [`out`](#out)(F, J), and [`takes_el`](#takes_el)(J).

> a function whose result or whose writes depend on the object it is run on

`bound`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`from_param`](#from_param)(something, F, something);
4. if [`own_via`](#own_via)(F, something);
5. if [`own_thru`](#own_thru)(F, something, something).

> THE RESULT: what does not depend on the object goes to the source at once

`result`(C, J) either:

1. if [`does`](js-named-calls.rofl.md#does)(C, J) and [`callee`](js-named-calls.rofl.md#callee)(C, something);
2. if [`does`](js-named-calls.rofl.md#does)(C, J) and [`reads`](#reads)(C).

<a id="reads"></a>`reads`(N) if all of:
  - [`settled`](js-text.rofl.md#settled)(N, F);
  - [`getter`](js-named-calls.rofl.md#getter)(F);
  - [`a_mem`](#a_mem)(N).

<a id="a_mem"></a>`a_mem`(N) if [`mem`](js-named-calls.rofl.md#mem)(N, something, something).

`does`(X, J) if all of:
  - [`does`](js-named-calls.rofl.md#does)(C, J);
  - [`back_to`](#back_to)(C, X);
  - unless [`put_back`](#put_back)(C, X).

> `o[k] = revive(o[k])`: what revive hands back of its argument lay there already, so it is not asked of every object revive is given

<a id="put_back"></a>`put_back`(C, Z) if all of:
  - [`assign`](#assign)(S, L, C);
  - [`arg`](js-named-calls.rofl.md#arg)(C, something, Z);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, something);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(Z, something);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - [`object_of`](js-structure.rofl.md#object_of)(Z, Y);
  - [`takes`](js-named-calls.rofl.md#takes)(X, D);
  - [`takes`](js-named-calls.rofl.md#takes)(Y, D).

`jobs`(N, J) either:

1. if all of:
   - [`result`](js-named-calls.rofl.md#result)(C, J);
   - [`free`](js-named-calls.rofl.md#free)(J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is rt(F);
2. if [`loose`](#loose)(F, J), [`free`](js-named-calls.rofl.md#free)(J), and N is rt(F).

<a id="out"></a>`out`(F, rt(F)) if [`jobs`](js-named-calls.rofl.md#jobs)(rt(F), something).

`does`(E, J) if [`out`](#out)(F, J) and [`from_else`](#from_else)(ret(F), E).

> a method run on an object may make a new one: `createView() { return new View() }`

`does`(E, J) if [`loose`](#loose)(F, J) and [`from_new`](#from_new)(ret(F), E).

> a call whose result a function gives back, and the call that function was run by: the frame
> the frame matters only to a function handed on by that call: it may take things from the function around it

<a id="framy"></a>`framy`(E) if [`arg`](js-named-calls.rofl.md#arg)(E, something, B) and [`is_fn`](js-text.rofl.md#is_fn)(B).

<a id="inner"></a>`inner`(E, C, J) either:

1. if all of:
   - [`framy`](#framy)(E);
   - [`from_call`](#from_call)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`result`](js-named-calls.rofl.md#result)(C, J);
2. if all of:
   - [`framy`](#framy)(E);
   - [`from_call`](#from_call)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`inner`](#inner)(C, something, J).

<a id="tail"></a>`tail`(F, E) if [`from_call`](#from_call)(ret(F), E), unless [`framy`](#framy)(E).

<a id="handed"></a>`handed`(F, rt(F)) if [`tail`](#tail)(F, something) and [`jobs`](js-named-calls.rofl.md#jobs)(rt(F), something).

`inner`(E, N, J) either:

1. if [`handed`](#handed)(F, J), [`tail`](#tail)(F, E), and N is `none`;
2. if all of:
   - [`loose`](#loose)(F, J);
   - [`from_call`](#from_call)(ret(F), E);
   - [`framy`](#framy)(E);
   - N is `none`;
3. if [`framed`](#framed)(F, something, J), [`from_call`](#from_call)(ret(F), E), and N is `none`.

`jobs`(rt(F), J) if all of:
  - [`inner`](#inner)(C, something, J);
  - [`free`](js-named-calls.rofl.md#free)(J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

`out`(F, J) if [`framed`](#framed)(F, something, J).

`does`(E, J) if [`framed`](#framed)(F, something, J) and [`from_new`](#from_new)(ret(F), E).

> THE SCOPE OF A FUNCTION BORN IN ANOTHER: what it gives back may hang on a parameter or on `this` of the function
> around it. Born for the call C (its frame), it takes them from C; with no frame, from every call.

<a id="captures"></a>`captures`(B, F, I, `run`, N) if all of:
  - [`src`](#src)(ret(B), E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, N);
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, call(K), X) if all of:
  - [`src`](#src)(ret(B), E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, N);
  - [`mem`](js-named-calls.rofl.md#mem)(N, X, K);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, read(K), X) if all of:
  - [`src`](#src)(ret(B), E);
  - [`mem`](js-named-calls.rofl.md#mem)(E, X, K);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, `it`, E) if [`src`](#src)(ret(B), E), [`param`](js-named-calls.rofl.md#param)(E, F, I), and F differs from B.

<a id="captures_this"></a>`captures_this`(B, CD, X) either:

1. if all of:
   - [`src`](#src)(ret(B), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - X is call(K);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(B);
2. if all of:
   - [`src`](#src)(ret(B), E);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - X is read(K);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(B).

<a id="onward"></a>`onward`(Y, W, E) either:

1. if all of:
   - [`framed`](#framed)(B, C, something);
   - [`captures`](#captures)(B, F, I, W, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - E is fm(B, C);
   - unless [`of_scope`](#of_scope)(Y);
2. if all of:
   - [`framed`](#framed)(B, `none`, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `none`);
3. if all of:
   - [`framed`](#framed)(B, `top`, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `top`);
4. if all of:
   - [`loose`](#loose)(B, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `loose`);
5. if all of:
   - [`framed`](#framed)(B, C, something);
   - [`captures_this`](#captures_this)(B, something, W);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, Y, something);
   - E is fm(B, C);
   - unless [`of_scope`](#of_scope)(Y).

<a id="free_this"></a>`free_this`(CD, W, E) either:

1. if all of:
   - [`framed`](#framed)(B, C, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, R, something);
   - [`of_scope`](#of_scope)(R);
   - E is fm(B, C);
2. if all of:
   - [`framed`](#framed)(B, `none`, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `none`);
3. if all of:
   - [`framed`](#framed)(B, `top`, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `top`);
4. if all of:
   - [`loose`](#loose)(B, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `loose`).

`need`(N, K, E) either:

1. if [`free_this`](#free_this)(CD, call(K), J), N is any(CD), and E is back(J);
2. if [`free_this`](#free_this)(CD, read(K), E) and N is any(CD).

`lands`(X, T), in the walk if [`onward`](#onward)(X, `it`, T).

> so what is done with the result is done to the argument of the same call

<a id="hangs"></a>`hangs`(C, X, W) if all of:
  - [`via`](#via)(F, I, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

`onward`(X, W, N) either:

1. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - [`busy`](js-walk-values.rofl.md#busy)(C);
   - N is to(C);
   - unless [`of_scope`](#of_scope)(X);
2. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - [`from_call`](#from_call)(key(X, K), C);
   - [`keyed`](js-text.rofl.md#keyed)(key(X, K), something);
   - N is ks(X, K);
   - unless [`of_scope`](#of_scope)(X);
3. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - [`from_call`](#from_call)(ret(F), C);
   - [`inner`](#inner)(C, something, something);
   - N is fr(C);
   - unless [`of_scope`](#of_scope)(X);
   - unless [`in_param`](#in_param)(X, F).

<a id="in_param"></a>`in_param`(X, F) if [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

`does`(X, N) either:

1. if [`onward`](#onward)(X, `run`, J) and N is back(J);
2. if [`onward`](#onward)(X, call(K), J) and N is at(K, back(J));
3. if [`onward`](#onward)(X, read(K), J) and N is at(K, J).

<a id="loose"></a>`loose`(F, J) either:

1. if all of:
   - [`does`](js-named-calls.rofl.md#does)(F, back(T));
   - [`is_fn`](js-text.rofl.md#is_fn)(F);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, J);
2. if [`does`](js-named-calls.rofl.md#does)(F, J) and [`getter`](js-named-calls.rofl.md#getter)(F).

> THE OBJECT: `o(C, E)` is what `new` at E made for the call C of the function that gave it back

<a id="inst"></a>`inst`(N, J) either:

1. if all of:
   - [`result`](js-named-calls.rofl.md#result)(C, J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](#from_new)(ret(F), E);
   - N is o(C, `top`, E);
2. if all of:
   - [`inner`](#inner)(C, W, J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](#from_new)(ret(F), E);
   - N is o(C, W, E);
3. if all of:
   - [`does`](js-named-calls.rofl.md#does)(E, at(KK, TT));
   - [`new_at`](js-named-calls.rofl.md#new_at)(E);
   - N is o(`top`, `top`, E);
   - J is at(KK, TT);
4. if all of:
   - [`does`](js-named-calls.rofl.md#does)(E, put(KK, TT));
   - [`new_at`](js-named-calls.rofl.md#new_at)(E);
   - N is o(`top`, `top`, E);
   - J is put(KK, TT);
5. if all of:
   - [`does`](js-named-calls.rofl.md#does)(CD, at(KK, TT));
   - [`cls`](js-prototypes.rofl.md#cls)(CD);
   - N is s(CD);
   - J is at(KK, TT);
6. if all of:
   - [`does`](js-named-calls.rofl.md#does)(CD, put(KK, TT));
   - [`cls`](js-prototypes.rofl.md#cls)(CD);
   - N is s(CD);
   - J is put(KK, TT).

<a id="class_of"></a>`class_of`(O, CD) if [`obj_new`](#obj_new)(E, O) and [`new`](js-named-calls.rofl.md#new)(E, CD).

<a id="obj_new"></a>`obj_new`(E, o(C, W, E)) if [`inst`](#inst)(o(C, W, E), something).

`class_of`(N, CD) either:

1. if [`cls`](js-prototypes.rofl.md#cls)(CD) and N is s(CD);
2. if [`cls`](js-prototypes.rofl.md#cls)(CD) and N is any(CD).

<a id="above"></a>`above`(CD, CD) if [`cls`](js-prototypes.rofl.md#cls)(CD).

<a id="above_said"></a>`above_said`(CD, N) either:

1. if [`cls`](js-prototypes.rofl.md#cls)(CD) and N is CD;
2. if [the super](js-dataflow.rofl.md#super_of) of CD is a class S and [`above_said`](#above_said)(S, N).

`above`(CD, X) if [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S) and [`above`](#above)(S, X).

<a id="of_scope"></a>`of_scope`(T) if [`in_class`](js-prototypes.rofl.md#in_class)(T, something).

`in_class`(T, CD) either:

1. if [`this_of`](js-text.rofl.md#this_of)(T, M) and [`field`](js-prototypes.rofl.md#field)(CD, something, M);
2. if all of:
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - [`private_method`](js-dataflow.rofl.md#private_method)(M);
   - CD [has the private member](js-dataflow.rofl.md#private_member) some name at a node M;
3. if [`tcls`](js-text.rofl.md#tcls)(T, CD).

<a id="own_mem"></a>`own_mem`(CD, N, K) if [`mem`](js-named-calls.rofl.md#mem)(N, T, K) and [`in_class`](js-prototypes.rofl.md#in_class)(T, CD).

`own_key`(CD, N, K), in the walk either:

1. if [`own_mem`](#own_mem)(CD, N, K);
2. if [`el_mem`](#el_mem)(N, T, K) and [`in_class`](js-prototypes.rofl.md#in_class)(T, CD).

> A WRAPPER MADE IN THE CLASS: `this.map.set(k, new Entry(k, value))`, `return this.map.get(k)?.value`. What lies in the wrapper is
> a place of the object itself, `in(K, K2)`: what one map was given is asked of that map, and not of every map of the class.

`own_key`(CD, N, in(K, K2)), in the walk if [`own_in`](#own_in)(CD, N, K, K2).

<a id="own_in"></a>`own_in`(CD, N, K, K2) either:

1. if all of:
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K2);
   - [`own_mem`](#own_mem)(CD, X, K);
   - [`wraps`](#wraps)(CD, K, K2);
2. if all of:
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K2);
   - [`el_mem`](#el_mem)(X, T, K);
   - [`in_class`](js-prototypes.rofl.md#in_class)(T, CD);
   - [`wraps`](#wraps)(CD, K, K2).

<a id="wraps"></a>`wraps`(X, K, K2) if all of:
  - [`wrapped`](#wrapped)(X, K, K2, something);
  - unless [`mixed`](#mixed)(X, K);
  - unless [`rewritten`](#rewritten)(X, K, K2).

<a id="rewritten"></a>`rewritten`(Y, K, K2) if all of:
  - [`kept`](#kept)(Y, K, V);
  - [`new_of`](js-callgraph.rofl.md#new_of)(V, CD) in the flow;
  - [`kept`](#kept)(CD, K2, X);
  - unless [`ctor_hands`](#ctor_hands)(X).

<a id="ctor_hands"></a>`ctor_hands`(X) if [`param`](js-named-calls.rofl.md#param)(X, F, something) and [`a_ctor`](#a_ctor)(F).

<a id="wrapped"></a>`wrapped`(Y, K, K2, X) if all of:
  - [`kept`](#kept)(Y, K, V);
  - [`new_of`](js-callgraph.rofl.md#new_of)(V, CD) in the flow;
  - [`ctorp`](js-text.rofl.md#ctorp)(CD, K2, I);
  - an invocation V [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="mixed"></a>`mixed`(X, K) if [`kept`](#kept)(X, K, V), unless [`new_said`](js-prototypes.rofl.md#new_said)(V).

`src`(key(Y, in(K, K2)), X) if [`wrapped`](#wrapped)(Y, K, K2, X) and [`wraps`](#wraps)(Y, K, K2).

`place`(X, in(K, K2)), in the walk if [`wraps`](#wraps)(X, K, K2).

> what a body does with `this` is done to any object of the class

`inst`(any(CD), J) if [`in_class`](js-prototypes.rofl.md#in_class)(T, CD) and [`does`](js-named-calls.rofl.md#does)(T, J).

`need`(E, K, X) either:

1. if all of:
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - [`busy`](js-walk-values.rofl.md#busy)(N);
   - E is any(CD);
   - X is to(N);
2. if [`inst`](#inst)(E, at(K, X)).

<a id="called"></a>`called`(O, C) either:

1. if [`inst`](#inst)(O, at(something, to(N))) and [`callee`](js-named-calls.rofl.md#callee)(C, N);
2. if all of:
   - [`reads`](#reads)(C);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, C, something) in the walk;
   - O is any(CD);
3. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, something) in the walk;
   - O is any(CD).

> a key: a method is run, a getter or a run method gives back, a field is a place of the object

<a id="may_hold"></a>`may_hold`(O, X) either:

1. if [`class_of`](#class_of)(O, CD) and [`above`](#above)(CD, X);
2. if [`above`](#above)(X, CD) and O is any(CD).

<a id="meets"></a>`meets`(O, M, J) either:

1. if all of:
   - [`need`](js-named-calls.rofl.md#need)(O, K, J);
   - [`class_of`](#class_of)(O, CD);
   - [`look`](#look)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
2. if all of:
   - [`need_any`](#need_any)(CD, K, J);
   - [`look_below`](#look_below)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
   - O is any(CD).

> `super.m()`: the class is written, the one the method's class stands on, whatever object `this` is

`does`(M, run(C)) if all of:
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - [`super_read`](js-dataflow.rofl.md#super_read)(N, B, K);
  - [`look`](#look)(B, K, M);
  - [`is_fn`](js-text.rofl.md#is_fn)(M).

> the nearest one: a class's own hides the one above

<a id="look"></a>`look`(CD, K, M) either:

1. if [`field`](js-prototypes.rofl.md#field)(CD, K, M);
2. if all of:
   - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
   - [`look`](#look)(S, K, M);
   - unless [`own_m`](#own_m)(CD, K).

<a id="own_m"></a>`own_m`(CD, K) if [`field`](js-prototypes.rofl.md#field)(CD, K, something).

<a id="look_below"></a>`look_below`(CD, K, M) if [`above`](#above)(B, CD) and [`field`](js-prototypes.rofl.md#field)(B, K, M).

<a id="member_or_fn"></a>`member_or_fn`(M) if [`field`](js-prototypes.rofl.md#field)(something, something, M) and [`is_fn`](js-text.rofl.md#is_fn)(M).

> (`o.k` with a `set k` of the class is no read of the function that sets it: only a write of `o.k` runs that)

`runs_plain`(C, M) if all of:
  - [`met`](#met)(M, T);
  - [`jobs`](js-named-calls.rofl.md#jobs)(T, run(C));
  - unless [`getter`](js-named-calls.rofl.md#getter)(M);
  - unless [`setter`](js-text.rofl.md#setter)(M).

<a id="met"></a>`met`(M, T) if [`meets`](#meets)(something, M, T).

<a id="gives"></a>`gives`(O, M, J) either:

1. if [`meets`](#meets)(O, M, J) and [`getter`](js-named-calls.rofl.md#getter)(M);
2. if all of:
   - [`meets`](#meets)(O, M, back(J));
   - unless [`getter`](js-named-calls.rofl.md#getter)(M);
   - unless [`setter`](js-text.rofl.md#setter)(M);
3. if all of:
   - [`meets`](#meets)(O, M, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, back(J));
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - unless [`getter`](js-named-calls.rofl.md#getter)(M);
   - unless [`setter`](js-text.rofl.md#setter)(M).

`plain_t`(J) either:

1. if [`direct`](#direct)(J);
2. if [`framed`](#framed)(B, W, something) and J is fm(B, W);
3. if [`loose`](#loose)(B, something) and J is fm(B, `loose`);
4. if [`lands_key`](#lands_key)(X, K, something) and J is ks(X, K);
5. if [`of`](#of)(O, P, back(something)) and J is ob(O, P).

`loose`(M, J) if [`given`](js-types.rofl.md#given)(M, T) in the walk and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

`given`(M, T), in the walk if [`gives`](#gives)(something, M, T).

`of`(O, N, J) either:

1. if [`gives`](#gives)(O, M, J) and N is ret(M);
2. if all of:
   - [`runs_on`](#runs_on)(any(CD), C, F);
   - [`result`](js-named-calls.rofl.md#result)(C, something);
   - [`returns_own`](#returns_own)(F);
   - O is any(CD);
   - N is ret(F);
   - J is rs(C).

> the object is found from the result: what is done with `x.k()` is done to x, at k, to what it gives back

`hangs`(C, R, E) either:

1. if all of:
   - [`returns_own`](#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, R, K);
   - E is call(K);
2. if all of:
   - [`returns_own`](#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`reads`](#reads)(C);
   - [`mem`](js-named-calls.rofl.md#mem)(C, R, K);
   - E is read(K).

> a call by an interface runs many functions; on this object only the one its class holds

<a id="runs_on"></a>`runs_on`(O, C, F) either:

1. if all of:
   - [`called`](#called)(O, C);
   - [`call_key`](#call_key)(C, K);
   - [`class_of`](#class_of)(O, CD);
   - [`look`](#look)(CD, K, F);
   - [`bound`](js-named-calls.rofl.md#bound)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if all of:
   - [`called`](#called)(any(CD), C);
   - [`call_key`](#call_key)(C, K);
   - [`look_below`](#look_below)(CD, K, F);
   - [`bound`](js-named-calls.rofl.md#bound)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - O is any(CD).

<a id="call_key"></a>`call_key`(C, K) either:

1. if [`callee`](js-named-calls.rofl.md#callee)(C, N) and [`mem`](js-named-calls.rofl.md#mem)(N, something, K);
2. if [`reads`](#reads)(C) and [`mem`](js-named-calls.rofl.md#mem)(C, something, K).

`returns_own`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`own_via`](#own_via)(F, something);
4. if [`own_thru`](#own_thru)(F, something, something).

`of`(O, key(X, K), J) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - [`may_hold`](#may_hold)(O, X);
  - [`place`](js-types.rofl.md#place)(X, K) in the walk.

`place`(X, K), in the walk either:

1. if [`kept`](#kept)(X, K, something);
2. if [`ctorp`](js-text.rofl.md#ctorp)(X, K, something).

> from a place of the object to the next one

`need`(O, K, J) either:

1. if [`of`](#of)(O, P, J) and [`from_field`](#from_field)(P, K);
2. if all of:
   - [`of`](#of)(O, P, T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`from_run`](#from_run)(P, K);
   - J is back(T);
3. if [`of`](#of)(O, P, back(something)), [`from_run`](#from_run)(P, K), and J is back(ob(O, P));
4. if all of:
   - [`of`](#of)(O, ret(M), T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`own_via`](#own_via)(M, call(K));
   - J is back(T);
5. if all of:
   - [`of`](#of)(O, ret(M), back(something));
   - [`own_via`](#own_via)(M, call(K));
   - J is back(ob(O, ret(M)));
6. if [`of`](#of)(O, ret(M), J) and [`own_via`](#own_via)(M, read(K));
7. if all of:
   - [`of`](#of)(O, ret(M), T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`own_thru`](#own_thru)(M, K, W);
   - J is th(W, T).

`th`(W, T) if [`need`](js-named-calls.rofl.md#need)(something, something, th(W, T)).

`jobs`(N, E) either:

1. if [`th`](js-named-calls.rofl.md#th)(call(K), T), N is th(call(K), T), and E is at(K, back(T));
2. if [`th`](js-named-calls.rofl.md#th)(read(K), T), N is th(read(K), T), and E is at(K, T).

`free`(J) if [`th`](js-named-calls.rofl.md#th)(W, T) and [`jobs`](js-named-calls.rofl.md#jobs)(th(W, T), J).

`keyed`(key(A, K), J) if [`of`](#of)(something, key(A, K), J).

<a id="asks_f"></a>`asks_f`(E, P) either:

1. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_else`](#from_else)(P, E);
2. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_new`](#from_new)(P, E).

<a id="place_f"></a>`place_f`(P, T) if [`keyed`](js-text.rofl.md#keyed)(P, T).

> A FIELD IS ASKED ONCE too: `fd(P)` is all that is asked of the place P of a class

`does`(E, fd(P)) if [`asks_f`](#asks_f)(E, P) and [`tok`](#tok)(fd(P)).

`tok`(fd(P)) if [`jobs`](js-named-calls.rofl.md#jobs)(fd(P), something).

`jobs`(N, J) either:

1. if all of:
   - [`place_f`](#place_f)(P, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, J);
   - [`free`](js-named-calls.rofl.md#free)(J);
   - N is fd(P);
2. if [`place_f`](#place_f)(P, back(T)), N is fd(P), and J is back(T).

<a id="run_f"></a>`run_f`(P, C) if [`place_f`](#place_f)(P, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, run(C)).

`does`(E, N) either:

1. if [`run_f`](#run_f)(P, C), [`asks_f`](#asks_f)(E, P), and N is run(C);
2. if all of:
   - [`place_f`](#place_f)(P, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, run_on(O, C));
   - [`asks_f`](#asks_f)(E, P);
   - N is run_on(O, C);
3. if all of:
   - [`place_f`](#place_f)(P, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, own(O, J));
   - [`asks_f`](#asks_f)(E, P);
   - N is own(O, J).

`result`(E, J) if [`from_call`](#from_call)(key(A, K), E) and [`jobs`](js-named-calls.rofl.md#jobs)(ks(A, K), J).

<a id="put_on"></a>`put_on`(O, K, V) if [`inst`](#inst)(O, put(K, V)).

`lands`(V, T), in the walk if [`need`](js-named-calls.rofl.md#need)(O, K, T) and [`put_on`](#put_on)(O, K, V).

<a id="need_any"></a>`need_any`(CD, K, T) if [`need`](js-named-calls.rofl.md#need)(any(CD), K, T).

<a id="put_below"></a>`put_below`(CD, K, V) if [`put_on`](#put_on)(O, K, V), [`class_of`](#class_of)(O, B), and [`above`](#above)(B, CD).

`asks_f`(V, fk(CD, K)) if [`put_below`](#put_below)(CD, K, V) and [`need_any`](#need_any)(CD, K, something).

`place_f`(fk(CD, K), T) if [`need_any`](#need_any)(CD, K, T).

> a parameter kept in a field: only what the calls on this object hand in

`fed`(O, M, I, J) if [`of`](#of)(O, P, J) and [`from_param`](#from_param)(P, M, I), unless [`a_ctor`](#a_ctor)(M).

> a field of the base class is filled by the constructor of every class that stands on it; an object of one of them is made by
> its own constructor, by the nearest above, or by one of a class below, and by no brother's

`fed`(O, M, I, J) if all of:
  - [`of`](#of)(O, P, J);
  - [`from_param`](#from_param)(P, M, I);
  - [`class_of`](#class_of)(O, CD);
  - [`makes`](#makes)(CD, M).

<a id="makes"></a>`makes`(CD, M) either:

1. if [`builds`](#builds)(CD, M);
2. if [`above`](#above)(B, CD) and [`builds`](#builds)(B, M).

`lands`(X, J), in the walk if all of:
  - [`fed`](js-named-calls.rofl.md#fed)(o(X, W, E), M, I, J);
  - [`runs_on`](#runs_on)(o(X, W, E), C, M);
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

<a id="fed_new"></a>`fed_new`(X, W, E, I, J) if [`fed`](js-named-calls.rofl.md#fed)(o(X, W, E), M, I, J) and [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk.

`lands`(Y, J), in the walk either:

1. if all of:
   - [`fed_new`](#fed_new)(X, something, E, I, J);
   - [`arg`](js-named-calls.rofl.md#arg)(E, I, Y);
   - unless [`outer`](#outer)(E, I);
2. if all of:
   - [`fed_new`](#fed_new)(`top`, something, E, I, J);
   - [`arg`](js-named-calls.rofl.md#arg)(E, I, Y);
   - [`outer`](#outer)(E, I).

<a id="brought"></a>`brought`(X, W, B, J) if all of:
  - [`fed_new`](#fed_new)(X, W, E, I, J);
  - [`outer_arg`](#outer_arg)(E, I, F, N);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(X, N, B).

`lands`(B, T), in the walk if [`brought`](#brought)(something, something, B, T), unless [`is_fn`](js-text.rofl.md#is_fn)(B).

`does`(B, run(C)) if all of:
  - [`brought`](#brought)(something, something, B, T);
  - [`jobs`](js-named-calls.rofl.md#jobs)(T, run(C));
  - [`is_fn`](js-text.rofl.md#is_fn)(B).

<a id="framed"></a>`framed`(B, W, J) either:

1. if all of:
   - [`brought`](#brought)(something, W, B, back(T));
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, J);
2. if all of:
   - [`brought`](#brought)(something, W, B, T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, back(S));
   - [`jobs`](js-named-calls.rofl.md#jobs)(S, J).

`socket`(M, I, J) either:

1. if all of:
   - [`fed`](js-named-calls.rofl.md#fed)(any(CD), M, I, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, J);
   - unless [`own_key_fn`](#own_key_fn)(M, I, J);
2. if [`fed`](js-named-calls.rofl.md#fed)(s(CD), M, I, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

> A FUNCTION HANDED TO `new` AND RUN BY A METHOD ON WHAT THE METHOD IS HANDED: `new Keyed(k => ..)`, `get(k) { .. this.toKey(k) .. }`.
> `run_on(made(E), C)`: C runs it for the objects made at E, so what it is handed comes from the calls on those and on no others.

<a id="filled_by"></a>`filled_by`(CD, K, M, I) either:

1. if all of:
   - [`kept`](#kept)(CD, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, M, I) in the walk;
   - [`a_ctor`](#a_ctor)(M);
2. if [`ctorp`](js-text.rofl.md#ctorp)(CD, K, I) and [`ctor`](js-prototypes.rofl.md#ctor)(CD, M);
3. if all of:
   - [`super_call`](#super_call)(S, G);
   - [`arg`](js-named-calls.rofl.md#arg)(S, L, X);
   - [`filled_by`](#filled_by)(CD, K, G, L);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk;
   - [`a_ctor`](#a_ctor)(M).

<a id="super_call"></a>`super_call`(S, G) if [`sup`](js-text.rofl.md#sup)(S) and [`settled`](js-text.rofl.md#settled)(S, G).

<a id="passes_own"></a>`passes_own`(C, CD, K) if all of:
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - [`own_mem`](#own_mem)(CD, N, K);
  - [`arg`](js-named-calls.rofl.md#arg)(C, something, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
  - [`member_fn`](js-prototypes.rofl.md#member_fn)(F).

<a id="made_run"></a>`made_run`(M, I, C) if [`passes_own`](#passes_own)(C, CD, K) and [`filled_by`](#filled_by)(CD, K, M, I).

<a id="own_key_fn"></a>`own_key_fn`(M, I, run(C)) if [`made_run`](#made_run)(M, I, C).

`does`(V, run_on(Z, C)) if [`made_run`](#made_run)(M, I, C) and [`handed_new`](#handed_new)(Z, M, I, V).

<a id="handed_new"></a>`handed_new`(made(E), M, I, V) if all of:
  - [`new_at`](js-named-calls.rofl.md#new_at)(E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(E, I, V).

`fed`(O, M, I, T) if [`into`](#into)(Z, M, I, T) and [`made_there`](#made_there)(Z, O).

<a id="made_there"></a>`made_there`(made(E), O) if [`obj_new`](#obj_new)(E, O).

> an argument of `new` inside a function that is that function's own parameter

<a id="hand"></a>`hand`(E, I, Y) if [`new_at`](js-named-calls.rofl.md#new_at)(E) and [`arg`](js-named-calls.rofl.md#arg)(E, I, Y).

`hand`(E, I, X) if [`hand`](#hand)(E, I, Y) and [`takes`](js-named-calls.rofl.md#takes)(Y, X).

<a id="outer_arg"></a>`outer_arg`(E, I, F, N) if [`hand`](#hand)(E, I, X) and [`param`](js-named-calls.rofl.md#param)(X, F, N).

<a id="outer"></a>`outer`(E, I) if [`outer_arg`](#outer_arg)(E, I, something, something).

> AN OBJECT WRITTEN AS A LITERAL, OR A MODULE

<a id="holds"></a>`holds`(O, J) if [`in_literal`](#in_literal)(T, O) and [`does`](js-named-calls.rofl.md#does)(T, J).

<a id="in_literal"></a>`in_literal`(T, O) if all of:
  - [`this_of`](js-text.rofl.md#this_of)(T, M);
  - [`has`](js-text.rofl.md#has)(O, something, M);
  - unless [`describes`](js-named-calls.rofl.md#describes)(M, something).

`holds`(O, N) either:

1. if all of:
   - [`does`](js-named-calls.rofl.md#does)(O, at(KK, TT));
   - [`thing`](js-named-calls.rofl.md#thing)(O);
   - N is at(KK, TT);
2. if all of:
   - [`does`](js-named-calls.rofl.md#does)(O, put(KK, TT));
   - [`thing`](js-named-calls.rofl.md#thing)(O);
   - N is put(KK, TT).

<a id="asked"></a>`asked`(O, K, J) if [`holds`](#holds)(O, at(K, J)).

`written`(O, K, V) if [`holds`](#holds)(O, put(K, V)).

`thing`(O) either:

1. if [`has`](js-text.rofl.md#has)(O, something, something);
2. if [`modm`](js-text.rofl.md#modm)(O, something, something);
3. if [`spread`](js-text.rofl.md#spread)(O, something);
4. if [`elem`](js-text.rofl.md#elem)(O, something);
5. if [`literal_obj`](js-text.rofl.md#literal_obj)(O).

`lands`(V, J), in the walk either:

1. if [`asked`](#asked)(O, `each`, J) and [`elem`](js-text.rofl.md#elem)(O, V);
2. if [`asked`](#asked)(O, nth(K), J) and [`elem_at`](js-dataflow.rofl.md#elem_at)(O, K, V) in the walk;
3. if [`asked`](#asked)(O, K, J) and [`has`](js-text.rofl.md#has)(O, K, V);
4. if [`asked`](#asked)(O, K, J) and [`modm`](js-text.rofl.md#modm)(O, K, V);
5. if [`asked`](#asked)(O, K, J) and [`written`](js-text.rofl.md#written)(O, K, V).

`does`(X, at(K, J)) if [`holds`](#holds)(O, at(K, J)) and [`spread`](js-text.rofl.md#spread)(O, X).

> AN OBJECT A FUNCTION WRITES FOR EACH CALL (`function opts(p) { return { port: p } }`, `const o = {}; o.port = p; return o`):
> it holds under the key what that call hands, not what any call does

<a id="ret_lit"></a>`ret_lit`(F, E) if [`ret`](js-text.rofl.md#ret)(F, E).

`ret_lit`(F, X) if [`ret_lit`](#ret_lit)(F, E) and [`takes`](js-named-calls.rofl.md#takes)(E, X).

<a id="keeps_param"></a>`keeps_param`(O, K, F, I) either:

1. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`has`](js-text.rofl.md#has)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk;
2. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(O);
   - [`filled_with`](#filled_with)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk.

<a id="made_with"></a>`made_with`(F, I, K) either:

1. if [`keeps_param`](#keeps_param)(something, K, F, I);
2. if all of:
   - [`src`](#src)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`made_with`](#made_with)(G, L, K);
   - [`arg`](js-named-calls.rofl.md#arg)(E, L, X);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="filled_with"></a>`filled_with`(O, K, V) if [`puts`](js-named-calls.rofl.md#puts)(X, K, V) and [`comes_to`](#comes_to)(X, O).

<a id="comes_to"></a>`comes_to`(X, O) either:

1. if [`puts`](js-named-calls.rofl.md#puts)(X, something, something) and [`takes`](js-named-calls.rofl.md#takes)(X, O);
2. if [`comes_to`](#comes_to)(X, Y) and [`takes`](js-named-calls.rofl.md#takes)(Y, O).

<a id="by_call"></a>`by_call`(C, I, K) if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`made_with`](#made_with)(F, I, K).

<a id="from_out"></a>`from_out`(C, T) if all of:
  - [`by_call`](#by_call)(C, something, something);
  - [`result`](js-named-calls.rofl.md#result)(C, T);
  - [`not_back`](#not_back)(T);
  - [`full`](js-named-calls.rofl.md#full)(T).

`from_out`(C, U) if [`from_out`](#from_out)(C, T) and [`j_lit`](#j_lit)(T, U).

`lands`(X, T), in the walk either:

1. if all of:
   - [`by_call`](#by_call)(C, I, K);
   - [`result`](js-named-calls.rofl.md#result)(C, at(K, T));
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, X);
2. if all of:
   - [`from_out`](#from_out)(C, U);
   - [`by_call`](#by_call)(C, I, K);
   - [`j_at`](#j_at)(U, K, T);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

> where C is itself what its function gives back, a parameter of that function is said by `made_with` at the outer call

<a id="from_up"></a>`from_up`(C, N) either:

1. if all of:
   - [`by_call`](#by_call)(C, something, something);
   - [`result`](js-named-calls.rofl.md#result)(C, rt(F));
   - [`full`](js-named-calls.rofl.md#full)(rt(F));
   - N is rt(F);
2. if all of:
   - [`by_call`](#by_call)(C, something, something);
   - [`inner`](#inner)(C, something, rt(F));
   - [`full`](js-named-calls.rofl.md#full)(rt(F));
   - N is rt(F);
3. if [`from_up`](#from_up)(C, T) and [`j_lit`](#j_lit)(T, N).

`lands`(X, J), in the walk if all of:
  - [`from_up`](#from_up)(C, U);
  - [`by_call`](#by_call)(C, I, K);
  - [`j_at`](#j_at)(U, K, J);
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X);
  - unless [`a_param`](#a_param)(X).

> so at the literal itself only what is asked of it in place is asked of every call

<a id="per_call"></a>`per_call`(O, K) if [`keeps_param`](#keeps_param)(O, K, something, something) and [`literal_obj`](js-text.rofl.md#literal_obj)(O).

<a id="in_place"></a>`in_place`(O, T) if all of:
  - [`per_call`](#per_call)(O, something);
  - [`does`](js-named-calls.rofl.md#does)(O, T);
  - [`not_back`](#not_back)(T);
  - [`full`](js-named-calls.rofl.md#full)(T).

`in_place`(O, U) if [`in_place`](#in_place)(O, T) and [`j_lit`](#j_lit)(T, U).

<a id="not_back"></a>`not_back`(N) either:

1. if [`tok`](#tok)(as(F, I)) and N is as(F, I);
2. if [`tok`](#tok)(fd(P)) and N is fd(P);
3. if [`tok`](#tok)(cp(F, I)) and N is cp(F, I).

`does`(O, at(K, J)) if [`per_call`](#per_call)(O, K), [`in_place`](#in_place)(O, T), and [`j_at`](#j_at)(T, K, J).

`runs_plain`(C, F) if all of:
  - [`does`](js-named-calls.rofl.md#does)(F, run(C));
  - [`is_fn`](js-text.rofl.md#is_fn)(F);
  - unless [`getter`](js-named-calls.rofl.md#getter)(F).

`runs`(C, F), in the walk if [`runs_plain`](js-text.rofl.md#runs_plain)(C, F).

`runs_plain`(C, F) if [`settled`](js-text.rofl.md#settled)(C, F), unless [`plain`](#plain)(C).

<a id="plain"></a>`plain`(C) if [`callee`](js-named-calls.rofl.md#callee)(C, something), unless [`sup`](js-text.rofl.md#sup)(C).

> `new Uri(..)` of a class with no constructor of its own runs the nearest one above it

<a id="no_ctor"></a>`no_ctor`(CD) if [`cls`](js-prototypes.rofl.md#cls)(CD), unless [`has_ctor`](#has_ctor)(CD).

<a id="has_ctor"></a>`has_ctor`(CD) if [`ctor`](js-prototypes.rofl.md#ctor)(CD, something).

<a id="builds"></a>`builds`(CD, M) either:

1. if [`ctor`](js-prototypes.rofl.md#ctor)(CD, M);
2. if all of:
   - [`no_ctor`](#no_ctor)(CD);
   - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
   - [`builds`](#builds)(S, M).

`runs_plain`(E, M) if all of:
  - [`new`](js-named-calls.rofl.md#new)(E, CD);
  - [`no_ctor`](#no_ctor)(CD);
  - [`builds`](#builds)(CD, M).

> A FUNCTION IS ASKED ONCE. All that is asked of its result is one job, `rt(F)`; of its parameter I, `as(F, I)`.
> The job travels as one and is opened only where a value is born, and there only the keys the value
> has are taken: so the askers of a function are not multiplied by the places on the way.

`tok`(N) either:

1. if [`jobs`](js-named-calls.rofl.md#jobs)(rt(F), something) and N is rt(F);
2. if [`socket`](#socket)(F, I, something) and N is as(F, I), unless [`kept_fn`](#kept_fn)(F).

`jobs`(as(F, I), J) if all of:
  - [`socket`](#socket)(F, I, J);
  - [`free`](js-named-calls.rofl.md#free)(J);
  - unless [`kept_fn`](#kept_fn)(F).

> a job that belongs to one object, `own(O, T)`, and a run travel by themselves: they are few

`does`(X, N) either:

1. if all of:
   - [`socket`](#socket)(F, I, run(C));
   - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
   - N is run(C);
   - unless [`kept_fn`](#kept_fn)(F);
2. if all of:
   - [`socket`](#socket)(F, I, run_on(O, C));
   - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
   - N is run_on(O, C);
   - unless [`kept_fn`](#kept_fn)(F).

`out`(F, N) either:

1. if all of:
   - [`result`](js-named-calls.rofl.md#result)(X, run(C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
2. if all of:
   - [`inner`](#inner)(X, something, run(C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
3. if [`loose`](#loose)(F, run(C)) and N is run(C);
4. if all of:
   - [`result`](js-named-calls.rofl.md#result)(X, run_on(O, C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
5. if all of:
   - [`inner`](#inner)(X, something, run_on(O, C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
6. if [`loose`](#loose)(F, run_on(O, C)) and N is run_on(O, C).

`inner`(E, N, X) either:

1. if [`tail`](#tail)(F, E), [`out`](#out)(F, run(C)), N is `none`, and X is run(C);
2. if [`tail`](#tail)(F, E), [`out`](#out)(F, run_on(O, C)), N is `none`, and X is run_on(O, C).

`does`(X, own(O, T)) if all of:
  - [`socket`](#socket)(F, I, own(O, T));
  - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
  - unless [`kept_fn`](#kept_fn)(F).

`out`(F, N) either:

1. if all of:
   - [`result`](js-named-calls.rofl.md#result)(C, own(O, T));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T);
2. if all of:
   - [`inner`](#inner)(C, something, own(O, T));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T).

`free`(T) if [`tok`](#tok)(T).

`free`(at(K, T)) if [`does`](js-named-calls.rofl.md#does)(something, at(K, T)).

`free`(at(K, T)) if [`socket`](#socket)(something, something, at(K, T)).

`free`(back(T)) if [`socket`](#socket)(something, something, back(T)).

`free`(back(T)) if [`does`](js-named-calls.rofl.md#does)(something, back(T)).

`free`(put(K, V)) if [`does`](js-named-calls.rofl.md#does)(something, put(K, V)).

`free`(hrun(M, I)) if [`does`](js-named-calls.rofl.md#does)(something, hrun(M, I)).

`free`(wait(A)) if [`does`](js-named-calls.rofl.md#does)(something, wait(A)).

> opened at X: the jobs inside, one within another

`open`(E, T) if all of:
  - [`does`](js-named-calls.rofl.md#does)(E, T);
  - [`full`](js-named-calls.rofl.md#full)(T);
  - [`born`](js-named-calls.rofl.md#born)(E);
  - unless [`is_fn`](js-text.rofl.md#is_fn)(E).

`open`(E, U) if all of:
  - [`open`](js-named-calls.rofl.md#open)(E, T);
  - [`j_full`](#j_full)(T, U);
  - unless [`is_fn`](js-text.rofl.md#is_fn)(E).

`open`(E, U) if all of:
  - [`open`](js-named-calls.rofl.md#open)(E, T);
  - [`j_fn`](#j_fn)(T, U);
  - [`is_fn`](js-text.rofl.md#is_fn)(E).

> through a door: what was made by `new` by its class, a literal and a list only where the test says "not of the class"

`open`(E, T) either:

1. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, D);
   - [`door`](#door)(D, T, U);
   - [`new`](js-named-calls.rofl.md#new)(E, CD);
   - [`let_in`](#let_in)(CD, U);
2. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, D);
   - [`door`](#door)(D, T, U);
   - [`new`](js-named-calls.rofl.md#new)(E, CD);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`kept_out`](#kept_out)(CD, U);
3. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, D);
   - [`door`](#door)(D, T, U);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless [`no_list`](#no_list)(U);
4. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, D);
   - [`door`](#door)(D, T, U);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless [`array`](#array)(E);
5. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, D);
   - [`door`](#door)(D, T, U);
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, `list`) in the walk;
   - [`array`](#array)(E).

> a job that holds nothing to do with a thing is not opened

`full`(T) either:

1. if [`j_at`](#j_at)(T, something, something);
2. if [`j_put`](#j_put)(T, something, something);
3. if [`j_back`](#j_back)(T, something);
4. if [`j_hrun`](#j_hrun)(T, something, something);
5. if [`j_tok`](#j_tok)(T, U) and [`full`](js-named-calls.rofl.md#full)(U).

<a id="j_full"></a>`j_full`(T, U) if all of:
  - [`j_tok`](#j_tok)(T, U);
  - [`full`](js-named-calls.rofl.md#full)(U);
  - unless [`door`](#door)(T, something, something).

<a id="j_lit"></a>`j_lit`(T, U) either:

1. if [`j_full`](#j_full)(T, U);
2. if all of:
   - [`door`](#door)(T, U, X);
   - [`full`](js-named-calls.rofl.md#full)(U);
   - unless [`of_a_kind`](#of_a_kind)(X).

<a id="j_fn"></a>`j_fn`(T, U) if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U).

> a function is only run or given back from: few jobs hold that

`open`(E, T) if all of:
  - [`does`](js-named-calls.rofl.md#does)(E, T);
  - [`fn_tok`](#fn_tok)(T);
  - [`is_fn`](js-text.rofl.md#is_fn)(E).

<a id="fn_tok"></a>`fn_tok`(T) either:

1. if [`j_back`](#j_back)(T, something);
2. if [`j_hrun`](#j_hrun)(T, something, something);
3. if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U).

`does`(E, N) either:

1. if [`open`](js-named-calls.rofl.md#open)(E, T), [`j_run`](#j_run)(T, C), and N is run(C);
2. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, T);
   - [`j_run_on`](#j_run_on)(T, O, C);
   - N is run_on(O, C);
3. if [`open`](js-named-calls.rofl.md#open)(E, T), [`j_back`](#j_back)(T, J), and N is back(J);
4. if [`open`](js-named-calls.rofl.md#open)(E, T), [`j_hrun`](#j_hrun)(T, M, I), and N is hrun(M, I);
5. if [`open`](js-named-calls.rofl.md#open)(E, T), [`j_put`](#j_put)(T, K, V), and N is put(K, V);
6. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, T);
   - [`has_k`](#has_k)(E, K);
   - [`j_at`](#j_at)(T, K, J);
   - N is at(K, J);
   - unless [`per_call`](#per_call)(E, K).

> `{ ...meta, k: v }`: meta is given the job as it came, not every job inside it, or each such function would hold a copy of all

`does`(X, T) if all of:
  - [`does`](js-named-calls.rofl.md#does)(E, T);
  - [`full`](js-named-calls.rofl.md#full)(T);
  - [`spread`](js-text.rofl.md#spread)(E, X).

<a id="has_k"></a>`has_k`(E, K) if [`has`/`modm`](js-text.rofl.md#has)(E, K, something).

`has_k`(E, `each`) if [`elem`](js-text.rofl.md#elem)(E, something).

`has_k`(E, nth(K)) if [`elem_at`](js-dataflow.rofl.md#elem_at)(E, K, something) in the walk.

`has_k`(E, K) if [`does`](js-named-calls.rofl.md#does)(E, put(K, something)).

`has_k`(E, K) if [`new`](js-named-calls.rofl.md#new)(E, CD) and [`class_k`](#class_k)(CD, K).

`has_k`(E, K) if [`cls`](js-prototypes.rofl.md#cls)(E) and [`class_k`](#class_k)(E, K).

<a id="class_k"></a>`class_k`(CD, K) either:

1. if [`above`](#above)(CD, X) and [`field`](js-prototypes.rofl.md#field)(X, K, something);
2. if [`above`](#above)(CD, X) and [`place`](js-types.rofl.md#place)(X, K) in the walk;
3. if [`put_on`](#put_on)(O, K, something) and [`class_of`](#class_of)(O, CD).

<a id="below_k"></a>`below_k`(CD, K) if [`above`](#above)(B, CD) and [`class_k`](#class_k)(B, K).

<a id="obj_k"></a>`obj_k`(O, K) either:

1. if [`class_of`](#class_of)(O, CD) and [`class_k`](#class_k)(CD, K);
2. if [`below_k`](#below_k)(CD, K) and O is any(CD).

<a id="open_o"></a>`open_o`(O, T) if [`inst`](#inst)(O, T) and [`full`](js-named-calls.rofl.md#full)(T).

`open_o`(O, U) if [`open_o`](#open_o)(O, T) and [`j_full`](#j_full)(T, U).

`open_o`(O, T) if all of:
  - [`open_o`](#open_o)(O, D);
  - [`door`](#door)(D, T, U);
  - [`class_of`](#class_of)(O, CD);
  - [`let_in`](#let_in)(CD, U).

`open_o`(any(CD), T) if all of:
  - [`open_o`](#open_o)(any(CD), D);
  - [`door`](#door)(D, T, U);
  - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, X) in the walk;
  - [`above_said`](#above_said)(X, CD).

`open_o`(O, T) if all of:
  - [`open_o`](#open_o)(O, D);
  - [`door`](#door)(D, T, U);
  - [`class_of`](#class_of)(O, CD);
  - unless [`of_a_kind`](#of_a_kind)(U);
  - unless [`kept_out`](#kept_out)(CD, U).

`inst`(O, N) either:

1. if [`open_o`](#open_o)(O, T), [`obj_k`](#obj_k)(O, K), [`j_at`](#j_at)(T, K, J), and N is at(K, J);
2. if [`open_o`](#open_o)(O, T), [`j_put`](#j_put)(T, K, V), and N is put(K, V).

<a id="open_h"></a>`open_h`(O, T) if all of:
  - [`does`](js-named-calls.rofl.md#does)(O, T);
  - [`tok`](#tok)(T);
  - [`modm`](js-text.rofl.md#modm)(O, something, something).

`open_h`(O, T) if all of:
  - [`in_literal`](#in_literal)(X, O);
  - [`does`](js-named-calls.rofl.md#does)(X, T);
  - [`tok`](#tok)(T).

`open_h`(O, U) if [`open_h`](#open_h)(O, T) and [`j_tok`](#j_tok)(T, U).

`holds`(O, at(K, J)) if [`open_h`](#open_h)(O, T), [`has_k`](#has_k)(O, K), and [`j_at`](#j_at)(T, K, J).

`does`(Y, T) if all of:
  - [`in_literal`](#in_literal)(X, O);
  - [`does`](js-named-calls.rofl.md#does)(X, T);
  - [`tok`](#tok)(T);
  - [`spread`](js-text.rofl.md#spread)(O, Y).

`holds`(O, put(K, V)) if [`open_h`](#open_h)(O, T) and [`j_put`](#j_put)(T, K, V).

`passes`(F, I, T), in the walk if [`socket`](#socket)(F, I, T), [`tok`](#tok)(T), and [`kept_fn`](#kept_fn)(F).

<a id="in_job"></a>`in_job`(T, U) if [`looked`](#looked)(T), [`jobs`](js-named-calls.rofl.md#jobs)(T, U), and [`tok`](#tok)(U).

`in_job`(T, V) if [`in_job`](#in_job)(T, U) and [`j_tok`](#j_tok)(U, V).

`jobs`(T, N) either:

1. if [`in_job`](#in_job)(T, U), [`j_run`](#j_run)(U, C), and N is run(C);
2. if [`in_job`](#in_job)(T, U), [`j_run_on`](#j_run_on)(U, O, C), and N is run_on(O, C);
3. if [`in_job`](#in_job)(T, U), [`j_back`](#j_back)(U, J), and N is back(J);
4. if [`in_job`](#in_job)(T, U), [`j_hrun`](#j_hrun)(U, M, I), and N is hrun(M, I).

<a id="looked"></a>`looked`(T) either:

1. if [`met`](#met)(something, T);
2. if [`brought`](#brought)(something, something, something, T).

> a job inside a job, by its kind and key

<a id="j_at"></a>`j_at`(T, K, J) if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, at(K, J)).

<a id="j_run"></a>`j_run`(T, C) if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, run(C)).

<a id="j_run_on"></a>`j_run_on`(T, O, C) if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, run_on(O, C)).

<a id="j_back"></a>`j_back`(T, J) if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, back(J)).

<a id="j_hrun"></a>`j_hrun`(T, M, I) if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, hrun(M, I)).

<a id="j_put"></a>`j_put`(T, K, V) if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, put(K, V)).

<a id="j_tok"></a>`j_tok`(T, U) if [`jobs`](js-named-calls.rofl.md#jobs)(T, U), [`tok`](#tok)(U), and [`tok`](#tok)(T).

> THE OTHER HALF OF A CLOSURE: what it hands on. `map(fn) { return derived(() => fn(this.get())) }`: the function that `fn`
> is was handed at a call X of `map`, so the argument beside it is worked out for the same X: `this` is what X is made on,
> a parameter of `map` is X's argument. `cp(F, I)`: all that is asked of the parameter I of F.

<a id="inner_call"></a>`inner_call`(C, M, J) if [`callee`](js-named-calls.rofl.md#callee)(C, N) and [`is_param`](js-dataflow.rofl.md#is_param)(N, M, J) in the walk.

<a id="hung"></a>`hung`(C, I, E) if [`inner_call`](#inner_call)(C, something, something) and [`arg`](js-named-calls.rofl.md#arg)(C, I, E).

`hung`(C, I, X) if [`hung`](#hung)(C, I, E) and [`takes`](js-named-calls.rofl.md#takes)(E, X).

<a id="hangs_on"></a>`hangs_on`(C, I, M, L, Y, E) either:

1. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`param`](js-named-calls.rofl.md#param)(E, M, L);
   - Y is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, L) in the walk;
   - Y is `run`;
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is call(K);
4. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`mem`](js-named-calls.rofl.md#mem)(E, X, K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(K);
5. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`elof`](js-text.rofl.md#elof)(E, X);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(`each`).

<a id="hangs_this"></a>`hangs_this`(C, I, M, X) either:

1. if all of:
   - [`hung`](#hung)(C, I, T);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, T, K);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is call(K);
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`mem`](js-named-calls.rofl.md#mem)(E, T, K);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is read(K).

> `each(f) { for (const [, e] of this.map) f(e.value) }`: what lies in the map of the very object `each` is called on

`hangs_this`(C, I, M, read(K)) if all of:
  - [`hung`](#hung)(C, I, E);
  - [`inner_call`](#inner_call)(C, M, something);
  - [`in_member`](#in_member)(M, CD);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk.

<a id="in_member"></a>`in_member`(M, CD) if [`field`](js-prototypes.rofl.md#field)(CD, something, M) and [`member_fn`](js-prototypes.rofl.md#member_fn)(M).

<a id="framed_arg"></a>`framed_arg`(C, I) either:

1. if [`hangs_on`](#hangs_on)(C, I, something, something, something, something);
2. if [`hangs_this`](#hangs_this)(C, I, something, something).

> `cloneAndChange(o, fn) { return _clone(o, fn) }`: the function goes on to the one that runs it, and the value goes beside it.
> `on_to(Y, C, M, G, J)`: call Y in M hands M's own parameter J to G, where C runs it

<a id="cb_of"></a>`cb_of`(C, M, J) either:

1. if [`inner_call`](#inner_call)(C, M, J);
2. if [`on_to`](#on_to)(something, C, M, something, J).

<a id="on_to"></a>`on_to`(Y, C, M, G, J) if all of:
  - [`cb_of`](#cb_of)(C, G, L);
  - a call Y [resolves to](js-callgraph.rofl.md#resolves) G;
  - [`arg`](js-named-calls.rofl.md#arg)(Y, L, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, J) in the walk.

<a id="beside"></a>`beside`(C, I, M, L, W) either:

1. if [`hangs_on`](#hangs_on)(C, I, M, L, W, something);
2. if [`with_it`](#with_it)(something, C, I, M, something, something, W, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk.

<a id="with_it"></a>`with_it`(Y, C, I, M, G, L, W, X) if all of:
  - [`on_to`](#on_to)(Y, C, M, G, something);
  - [`beside`](#beside)(C, I, G, L, W);
  - [`arg`](js-named-calls.rofl.md#arg)(Y, L, X).

> G calls itself for each element of the same value: what fn does to the value it does to all inside it

<a id="again"></a>`again`(Y, C, I, G, L) if [`with_it`](#with_it)(Y, C, I, G, G, L, `it`, X) and [`part_of`](#part_of)(X, G, L).

<a id="deep"></a>`deep`(C, I, G, L) if [`again`](#again)(something, C, I, G, L).

`deep`(C, I, M, N) if all of:
  - [`on_to`](#on_to)(Y, C, M, G, something);
  - [`deep`](#deep)(C, I, G, L);
  - [`arg`](js-named-calls.rofl.md#arg)(Y, L, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, N) in the walk.

<a id="goes_beside"></a>`goes_beside`(Y, C, I) either:

1. if [`with_it`](#with_it)(Y, C, I, M, something, something, something, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, something) in the walk;
2. if [`again`](#again)(Y, C, I, something, something).

> a value of M's own handed beside the function belongs to no call of M: there the argument stays with the function

<a id="astray"></a>`astray`(C, I, M) either:

1. if all of:
   - [`on_to`](#on_to)(Y, C, M, something, something);
   - [`framed_arg`](#framed_arg)(C, I);
   - unless [`goes_beside`](#goes_beside)(Y, C, I);
2. if [`on_to`](#on_to)(something, C, M, G, something) and [`astray`](#astray)(C, I, G).

<a id="covers"></a>`covers`(C, I, M) either:

1. if [`beside`](#beside)(C, I, M, something, something), unless [`astray`](#astray)(C, I, M);
2. if [`hangs_this`](#hangs_this)(C, I, M, something), unless [`astray`](#astray)(C, I, M).

<a id="handed_at"></a>`handed_at`(F, X) if [`arg`](js-named-calls.rofl.md#arg)(X, something, F) and [`is_fn`](js-text.rofl.md#is_fn)(F).

<a id="one_site"></a>`one_site`(F) if [`handed_at`](#handed_at)(F, something).

<a id="runs_any"></a>`runs_any`(X, G) if [`runs`](js-callgraph.rofl.md#runs)(X, G) in the walk.

<a id="for_call"></a>`for_call`(C, I, F, X, M) if all of:
  - [`covers`](#covers)(C, I, M);
  - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
  - [`handed_at`](#handed_at)(F, X);
  - [`runs_any`](#runs_any)(X, M).

`handed_by`(F, I, Y) either:

1. if all of:
   - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - unless [`framed_arg`](#framed_arg)(C, I);
2. if all of:
   - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - unless [`one_site`](#one_site)(F);
3. if all of:
   - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - [`handed_at`](#handed_at)(F, X);
   - [`runs_any`](#runs_any)(X, G);
   - unless [`covers`](#covers)(C, I, G).

`onward`(Y, W, E) either:

1. if all of:
   - [`for_call`](#for_call)(C, I, F, X, M);
   - [`beside`](#beside)(C, I, M, L, W);
   - [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), something);
   - [`arg`](js-named-calls.rofl.md#arg)(X, L, Y);
   - E is cp(F, I);
   - unless [`of_scope`](#of_scope)(Y);
2. if all of:
   - [`for_call`](#for_call)(C, I, F, X, M);
   - [`hangs_this`](#hangs_this)(C, I, M, W);
   - [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), something);
   - [`callee`](js-named-calls.rofl.md#callee)(X, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, Y, something);
   - E is cp(F, I);
   - unless [`of_scope`](#of_scope)(Y).

`free_this`(CD, W, cp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, X, M);
  - [`hangs_this`](#hangs_this)(C, I, M, W);
  - [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), something);
  - [`callee`](js-named-calls.rofl.md#callee)(X, N);
  - [`mem`](js-named-calls.rofl.md#mem)(N, R, something);
  - [`in_class`](js-prototypes.rofl.md#in_class)(R, CD).

`jobs`(cp(F, I), J) if [`socket`](#socket)(F, I, J) and [`one_site`](#one_site)(F).

`plain_t`(cp(F, I)) if [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), something).

> `dp(F, I)`: the same done to an element, and to each element inside it

`onward`(Y, read(`each`), dp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, X, M);
  - [`deep`](#deep)(C, I, M, L);
  - [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), something);
  - [`arg`](js-named-calls.rofl.md#arg)(X, L, Y);
  - unless [`of_scope`](#of_scope)(Y).

<a id="deep_fn"></a>`deep_fn`(F, I) if [`for_call`](#for_call)(C, I, F, something, M) and [`deep`](#deep)(C, I, M, something).

`jobs`(N, J) either:

1. if all of:
   - [`deep_fn`](#deep_fn)(F, I);
   - [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), J);
   - N is dp(F, I);
2. if all of:
   - [`deep_fn`](#deep_fn)(F, I);
   - [`jobs`](js-named-calls.rofl.md#jobs)(cp(F, I), something);
   - N is dp(F, I);
   - J is at(`each`, dp(F, I)).

`plain_t`(dp(F, I)) if [`jobs`](js-named-calls.rofl.md#jobs)(dp(F, I), something).

> A LIST OR A MAP KEPT IN A FIELD. What lies in it is a place of its own beside the field, `el(K)`: `this.queue.push(v)`
> writes v to `el(queue)` of this object; `this.queue.shift()`, `for (const v of this.queue)` and `this.queue.map(v => ..)`
> read it there. So what one object holds stays with that object, and `this.queue.clear()` is asked of the list alone.
> A list of the language is known by what the field is given (`= []`, `= new Map()`): `add` of a class of the code goes its own way.

<a id="list_use"></a>`list_use`(X, O, K) either:

1. if all of:
   - [`own_mem`](#own_mem)(CD, X, K);
   - [`listed`](#listed)(CD, K);
   - [`mem`](js-named-calls.rofl.md#mem)(X, O, K);
2. if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`list_use`](#list_use)(Y, O, K);
3. if [`cut_from`](#cut_from)(X, O, K).

<a id="cut_from"></a>`cut_from`(C, O, K) if [`list_call`](#list_call)(C, G, O, K) and [`gives_list`](#gives_list)(G).

> what `get`, `shift` or `at` takes out of it may be a map or a list again, with a place of its own (one level: below it, all is one)

`list_use`(C, O, W) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - [`within`](#within)(K, W);
  - unless [`gives_list`](#gives_list)(G).

<a id="within"></a>`within`(K, el(K)) if [`listed`](#listed)(something, K).

`within`(el(K), el(K)) if [`listed`](#listed)(something, K).

> the list handed on whole, `dispose(this.queue)`, `return this.map.values()`: an element taken out of it there lies here

`need`(O, el(K), ea(J)) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - [`listed`](#listed)(something, K);
  - [`asks_el`](#asks_el)(J).

> `ea(J)`: what J asks of each element, one job however many places hold a list

<a id="takes_el"></a>`takes_el`(J) either:

1. if [`j_at`](#j_at)(J, `each`, something);
2. if [`j_tok`](#j_tok)(J, U) and [`takes_el`](#takes_el)(U).

<a id="ea_of"></a>`ea_of`(J) either:

1. if [`need`](js-named-calls.rofl.md#need)(something, something, ea(J));
2. if [`of`](#of)(something, something, ea(J));
3. if [`does`](js-named-calls.rofl.md#does)(something, ea(J));
4. if [`jobs`](js-named-calls.rofl.md#jobs)(something, ea(J)).

`jobs`(N, X) either:

1. if all of:
   - [`ea_of`](#ea_of)(J);
   - [`jobs`](js-named-calls.rofl.md#jobs)(J, at(`each`, T));
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, X);
   - N is ea(J);
2. if all of:
   - [`ea_of`](#ea_of)(J);
   - [`jobs`](js-named-calls.rofl.md#jobs)(J, U);
   - [`takes_el`](#takes_el)(U);
   - N is ea(J);
   - X is ea(U).

`plain_t`(ea(J)) if [`ea_of`](#ea_of)(J).

`tok`(ea(J)) if [`plain_t`](js-walk-values.rofl.md#plain_t)(ea(J)).

<a id="asks_el"></a>`asks_el`(J) either:

1. if [`direct`](#direct)(J) and [`jobs`](js-named-calls.rofl.md#jobs)(J, at(`each`, something));
2. if all of:
   - [`direct`](#direct)(J);
   - [`jobs`](js-named-calls.rofl.md#jobs)(J, U);
   - [`takes_el`](#takes_el)(U).

<a id="direct"></a>`direct`(E) either:

1. if [`busy`](js-walk-values.rofl.md#busy)(N) and E is to(N);
2. if [`result`](js-named-calls.rofl.md#result)(C, something) and E is rs(C);
3. if [`inner`](#inner)(C, something, something) and E is fr(C).

> `let m = this.data; .. m = m.get(k); .. m.set(k, v)`: m is the map itself, or a map within it, and `set` is the map's own,
> not the `set` of whatever object of the code lies in it

<a id="own_list"></a>`own_list`(X) if all of:
  - [`own_mem`](#own_mem)(CD, X, K);
  - [`listed`](#listed)(CD, K);
  - unless [`else_kept`](#else_kept)(CD, K).

<a id="else_kept"></a>`else_kept`(CD, K) either:

1. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, something, something) in the walk;
   - [`above_said`](#above_said)(B, X);
   - [`above_said`](#above_said)(B, CD);
2. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
   - [`above_said`](#above_said)(B, X);
   - [`above_said`](#above_said)(B, CD);
   - unless [`host_list`](#host_list)(V);
   - unless [`dictionary`](#dictionary)(V).

`own_list`(X) if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`own_list`](#own_list)(Y).

<a id="on_list"></a>`on_list`(C) if all of:
  - [`own_list`](#own_list)(X);
  - [`mem`](js-named-calls.rofl.md#mem)(N, X, G);
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - [`list_word`](#list_word)(G).

In the main:

<a id="list_word"></a>`list_word`(G) either:

1. if [`adds`](js-text.rofl.md#adds)(G, something);
2. if [`gives_el`](js-text.rofl.md#gives_el)(G).

`list_word` includes "has", "delete", "clear", "forEach", "keys", "entries".

In the walk:

<a id="listed"></a>`listed`(CD, K) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
  - [`host_list`](#host_list)(V);
  - [`above_said`](#above_said)(B, X);
  - [`above_said`](#above_said)(B, CD).

<a id="host_list"></a>`host_list`(V) either:

1. if [`array`](#array)(V);
2. if V [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
3. if [`takes`](js-named-calls.rofl.md#takes)(V, X) and [`host_list`](#host_list)(X).

`listed`(CD, K) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
  - [`dictionary`](#dictionary)(V);
  - [`above_said`](#above_said)(B, X);
  - [`above_said`](#above_said)(B, CD).

<a id="dictionary"></a>`dictionary`(V) either:

1. if [`literal_obj`](js-text.rofl.md#literal_obj)(V), unless [`has_own`](#has_own)(V);
2. if [`empty_object`](#empty_object)(V).

<a id="has_own"></a>`has_own`(V) if [`has`](js-text.rofl.md#has)(V, something, something).

<a id="list_call"></a>`list_call`(C, G, O, K) if all of:
  - [`list_use`](#list_use)(X, O, K);
  - [`mem`](js-named-calls.rofl.md#mem)(N, X, G);
  - [`callee`](js-named-calls.rofl.md#callee)(C, N).

<a id="gives_out"></a>`gives_out`(C, O, K) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](#gives_list)(G).

> `this.map.values()` is the list again, and stands where the field stands

<a id="el_mem"></a>`el_mem`(C, O, K) if [`cut_from`](#cut_from)(C, O, K).

`puts`(O, N, V) either:

1. if all of:
   - [`list_call`](#list_call)(C, P, O, K);
   - [`adds`](js-text.rofl.md#adds)(P, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at an index I;
   - N is el(K);
2. if all of:
   - [`assign`](#assign)(Y, L, V);
   - Y [is plain](js-dataflow.rofl.md#plain_assign);
   - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
   - [`object_of`](js-structure.rofl.md#object_of)(L, X);
   - [`list_use`](#list_use)(X, O, K);
   - N is el(K).

> a computed key that is a symbol (`o[kReady] = v`) names one member, as a written name does

`open_key`(L), in the walk if [`computed_key`](js-dataflow.rofl.md#computed_key)(L, Q), unless [`symbol_key`](js-dataflow.rofl.md#symbol_key)(Q, something).

`el_mem`(C, O, N) either:

1. if [`gives_out`](#gives_out)(C, O, K) and N is el(K);
2. if [`list_use`](#list_use)(X, O, K), [`loop_use`](js-text.rofl.md#loop_use)(C, X), and N is el(K);
3. if [`list_use`](#list_use)(X, O, K), [`elof`](js-text.rofl.md#elof)(C, X), and N is el(K).

> `for (const [k, v] of this.map)`: v

`el_mem`(U, O, N) either:

1. if all of:
   - [`list_call`](#list_call)(something, "set", something, K);
   - [`list_use`](#list_use)(X, O, K);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, X);
   - D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
   - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, U);
   - N is el(K);
2. if all of:
   - [`list_call`](#list_call)(C, G, O, K);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`listed_cb`](js-text.rofl.md#listed_cb)(G, 0, something);
   - [`param`](js-named-calls.rofl.md#param)(U, F, 0);
   - N is el(K).

> A LIST, A MAP OR A DICTIONARY WRITTEN IN A FUNCTION (`const r = []; r.push(x); return r`, `d[key] = v`): what is put in it
> where it is in sight lies in it under `each`, and whoever takes an element out, there or far from there, asks it so.

<a id="bag"></a>`bag`(B) if [`host_list`](#host_list)(B), unless [`passed_on`](#passed_on)(B).

<a id="passed_on"></a>`passed_on`(X) if [`takes`](js-named-calls.rofl.md#takes)(X, something).

`bag`(B) if [`empty_object`](#empty_object)(B).

<a id="in_bag"></a>`in_bag`(X, B) either:

1. if [`takes`](js-named-calls.rofl.md#takes)(X, B) and [`bag`](#bag)(B);
2. if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`in_bag`](#in_bag)(Y, B);
3. if [`takes`](js-named-calls.rofl.md#takes)(X, B) and [`literal_obj`](js-text.rofl.md#literal_obj)(B).

`puts`(X, `each`, V) if all of:
  - [`in_bag`](#in_bag)(X, something);
  - [`put_in`](#put_in)(X, V);
  - unless [`part_out`](#part_out)(X, V).

<a id="put_in"></a>`put_in`(X, V) if all of:
  - [`mem`](js-named-calls.rofl.md#mem)(N, X, P);
  - [`adds`](js-text.rofl.md#adds)(P, I);
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at an index I.

> (`handlers[name] = handler` of a function's own two parameters is said by key at each call, store_pkey, and not of any key)

`put_in`(X, V) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - unless [`entry_write`](js-dataflow.rofl.md#entry_write)(L, something);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(Y).

> A COPY IS ASKED AS THE ORIGINAL. `clone(o)` that fills a new object with parts of `o` (`r[k] = o[k]`, `r[k] = clone(o[k])`,
> `for (const e of o) r.push(clone(e))`) gives back what `o` holds at the key it is asked at: of the call's own argument,
> not of every object ever cloned, and not of every key of it.

<a id="part_of"></a>`part_of`(U, F, I) either:

1. if [`elof`](js-text.rofl.md#elof)(U, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
2. if [`far_el`](#far_el)(U, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
3. if [`takes`](js-named-calls.rofl.md#takes)(U, X) and [`part_of`](#part_of)(X, F, I).

<a id="copied_again"></a>`copied_again`(C, X, F, I) if all of:
  - [`part_of`](#part_of)(X, F, I);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - C [resolves to](js-callgraph.rofl.md#resolves) F.

<a id="copy_of"></a>`copy_of`(V, F, I) either:

1. if [`part_of`](#part_of)(V, F, I);
2. if [`copied_again`](#copied_again)(V, something, F, I);
3. if [`takes`](js-named-calls.rofl.md#takes)(V, X) and [`copy_of`](#copy_of)(X, F, I).

`copies`(F, I) either:

1. if all of:
   - [`ret`](js-text.rofl.md#ret)(F, E);
   - [`in_bag`](#in_bag)(E, B);
   - [`in_bag`](#in_bag)(X, B);
   - [`put_in`](#put_in)(X, V);
   - [`copy_of`](#copy_of)(V, F, I);
2. if all of:
   - [`ret`](js-text.rofl.md#ret)(F, E);
   - [`in_bag`](#in_bag)(E, B);
   - [`in_bag`](#in_bag)(X, B);
   - [`object_of`](js-structure.rofl.md#object_of)(L, X);
   - [`entry_write`](js-dataflow.rofl.md#entry_write)(L, Y);
   - [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

`gives_back`(F, I) if [`copies`](js-named-calls.rofl.md#copies)(F, I).

<a id="part_out"></a>`part_out`(X, V) if all of:
  - [`copies`](js-named-calls.rofl.md#copies)(F, I);
  - [`part_of`](#part_of)(V, F, I);
  - [`put_in`](#put_in)(X, V).

`put_back`(C, X) if [`copied_again`](#copied_again)(C, X, something, something).

<a id="empty_object"></a>`empty_object`(C) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "create".

`thing`(B) if [`bag`](#bag)(B).

`born`(B) if [`bag`](#bag)(B).

`lands`(V, J), in the walk if [`asked`](#asked)(B, nth(something), J) and [`written`](js-text.rofl.md#written)(B, `each`, V).

`does`(E, N) either:

1. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, T);
   - [`bag`](#bag)(E);
   - [`j_at`](#j_at)(T, nth(K), J);
   - N is at(nth(K), J);
2. if all of:
   - [`open`](js-named-calls.rofl.md#open)(E, T);
   - [`bag`](#bag)(E);
   - [`j_at`](#j_at)(T, `each`, J);
   - N is at(`each`, J).

> `xs.pop()`, `for (const x of xs)`, `xs.forEach(x => ..)`, `m.get(k)` take one out; `xs.slice()`, `xs.filter(f)`, `Object.values(d)`
> give a list of the same; what `xs.map(f)` holds is what f gives back

<a id="list_op"></a>`list_op`(C, X, G) if [`member_call`](js-callgraph.rofl.md#member_call)(C, X, G), unless [`list_use`](#list_use)(X, something, something).

<a id="far_el"></a>`far_el`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](#gives_list)(G);
  - unless [`keyless`](#keyless)(C, G).

> `observable.get()`: a map is never read without a key

<a id="keyless"></a>`keyless`(C, "get") if [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "get"), unless an invocation C [passes](js-dataflow.rofl.md#arg_at) some node at 0.

`far_el`(U, X) either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, X), unless [`list_use`](#list_use)(X, something, something);
2. if all of:
   - [`list_op`](#list_op)(C, X, G);
   - [`listed_cb`](js-text.rofl.md#listed_cb)(G, 0, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`param`](js-named-calls.rofl.md#param)(U, F, 0);
3. if all of:
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, X);
   - D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
   - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, U).

> `[...xs]` holds what xs holds

`does`(X, N) either:

1. if all of:
   - [`asked`](#asked)(B, `each`, J);
   - [`spread_elems`](#spread_elems)(B, something, X);
   - N is at(`each`, J);
2. if all of:
   - [`asked`](#asked)(B, nth(something), J);
   - [`spread_elems`](#spread_elems)(B, something, X);
   - N is at(`each`, J).

`asker`(U) if [`far_el`](#far_el)(U, something).

`does`(X, at(`each`, to(U))) if all of:
  - [`far_el`](#far_el)(U, X);
  - [`busy`](js-walk-values.rofl.md#busy)(U);
  - [`used_here`](#used_here)(U).

> (an element is asked for where it is used as an object: `x.hit()`, `x()`, `return x`. Where it is only handed on, `use(x)`,
> it is most often a string, an id, and asking every list of ids for objects made six times the links between searches:
> vscode, 2405 files, for 85 calls of 30 575; what `use` does to it there stays unknown)

<a id="used_here"></a>`used_here`(U) either:

1. if [`mem`](js-named-calls.rofl.md#mem)(something, U, something);
2. if [`callee`](js-named-calls.rofl.md#callee)(something, U);
3. if [`elof`](js-text.rofl.md#elof)(something, U);
4. if [`ret`](js-text.rofl.md#ret)(something, U);
5. if [`loop_use`](js-text.rofl.md#loop_use)(something, U);
6. if [`list_op`](#list_op)(something, U, something).

`same`(C, X) either:

1. if [`list_op`](#list_op)(C, X, G) and [`gives_list`](#gives_list)(G);
2. if C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "values" and C [passes](js-dataflow.rofl.md#arg_at) X at 0.

`lands`(E, T), in the walk if all of:
  - [`list_op`](#list_op)(C, something, "map");
  - [`does`](js-named-calls.rofl.md#does)(C, at(`each`, T) or at(nth(something), T));
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - [`ret`](js-text.rofl.md#ret)(F, E).

`gives_list` includes "slice", "filter", "values", "reverse", "sort", "concat".

Declared as facts:

- <a id="gives_list"></a>`gives_list` — rows in this file

> WHAT A PLACE RUNS, over the calls the walk found: `enters(X, F)`, X a call, a `new`, a read of a getter. A class stands
> for the first values of its fields, which every `new` of it or of a class below it works out.

`enters`(C, F) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if [`new`](js-named-calls.rofl.md#new)(C, CD) and [`above`](#above)(CD, F);
3. if [`settled`](js-text.rofl.md#settled)(C, F) and [`getter`](js-named-calls.rofl.md#getter)(F).

> a getter found through the object: `rd(N)` asks only which one it is, nothing more is done with it

<a id="getkey"></a>`getkey`(K) either:

1. if [`field`](js-prototypes.rofl.md#field)(something, K, G) and [`getter`](js-named-calls.rofl.md#getter)(G);
2. if [`has`](js-text.rofl.md#has)(something, K, G) and [`getter`](js-named-calls.rofl.md#getter)(G).

<a id="sure"></a>`sure`(N) if [`settled`](js-text.rofl.md#settled)(N, something).

`busy`(N) if all of:
  - [`mem`](js-named-calls.rofl.md#mem)(N, something, K);
  - [`getkey`](#getkey)(K);
  - unless [`sure`](#sure)(N).

`enters`(N, G) if [`gives`](#gives)(something, G, to(N)), unless a member N [is only written](js-controlflow.rofl.md#only_written).

> `o.k = v` where k is a setter runs it, and v is its argument

<a id="setkey"></a>`setkey`(K) if [`field`](js-prototypes.rofl.md#field)(something, K, S) and [`setter`](js-text.rofl.md#setter)(S).

`busy`(N) if all of:
  - [`written`](js-text.rofl.md#written)(N);
  - [`mem`](js-named-calls.rofl.md#mem)(N, something, K);
  - [`setkey`](#setkey)(K).

<a id="sets"></a>`sets`(N, S) either:

1. if all of:
   - [`meets`](#meets)(something, S, to(N));
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-text.rofl.md#written)(N);
2. if all of:
   - [`settled`](js-text.rofl.md#settled)(N, S);
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-text.rofl.md#written)(N).

`runs_plain`(N, S) if [`sets`](#sets)(N, S).

> a function handed to the host

`does`(X, N) either:

1. if all of:
   - [`x_cb`](js-text.rofl.md#x_cb)(M, I, something);
   - [`arg`](js-named-calls.rofl.md#arg)(M, I, X);
   - N is hrun(M, I);
2. if all of:
   - [`x_then`](js-text.rofl.md#x_then)(M, something, something);
   - [`arg`](js-named-calls.rofl.md#arg)(M, I, X);
   - N is hrun(M, I).

<a id="hruns"></a>`hruns`(M, I, F) either:

1. if [`does`](js-named-calls.rofl.md#does)(F, hrun(M, I)) and [`is_fn`](js-text.rofl.md#is_fn)(F);
2. if all of:
   - [`met`](#met)(F, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, hrun(M, I));
   - unless [`getter`](js-named-calls.rofl.md#getter)(F);
   - unless [`setter`](js-text.rofl.md#setter)(F).

> a parameter kept in a field may come from its default

`lands`(D, J), in the walk if [`fed`](js-named-calls.rofl.md#fed)(something, M, I, J) and [`x_pdef`](js-text.rofl.md#x_pdef)(M, I, D).

