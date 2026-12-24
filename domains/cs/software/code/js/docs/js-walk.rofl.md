---
world: js-walk
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk

> A USE WALKS BACK TO WHERE THE VALUE IS BORN, AND A FIELD BELONGS TO ITS OBJECT. Jobs: `run(C)` (call C runs it),
> `at(K, J)` (J is done to what it holds under K), `put(K, V)` (V is written there),
> `back(J)` (it is run, and J is done to what it gives back). `does(E, J)`: J is done to what E gives.

Reads:

- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [fn_node](js-callgraph.rofl.md#fn_node), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [last_arg](js-callgraph.rofl.md#last_arg), [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [outside](js-concurrency.rofl.md#outside)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [entry_write](js-dataflow.rofl.md#entry_write), [ident_in](js-dataflow.rofl.md#ident_in), [param_rest](js-dataflow.rofl.md#param_rest), [private_member](js-dataflow.rofl.md#private_member), [private_method](js-dataflow.rofl.md#private_method), [rest_at](js-dataflow.rofl.md#rest_at), [symbol_key](js-dataflow.rofl.md#symbol_key)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [class_method_of](js-dataflow.rofl.md#class_method_of), [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lands](js-dataflow.rofl.md#lands), [lit_of](js-dataflow.rofl.md#lit_of), [open_key](js-dataflow.rofl.md#open_key), [own_key](js-dataflow.rofl.md#own_key), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [super_of](js-dataflow.rofl.md#super_of), [super_read](js-dataflow.rofl.md#super_read)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-named-calls: [arg](js-named-calls.rofl.md#arg), [asker](js-named-calls.rofl.md#asker), [born](js-named-calls.rofl.md#born), [bound](js-named-calls.rofl.md#bound), [bound_so](js-named-calls.rofl.md#bound_so), [by_key](js-named-calls.rofl.md#by_key), [callee](js-named-calls.rofl.md#callee), [copies](js-named-calls.rofl.md#copies), [describes](js-named-calls.rofl.md#describes), [does](js-named-calls.rofl.md#does), [fed](js-named-calls.rofl.md#fed), [free](js-named-calls.rofl.md#free), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [gives_self](js-named-calls.rofl.md#gives_self), [handed_by](js-named-calls.rofl.md#handed_by), [has_k](js-named-calls.rofl.md#has_k), [holds](js-named-calls.rofl.md#holds), [invokes](js-named-calls.rofl.md#invokes), [jobs](js-named-calls.rofl.md#jobs), [known](js-named-calls.rofl.md#known), [made_as_this](js-named-calls.rofl.md#made_as_this), [mem](js-named-calls.rofl.md#mem), [need](js-named-calls.rofl.md#need), [new](js-named-calls.rofl.md#new), [new_at](js-named-calls.rofl.md#new_at), [open](js-named-calls.rofl.md#open), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in), [puts](js-named-calls.rofl.md#puts), [result](js-named-calls.rofl.md#result), [takes](js-named-calls.rofl.md#takes), [th](js-named-calls.rofl.md#th), [thing](js-named-calls.rofl.md#thing), [twin_of](js-named-calls.rofl.md#twin_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [counted](js-prototypes.rofl.md#counted), [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [store_sym](js-surface.rofl.md#store_sym)
- from js-taint, in the taint: [carries](js-taint.rofl.md#carries)
- from js-text, in the code: [typeof_test](js-text.rofl.md#typeof_test)
- from js-text, in the main: [adds](js-text.rofl.md#adds), [gives_el](js-text.rofl.md#gives_el), [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [dead](js-text.rofl.md#dead), [each_of](js-text.rofl.md#each_of), [elem](js-text.rofl.md#elem), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [hands](js-text.rofl.md#hands), [has](js-text.rofl.md#has), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [listed_cb](js-text.rofl.md#listed_cb), [literal_obj](js-text.rofl.md#literal_obj), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [modm](js-text.rofl.md#modm), [of_primitive](js-text.rofl.md#of_primitive), [own_body_call](js-text.rofl.md#own_body_call), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [runs_plain](js-text.rofl.md#runs_plain), [same](js-text.rofl.md#same), [sets_this](js-text.rofl.md#sets_this), [setter](js-text.rofl.md#setter), [settled](js-text.rofl.md#settled), [spread](js-text.rofl.md#spread), [sup](js-text.rofl.md#sup), [supm](js-text.rofl.md#supm), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written), [x_cb](js-text.rofl.md#x_cb), [x_pdef](js-text.rofl.md#x_pdef), [x_then](js-text.rofl.md#x_then)
- from js-types, in the typed: [given](js-types.rofl.md#given), [place](js-types.rofl.md#place)
- from js-walk-language, in the main: [gives_list](js-walk-language.rofl.md#gives_list), [strict](js-walk-language.rofl.md#strict)
- from js-walk-language: [class_k](js-walk-language.rofl.md#class_k), [far_el](js-walk-language.rofl.md#far_el), [framed](js-walk-language.rofl.md#framed), [hangs](js-walk-language.rofl.md#hangs), [kept](js-walk-language.rofl.md#kept), [of](js-walk-language.rofl.md#of), [other_key](js-walk-language.rofl.md#other_key), [plain_t](js-walk-language.rofl.md#plain_t), [returns_own](js-walk-language.rofl.md#returns_own), [spelled](js-walk-language.rofl.md#spelled), [src](js-walk-language.rofl.md#src), [used_here](js-walk-language.rofl.md#used_here), [walked_list](js-walk-language.rofl.md#walked_list)
- from js-walk-values: [busy](js-walk-values.rofl.md#busy)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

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
4. if [`hangs`](js-walk-language.rofl.md#hangs)(N, something, something).

`jobs`(E, J) either:

1. if all of:
   - [`does`](js-named-calls.rofl.md#does)(N, J);
   - [`asker`](js-named-calls.rofl.md#asker)(N);
   - E is to(N);
2. if all of:
   - [`result`](js-named-calls.rofl.md#result)(C, J);
   - [`returns`](js-dataflow.rofl.md#returns)(C) in the walk;
   - E is rs(C).

`returns`(C), in the walk if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`returns_own`](js-walk-language.rofl.md#returns_own)(F).

`jobs`(N, J) either:

1. if all of:
   - [`inner`](#inner)(C, something, J);
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, something, something);
   - N is fr(C);
2. if [`framed`](js-walk-language.rofl.md#framed)(B, W, J), [`binds`](#binds)(B), and N is fm(B, W);
3. if [`loose`](#loose)(B, J), [`binds`](#binds)(B), and N is fm(B, `loose`).

<a id="binds"></a>`binds`(B) either:

1. if [`captures`](#captures)(B, something, something, something, something);
2. if [`captures_this`](#captures_this)(B, something, something).

`jobs`(ks(X, K), J) if [`lands_key`](#lands_key)(X, K, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

<a id="lands_key"></a>`lands_key`(X, K, T) if [`keyed`](js-text.rofl.md#keyed)(key(X, K), T) and [`from_call`](#from_call)(key(X, K), something).

`jobs`(ob(O, P), back(T)) if [`of`](js-walk-language.rofl.md#of)(O, P, back(T)).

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
3. if [`takes`](js-named-calls.rofl.md#takes)(E, X) and [`does`](js-named-calls.rofl.md#does)(E, N);
4. if [`brings`](#brings)(E, X) and [`does`](js-named-calls.rofl.md#does)(E, N).

<a id="brings"></a>`brings`(E, X) if [`imp`](js-text.rofl.md#imp)(E, X) and [`whole`](js-callgraph.rofl.md#whole)(X) in the walk.

`does`(R, J) if [`same`](js-text.rofl.md#same)(C, R) and [`does`](js-named-calls.rofl.md#does)(C, J).

`whole`(X), in the walk either:

1. if [`is_fn`](js-text.rofl.md#is_fn)(X);
2. if [`cls`](js-prototypes.rofl.md#cls)(X);
3. if [`modm`](js-text.rofl.md#modm)(X, something, something);
4. if [`literal_obj`](js-text.rofl.md#literal_obj)(X);
5. if [`new_at`](js-named-calls.rofl.md#new_at)(X).

> THE ARGUMENT

<a id="socket"></a>`socket`(F, I, J) if all of:
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`does`](js-named-calls.rofl.md#does)(E, J);
  - unless [`keeper_fn`](#keeper_fn)(F);
  - unless [`no_object`](#no_object)(E);
  - unless [`no_call`](#no_call)(E).

> `Array.isArray(x) ? x : [x]`, `typeof x === 'function' ? x(el) : use(x)`: there x is a list, or any thing but a function,
> and no call runs it

`socket`(F, I, J) if all of:
  - [`no_call`](#no_call)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`does`](js-named-calls.rofl.md#does)(E, J);
  - [`of_a_thing`](#of_a_thing)(J);
  - unless [`keeper_fn`](#keeper_fn)(F).

<a id="no_call"></a>`no_call`(U) either:

1. if all of:
   - [`list_test`](#list_test)(G, Name, File);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
2. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "function", `yes`);
   - [`holds_at`](#holds_at)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File);
3. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "function", `no`);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
4. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `yes`);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
5. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `no`);
   - [`holds_at`](#holds_at)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File).

<a id="list_test"></a>`list_test`(G, Name, File) if all of:
  - a call G [calls the static](js-globals.rofl.md#es_static_call) "isArray" of "Array" from some release;
  - G [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - X [reads](js-dataflow.rofl.md#ident_in) Name in File.

<a id="of_a_thing"></a>`of_a_thing`(N) either:

1. if [`no_call`](#no_call)(E), [`does`](js-named-calls.rofl.md#does)(E, at(K, T)), and N is at(K, T);
2. if [`no_call`](#no_call)(E), [`does`](js-named-calls.rofl.md#does)(E, put(K, V)), and N is put(K, V);
3. if [`no_call`](#no_call)(E), [`does`](js-named-calls.rofl.md#does)(E, N), and [`tok`](#tok)(N).

`socket`(F, I, what(A)) if all of:
  - [`no_object`](#no_object)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`does`](js-named-calls.rofl.md#does)(E, what(A));
  - unless [`keeper_fn`](#keeper_fn)(F).

> `if (typeof x === 'object') .. else use(x)`, `typeof x === 'string' ? use(x) : ..`: at such a read x is no object, whatever
> objects the callers hand; only which string or number it is is asked of them

<a id="no_object"></a>`no_object`(U) either:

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

<a id="named_within"></a>`named_within`(U, N, Name, File) either:

1. if all of:
   - [`guards_name`](#guards_name)(N, Name, File);
   - [`inside`](#inside)(N, U);
   - U [reads](js-dataflow.rofl.md#ident_in) Name in File;
2. if all of:
   - [`guards_name`](#guards_name)(U, Name, File);
   - U [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - N is U.

<a id="guards_name"></a>`guards_name`(N, Name, File) either:

1. if [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, something, something) and [`holds_at`](#holds_at)(N, G, something);
2. if [`list_test`](#list_test)(G, Name, File) and [`holds_at`](#holds_at)(N, G, something);
3. if [`length_test`](#length_test)(G, Name, File, something, something) and [`holds_at`](#holds_at)(N, G, something).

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

<a id="a_test"></a>`a_test`(G) either:

1. if [`typeof_test`](js-text.rofl.md#typeof_test)(G, something, something, something, something);
2. if [`list_test`](#list_test)(G, something, something);
3. if [`length_test`](#length_test)(G, something, something, something, something).

`has_methods` includes "object", "function".

`socket`(F, I, J) if [`at_keeper`](#at_keeper)(F, I, J) and [`outside`](js-concurrency.rofl.md#outside)(J) in the walk.

<a id="at_keeper"></a>`at_keeper`(F, I, J) if all of:
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`does`](js-named-calls.rofl.md#does)(E, J);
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

<a id="kept_in"></a>`kept_in`(X, F) if [`kept`](js-walk-language.rofl.md#kept)(X, something, F) and [`is_fn`](js-text.rofl.md#is_fn)(F).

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
  - [`of`](js-walk-language.rofl.md#of)(O, key(Y, K), T);
  - [`kept`](js-walk-language.rofl.md#kept)(Y, K, F);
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
   - unless [`getter`](js-named-calls.rofl.md#getter)(B).

`runs`(C, B), in the walk if [`ran_on`](#ran_on)(something, C, B).

> and what the body hands it comes from the calls made on O

<a id="enter"></a>`enter`(O, X, par(B, I)) if all of:
  - [`socket`](#socket)(B, I, something);
  - [`ran_on`](#ran_on)(O, C, B);
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

`jobs`(par(B, I), J) if [`socket`](#socket)(B, I, J) and [`ran_on`](#ran_on)(something, something, B).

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

`src`(ret(F), E) if [`ret`](js-text.rofl.md#ret)(F, E).

`src`(key(Y, K), V) if [`kept`](js-walk-language.rofl.md#kept)(Y, K, V).

`src`(P, X) if [`src`](js-walk-language.rofl.md#src)(P, E) and [`takes`](js-named-calls.rofl.md#takes)(E, X).

`src`(P, Y) if [`src`](js-walk-language.rofl.md#src)(P, E) and [`back_to`](#back_to)(E, Y).

> a method called on `this`, or `super(..)`: its parameter is what that call hands

`src`(key(K, L), X) if all of:
  - [`src`](js-walk-language.rofl.md#src)(key(K, L), E);
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - [`member_fn`](js-prototypes.rofl.md#member_fn)(M);
  - [`hands_self`](#hands_self)(M, I, X).

> (what `super(a)` of one class below hands is of that class: the field is its own, and no brother's and not the base's)

`src`(key(B, L), X) if [`field_up`](#field_up)(B, L, X).

`place`(B, L), in the walk if [`field_up`](#field_up)(B, L, something).

<a id="field_up"></a>`field_up`(B, L, X) if all of:
  - [`hands_up`](#hands_up)(B, M, I, X);
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - [`src`](js-walk-language.rofl.md#src)(key(something, L), E).

<a id="hands_up"></a>`hands_up`(B, M, I, X) if all of:
  - [`sup`](js-text.rofl.md#sup)(S);
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(S, I, X);
  - [`inside`](#inside)(G, S);
  - [`ctor`](js-prototypes.rofl.md#ctor)(B, G).

<a id="hands_self"></a>`hands_self`(M, I, X) if all of:
  - [`callee`](js-named-calls.rofl.md#callee)(S, N);
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk;
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(S, I, X).

<a id="hands_inside"></a>`hands_inside`(M, I, X) if all of:
  - [`on_this`](#on_this)(S);
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(S, I, X).

<a id="on_this"></a>`on_this`(S) either:

1. if [`sup`](js-text.rofl.md#sup)(S);
2. if [`callee`](js-named-calls.rofl.md#callee)(S, N) and [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

`kept`(X, K, V) either:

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
   - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, something);
   - unless [`invokes`](js-named-calls.rofl.md#invokes)(C, something, something).

> `f.call(o)` gives back o where f gives back its `this`

`back_to`(C, R) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
  - [`invokes`](js-named-calls.rofl.md#invokes)(C, something, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node R at 0.

<a id="gives_back"></a>`gives_back`(F, I) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless [`no_object`](#no_object)(E).

> `append(parent, ...children)` that gives back `children[0]`: each call its own argument

`gives_back`(F, I) if [`src`](js-walk-language.rofl.md#src)(ret(F), E) and [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, I) in the walk.

`rest_at`(E, F, I), in the walk if all of:
  - [`elof_at`](js-text.rofl.md#elof_at)(E, K);
  - [`object_of`](js-structure.rofl.md#object_of)(E, U);
  - [`rest`](js-text.rofl.md#rest)(U, F, P);
  - I is P + K.

`gives_self`(F) if [`src`](js-walk-language.rofl.md#src)(ret(F), T) and [`this_of`](js-text.rofl.md#this_of)(T, F).

> what such a source is: a field of `this`, a run of a field of `this`, a parameter, another call, or a thing by itself

<a id="from_field"></a>`from_field`(P, K) if [`src`](js-walk-language.rofl.md#src)(P, E) and [`own_key`](js-dataflow.rofl.md#own_key)(something, E, K) in the walk.

<a id="from_run"></a>`from_run`(P, K) if all of:
  - [`src`](js-walk-language.rofl.md#src)(P, E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, N);
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, K) in the walk.

<a id="from_param"></a>`from_param`(N, M, I) either:

1. if all of:
   - [`src`](js-walk-language.rofl.md#src)(key(A, K), E);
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
   - [`src`](js-walk-language.rofl.md#src)(key(A, K), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - X is key(A, K);
   - unless [`of_own`](#of_own)(N);
2. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - X is ret(F);
   - unless [`of_own`](#of_own)(N);
   - unless [`of_own`](#of_own)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E).

> (`return xs.reduce((a, f) => f(a), v)`: the parameter is that of a function written inside)

`from_call`(ret(F), E) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
  - [`by_param`](#by_param)(E, G);
  - [`inside`](#inside)(F, G);
  - unless [`by_param`](#by_param)(E, F).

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
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
   - Y is `run`;
2. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K);
   - [`known`](js-named-calls.rofl.md#known)(K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is call(K);
3. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`mem`](js-named-calls.rofl.md#mem)(E, X, K);
   - [`known`](js-named-calls.rofl.md#known)(K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is read(K);
4. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`via`](#via)(G, L, Y);
   - [`arg`](js-named-calls.rofl.md#arg)(E, L, X);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> the same where the method hands `this` on: `return reader.readObservable(this)`

<a id="own_via"></a>`own_via`(M, W) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(M), E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
  - [`via`](#via)(G, L, W);
  - [`arg`](js-named-calls.rofl.md#arg)(E, L, T);
  - [`this_of`](js-text.rofl.md#this_of)(T, M).

> the same where it is a method of what a field of `this` holds: `return this.inner.path()`, `return this.inner.size`

<a id="own_thru"></a>`own_thru`(M, K, Y) either:

1. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(M), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, K2);
   - [`known`](js-named-calls.rofl.md#known)(K2);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is call(K2);
2. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(M), E);
   - [`mem`](js-named-calls.rofl.md#mem)(E, X, K2);
   - [`known`](js-named-calls.rofl.md#known)(K2);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is read(K2).

<a id="thru"></a>`thru`(E) either:

1. if [`mem`](js-named-calls.rofl.md#mem)(E, X, something) and [`own_key`](js-dataflow.rofl.md#own_key)(something, X, something) in the walk;
2. if [`callee`](js-named-calls.rofl.md#callee)(E, N) and [`thru`](#thru)(N).

<a id="from_new"></a>`from_new`(P, E) if [`src`](js-walk-language.rofl.md#src)(P, E) and [`new_at`](js-named-calls.rofl.md#new_at)(E).

<a id="from_else"></a>`from_else`(N, E) either:

1. if all of:
   - [`src`](js-walk-language.rofl.md#src)(key(A, K), E);
   - N is key(A, K);
   - unless [`goes_on`](#goes_on)(E);
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
2. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - N is ret(F);
   - unless [`goes_on`](#goes_on)(E);
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E);
   - unless [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, something) in the walk;
   - unless [`by_key`](js-named-calls.rofl.md#by_key)(E);
3. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - G differs from F;
   - N is ret(F);
4. if all of:
   - [`src`](js-walk-language.rofl.md#src)(key(A, K), E);
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - N is key(A, K);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(G);
5. if [`src`](js-walk-language.rofl.md#src)(N, E) and [`no_object`](#no_object)(E).

<a id="of_param"></a>`of_param`(E) if [`param`](js-named-calls.rofl.md#param)(E, something, something).

<a id="of_own"></a>`of_own`(N) if [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

<a id="goes_on"></a>`goes_on`(E) either:

1. if [`takes`](js-named-calls.rofl.md#takes)(E, something);
2. if [`callee`](js-named-calls.rofl.md#callee)(E, something);
3. if [`new_at`](js-named-calls.rofl.md#new_at)(E);
4. if [`this_of`](js-text.rofl.md#this_of)(E, something).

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
3. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(F, something, J);
   - [`from_call`](#from_call)(ret(F), E);
   - N is `none`.

`jobs`(rt(F), J) if all of:
  - [`inner`](#inner)(C, something, J);
  - [`free`](js-named-calls.rofl.md#free)(J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

`out`(F, J) if [`framed`](js-walk-language.rofl.md#framed)(F, something, J).

`does`(E, J) if [`framed`](js-walk-language.rofl.md#framed)(F, something, J) and [`from_new`](#from_new)(ret(F), E).

> THE SCOPE OF A FUNCTION BORN IN ANOTHER: what it gives back may hang on a parameter or on `this` of the function
> around it. Born for the call C (its frame), it takes them from C; with no frame, from every call.

<a id="captures"></a>`captures`(B, F, I, `run`, N) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(B), E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, N);
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, call(K), X) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(B), E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, N);
  - [`mem`](js-named-calls.rofl.md#mem)(N, X, K);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, read(K), X) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(B), E);
  - [`mem`](js-named-calls.rofl.md#mem)(E, X, K);
  - [`known`](js-named-calls.rofl.md#known)(K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, `it`, E) if all of:
  - [`src`](js-walk-language.rofl.md#src)(ret(B), E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - F differs from B.

<a id="captures_this"></a>`captures_this`(B, CD, X) either:

1. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(B), E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - X is call(K);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(B);
2. if all of:
   - [`src`](js-walk-language.rofl.md#src)(ret(B), E);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - X is read(K);
   - unless [`member_fn`](js-prototypes.rofl.md#member_fn)(B).

<a id="onward"></a>`onward`(Y, W, E) either:

1. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, C, something);
   - [`captures`](#captures)(B, F, I, W, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - E is fm(B, C);
   - unless [`of_scope`](#of_scope)(Y);
2. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, `none`, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `none`);
3. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, `top`, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `top`);
4. if all of:
   - [`loose`](#loose)(B, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `loose`);
5. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, C, something);
   - [`captures_this`](#captures_this)(B, something, W);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, Y, something);
   - E is fm(B, C);
   - unless [`of_scope`](#of_scope)(Y).

<a id="free_this"></a>`free_this`(CD, W, E) either:

1. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, C, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, R, something);
   - [`of_scope`](#of_scope)(R);
   - E is fm(B, C);
2. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, `none`, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `none`);
3. if all of:
   - [`framed`](js-walk-language.rofl.md#framed)(B, `top`, something);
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

`hangs`(C, X, W) if all of:
  - [`via`](#via)(F, I, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X).

`onward`(X, W, N) either:

1. if all of:
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, X, W);
   - [`busy`](js-walk-values.rofl.md#busy)(C);
   - N is to(C);
   - unless [`of_scope`](#of_scope)(X);
2. if all of:
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, X, W);
   - [`from_call`](#from_call)(key(X, K), C);
   - [`keyed`](js-text.rofl.md#keyed)(key(X, K), something);
   - N is ks(X, K);
   - unless [`of_scope`](#of_scope)(X);
3. if all of:
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, X, W);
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

`runs_plain`(C, M) if all of:
  - [`met`](#met)(M, T);
  - [`jobs`](js-named-calls.rofl.md#jobs)(T, run(C));
  - unless [`getter`](js-named-calls.rofl.md#getter)(M).

<a id="met"></a>`met`(M, T) if [`meets`](#meets)(something, M, T).

<a id="gives"></a>`gives`(O, M, J) either:

1. if [`meets`](#meets)(O, M, J) and [`getter`](js-named-calls.rofl.md#getter)(M);
2. if [`meets`](#meets)(O, M, back(J)), unless [`getter`](js-named-calls.rofl.md#getter)(M);
3. if all of:
   - [`meets`](#meets)(O, M, T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, back(J));
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - unless [`getter`](js-named-calls.rofl.md#getter)(M).

`plain_t`(E) either:

1. if [`busy`](js-walk-values.rofl.md#busy)(N) and E is to(N);
2. if [`result`](js-named-calls.rofl.md#result)(C, something) and E is rs(C);
3. if [`inner`](#inner)(C, something, something) and E is fr(C);
4. if [`framed`](js-walk-language.rofl.md#framed)(B, W, something) and E is fm(B, W);
5. if [`loose`](#loose)(B, something) and E is fm(B, `loose`);
6. if [`lands_key`](#lands_key)(X, K, something) and E is ks(X, K);
7. if [`of`](js-walk-language.rofl.md#of)(O, P, back(something)) and E is ob(O, P).

`loose`(M, J) if [`given`](js-types.rofl.md#given)(M, T) in the walk and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

`given`(M, T), in the walk if [`gives`](#gives)(something, M, T).

`of`(O, N, J) either:

1. if [`gives`](#gives)(O, M, J) and N is ret(M);
2. if all of:
   - [`runs_on`](#runs_on)(any(CD), C, F);
   - [`result`](js-named-calls.rofl.md#result)(C, something);
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - O is any(CD);
   - N is ret(F);
   - J is rs(C).

> the object is found from the result: what is done with `x.k()` is done to x, at k, to what it gives back

`hangs`(C, R, E) either:

1. if all of:
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`mem`](js-named-calls.rofl.md#mem)(N, R, K);
   - E is call(K);
2. if all of:
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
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

1. if [`kept`](js-walk-language.rofl.md#kept)(X, K, something);
2. if [`ctorp`](js-text.rofl.md#ctorp)(X, K, something).

> from a place of the object to the next one

`need`(O, K, J) either:

1. if [`of`](js-walk-language.rofl.md#of)(O, P, J) and [`from_field`](#from_field)(P, K);
2. if all of:
   - [`of`](js-walk-language.rofl.md#of)(O, P, T);
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`from_run`](#from_run)(P, K);
   - J is back(T);
3. if all of:
   - [`of`](js-walk-language.rofl.md#of)(O, P, back(something));
   - [`from_run`](#from_run)(P, K);
   - J is back(ob(O, P));
4. if all of:
   - [`of`](js-walk-language.rofl.md#of)(O, ret(M), T);
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`own_via`](#own_via)(M, call(K));
   - J is back(T);
5. if all of:
   - [`of`](js-walk-language.rofl.md#of)(O, ret(M), back(something));
   - [`own_via`](#own_via)(M, call(K));
   - J is back(ob(O, ret(M)));
6. if [`of`](js-walk-language.rofl.md#of)(O, ret(M), J) and [`own_via`](#own_via)(M, read(K));
7. if all of:
   - [`of`](js-walk-language.rofl.md#of)(O, ret(M), T);
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`own_thru`](#own_thru)(M, K, W);
   - J is th(W, T).

`th`(W, T) if [`need`](js-named-calls.rofl.md#need)(something, something, th(W, T)).

`jobs`(N, E) either:

1. if [`th`](js-named-calls.rofl.md#th)(call(K), T), N is th(call(K), T), and E is at(K, back(T));
2. if [`th`](js-named-calls.rofl.md#th)(read(K), T), N is th(read(K), T), and E is at(K, T).

`free`(J) if [`th`](js-named-calls.rofl.md#th)(W, T) and [`jobs`](js-named-calls.rofl.md#jobs)(th(W, T), J).

`keyed`(key(A, K), J) if [`of`](js-walk-language.rofl.md#of)(something, key(A, K), J).

<a id="asks_f"></a>`asks_f`(E, P) either:

1. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_else`](#from_else)(P, E);
2. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_new`](#from_new)(P, E).

<a id="place_f"></a>`place_f`(P, T) if [`keyed`](js-text.rofl.md#keyed)(P, T).

> A FIELD IS ASKED ONCE too: `fd(P)` is all that is asked of the place P of a class

`does`(E, fd(P)) if [`asks_f`](#asks_f)(E, P) and [`tok`](#tok)(fd(P)).

<a id="tok"></a>`tok`(fd(P)) if [`jobs`](js-named-calls.rofl.md#jobs)(fd(P), something).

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

`fed`(O, M, I, J) if all of:
  - [`of`](js-walk-language.rofl.md#of)(O, P, J);
  - [`from_param`](#from_param)(P, M, I);
  - unless [`a_ctor`](#a_ctor)(M).

> a field of the base class is filled by the constructor of every class that stands on it; an object of one of them is made by
> its own constructor, by the nearest above, or by one of a class below, and by no brother's

`fed`(O, M, I, J) if all of:
  - [`of`](js-walk-language.rofl.md#of)(O, P, J);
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

`framed`(B, W, J) either:

1. if all of:
   - [`brought`](#brought)(something, W, B, back(T));
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, J);
2. if all of:
   - [`brought`](#brought)(something, W, B, T);
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, back(S));
   - [`jobs`](js-named-calls.rofl.md#jobs)(S, J).

`socket`(M, I, J) if [`fed`](js-named-calls.rofl.md#fed)(any(CD) or s(CD), M, I, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, J).

> an argument of `new` inside a function that is that function's own parameter

<a id="hand"></a>`hand`(E, I, Y) if [`new_at`](js-named-calls.rofl.md#new_at)(E) and [`arg`](js-named-calls.rofl.md#arg)(E, I, Y).

`hand`(E, I, X) if [`hand`](#hand)(E, I, Y) and [`takes`](js-named-calls.rofl.md#takes)(Y, X).

<a id="outer_arg"></a>`outer_arg`(E, I, F, N) if [`hand`](#hand)(E, I, X) and [`param`](js-named-calls.rofl.md#param)(X, F, N).

<a id="outer"></a>`outer`(E, I) if [`outer_arg`](#outer_arg)(E, I, something, something).

> AN OBJECT WRITTEN AS A LITERAL, OR A MODULE

`holds`(O, J) if [`in_literal`](#in_literal)(T, O) and [`does`](js-named-calls.rofl.md#does)(T, J).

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

<a id="asked"></a>`asked`(O, K, J) if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)).

`written`(O, K, V) if [`holds`](js-named-calls.rofl.md#holds)(O, put(K, V)).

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

`does`(X, at(K, J)) if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)) and [`spread`](js-text.rofl.md#spread)(O, X).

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
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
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

`from_out`(C, U) if [`from_out`](#from_out)(C, T) and [`j_full`](#j_full)(T, U).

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
3. if [`from_up`](#from_up)(C, T) and [`j_full`](#j_full)(T, N).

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

`in_place`(O, U) if [`in_place`](#in_place)(O, T) and [`j_full`](#j_full)(T, U).

<a id="not_back"></a>`not_back`(N) either:

1. if [`tok`](#tok)(as(F, I)) and N is as(F, I);
2. if [`tok`](#tok)(fd(P)) and N is fd(P);
3. if [`tok`](#tok)(cp(F, I)) and N is cp(F, I).

`does`(O, at(K, J)) if [`per_call`](#per_call)(O, K), [`in_place`](#in_place)(O, T), and [`j_at`](#j_at)(T, K, J).

`runs_plain`(C, F) if all of:
  - [`does`](js-named-calls.rofl.md#does)(F, run(C));
  - [`is_fn`](js-text.rofl.md#is_fn)(F);
  - unless [`getter`](js-named-calls.rofl.md#getter)(F);
  - unless [`by_length`](#by_length)(C).

> `if (f.length === 2) f(err, done); else f(err, self, done)`: at each call only a function of so many parameters

`runs_plain`(C, F) if all of:
  - [`does`](js-named-calls.rofl.md#does)(F, run(C));
  - [`by_length`](#by_length)(C);
  - [`takes_n`](#takes_n)(F, N);
  - [`fits`](#fits)(C, N);
  - unless [`getter`](js-named-calls.rofl.md#getter)(F).

<a id="by_length"></a>`by_length`(C) if [`length_said`](#length_said)(C, something, something, something).

<a id="length_said"></a>`length_said`(C, Op, K, How) if all of:
  - [`length_test`](#length_test)(G, Name, File, Op, K);
  - [`holds_at`](#holds_at)(N, G, How);
  - [`named_within`](#named_within)(U, N, Name, File);
  - [`callee`](js-named-calls.rofl.md#callee)(C, U) in the value.

<a id="length_test"></a>`length_test`(G, Name, File, Op, K) if all of:
  - [`binary`](#binary)(G, Op, L, R);
  - [`prop_name`](js-structure.rofl.md#prop_name)(L, X, "length");
  - X [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(R, K);
  - `int` is type_of(K);
  - [`length_op`](#length_op)(Op).

`length_op` includes "===", "==", "!==", "!=", "<", ">", "<=", ">=".

<a id="fits"></a>`fits`(C, N) if [`by_length`](#by_length)(C) and [`a_length`](#a_length)(N), unless [`misfits`](#misfits)(C, N).

<a id="misfits"></a>`misfits`(C, N) either:

1. if all of:
   - [`length_said`](#length_said)(C, Op, K, `truthy`);
   - [`a_length`](#a_length)(N);
   - unless [`length_is`](#length_is)(N, Op, K);
2. if [`length_said`](#length_said)(C, Op, K, `falsy`) and [`length_is`](#length_is)(N, Op, K).

<a id="length_is"></a>`length_is`(N, Op, K) either:

1. if all of:
   - [`length_test`](#length_test)(something, something, something, Op, K);
   - [`a_length`](#a_length)(N);
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - N is K;
2. if all of:
   - [`length_test`](#length_test)(something, something, something, Op, K);
   - [`a_length`](#a_length)(N);
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - N differs from K;
3. if all of:
   - [`length_test`](#length_test)(something, something, something, "<", K);
   - [`a_length`](#a_length)(N);
   - N < K;
   - Op is "<";
4. if all of:
   - [`length_test`](#length_test)(something, something, something, ">", K);
   - [`a_length`](#a_length)(N);
   - N > K;
   - Op is ">";
5. if all of:
   - [`length_test`](#length_test)(something, something, something, "<=", K);
   - [`a_length`](#a_length)(N);
   - N <= K;
   - Op is "<=";
6. if all of:
   - [`length_test`](#length_test)(something, something, something, ">=", K);
   - [`a_length`](#a_length)(N);
   - N >= K;
   - Op is ">=".

<a id="a_length"></a>`a_length`(N) if [`takes_n`](#takes_n)(something, N).

Declared as facts:

- <a id="length_op"></a>`length_op` — rows in this file

> the length of a function: its parameters up to the first that has a default

<a id="takes_n"></a>`takes_n`(F, E) either:

1. if all of:
   - [`is_fn`](js-text.rofl.md#is_fn)(F);
   - E is 0;
   - unless [`counted`](js-prototypes.rofl.md#counted)(F, 0);
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - unless [`counted`](js-prototypes.rofl.md#counted)(F, E).

`counted`(F, E) either:

1. if all of:
   - [`is_fn`](js-text.rofl.md#is_fn)(F);
   - [`param`](js-named-calls.rofl.md#param)(F, 0, P) in the value;
   - E is 0;
   - unless [`has_default`](#has_default)(P);
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - [`param`](js-named-calls.rofl.md#param)(F, E, P) in the value;
   - unless [`has_default`](#has_default)(P).

<a id="has_default"></a>`has_default`(P) if [`decl`](#decl)(P, `param`) and [`assign`](#assign)(something, P, something).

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

> a job that holds nothing to do with a thing is not opened

`full`(T) either:

1. if [`j_at`](#j_at)(T, something, something);
2. if [`j_put`](#j_put)(T, something, something);
3. if [`j_back`](#j_back)(T, something);
4. if [`j_hrun`](#j_hrun)(T, something, something);
5. if [`j_tok`](#j_tok)(T, U) and [`full`](js-named-calls.rofl.md#full)(U).

<a id="j_full"></a>`j_full`(T, U) if [`j_tok`](#j_tok)(T, U) and [`full`](js-named-calls.rofl.md#full)(U).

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
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, K);
   - [`j_at`](#j_at)(T, K, J);
   - N is at(K, J);
   - unless [`per_call`](#per_call)(E, K).

> `{ ...meta, k: v }`: meta is given the job as it came, not every job inside it, or each such function would hold a copy of all

`does`(X, T) if all of:
  - [`does`](js-named-calls.rofl.md#does)(E, T);
  - [`full`](js-named-calls.rofl.md#full)(T);
  - [`spread`](js-text.rofl.md#spread)(E, X).

`has_k`(E, K) if [`has`/`modm`](js-text.rofl.md#has)(E, K, something).

`has_k`(E, `each`) if [`elem`](js-text.rofl.md#elem)(E, something).

`has_k`(E, nth(K)) if [`elem_at`](js-dataflow.rofl.md#elem_at)(E, K, something) in the walk.

`has_k`(E, K) if [`does`](js-named-calls.rofl.md#does)(E, put(K, something)).

`has_k`(E, K) if [`new`](js-named-calls.rofl.md#new)(E, CD) and [`class_k`](js-walk-language.rofl.md#class_k)(CD, K).

`has_k`(E, K) if [`cls`](js-prototypes.rofl.md#cls)(E) and [`class_k`](js-walk-language.rofl.md#class_k)(E, K).

`class_k`(CD, K) either:

1. if [`above`](#above)(CD, X) and [`field`](js-prototypes.rofl.md#field)(X, K, something);
2. if [`above`](#above)(CD, X) and [`place`](js-types.rofl.md#place)(X, K) in the walk;
3. if [`put_on`](#put_on)(O, K, something) and [`class_of`](#class_of)(O, CD).

<a id="below_k"></a>`below_k`(CD, K) if [`above`](#above)(B, CD) and [`class_k`](js-walk-language.rofl.md#class_k)(B, K).

<a id="obj_k"></a>`obj_k`(O, K) either:

1. if [`class_of`](#class_of)(O, CD) and [`class_k`](js-walk-language.rofl.md#class_k)(CD, K);
2. if [`below_k`](#below_k)(CD, K) and O is any(CD).

<a id="open_o"></a>`open_o`(O, T) if [`inst`](#inst)(O, T) and [`full`](js-named-calls.rofl.md#full)(T).

`open_o`(O, U) if [`open_o`](#open_o)(O, T) and [`j_full`](#j_full)(T, U).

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

`holds`(O, at(K, J)) if all of:
  - [`open_h`](#open_h)(O, T);
  - [`has_k`](js-named-calls.rofl.md#has_k)(O, K);
  - [`j_at`](#j_at)(T, K, J).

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

> another object of the class of `this` is not `this`: what hangs on it does not hang on the call around

<a id="hung"></a>`hung`(C, I, E) if [`inner_call`](#inner_call)(C, something, something) and [`arg`](js-named-calls.rofl.md#arg)(C, I, E).

`hung`(C, I, X) if all of:
  - [`hung`](#hung)(C, I, E);
  - [`takes`](js-named-calls.rofl.md#takes)(E, X);
  - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
  - unless [`twin_of`](js-named-calls.rofl.md#twin_of)(E, something).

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
   - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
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
   - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M, something);
   - [`mem`](js-named-calls.rofl.md#mem)(E, T, K);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is read(K).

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

`handed_by`(F, I, X) if all of:
  - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
  - [`arg`](js-named-calls.rofl.md#arg)(C, I, X);
  - unless [`framed_arg`](#framed_arg)(C, I);
  - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I).

> `task(...args, done)`, `args.push(done); task.apply(this, args)`: handed over after a list of unknown length, done is what
> task has last

`handed_by`(F, I, X) if all of:
  - [`after_list`](#after_list)(C, X);
  - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
  - [`last_param`](#last_param)(F, I).

`lands`(X, T), in the walk if all of:
  - [`rest`](js-text.rofl.md#rest)(U, F, something);
  - [`does`](js-named-calls.rofl.md#does)(U, at(`each`, T));
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`after_list`](#after_list)(C, X).

<a id="last_param"></a>`last_param`(F, I) if all of:
  - F [takes](js-dataflow.rofl.md#param_of) some name at an index I;
  - an index J is I + 1;
  - unless F [takes](js-dataflow.rofl.md#param_of) some name at J;
  - unless [`has_rest`](#has_rest)(F).

<a id="has_rest"></a>`has_rest`(F) if F [has the rest parameter](js-dataflow.rofl.md#param_rest) at some index some node and some name.

<a id="after_list"></a>`after_list`(C, X) either:

1. if all of:
   - [`after_spread`](js-dataflow.rofl.md#after_spread)(C, I) in the code;
   - [`argument_at`](js-structure.rofl.md#argument_at)(C, I, X);
   - N is I + 1;
   - unless [`argument_at`](js-structure.rofl.md#argument_at)(C, N, something);
   - unless [`spread_args`](#spread_args)(C, I, something);
2. if all of:
   - [`spread_args`](#spread_args)(C, something, L);
   - [`ends_in`](#ends_in)(L, X);
   - unless [`after_spread_any`](#after_spread_any)(C);
3. if all of:
   - [`invokes`](js-named-calls.rofl.md#invokes)(C, something, "apply");
   - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
   - [`ends_in`](#ends_in)(L, X).

<a id="after_spread_any"></a>`after_spread_any`(C) if [`after_spread`](js-dataflow.rofl.md#after_spread)(C, something) in the code.

<a id="ends_in"></a>`ends_in`(L, X) either:

1. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(L, something, "concat");
   - [`last_arg`](js-callgraph.rofl.md#last_arg)(L, X);
   - X is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`given_name`](#given_name)(L, F, N);
   - [`given_name`](#given_name)(R, F, N);
   - [`put_in`](js-named-calls.rofl.md#put_in)(R, X);
   - X is a [function](js-callgraph.rofl.md#fn_node).

<a id="given_name"></a>`given_name`(L, F, N) if F [uses](js-dataflow.rofl.md#param_use) N at a node L.

`handed_by`(F, I, Y) either:

1. if all of:
   - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - unless [`one_site`](#one_site)(F);
   - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I);
2. if all of:
   - [`runs_plain`](js-text.rofl.md#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - [`arg`](js-named-calls.rofl.md#arg)(C, I, Y);
   - [`handed_at`](#handed_at)(F, X);
   - [`runs_any`](#runs_any)(X, G);
   - unless [`covers`](#covers)(C, I, G);
   - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I).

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
3. if [`list_call`](#list_call)(X, G, O, K) and [`gives_list`](js-walk-language.rofl.md#gives_list)(G).

> what `get`, `shift` or `at` takes out of it may be a map or a list again, with a place of its own (one level: below it, all is one)

`list_use`(C, O, W) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - [`within`](#within)(K, W);
  - unless [`gives_list`](js-walk-language.rofl.md#gives_list)(G).

> `this.on[ev] = []`, `this.on[ev].push(h)`: a list under each name

`list_use`(U, O, el(K)) if all of:
  - [`rows_kept`](#rows_kept)(CD, K);
  - [`own_mem`](#own_mem)(CD, X, K);
  - [`mem`](js-named-calls.rofl.md#mem)(X, O, K);
  - [`elof`](js-text.rofl.md#elof)(U, X).

<a id="rows_kept"></a>`rows_kept`(CD, K) if all of:
  - [`own_mem`](#own_mem)(B, X, K);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`host_list`](#host_list)(V);
  - [`above_said`](#above_said)(CD, B).

<a id="within"></a>`within`(K, el(K)) if [`listed`](#listed)(something, K).

`within`(el(K), el(K)) if [`listed`](#listed)(something, K).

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

<a id="gives_out"></a>`gives_out`(C, O, K) if [`list_call`](#list_call)(C, G, O, K) and [`gives_el`](js-text.rofl.md#gives_el)(G).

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

<a id="el_mem"></a>`el_mem`(C, O, N) either:

1. if [`gives_out`](#gives_out)(C, O, K) and N is el(K);
2. if [`list_use`](#list_use)(X, O, K), [`loop_use`](js-text.rofl.md#loop_use)(C, X), and N is el(K);
3. if all of:
   - [`list_use`](#list_use)(X, O, K);
   - [`elof`](js-text.rofl.md#elof)(C, X);
   - N is el(K);
   - unless [`by_key`](js-named-calls.rofl.md#by_key)(C).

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
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - unless [`part_out`](#part_out)(X, V).

> `const on = { open: [], close: [] }`, `on[ev].push(h)`: into the lists it holds

`puts`(X, `each`, V) if all of:
  - [`elof`](js-text.rofl.md#elof)(X, T);
  - [`row_of`](#row_of)(T, something);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V).

`comes_to`(X, Y) if all of:
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, something);
  - [`elof`](js-text.rofl.md#elof)(X, T);
  - [`row_of`](#row_of)(T, Y).

<a id="row_of"></a>`row_of`(T, Y) either:

1. if all of:
   - [`literal_obj`](js-text.rofl.md#literal_obj)(T);
   - [`has`](js-text.rofl.md#has)(T, something, Y);
   - [`array`](#array)(Y);
2. if [`takes`](js-named-calls.rofl.md#takes)(T, X) and [`row_of`](#row_of)(X, Y).

`put_in`(X, V) if all of:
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
2. if [`far_el`](js-walk-language.rofl.md#far_el)(U, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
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
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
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
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V).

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

`far_el`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](js-walk-language.rofl.md#gives_list)(G);
  - unless [`keyless`](#keyless)(C, G);
  - unless [`other_key`](js-walk-language.rofl.md#other_key)(C).

> `Array.prototype.slice.call(arguments, 1)`, `Array.from(arguments)`

`list_op`(C, X, G) either:

1. if all of:
   - [`invokes`](js-named-calls.rofl.md#invokes)(C, M, "call");
   - [`prop_name`](js-structure.rofl.md#prop_name)(M, something, G);
   - [`gives_list`](js-walk-language.rofl.md#gives_list)(G);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
2. if all of:
   - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Array" at "from";
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - G is "slice".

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
   - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, U);
   - unless [`walked_list`](js-walk-language.rofl.md#walked_list)(X, something, something).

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

`asker`(U) if [`far_el`](js-walk-language.rofl.md#far_el)(U, something).

`does`(X, at(`each`, to(U))) if all of:
  - [`far_el`](js-walk-language.rofl.md#far_el)(U, X);
  - [`busy`](js-walk-values.rofl.md#busy)(U);
  - [`used_here`](js-walk-language.rofl.md#used_here)(U).

> (an element is asked for where it is used as an object: `x.hit()`, `x()`, `return x`. Where it is only handed on, `use(x)`,
> it is most often a string, an id, and asking every list of ids for objects made six times the links between searches:
> vscode, 2405 files, for 85 calls of 30 575; what `use` does to it there stays unknown)

`used_here`(U) either:

1. if [`mem`](js-named-calls.rofl.md#mem)(something, U, something);
2. if [`callee`](js-named-calls.rofl.md#callee)(something, U);
3. if [`elof`](js-text.rofl.md#elof)(something, U);
4. if [`ret`](js-text.rofl.md#ret)(something, U);
5. if [`loop_use`](js-text.rofl.md#loop_use)(something, U);
6. if [`list_op`](#list_op)(something, U, something).

`same`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_list`](js-walk-language.rofl.md#gives_list)(G);
  - unless [`spelled`](js-walk-language.rofl.md#spelled)(X).

> `const done = args.pop(); done(v)`: used by its name

`used_here`(U) if all of:
  - [`takes`](js-named-calls.rofl.md#takes)(N, U);
  - [`used_here`](js-walk-language.rofl.md#used_here)(N);
  - [`far_el`](js-walk-language.rofl.md#far_el)(U, X);
  - [`given_list`](#given_list)(X).

> what a call was handed is few: `const done = args.pop(); after(p, done)` is asked as a parameter is, where the text says
> whom it is handed to. Through a function that is itself handed in (`fn(args, done)`) the calls of all its makers would meet

`used_here`(U) if all of:
  - [`far_el`](js-walk-language.rofl.md#far_el)(U, X);
  - [`given_list`](#given_list)(X);
  - [`named_taker`](#named_taker)(U).

<a id="named_taker"></a>`named_taker`(X) either:

1. if a call C [resolves to](js-callgraph.rofl.md#resolves) some function and C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
2. if [`takes`](js-named-calls.rofl.md#takes)(N, X) and [`named_taker`](#named_taker)(N).

<a id="given_list"></a>`given_list`(X) if [`rest`](js-text.rofl.md#rest)(X, something, something).

`given_list`(X) if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`given_list`](#given_list)(Y).

`given_list`(C) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_list`](js-walk-language.rofl.md#gives_list)(G);
  - [`given_list`](#given_list)(X).

> (`args.slice(-1)[0]`: what is first there need not be first in args)

`does`(X, at(`each`, J)) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_list`](js-walk-language.rofl.md#gives_list)(G);
  - [`does`](js-named-calls.rofl.md#does)(C, at(nth(something), J)).

`same`(C, X) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "values" and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`lands`(E, T), in the walk if all of:
  - [`list_op`](#list_op)(C, something, "map");
  - [`does`](js-named-calls.rofl.md#does)(C, at(`each`, T) or at(nth(something), T));
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - [`ret`](js-text.rofl.md#ret)(F, E).

`gives_list` includes "slice", "filter", "values", "reverse", "sort", "concat".

Declared as facts:

- `gives_list` — rows in this file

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
   - unless [`getter`](js-named-calls.rofl.md#getter)(F).

> a parameter kept in a field may come from its default

`lands`(D, J), in the walk if [`fed`](js-named-calls.rofl.md#fed)(something, M, I, J) and [`x_pdef`](js-text.rofl.md#x_pdef)(M, I, D).

