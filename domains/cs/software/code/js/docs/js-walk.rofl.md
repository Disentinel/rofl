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
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [fn_node](js-callgraph.rofl.md#fn_node), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs), [type_name_at](js-callgraph.rofl.md#type_name_at)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [last_arg](js-callgraph.rofl.md#last_arg), [member_call](js-callgraph.rofl.md#member_call), [member_type_at](js-callgraph.rofl.md#member_type_at), [names_lib](js-callgraph.rofl.md#names_lib)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-concurrency, in the task: [outside](js-concurrency.rofl.md#outside)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [guarded](js-controlflow.rofl.md#guarded), [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [assigned](js-dataflow.rofl.md#assigned), [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [entry_write](js-dataflow.rofl.md#entry_write), [fixed_read](js-dataflow.rofl.md#fixed_read), [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in), [imports_name](js-dataflow.rofl.md#imports_name), [param_rest](js-dataflow.rofl.md#param_rest), [private_member](js-dataflow.rofl.md#private_member), [private_method](js-dataflow.rofl.md#private_method), [rest_at](js-dataflow.rofl.md#rest_at), [symbol_key](js-dataflow.rofl.md#symbol_key)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [class_method_of](js-dataflow.rofl.md#class_method_of), [ctor_of](js-dataflow.rofl.md#ctor_of), [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lands](js-dataflow.rofl.md#lands), [lit_of](js-dataflow.rofl.md#lit_of), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [own_key](js-dataflow.rofl.md#own_key), [param_member](js-dataflow.rofl.md#param_member), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects_c](js-dataflow.rofl.md#selects_c), [super_of](js-dataflow.rofl.md#super_of), [super_read](js-dataflow.rofl.md#super_read)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [new](js-jsx.rofl.md#new), [new_at](js-jsx.rofl.md#new_at), [runs_plain](js-jsx.rofl.md#runs_plain), [settled](js-jsx.rofl.md#settled), [spread](js-jsx.rofl.md#spread)
- from js-libraries: [looked](js-libraries.rofl.md#looked), [obj_key](js-libraries.rofl.md#obj_key), [rd_t](js-libraries.rofl.md#rd_t), [same](js-libraries.rofl.md#same), [x_cb](js-libraries.rofl.md#x_cb)
- from js-modules, in the code: [module_target](js-modules.rofl.md#module_target)
- from js-named-calls: [all_at](js-named-calls.rofl.md#all_at), [asker](js-named-calls.rofl.md#asker), [at_obj](js-named-calls.rofl.md#at_obj), [born](js-named-calls.rofl.md#born), [bound](js-named-calls.rofl.md#bound), [bound_so](js-named-calls.rofl.md#bound_so), [by_ctor](js-named-calls.rofl.md#by_ctor), [by_key](js-named-calls.rofl.md#by_key), [by_maker](js-named-calls.rofl.md#by_maker), [class_k](js-named-calls.rofl.md#class_k), [class_of](js-named-calls.rofl.md#class_of), [copies](js-named-calls.rofl.md#copies), [describes](js-named-calls.rofl.md#describes), [fed](js-named-calls.rofl.md#fed), [fn_by_kind](js-named-calls.rofl.md#fn_by_kind), [free](js-named-calls.rofl.md#free), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [gives_self](js-named-calls.rofl.md#gives_self), [goes_to_rd](js-named-calls.rofl.md#goes_to_rd), [handed_by](js-named-calls.rofl.md#handed_by), [has_k](js-named-calls.rofl.md#has_k), [holds](js-named-calls.rofl.md#holds), [inst](js-named-calls.rofl.md#inst), [invokes](js-named-calls.rofl.md#invokes), [jobs](js-named-calls.rofl.md#jobs), [kept_in](js-named-calls.rofl.md#kept_in), [made_as_this](js-named-calls.rofl.md#made_as_this), [made_bare](js-named-calls.rofl.md#made_bare), [need](js-named-calls.rofl.md#need), [new_seen](js-named-calls.rofl.md#new_seen), [or_assign](js-named-calls.rofl.md#or_assign), [other_way](js-named-calls.rofl.md#other_way), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in), [rd_in](js-named-calls.rofl.md#rd_in), [result](js-named-calls.rofl.md#result), [th](js-named-calls.rofl.md#th), [thing](js-named-calls.rofl.md#thing), [twin_of](js-named-calls.rofl.md#twin_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [counted](js-prototypes.rofl.md#counted), [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn), [new_said](js-prototypes.rofl.md#new_said), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [store_sym](js-surface.rofl.md#store_sym)
- from js-taint, in the taint: [carries](js-taint.rofl.md#carries)
- from js-text, in the code: [typeof_test](js-text.rofl.md#typeof_test)
- from js-text, in the main: [adds](js-text.rofl.md#adds), [gives_el](js-text.rofl.md#gives_el), [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [dead](js-text.rofl.md#dead), [each_of](js-text.rofl.md#each_of), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [global_put](js-text.rofl.md#global_put), [hands](js-text.rofl.md#hands), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [listed_cb](js-text.rofl.md#listed_cb), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [modm](js-text.rofl.md#modm), [of_primitive](js-text.rofl.md#of_primitive), [own_body_call](js-text.rofl.md#own_body_call), [put_often](js-text.rofl.md#put_often), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [sets_this](js-text.rofl.md#sets_this), [setter](js-text.rofl.md#setter), [sup](js-text.rofl.md#sup), [supm](js-text.rofl.md#supm), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of), [under_key](js-text.rofl.md#under_key), [written](js-text.rofl.md#written), [x_pdef](js-text.rofl.md#x_pdef), [x_then](js-text.rofl.md#x_then), [yielded](js-text.rofl.md#yielded)
- from js-types, in the typed: [given](js-types.rofl.md#given), [place](js-types.rofl.md#place)
- from js-walk-container: [box_at](js-walk-container.rofl.md#box_at), [in_box](js-walk-container.rofl.md#in_box)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy), [gives](js-walk-effects.rofl.md#gives), [gives_out](js-walk-effects.rofl.md#gives_out), [handed_at](js-walk-effects.rofl.md#handed_at), [is_host](js-walk-effects.rofl.md#is_host), [made_with](js-walk-effects.rofl.md#made_with), [pkg](js-walk-effects.rofl.md#pkg)
- from js-walk-forms, in the main: [gives_list](js-walk-forms.rofl.md#gives_list)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-language, in the main: [strict](js-walk-language.rofl.md#strict)
- from js-walk-language: [direct](js-walk-language.rofl.md#direct), [framed](js-walk-language.rofl.md#framed), [hangs](js-walk-language.rofl.md#hangs), [kept](js-walk-language.rofl.md#kept), [of](js-walk-language.rofl.md#of), [other_key](js-walk-language.rofl.md#other_key), [plain_t](js-walk-language.rofl.md#plain_t), [returns_own](js-walk-language.rofl.md#returns_own), [spelled](js-walk-language.rofl.md#spelled), [src](js-walk-language.rofl.md#src), [super_call](js-walk-language.rofl.md#super_call), [used_here](js-walk-language.rofl.md#used_here), [walked_list](js-walk-language.rofl.md#walked_list)
- from js-walk-made: [laid_there](js-walk-made.rofl.md#laid_there), [look_below](js-walk-made.rofl.md#look_below), [own_run](js-walk-made.rofl.md#own_run)
- from js-walk-paths: [at_path](js-walk-paths.rofl.md#at_path), [base_t](js-walk-paths.rofl.md#base_t), [by_path](js-walk-paths.rofl.md#by_path), [list_deep](js-walk-paths.rofl.md#list_deep), [not_at](js-walk-paths.rofl.md#not_at), [tok_b](js-walk-paths.rofl.md#tok_b)
- from js-walk-throws: [k_catch](js-walk-throws.rofl.md#k_catch), [sets](js-walk-throws.rofl.md#sets), [settler](js-walk-throws.rofl.md#settler), [tok](js-walk-throws.rofl.md#tok)
- from js-walk-values: [asks_what](js-walk-values.rofl.md#asks_what), [read_open](js-walk-values.rofl.md#read_open)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="lib_instance_returns"></a>`lib_instance_returns`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="call"></a>`call`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="extends"></a>`extends`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="mark"></a>`mark`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="target"></a>`target`
  - <a id="unary"></a>`unary`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- `assigned`(L), in the walk if [`assign`](#assign)(something, L, something).
- `guarded`(U), in the walk if [`guard`](js-concurrency.rofl.md#guard)(U, something, something) in the walk.
- <a id="kept_fn"></a>F is kept if [`kept_in`](js-named-calls.rofl.md#kept_in)(something, F).
- <a id="of_scope"></a>A node is the this of some class if it [is the this of the class](js-prototypes.rofl.md#in_class) some class.
- Each(C) gets at 0 el(C) if [`mapped`](#mapped)(C, something, something).

A node

- is asked run(an invocation C) if all of:
  - C [calls what is at](js-jsx.rofl.md#callee) it;
  - unless [`dead`](js-text.rofl.md#dead)(C);
  - unless [`of_primitive`](js-text.rofl.md#of_primitive)(C);
  - unless [`on_list`](#on_list)(C).
- is asked put(a key K, V) if all of:
  - [`puts`](js-bundles.rofl.md#puts)(it, K, V);
  - K [is asked for](js-jsx.rofl.md#known);
  - unless it [is the this of some class](#of_scope).
- is asked at(a key K, to(a node N)) if all of:
  - N [reads the key](js-bundles.rofl.md#mem) of it K;
  - K [is asked for](js-jsx.rofl.md#known);
  - N [is asked something](js-walk-effects.rofl.md#busy);
  - unless it [is the this of some class](#of_scope).
- is asked at(a key K, to(a node E)) if all of:
  - [`el_mem`](#el_mem)(E, it, K);
  - K [is asked for](js-jsx.rofl.md#known);
  - E [is asked something](js-walk-effects.rofl.md#busy);
  - unless it [is the this of some class](#of_scope).

A node N is asked something either:

1. if [`asker`](js-named-calls.rofl.md#asker)(N) and N [is asked](js-bundles.rofl.md#does) some job;
2. if [`guarded`](js-controlflow.rofl.md#guarded)(N) in the walk and N [is asked](js-bundles.rofl.md#does) some job;
3. if [`back_door`](#back_door)(something, something, N, something) and N [is asked](js-bundles.rofl.md#does) some job.

`asker`(N) either:

1. if a node N [reads the key](js-bundles.rofl.md#mem) of some node some key;
2. if [`el_mem`](#el_mem)(N, something, something);
3. if a node N [is an element of](js-text.rofl.md#elof) some node;
4. if [`hangs`](js-walk-language.rofl.md#hangs)(N, something, something).

A job E hands on a job J either:

1. if all of:
   - a node N [is asked](js-bundles.rofl.md#does) J;
   - [`asker`](js-named-calls.rofl.md#asker)(N);
   - E is to(N);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(N) in the walk;
   - unless [`under_key`](js-text.rofl.md#under_key)(N, something);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(N);
2. if [`asker`](js-named-calls.rofl.md#asker)(N), [`past_guard`](#past_guard)(N, J), and E is to(N);
3. if all of:
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) J;
   - [`returns`](js-dataflow.rofl.md#returns)(C) in the walk;
   - E is rs(C);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C).

`returns`(C), in the walk if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`returns_own`](js-walk-language.rofl.md#returns_own)(F).

A job N hands on a job J either:

1. if all of:
   - a node C [is asked within](#inner) some frame and J;
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, something, something);
   - N is fr(C);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C);
2. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) W and J;
   - [`binds`](#binds)(B);
   - N is fm(B, W);
3. if B [is asked with no call at hand](#loose) J, [`binds`](#binds)(B), and N is fm(B, `loose`).

<a id="binds"></a>`binds`(B) either:

1. if [`captures`](#captures)(B, something, something, something, something);
2. if [`captures_this`](#captures_this)(B, something, something).

Ks(X, K) hands on a job J if [`lands_key`](#lands_key)(X, K, T) and a job T [hands on](js-named-calls.rofl.md#jobs) J.

<a id="lands_key"></a>`lands_key`(X, K, T) if all of:
  - [`keyed`](js-text.rofl.md#keyed)(key(X, K), T);
  - key(X, K) [comes from the call](#from_call) some node;
  - unless [`prim_place`](#prim_place)(key(X, K)).

Ob(an object O, a place P) hands on back(T) if O [is asked of the object](js-walk-language.rofl.md#of) P and back(T).

> what is done where the job came from is done to what it landed on

A node E is asked a job J either:

1. if [`lands`](js-dataflow.rofl.md#lands)(E, T) in the walk and a job T [hands on](js-named-calls.rofl.md#jobs) J;
2. if [`lands`](js-dataflow.rofl.md#lands)(E, back(T)) in the walk and J is back(T).

A job N hands on a job E either:

1. if [`meets`](#meets)(something, something, back(T)), N is back(T), and E is back(T);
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

A node X is asked a job N either:

1. if all of:
   - a node U [is an element of](js-text.rofl.md#elof) X;
   - U [is asked something](js-walk-effects.rofl.md#busy);
   - [`elof_at`](js-text.rofl.md#elof_at)(U, K);
   - N is at(nth(K), to(U));
2. if all of:
   - [`each_of`](js-text.rofl.md#each_of)(U, F, I);
   - a node U [is asked](js-bundles.rofl.md#does) N;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - [`elem`](js-jsx.rofl.md#elem)(Y, X);
3. if all of:
   - a node E [is the value of](js-bundles.rofl.md#takes) X;
   - E [is asked](js-bundles.rofl.md#does) N;
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
4. if a node E [is the value of](js-bundles.rofl.md#takes) X and [`past_guard`](#past_guard)(E, N);
5. if [`brings`](#brings)(E, X) and a node E [is asked](js-bundles.rofl.md#does) N.

<a id="brings"></a>`brings`(E, X) if [`imp`](js-text.rofl.md#imp)(E, X) and [`whole`](js-callgraph.rofl.md#whole)(X) in the walk.

A node is asked a job J if all of:
  - [`same`](js-libraries.rofl.md#same)(C, it);
  - a node C [is asked](js-bundles.rofl.md#does) J;
  - unless [`k_catch`](js-walk-throws.rofl.md#k_catch)(C).

`whole`(X), in the walk either:

1. if X [is a function](js-text.rofl.md#is_fn);
2. if X [stands as a class](js-prototypes.rofl.md#cls);
3. if [`modm`](js-text.rofl.md#modm)(X, something, something);
4. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(X);
5. if [`new_at`](js-jsx.rofl.md#new_at)(X).

> THE ARGUMENT

<a id="socket"></a>F is asked of its argument at an index I a job J if all of:
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - a node E [is asked](js-bundles.rofl.md#does) J;
  - unless [`keeper_fn`](#keeper_fn)(F);
  - unless E [is no object](#no_object);
  - unless [`no_call`](#no_call)(E);
  - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk.

> `typeof x === 'function' ? x(el) : use(x)`: there x is any thing but a function,
> and no call runs it

F is asked of its argument at an index I a job J if all of:
  - [`no_call`](#no_call)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - a node E [is asked](js-bundles.rofl.md#does) J;
  - [`of_a_thing`](#of_a_thing)(J);
  - unless [`keeper_fn`](#keeper_fn)(F);
  - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk.

<a id="no_call"></a>`no_call`(U) either:

1. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "function", `yes`);
   - [`holds_at`](#holds_at)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File);
2. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "function", `no`);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
3. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `yes`);
   - [`holds_at`](#holds_at)(N, G, `truthy`);
   - [`named_within`](#named_within)(U, N, Name, File);
4. if all of:
   - [`typeof_test`](js-text.rofl.md#typeof_test)(G, Name, File, "object", `no`);
   - [`holds_at`](#holds_at)(N, G, `falsy`);
   - [`named_within`](#named_within)(U, N, Name, File).

<a id="of_a_thing"></a>`of_a_thing`(N) either:

1. if all of:
   - [`no_call`](#no_call)(E);
   - a node E [is asked](js-bundles.rofl.md#does) at(K, T);
   - N is at(K, T);
2. if all of:
   - [`no_call`](#no_call)(E);
   - a node E [is asked](js-bundles.rofl.md#does) put(K, V);
   - N is put(K, V);
3. if all of:
   - [`no_call`](#no_call)(E);
   - a node E [is asked](js-bundles.rofl.md#does) N;
   - N [is a job of its own](js-walk-throws.rofl.md#tok).

F is asked of its argument at an index I a job J either:

1. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`past_guard`](#past_guard)(E, J);
   - unless [`keeper_fn`](#keeper_fn)(F);
   - unless a node E [is no object](#no_object);
2. if all of:
   - a node E [is no object](#no_object);
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - E [is asked](js-bundles.rofl.md#does) what(A);
   - J is what(A);
   - unless [`keeper_fn`](#keeper_fn)(F).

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
2. if [`length_test`](#length_test)(G, Name, File, something, something) and [`holds_at`](#holds_at)(N, G, something).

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
2. if [`length_test`](#length_test)(G, something, something, something, something).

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
   - [`nth`](#nth)(G, 0, O);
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

<a id="by_fn_kind"></a>`by_fn_kind`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, something, `async_fn`) in the walk.

> what is tested, by how it is written: `x`, `x.k`, `this.k`

<a id="kind_of"></a>`kind_of`(O) if [`kind_test`](#kind_test)(something, O, something).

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

<a id="tests_ref"></a>`tests_ref`(N, B, K, File) if all of:
  - [`tested_at`](#tested_at)(N, G, something);
  - [`kind_test`](#kind_test)(G, O, something);
  - [`test_ref`](#test_ref)(O, B, K, File).

<a id="ref_within"></a>`ref_within`(U, N, B, K, File) if all of:
  - [`tests_ref`](#tests_ref)(N, B, K, File);
  - [`inside`](#inside)(N, U);
  - [`ref_of`](#ref_of)(U, B, K, File).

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
   - a node U [is asked](js-bundles.rofl.md#does) run(C);
   - N is run(C);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`by_fn_kind`](#by_fn_kind)(U);
3. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - a node U [is asked](js-bundles.rofl.md#does) run_on(O, C);
   - N is run_on(O, C);
   - unless [`of_a_kind`](#of_a_kind)(U);
   - unless [`by_fn_kind`](#by_fn_kind)(U);
4. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - a node U [is asked](js-bundles.rofl.md#does) own(O, T);
   - N is own(O, T).

A job N is a door either:

1. if [`past_guard`](#past_guard)(U, gd(U)) and N is gd(U);
2. if [`past_guard`](#past_guard)(U, gd(U)) and N is gu(U).

A job N hands on a job E either:

1. if [`past_guard`](#past_guard)(U, gd(U)), N is gd(U), and E is gu(U);
2. if all of:
   - [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk;
   - a node U [is asked](js-bundles.rofl.md#does) E;
   - N is gu(U).

<a id="door"></a>`door`(gd(U), gu(U), U) if [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk.

<a id="let_in"></a>`let_in`(CD, U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, X) in the walk and a class CD [is said to stand on](#above_said) a class X.

<a id="kept_out"></a>`kept_out`(CD, U) if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, X) in the walk and a class CD [is said to stand on](#above_said) a class X.

> a class of the host, `e instanceof Error`: a class of the code is one where it stands on a class the code does not hold

`of_all` includes "Object", "Function", "Array".

<a id="host_door"></a>`host_door`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, host(something)) in the walk.

<a id="not_host"></a>`not_host`(U, Name) if [`guard`](js-concurrency.rofl.md#guard)(U, `falsy`, host(Name)) in the walk.

<a id="host_class"></a>`host_class`(CD) if all of:
  - a class CD [is said to stand on](#above_said) a class X;
  - [`extends`](#extends)(X, something);
  - unless [the super](js-dataflow.rofl.md#super_of) of X is some class.

`kept_out`(CD, U) if all of:
  - [`not_host`](#not_host)(U, Name);
  - a node X [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`extends`](#extends)(Y, X);
  - a class CD [is said to stand on](#above_said) a class Y.

`has_methods` includes "object", "function".

F is asked of its argument at an index I a job J if [`at_keeper`](#at_keeper)(F, I, J) and [`outside`](js-concurrency.rofl.md#outside)(J) in the walk.

<a id="at_keeper"></a>`at_keeper`(F, I, J) either:

1. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - a node E [is asked](js-bundles.rofl.md#does) a job J;
   - [`keeper_fn`](#keeper_fn)(F);
   - unless E [is no object](#no_object);
   - unless [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
2. if all of:
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - [`past_guard`](#past_guard)(E, J);
   - [`keeper_fn`](#keeper_fn)(F);
   - unless a node E [is no object](#no_object).

`outside`(T), in the walk if [`at_keeper`](#at_keeper)(something, something, T) and a job T [is a door](js-walk-paths.rofl.md#tok_b).

`outside`(run(C)), in the walk if [`at_keeper`](#at_keeper)(something, something, run(C)).

`outside`(run_on(O, C)), in the walk if [`at_keeper`](#at_keeper)(something, something, run_on(O, C)).

`outside`(at(K, T)), in the walk if [`at_keeper`](#at_keeper)(something, something, at(K, T)).

`outside`(back(T)), in the walk if [`at_keeper`](#at_keeper)(something, something, back(T)).

`outside`(put(K, V)), in the walk if [`at_keeper`](#at_keeper)(something, something, put(K, V)).

A node X is asked a job N either:

1. if all of:
   - as(F, I) [is a job of its own](js-walk-throws.rofl.md#tok);
   - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
   - N is as(F, I);
   - unless F [is kept](#kept_fn);
   - unless [`at_path`](js-walk-paths.rofl.md#at_path)(X, F, I);
2. if all of:
   - [`passes`](js-fields.rofl.md#passes)(F, I, N) in the walk;
   - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I X.

`passes`(F, I, N), in the walk either:

1. if all of:
   - F [is asked of its argument](#socket) at an index I run(C);
   - F [is kept](#kept_fn);
   - N is run(C);
   - unless [`own_run`](js-walk-made.rofl.md#own_run)(F, C);
2. if all of:
   - F [is asked of its argument](#socket) at an index I run_on(O, C);
   - F [is kept](#kept_fn);
   - N is run_on(O, C);
3. if all of:
   - F [is asked of its argument](#socket) at an index I at(K, T);
   - F [is kept](#kept_fn);
   - N is at(K, T);
4. if all of:
   - F [is asked of its argument](#socket) at an index I back(T);
   - F [is kept](#kept_fn);
   - N is back(T);
5. if all of:
   - F [is asked of its argument](#socket) at an index I put(K, V);
   - F [is kept](#kept_fn);
   - N is put(K, V).

Declared as facts:

- <a id="of_all"></a>`of_all` — rows in this file
- <a id="has_methods"></a>`has_methods` — rows in this file

> A FUNCTION HANDED TO AN OBJECT AND RUN BY ITS BODY. The class keeps a function of its own in a field (`this._event = cb => ..`).
> What is handed to that function on the object O is run, inside the body, by O: `run_on(O, C)`.

`kept_in`(X, F) if a class X [keeps](js-walk-language.rofl.md#kept) some key and F, and F [is a function](js-text.rofl.md#is_fn).

<a id="in_own_body"></a>`in_own_body`(C, CD) either:

1. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, something) in the walk;
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, something) in the walk;
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
3. if [`own_body_call`](js-text.rofl.md#own_body_call)(C, CD);
4. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [is an element of](js-text.rofl.md#elof) a node X;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk;
5. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [is the value of](js-bundles.rofl.md#takes) a node X;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk.

`own_run`(F, C) if [`own_run_in`](#own_run_in)(F, C, something).

<a id="own_run_in"></a>`own_run_in`(F, C, CD) if all of:
  - [`kept_in`](js-named-calls.rofl.md#kept_in)(X, F);
  - a class CD [is said to stand on](#above_said) a class X;
  - [`in_own_body`](#in_own_body)(C, CD).

<a id="ran"></a>`ran`(O, X, F) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) key(a class Y, a key K) and T;
  - Y [keeps](js-walk-language.rofl.md#kept) K and F;
  - F [is kept](#kept_fn);
  - [`jobs_in`](#jobs_in)(T, run(X)).

A node is asked run_on(O, C) if all of:
  - F [is asked of its argument](#socket) at an index I run(C);
  - [`own_run_in`](#own_run_in)(F, C, CD);
  - [`ran`](#ran)(O, X, F);
  - [`may_hold`](#may_hold)(O, CD);
  - an invocation X [gets](js-jsx.rofl.md#arg) at I it.

<a id="ran_on"></a>`ran_on`(O, C, B) either:

1. if a node B [is asked](js-bundles.rofl.md#does) run_on(O, C) and B [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`met`](#met)(B, T);
   - [`jobs_in`](#jobs_in)(T, run_on(O, C));
   - unless B [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(B).

`runs`(C, B), in the walk if [`ran_on`](#ran_on)(something, C, B).

> and what the body hands it comes from the calls made on O

<a id="enter"></a>`enter`(O, X, par(B, I)) if all of:
  - B [is asked of its argument](#socket) at an index I some job;
  - [`ran_on`](#ran_on)(O, C, B);
  - an invocation C [gets](js-jsx.rofl.md#arg) at I a node X.

A job N hands on a job J either:

1. if all of:
   - B [is asked of its argument](#socket) at an index I J;
   - [`run_by_object`](#run_by_object)(B);
   - B [is kept](#kept_fn);
   - N is par(B, I);
2. if all of:
   - [`asked_param`](#asked_param)(B, I);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is as(B, I);
3. if all of:
   - B [is asked of its argument](#socket) at an index I run(C);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is run(C);
   - unless B [is kept](#kept_fn);
4. if all of:
   - B [is asked of its argument](#socket) at an index I run_on(O, C);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is run_on(O, C);
   - unless B [is kept](#kept_fn).

<a id="run_by_object"></a>`run_by_object`(B) if [`ran_on`](#ran_on)(something, something, B).

<a id="asked_param"></a>`asked_param`(B, I) if B [is asked of its argument](#socket) at an index I some job, unless B [is kept](#kept_fn).

`plain_t`(par(B, I)) if [`enter`](#enter)(something, something, par(B, I)).

<a id="into"></a>`into`(O, M, I, T) if [`enter`](#enter)(O, X, T) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

`into`(O, N, L, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_inside`](#hands_inside)(something, M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

> inside the body the job stays with the object, `own(O, T)`, till it comes to a parameter of one of the object's methods

<a id="keeper_fn"></a>`keeper_fn`(M) either:

1. if all of:
   - [`kept_in`](js-named-calls.rofl.md#kept_in)(X, something);
   - a class X [holds for its objects](js-prototypes.rofl.md#field) some key and M;
   - M [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`kept_in`](js-named-calls.rofl.md#kept_in)(X, something);
   - a class B [is said to stand on](#above_said) a class X;
   - B [holds for its objects](js-prototypes.rofl.md#field) some key and M;
   - M [is a function](js-text.rofl.md#is_fn).

> (`super.fire(e)` of one class below is not what another class below, or the base itself, was handed: the object is of the
> class the call stands in)

<a id="hands_super"></a>`hands_super`(M, I, X, CD) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk;
  - [`keeper_fn`](#keeper_fn)(M);
  - C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - [`super_in`](#super_in)(N, CD).

<a id="super_in"></a>`super_in`(N, CD) if [`super_stands`](#super_stands)(something, N, something, CD).

<a id="super_stands"></a>`super_stands`(M, N, S, CD) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node S;
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M.

`into`(O, N, L, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_super`](#hands_super)(M, I, X, CD);
  - [`may_hold`](#may_hold)(O, CD);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

<a id="given_own"></a>`given_own`(O, Y, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_super`](#hands_super)(M, I, Y, CD);
  - [`may_hold`](#may_hold)(O, CD);
  - unless [`a_param`](#a_param)(Y).

`given_own`(O, Y, T) if [`enter`](#enter)(O, Y, T), unless [`a_param`](#a_param)(Y).

`given_own`(O, Y, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_inside`](#hands_inside)(something, M, I, Y);
  - unless [`a_param`](#a_param)(Y).

`given_own`(O, X, T) if all of:
  - [`given_own`](#given_own)(O, Y, T);
  - [`to_own`](#to_own)(Y);
  - a node Y [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="to_own"></a>`to_own`(Y) either:

1. if a node Y [is the value of](js-bundles.rofl.md#takes) a node X and [`of_own`](#of_own)(X);
2. if a node Y [is the value of](js-bundles.rofl.md#takes) a node X and [`to_own`](#to_own)(X).

A node is asked own(O, T) if all of:
  - [`given_own`](#given_own)(O, it, T);
  - unless [`of_own`](#of_own)(it);
  - unless [`to_own`](#to_own)(it).

> (`super.fire(this.waiting.shift())`: what waits in this very object, not in every object of the class)

`need`(O, K, T) if all of:
  - [`given_own`](#given_own)(O, X, T);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, K) in the walk;
  - [`may_hold`](#may_hold)(O, CD).

`into`(O, M, I, T) if [`at_keeper`](#at_keeper)(M, I, own(O, T)).

<a id="owned"></a>`owned`(E, T) if a node E [is asked](js-bundles.rofl.md#does) own(something, T) and [`born`](js-named-calls.rofl.md#born)(E).

A node is asked a job J if [`owned`](#owned)(it, T) and a job T [hands on](js-named-calls.rofl.md#jobs) J.

`born`(E) either:

1. if [`new_at`](js-jsx.rofl.md#new_at)(E);
2. if [`has`](js-jsx.rofl.md#has)(E, something, something);
3. if [`elem`](js-jsx.rofl.md#elem)(E, something);
4. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(E);
5. if E [is a function](js-text.rofl.md#is_fn);
6. if E [stands as a class](js-prototypes.rofl.md#cls);
7. if [`spread`](js-jsx.rofl.md#spread)(E, something).

<a id="a_param"></a>`a_param`(X) if [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk.

`fed`(o(X, W, E), M, I, T) if [`into`](#into)(o(X, W, E), M, I, T).

`carries`(M), in the walk if [`into`](#into)(something, M, something, something).

`bound`(M) if [`carries`](js-taint.rofl.md#carries)(M) in the walk.

A node is asked a job J if F [is asked of its argument](#socket) at an index I J and [`hands`](js-text.rofl.md#hands)(F, I, it).

> `(...xs) => all(xs)`: the list of the rest is a list like any other, and holds what each call hands from there on

`born`(U) if [`rest`](js-text.rofl.md#rest)(U, something, something).

`thing`(U) if [`rest`](js-text.rofl.md#rest)(U, something, something).

`has_k`(U, `each`) if [`rest`](js-text.rofl.md#rest)(U, something, something).

`lands`(X, T), in the walk either:

1. if all of:
   - [`asked`](#asked)(U, `each`, T);
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - I >= P;
2. if all of:
   - [`asked`](#asked)(U, nth(K), T);
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an index I is P + K;
   - an invocation C [gets](js-jsx.rofl.md#arg) at I a node X.

> WHERE A PLACE TAKES ITS VALUE FROM, inside the class: a place is what a function gives back, or a key of a class

Ret(F) is filled from a node E if F [gives back](js-text.rofl.md#ret) E.

Key(a class Y, a key K) is filled from a node V if Y [keeps](js-walk-language.rofl.md#kept) K and V.

A place

- is filled from a node X if it [is filled from](js-walk-language.rofl.md#src) a node E and E [is the value of](js-bundles.rofl.md#takes) X.
- is filled from a node Y if it [is filled from](js-walk-language.rofl.md#src) a node E and [`back_to`](#back_to)(E, Y).

> a method called on `this`, or `super(..)`: its parameter is what that call hands
> What a class below hands up, `super(new Keyed())`, is in the field of its own objects, and not of every object of the class

A place N is filled from a node X either:

1. if all of:
   - [`filled_in`](#filled_in)(K, L, M, I);
   - [`hands_inside`](#hands_inside)(B, M, I, X);
   - a class K [stands on](#above) a class B;
   - N is key(K, L);
2. if [`heir_fills`](#heir_fills)(B, L, X) and N is key(B, L).

`place`(B, L), in the walk if [`heir_fills`](#heir_fills)(B, L, something).

<a id="heir_fills"></a>`heir_fills`(B, L, X) if all of:
  - [`filled_in`](#filled_in)(K, L, M, I);
  - [`hands_inside`](#hands_inside)(B, M, I, X);
  - a class B [stands on](#above) a class K.

<a id="filled_in"></a>`filled_in`(K, L, M, I) if all of:
  - key(K, L) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - M [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="hands_inside"></a>`hands_inside`(B, M, I, X) if all of:
  - [`on_this`](#on_this)(S, B);
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - an invocation S [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="on_this"></a>`on_this`(S, B) either:

1. if all of:
   - [`sup`](js-text.rofl.md#sup)(S);
   - G [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node S;
   - a class B [is built by](js-prototypes.rofl.md#ctor) G;
2. if an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N and [`own_key`](js-dataflow.rofl.md#own_key)(B, N, something) in the walk.

A class X keeps K and V either:

1. if all of:
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) X;
   - [`puts`](js-bundles.rofl.md#puts)(T, K, V);
   - unless [`laid_there`](js-walk-made.rofl.md#laid_there)(V);
2. if X [holds for its objects](js-prototypes.rofl.md#field) K and V, unless V [is a function](js-text.rofl.md#is_fn);
3. if all of:
   - X [holds for its objects](js-prototypes.rofl.md#field) K and V;
   - V [is a function](js-text.rofl.md#is_fn);
   - unless V [is a member of a class](js-prototypes.rofl.md#member_fn).

A node M is a member of a class either:

1. if some node [is the this of](js-text.rofl.md#this_of) M, and some class [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if [`a_ctor`](#a_ctor)(M).

<a id="a_ctor"></a>`a_ctor`(M) if some class [is built by](js-prototypes.rofl.md#ctor) M.

M is a member of a class if some class [has the open method](js-dataflow.rofl.md#class_method) M.

<a id="back_to"></a>`back_to`(C, X) either:

1. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_back`](#gives_back)(F, I);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - unless a node F [is a plain value](#prim_at);
2. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - unless C [runs through](js-named-calls.rofl.md#invokes) some node by some name.

> `f.call(o)` gives back o where f gives back its `this`

`back_to`(C, R) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
  - an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by some name;
  - C [passes](js-dataflow.rofl.md#arg_at) a node R at 0.

<a id="gives_back"></a>`gives_back`(F, I) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless E [is no object](#no_object);
  - unless [`by_fn_kind`](#by_fn_kind)(E);
  - unless [`by_list`](#by_list)(E).

> `isAsync(f) ? asyncify(f) : f`: the argument comes back only where it is of that kind, so each call has a door of its own to it

<a id="some_back"></a>`some_back`(F, I, How) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`guard`](js-concurrency.rofl.md#guard)(E, How, `async_fn`) in the walk.

<a id="back_door"></a>`back_door`(X, bk(C, How), C, How) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`some_back`](#some_back)(F, I, How);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

> `Array.isArray(v) ? v[0] : v`: a list does not come back, and any other thing does

<a id="by_list"></a>`by_list`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, something, `list`) in the walk.

<a id="back_but"></a>`back_but`(F, I, How) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`guard`](js-concurrency.rofl.md#guard)(E, How, `list`) in the walk;
  - unless E [is no object](#no_object).

`back_door`(X, bl(C, How), C, How) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`back_but`](#back_but)(F, I, How);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="list_door"></a>`list_door`(bl(C, How), How) if [`back_door`](#back_door)(something, bl(C, How), C, How).

Gd(U) holds work if [`list_door`](#list_door)(U, something) and gu(U) [holds work](js-named-calls.rofl.md#full).

<a id="j_lit"></a>`j_lit`(gd(U), gu(U)) if [`list_door`](#list_door)(U, `falsy`) and gu(U) [holds work](js-named-calls.rofl.md#full).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](#doors_in) U;
   - [`list_door`](#list_door)(U, `falsy`);
   - N is gu(U);
   - unless [`array`](#array)(E);
2. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](#doors_in) U;
   - [`list_door`](#list_door)(U, `truthy`);
   - [`array`](#array)(E);
   - N is gu(U);
3. if all of:
   - [`fn_came`](#fn_came)(E, T);
   - a job T [holds the door](#doors_in) U;
   - [`list_door`](#list_door)(U, `falsy`);
   - N is gu(U).

<a id="class_door"></a>`class_door`(CD, T, U) if all of:
  - [`class_at`](#class_at)(CD, T);
  - a job T [holds the door](#doors_in) U;
  - [`list_door`](#list_door)(U, `falsy`).

<a id="open_h"></a>`open_h`(O, gu(U)) if all of:
  - [`open_h`](#open_h)(O, T);
  - a job T [holds the door](#doors_in) U;
  - [`list_door`](#list_door)(U, `falsy`).

A node is asked gd(U) if [`back_door`](#back_door)(it, U, C, something) and a node C [is asked something](js-walk-effects.rofl.md#busy).

<a id="at_door"></a>`at_door`(gd(U), U, C) if [`back_door`](#back_door)(something, U, C, something) and a node C [is asked something](js-walk-effects.rofl.md#busy).

A job T is a door either:

1. if [`at_door`](#at_door)(T, something, something);
2. if [`at_door`](#at_door)(something, U, something) and T is gu(U).

Gu(U) hands on a job J if [`at_door`](#at_door)(something, U, C) and a node C [is asked](js-bundles.rofl.md#does) J.

<a id="doors_in"></a>A job holds the door U if [`at_door`](#at_door)(it, U, something).

> `append(parent, ...children)` that gives back `children[0]`: each call its own argument

`gives_back`(F, I) if ret(F) [is filled from](js-walk-language.rofl.md#src) a node E and [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, I) in the walk.

`rest_at`(E, F, I), in the walk if all of:
  - [`elof_at`](js-text.rofl.md#elof_at)(E, K);
  - a node E [reads a key of](js-structure.rofl.md#object_of) a node U;
  - [`rest`](js-text.rofl.md#rest)(U, F, P);
  - I is P + K.

`gives_self`(F) if ret(F) [is filled from](js-walk-language.rofl.md#src) a node T and T [is the this of](js-text.rofl.md#this_of) F.

> what such a source is: a field of `this`, a run of a field of `this`, a parameter, another call, or a thing by itself

<a id="from_field"></a>`from_field`(P, K) if a place P [is filled from](js-walk-language.rofl.md#src) a node E and [`own_key`](js-dataflow.rofl.md#own_key)(something, E, K) in the walk.

<a id="from_run"></a>`from_run`(P, K) if all of:
  - a place P [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, K) in the walk.

<a id="from_param"></a>`from_param`(N, M, I) either:

1. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, M, I);
   - M [is a member of a class](js-prototypes.rofl.md#member_fn);
   - N is key(A, K);
   - unless E [is no object](#no_object);
2. if all of:
   - [`ctorp`](js-text.rofl.md#ctorp)(X, K, I);
   - a class X [is built by](js-prototypes.rofl.md#ctor) M;
   - N is key(X, K).

> `constructor(name: string) { this.name = name }`: of each object its own argument, and only which string it is

<a id="text_param"></a>`text_param`(key(A, K), M, I) if all of:
  - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - M [is a member of a class](js-prototypes.rofl.md#member_fn);
  - E [is no object](#no_object).

<a id="from_call"></a>A place X comes from the call E either:

1. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - X is key(A, K);
   - unless [`of_own`](#of_own)(N);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - X is ret(F);
   - unless [`of_own`](#of_own)(N);
   - unless [`of_own`](#of_own)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E).

> (`return xs.reduce((a, f) => f(a), v)`: the parameter is that of a function written inside)

Ret(F) comes from the call E if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) E;
  - [`by_param`](#by_param)(E, G);
  - [`inside`](#inside)(F, G);
  - unless [`by_param`](#by_param)(E, F).

> what a function gives back may hang on its parameter: `return p.x`, `return p()`, `return p.k()`, straight or through a call

`is_param`(X, F, I), in the walk either:

1. if [`param`](js-named-calls.rofl.md#param)(X, F, I);
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

<a id="by_param"></a>`by_param`(E, F) either:

1. if an invocation E [runs the parameter](#inner_call) of F at some index;
2. if all of:
   - an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
3. if a node E [reads the key](js-bundles.rofl.md#mem) of a node X some key and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

<a id="via"></a>`via`(F, I, Y) either:

1. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
   - Y is `run`;
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - K [is asked for](js-jsx.rofl.md#known);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is call(K);
3. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - K [is asked for](js-jsx.rofl.md#known);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is read(K);
4. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`via`](#via)(G, L, Y);
   - E [gets](js-jsx.rofl.md#arg) at an index L a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> the same where the method hands `this` on: `return reader.readObservable(this)`

<a id="own_via"></a>`own_via`(M, W) if all of:
  - ret(M) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
  - [`via`](#via)(G, L, W);
  - E [gets](js-jsx.rofl.md#arg) at an index L a node T;
  - T [is the this of](js-text.rofl.md#this_of) M.

> the same where it is a method of what a field of `this` holds: `return this.inner.path()`, `return this.inner.size`

<a id="own_thru"></a>`own_thru`(M, K, Y) either:

1. if all of:
   - ret(M) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - K2 [is asked for](js-jsx.rofl.md#known);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is call(K2);
   - unless [`from_keeper`](#from_keeper)(E, something, something, something);
2. if all of:
   - ret(M) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - K2 [is asked for](js-jsx.rofl.md#known);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is read(K2);
   - unless [`own_in`](#own_in)(something, E, something, something).

<a id="thru"></a>`thru`(E) either:

1. if a node E [reads the key](js-bundles.rofl.md#mem) of a node X some key and [`own_key`](js-dataflow.rofl.md#own_key)(something, X, something) in the walk;
2. if an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N and [`thru`](#thru)(N).

<a id="from_new"></a>`from_new`(P, E) if a place P [is filled from](js-walk-language.rofl.md#src) a node E and [`new_at`](js-jsx.rofl.md#new_at)(E).

<a id="from_else"></a>`from_else`(N, E) either:

1. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - N is key(A, K);
   - unless E [is the value of](js-bundles.rofl.md#takes) some node;
   - unless E [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`new_at`](js-jsx.rofl.md#new_at)(E);
   - unless E [is the this of](js-text.rofl.md#this_of) some function;
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - N is ret(F);
   - unless E [is the value of](js-bundles.rofl.md#takes) some node;
   - unless E [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`new_at`](js-jsx.rofl.md#new_at)(E);
   - unless E [is the this of](js-text.rofl.md#this_of) some function;
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E);
   - unless [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, something) in the walk;
   - unless [`by_key`](js-named-calls.rofl.md#by_key)(E);
3. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - G differs from F;
   - N is ret(F);
4. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - N is key(A, K);
   - unless G [is a member of a class](js-prototypes.rofl.md#member_fn);
5. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [is no object](#no_object);
   - N is key(A, K);
   - unless [`of_param`](#of_param)(E);
6. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [is no object](#no_object);
   - N is ret(F);
   - unless [`param`](js-named-calls.rofl.md#param)(E, F, something).

<a id="of_param"></a>`of_param`(E) if [`param`](js-named-calls.rofl.md#param)(E, something, something).

<a id="of_own"></a>`of_own`(N) if [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

> A GENERATOR GIVES BACK A LIST: what is done with an element of it is done with what is yielded, `gv(M)`, and where that is a
> field of its object, with the field of the very object it is run on: `for (const e of this.map.values()) yield e.value`

Gv(F) is filled from a node E if [`yielded`](js-text.rofl.md#yielded)(F, E).

`bound`(F) if [`from_field`](#from_field)(gv(F), something).

`returns_own`(F) if [`from_field`](#from_field)(gv(F), something).

An object is asked of the object gv(F) and ea(a job J) if all of:
  - it [is asked of the object](js-walk-language.rofl.md#of) ret(F) and J;
  - [`yielded`](js-text.rofl.md#yielded)(F, something);
  - [`asks_el`](#asks_el)(J).

> `yield [e.uri, e.value]`: each place of what is yielded is a place too, `gp(M, I)`, and what is done with it is asked of the object walked

Gp(F, I) is filled from a node E if [`yielded`](js-text.rofl.md#yielded)(F, X) and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, E) in the walk.

`bound`(F) if [`from_field`](#from_field)(gp(F, something), something).

`returns_own`(F) if [`from_field`](#from_field)(gp(F, something), something).

An object is asked of the object gp(F, I) and J if all of:
  - it [is asked of the object](js-walk-language.rofl.md#of) gv(F) and T;
  - [`own_place`](#own_place)(F, I);
  - [`at_place`](#at_place)(T, I, J).

<a id="own_place"></a>`own_place`(F, I) if [`from_field`](#from_field)(gp(F, I), something).

<a id="at_place"></a>`at_place`(T, I, J) if all of:
  - some object [is asked of the object](js-walk-language.rofl.md#of) gv(F) and T;
  - [`own_place`](#own_place)(F, I);
  - T [asks the key](#j_at) nth(I) or `each` and J.

<a id="own_part"></a>`own_part`(X, E) if all of:
  - [`yielded`](js-text.rofl.md#yielded)(something, X);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(X, something, E) in the walk;
  - [`of_own`](#of_own)(E).

<a id="yields_free"></a>`yields_free`(F, E) if all of:
  - [`yielded`](js-text.rofl.md#yielded)(F, E);
  - E neither [calls what is at](js-jsx.rofl.md#callee) some node nor [is the this of](js-text.rofl.md#this_of) some function;
  - unless a node E [is the value of](js-bundles.rofl.md#takes) some node;
  - unless [`new_at`](js-jsx.rofl.md#new_at)(E);
  - unless [`of_own`](#of_own)(E);
  - unless [`of_param`](#of_param)(E);
  - unless [`by_param`](#by_param)(E, something);
  - unless [`thru`](#thru)(E).

A node is asked ea(a job J) if [`yields_free`](#yields_free)(F, it), F [hands out](#out) J, and [`takes_el`](#takes_el)(J).

> a function whose result or whose writes depend on the object it is run on

`bound`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`from_param`](#from_param)(something, F, something);
4. if [`text_param`](#text_param)(something, F, something);
5. if [`own_via`](#own_via)(F, something);
6. if [`own_thru`](#own_thru)(F, something, something).

> THE RESULT: what does not depend on the object goes to the source at once

An invocation C is asked of its result J either:

1. if all of:
   - C [is asked](js-bundles.rofl.md#does) J;
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`under_key`](js-text.rofl.md#under_key)(C, something);
2. if C [is asked](js-bundles.rofl.md#does) J and [`reads`](#reads)(C).

<a id="reads"></a>`reads`(N) if all of:
  - [`settled`](js-jsx.rofl.md#settled)(N, F);
  - F [is a getter](js-named-calls.rofl.md#getter);
  - [`a_mem`](#a_mem)(N).

<a id="a_mem"></a>`a_mem`(N) if a node N [reads the key](js-bundles.rofl.md#mem) of some node some key.

A node is asked a job J if all of:
  - a node C [is asked](js-bundles.rofl.md#does) J;
  - [`back_to`](#back_to)(C, it);
  - unless [`put_back`](#put_back)(C, it).

> (of a string only which one it is, and each call its own argument too)
> (which job wants the text is one row, whatever is asked of it)

A node is asked what(X) if [`text_for`](#text_for)(it, T) and [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X).

<a id="text_for"></a>`text_for`(X, T) if all of:
  - [`gives_text`](#gives_text)(F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - C [is asked](js-bundles.rofl.md#does) a job T.

<a id="gives_text"></a>`gives_text`(F, I) either:

1. if [`gives_back`](#gives_back)(F, I) and a node F [is a plain value](#prim_at);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - E [is no object](#no_object).

> `o[k] = revive(o[k])`: what revive hands back of its argument lay there already, so it is not asked of every object revive is given

<a id="put_back"></a>`put_back`(C, Z) if all of:
  - [`assign`](#assign)(S, L, C);
  - an invocation C [gets](js-jsx.rofl.md#arg) at some index a node Z;
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - Z [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - Z [reads a key of](js-structure.rofl.md#object_of) a node Y;
  - X [is the value of](js-bundles.rofl.md#takes) a node D;
  - Y [is the value of](js-bundles.rofl.md#takes) D.

A job N hands on a job J either:

1. if all of:
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) J;
   - [`free`](js-named-calls.rofl.md#free)(J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is rt(F);
   - unless a node F [is a plain value](#prim_at);
   - unless [`copy_call`](#copy_call)(C, F);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C);
2. if all of:
   - [`prim_from`](#prim_from)(F, T);
   - [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X);
   - N is rt(F);
   - J is what(X).

<a id="prim_from"></a>`prim_from`(F, T) either:

1. if all of:
   - a node F [is a plain value](#prim_at);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) T;
2. if all of:
   - a node F [is a plain value](#prim_at);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - a node C [is asked within](#inner) some frame and T;
3. if a node F [is a plain value](#prim_at) and F [is asked with no call at hand](#loose) T.

Rt(a node F) hands on a job J if all of:
  - F [is asked with no call at hand](#loose) J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - unless F [is a plain value](#prim_at).

<a id="out"></a>F hands out rt(F) if rt(F) [hands on](js-named-calls.rofl.md#jobs) some job.

A node is asked a job J if all of:
  - F [hands out](#out) J;
  - [`from_else`](#from_else)(ret(F), it);
  - unless [`fn_by_kind`](js-named-calls.rofl.md#fn_by_kind)(it).

> a method run on an object may make a new one: `createView() { return new View() }`
> it keeps one job, `lo(F)`: what is asked of whatever F gives back with no call at hand

<a id="made_loose"></a>A node is made with no call at hand by F if [`from_new`](#from_new)(ret(F), it) and F [is asked with no call at hand](#loose) some job.

A node E is asked a job N either:

1. if E [is made with no call at hand by](#made_loose) F and N is lo(F);
2. if all of:
   - E [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) N;
   - [`hung`](#hung)(N).

<a id="hung"></a>`hung`(N) either:

1. if some function [is asked with no call at hand](#loose) run_on(O, C) and N is run_on(O, C);
2. if some function [is asked with no call at hand](#loose) own(O, C) and N is own(O, C).

Lo(F) hands on a job J if all of:
  - some node [is made with no call at hand by](#made_loose) F;
  - F [is asked with no call at hand](#loose) J;
  - [`free`](js-named-calls.rofl.md#free)(J).

Lo(F) is a door if some node [is made with no call at hand by](#made_loose) F.

`free`(N) either:

1. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) at(K, T);
   - N is at(K, T);
2. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) back(T);
   - N is back(T);
3. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) put(K, V);
   - N is put(K, V);
4. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) hrun(M, I);
   - N is hrun(M, I);
5. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) wait(A);
   - N is wait(A);
6. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) run(C);
   - N is run(C);
7. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) what(A);
   - N is what(A);
8. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](#loose) els(T);
   - N is els(T).

> a call whose result a function gives back, and the call that function was run by: the frame
> the frame matters only to a function handed on by that call: it may take things from the function around it

<a id="framy"></a>`framy`(E) if an invocation E [gets](js-jsx.rofl.md#arg) at some index a node B and B [is a function](js-text.rofl.md#is_fn).

<a id="inner"></a>A node E is asked within a frame C and J either:

1. if all of:
   - [`framy`](#framy)(E);
   - ret(F) [comes from the call](#from_call) E;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - C [is asked of its result](js-named-calls.rofl.md#result) J;
   - unless [`other_way`](js-named-calls.rofl.md#other_way)(C, E);
2. if all of:
   - [`framy`](#framy)(E);
   - ret(F) [comes from the call](#from_call) E;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - C [is asked within](#inner) some frame and J;
   - unless [`other_way`](js-named-calls.rofl.md#other_way)(C, E).

<a id="tail"></a>`tail`(F, E) if ret(F) [comes from the call](#from_call) E, unless [`framy`](#framy)(E).

<a id="handed"></a>`handed`(F, rt(F)) if [`tail`](#tail)(F, something) and rt(F) [hands on](js-named-calls.rofl.md#jobs) some job.

A node E is asked within a frame N and J either:

1. if [`handed`](#handed)(F, J), [`tail`](#tail)(F, E), and N is `none`;
2. if all of:
   - F [is asked with no call at hand](#loose) J;
   - ret(F) [comes from the call](#from_call) E;
   - [`framy`](#framy)(E);
   - N is `none`;
3. if all of:
   - F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and J;
   - ret(F) [comes from the call](#from_call) E;
   - N is `none`.

Rt(a node F) hands on a job J if all of:
  - a node C [is asked within](#inner) some frame and J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - unless F [is a plain value](#prim_at);
  - unless [`copy_call`](#copy_call)(C, F);
  - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C).

F hands out a job J if F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and J.

A node is asked a job J if F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and J, and [`from_new`](#from_new)(ret(F), it).

> THE SCOPE OF A FUNCTION BORN IN ANOTHER: what it gives back may hang on a parameter or on `this` of the function
> around it. Born for the call C (its frame), it takes them from C; with no frame, from every call.

<a id="captures"></a>`captures`(B, F, I, `run`, N) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, call(K), X) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - K [is asked for](js-jsx.rofl.md#known);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B;
  - unless [`by_ctor`](js-named-calls.rofl.md#by_ctor)(E).

`captures`(B, F, I, read(K), X) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - K [is asked for](js-jsx.rofl.md#known);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, `it`, E) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - F differs from B.

<a id="captures_this"></a>`captures_this`(B, CD, X) either:

1. if all of:
   - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - B [is a function](js-text.rofl.md#is_fn);
   - X is call(K);
   - unless [`by_ctor`](js-named-calls.rofl.md#by_ctor)(E);
   - unless B [is a member of a class](js-prototypes.rofl.md#member_fn);
2. if all of:
   - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk;
   - B [is a function](js-text.rofl.md#is_fn);
   - X is read(K);
   - unless B [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="onward"></a>`onward`(Y, W, E) either:

1. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
   - [`captures`](#captures)(B, F, I, W, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - C [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - E is fm(B, C);
   - unless Y [is the this of some class](#of_scope);
2. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `none` and some job;
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `none`);
3. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `top` and some job;
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `top`);
4. if all of:
   - B [is asked with no call at hand](#loose) some job;
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `loose`);
5. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
   - [`captures_this`](#captures_this)(B, something, W);
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
   - E is fm(B, C);
   - unless Y [is the this of some class](#of_scope).

<a id="free_this"></a>`free_this`(CD, W, E) either:

1. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
   - R [is the this of some class](#of_scope);
   - E is fm(B, C);
2. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `none` and some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `none`);
3. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `top` and some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `top`);
4. if all of:
   - B [is asked with no call at hand](#loose) some job;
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
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

`onward`(X, W, N) either:

1. if all of:
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, X, W);
   - a node C [is asked something](js-walk-effects.rofl.md#busy);
   - N is to(C);
   - unless a node X [is the this of some class](#of_scope);
2. if all of:
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, X, W);
   - key(X, K) [comes from the call](#from_call) C;
   - [`keyed`](js-text.rofl.md#keyed)(key(X, K), something);
   - N is ks(X, K);
   - unless a node X [is the this of some class](#of_scope);
3. if all of:
   - [`hangs`](js-walk-language.rofl.md#hangs)(C, X, W);
   - ret(F) [comes from the call](#from_call) C;
   - C [is asked within](#inner) some frame and some job;
   - N is fr(C);
   - unless a node X [is the this of some class](#of_scope);
   - unless [`in_param`](#in_param)(X, F).

<a id="in_param"></a>`in_param`(X, F) if [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

A node X is asked a job N either:

1. if [`onward`](#onward)(X, `run`, J) and N is back(J);
2. if [`onward`](#onward)(X, call(K), J) and N is at(K, back(J));
3. if [`onward`](#onward)(X, read(K), J) and N is at(K, J);
4. if [`onward`](#onward)(X, read(K), J), `int` is type_of(K), and N is at(nth(K), J).

<a id="loose"></a>A node F is asked with no call at hand J either:

1. if all of:
   - F [is asked](js-bundles.rofl.md#does) back(a job T);
   - F [is a function](js-text.rofl.md#is_fn);
   - T [hands on](js-named-calls.rofl.md#jobs) J;
2. if F [is asked](js-bundles.rofl.md#does) J and F [is a getter](js-named-calls.rofl.md#getter).

> THE OBJECT: `o(C, E)` is what `new` at E made for the call C of the function that gave it back

An object N asks of the object J either:

1. if all of:
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](#from_new)(ret(F), E);
   - N is o(C, `top`, E);
2. if all of:
   - a node C [is asked within](#inner) a frame W and J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](#from_new)(ret(F), E);
   - N is o(C, W, E);
3. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) at(KK, TT);
   - [`new_at`](js-jsx.rofl.md#new_at)(E);
   - N is o(`top`, `top`, E);
   - J is at(KK, TT);
4. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) put(KK, TT);
   - [`new_at`](js-jsx.rofl.md#new_at)(E);
   - N is o(`top`, `top`, E);
   - J is put(KK, TT);
5. if all of:
   - a node CD [is asked](js-bundles.rofl.md#does) at(KK, TT);
   - CD [stands as a class](js-prototypes.rofl.md#cls);
   - N is s(CD);
   - J is at(KK, TT);
6. if all of:
   - a node CD [is asked](js-bundles.rofl.md#does) put(KK, TT);
   - CD [stands as a class](js-prototypes.rofl.md#cls);
   - N is s(CD);
   - J is put(KK, TT).

An object is made of a class CD if [`obj_new`](#obj_new)(E, it) and [`new_seen`](js-named-calls.rofl.md#new_seen)(E, CD).

<a id="obj_new"></a>`obj_new`(E, o(C, W, E)) if o(C, W, E) [asks of the object](js-named-calls.rofl.md#inst) some job.

An object N is made of a class CD either:

1. if CD [stands as a class](js-prototypes.rofl.md#cls) and N is s(CD);
2. if CD [stands as a class](js-prototypes.rofl.md#cls) and N is any(CD).

<a id="above"></a>A class stands on it if it [stands as a class](js-prototypes.rofl.md#cls).

<a id="above_said"></a>A class CD is said to stand on a class N either:

1. if CD [stands as a class](js-prototypes.rofl.md#cls) and N is CD;
2. if [the super](js-dataflow.rofl.md#super_of) of CD [is said to stand on](#above_said) N.

A class stands on a class X if [`stands_on`](js-prototypes.rofl.md#stands_on)(it, S) and a class S [stands on](#above) X.

A node T is the this of the class CD either:

1. if T [is the this of](js-text.rofl.md#this_of) a node M, and CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if all of:
   - T [is the this of](js-text.rofl.md#this_of) a node M;
   - [`private_method`](js-dataflow.rofl.md#private_method)(M);
   - CD [has the private member](js-dataflow.rofl.md#private_member) some name at M;
3. if [`tcls`](js-text.rofl.md#tcls)(T, CD).

<a id="own_mem"></a>A class reads its own key N and K if N [reads the key](js-bundles.rofl.md#mem) of a node T K and T [is the this of the class](js-prototypes.rofl.md#in_class) it.

`own_key`(CD, N, K), in the walk either:

1. if a class CD [reads its own key](#own_mem) N and K;
2. if [`el_mem`](#el_mem)(N, T, K) and a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

> A WRAPPER MADE IN THE CLASS: `this.map.set(k, new Entry(k, value))`, `return this.map.get(k)?.value`. What lies in the wrapper is
> a place of the object itself, `in(K, K2)`: what one map was given is asked of that map, and not of every map of the class.

`own_key`(CD, N, in(K, K2)), in the walk if [`own_in`](#own_in)(CD, N, K, K2).

<a id="own_in"></a>`own_in`(CD, N, K, K2) either:

1. if all of:
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - a class CD [reads its own key](#own_mem) X and K;
   - [`wraps`](#wraps)(CD, K, K2);
2. if all of:
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - [`el_mem`](#el_mem)(X, T, K);
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
   - [`wraps`](#wraps)(CD, K, K2).

<a id="wraps"></a>`wraps`(X, K, K2) if all of:
  - [`wrapped`](#wrapped)(X, K, K2, something);
  - unless [`mixed`](#mixed)(X, K);
  - unless [`rewritten`](#rewritten)(X, K, K2).

<a id="rewritten"></a>`rewritten`(Y, K, K2) if all of:
  - a class Y [keeps](js-walk-language.rofl.md#kept) K and V;
  - [`new_of`](js-callgraph.rofl.md#new_of)(V, CD) in the flow;
  - a class CD [keeps](js-walk-language.rofl.md#kept) K2 and X;
  - unless [`ctor_hands`](#ctor_hands)(X).

<a id="ctor_hands"></a>`ctor_hands`(X) if [`param`](js-named-calls.rofl.md#param)(X, F, something) and [`a_ctor`](#a_ctor)(F).

<a id="wrapped"></a>`wrapped`(Y, K, K2, X) if all of:
  - a class Y [keeps](js-walk-language.rofl.md#kept) K and V;
  - [`new_of`](js-callgraph.rofl.md#new_of)(V, CD) in the flow;
  - [`ctorp`](js-text.rofl.md#ctorp)(CD, K2, I);
  - V [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="mixed"></a>`mixed`(X, K) if a class X [keeps](js-walk-language.rofl.md#kept) K and V, unless [`new_said`](js-prototypes.rofl.md#new_said)(V).

Key(Y, in(K, K2)) is filled from a node X if [`wrapped`](#wrapped)(Y, K, K2, X) and [`wraps`](#wraps)(Y, K, K2).

`place`(X, in(K, K2)), in the walk if [`wraps`](#wraps)(X, K, K2).

> NODES LINKED ONE TO ANOTHER: `const n = new Node(x); this.last.next = n; this.last = n`, `return this.first.element`. Where only
> one class makes them, what lies in a node lies in the list that made it, `in(Node, element)`, however far along the links.

<a id="knot"></a>`knot`(V, Z, W) if [`knot_made`](#knot_made)(Z, W, V).

`knot`(X, Z, W) if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`knot`](#knot)(Y, Z, W).

`knot`(X, Z, W) if a class Z [reads its own key](#own_mem) X and K, and [`knot_at`](#knot_at)(Z, K, W).

`knot`(X, Z, W) if all of:
  - [`knot`](#knot)(Y, Z, W);
  - a node X [reads the key](js-bundles.rofl.md#mem) of a node Y a key L;
  - [`knot_link`](#knot_link)(Z, W, L).

`knot`(X, Z, W) if all of:
  - [`knot`](#knot)(V, Z, W);
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node V at an index I;
  - [`on_own`](#on_own)(S, Z, M);
  - [`param`](js-named-calls.rofl.md#param)(X, M, I).

<a id="knot_made"></a>`knot_made`(X, W, N) if all of:
  - a class X [keeps](js-walk-language.rofl.md#kept) some key and V;
  - [`new_under`](#new_under)(V, N);
  - [`new_of`](js-callgraph.rofl.md#new_of)(N, W) in the flow.

<a id="new_under"></a>`new_under`(V, E) either:

1. if [`new_said`](js-prototypes.rofl.md#new_said)(V) and E is V;
2. if V [is the value of](js-bundles.rofl.md#takes) a node X and [`new_under`](#new_under)(X, E).

<a id="knot_at"></a>`knot_at`(X, K, W) if a class X [keeps](js-walk-language.rofl.md#kept) K and V, and [`knot`](#knot)(V, X, W).

<a id="knot_link"></a>`knot_link`(X, W, L) if all of:
  - [`knot`](#knot)(Y, X, W);
  - [`puts`](js-bundles.rofl.md#puts)(Y, L, V);
  - [`knot`](#knot)(V, X, W).

> (`static readonly Undefined = new Node(undefined)`, the end of every list, is the class's own)

<a id="stray_knot"></a>`stray_knot`(W) if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(N, W) in the flow;
  - unless [`knot_made`](#knot_made)(something, W, N);
  - unless a class W [holds for its objects](js-prototypes.rofl.md#field) some key and N.

`own_in`(X, N, W, K) if all of:
  - [`knot`](#knot)(Y, X, W);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node Y a key K;
  - [`in_knot`](#in_knot)(X, W, K).

<a id="in_knot"></a>`in_knot`(X, W, K) if all of:
  - [`knot_link`](#knot_link)(X, W, something);
  - [`filled_by`](#filled_by)(W, K, something, something);
  - unless [`knot_link`](#knot_link)(X, W, K);
  - unless [`stray_knot`](#stray_knot)(W).

Key(Y, in(W, K)) is filled from a node X if [`laid_in`](#laid_in)(Y, W, K, X).

<a id="laid_in"></a>`laid_in`(Z, W, K, X) either:

1. if all of:
   - [`in_knot`](#in_knot)(Z, W, K);
   - [`filled_by`](#filled_by)(W, K, M, I);
   - a class W [is built by](js-prototypes.rofl.md#ctor) M;
   - [`knot_made`](#knot_made)(Z, W, N);
   - an invocation N [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
2. if all of:
   - [`in_knot`](#in_knot)(Z, W, K);
   - [`knot`](#knot)(Y, Z, W);
   - [`puts`](js-bundles.rofl.md#puts)(Y, K, X).

`place`(X, in(W, K)), in the walk if [`in_knot`](#in_knot)(X, W, K).

> A LIST OF THE CODE'S OWN KEPT IN A FIELD: `queue = new List()`, `this.queue.push(e)`, `return this.queue.shift()`. What `push` puts
> where `shift` reads it lies in a place of the object that keeps the list, `in(queue, element)`: what one emitter queued is its own.

<a id="keeper"></a>`keeper`(X, K, C) if all of:
  - a class X [keeps](js-walk-language.rofl.md#kept) K and V;
  - [`new_of`](js-callgraph.rofl.md#new_of)(V, C) in the flow;
  - unless [`mixed`](#mixed)(X, K);
  - unless [`of_two`](#of_two)(X, K);
  - unless [`lent_out`](#lent_out)(X, K).

> (a list handed on, `return this.queue`, `fill(this.queue)`, may be given more by others: it is asked as any object is)

<a id="lent_out"></a>`lent_out`(Y, K) either:

1. if a class Y [reads its own key](#own_mem) X and K, and some function [gives back](js-text.rofl.md#ret) X;
2. if a class Y [reads its own key](#own_mem) X and K, and some node [is the value of](js-bundles.rofl.md#takes) X;
3. if a class Y [reads its own key](#own_mem) X and K, and [`puts`](js-bundles.rofl.md#puts)(something, something, X);
4. if a class Y [reads its own key](#own_mem) X and K, and [`has`](js-jsx.rofl.md#has)(something, something, X);
5. if all of:
   - a class Y [reads its own key](#own_mem) X and K;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) X at some index;
   - unless S [is a callback site](js-callgraph.rofl.md#callback_site) of some origin at some key.

<a id="of_two"></a>`of_two`(X, K) if all of:
  - a class X [keeps](js-walk-language.rofl.md#kept) K and V;
  - [`new_of`](js-callgraph.rofl.md#new_of)(V, C) in the flow;
  - X [keeps](js-walk-language.rofl.md#kept) K and U;
  - [`new_of`](js-callgraph.rofl.md#new_of)(U, D) in the flow;
  - C differs from D.

<a id="kept_call"></a>`kept_call`(S, Y, K, C, M) if all of:
  - an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node X a key G;
  - a class Y [reads its own key](#own_mem) X and K;
  - [`keeper`](#keeper)(Y, K, C);
  - [`has_method`](#has_method)(C, G, M);
  - M [is a function](js-text.rofl.md#is_fn).

<a id="has_method"></a>`has_method`(C, G, M) either:

1. if a class C [holds for its objects](js-prototypes.rofl.md#field) G and M;
2. if all of:
   - [the super](js-dataflow.rofl.md#super_of) of a class C is a class B;
   - [`has_method`](#has_method)(B, G, M);
   - unless [`own_m`](#own_m)(C, G).

> (as written: what comes to the place or to the result by names and by the class's own methods)

<a id="puts_at"></a>`puts_at`(C, Q, M, I) if all of:
  - [`written_to`](#written_to)(C, Q, X);
  - [`param`](js-named-calls.rofl.md#param)(X, M, I);
  - a class C [holds for its objects](js-prototypes.rofl.md#field) some key and M.

<a id="written_to"></a>`written_to`(C, Q, X) either:

1. if [`keeper`](#keeper)(something, something, C), and a class C [keeps](js-walk-language.rofl.md#kept) Q and X;
2. if all of:
   - [`keeper`](#keeper)(something, something, C);
   - [`laid_in`](#laid_in)(C, W, K, X);
   - Q is in(W, K);
3. if [`written_to`](#written_to)(C, Q, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node X;
4. if all of:
   - [`written_to`](#written_to)(C, Q, Y);
   - [`param`](js-named-calls.rofl.md#param)(Y, M, I);
   - [`on_own`](#on_own)(S, C, M);
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="on_own"></a>`on_own`(S, C, M) if all of:
  - an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N;
  - a class C [reads its own key](#own_mem) N and K;
  - [`has_method`](#has_method)(C, K, M).

<a id="gives_at"></a>`gives_at`(M, Q) if all of:
  - [`passed_back`](#passed_back)(M, C, X);
  - [`own_key`](js-dataflow.rofl.md#own_key)(C, X, Q) in the walk;
  - unless M [is a getter](js-named-calls.rofl.md#getter).

<a id="passed_back"></a>`passed_back`(M, C, X) either:

1. if all of:
   - [`keeper`](#keeper)(something, something, C);
   - a class C [holds for its objects](js-prototypes.rofl.md#field) some key and M;
   - M [gives back](js-text.rofl.md#ret) a node X;
2. if [`passed_back`](#passed_back)(M, C, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="holder"></a>`holder`(X, K, Q) if all of:
  - [`kept_call`](#kept_call)(something, X, K, C, M);
  - [`puts_at`](#puts_at)(C, Q, M, something);
  - [`kept_call`](#kept_call)(something, X, K, C, G);
  - [`gives_at`](#gives_at)(G, Q).

<a id="from_keeper"></a>`from_keeper`(S, X, K, Q) if all of:
  - [`kept_call`](#kept_call)(S, X, K, something, M);
  - [`gives_at`](#gives_at)(M, Q);
  - [`holder`](#holder)(X, K, Q).

`own_in`(X, S, K, Q) if [`from_keeper`](#from_keeper)(S, X, K, Q).

Key(Y, in(K, Q)) is filled from a node X if all of:
  - [`holder`](#holder)(Y, K, Q);
  - [`kept_call`](#kept_call)(S, Y, K, C, M);
  - [`puts_at`](#puts_at)(C, Q, M, I);
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) X at an index I.

`place`(X, in(K, Q)), in the walk if [`holder`](#holder)(X, K, Q).

> what a body does with `this` is done to any object of the class

Any(a class CD) asks of the object J if a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD and T [is asked](js-bundles.rofl.md#does) J.

`need`(E, K, X) either:

1. if all of:
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - a node N [is asked something](js-walk-effects.rofl.md#busy);
   - E is any(CD);
   - X is to(N);
2. if E [asks of the object](js-named-calls.rofl.md#inst) at(K, X).

<a id="called"></a>`called`(O, C) either:

1. if an object O [asks of the object](js-named-calls.rofl.md#inst) at(something, to(a node N)) and an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
2. if all of:
   - [`need`](js-named-calls.rofl.md#need)(O, something, R);
   - [`reader`](#reader)(R, N);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
3. if all of:
   - [`reads`](#reads)(C);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, C, something) in the walk;
   - O is any(CD);
4. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, something) in the walk;
   - O is any(CD).

> a key: a method is run, a getter or a run method gives back, a field is a place of the object

<a id="may_hold"></a>`may_hold`(O, X) either:

1. if an object O [is made of](js-named-calls.rofl.md#class_of) a class CD and CD [stands on](#above) a class X;
2. if a class X [stands on](#above) a class CD and O is any(CD).

<a id="meets"></a>`meets`(O, M, J) either:

1. if all of:
   - an object O [is made of](js-named-calls.rofl.md#class_of) a class CD;
   - [`need`](js-named-calls.rofl.md#need)(O, K, J);
   - K differs from "constructor";
   - [`look`](#look)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
2. if all of:
   - [`need_any`](#need_any)(CD, K, J);
   - K differs from "constructor";
   - [`look_below`](js-walk-made.rofl.md#look_below)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
   - O is any(CD).

> `super.m()`: the class is written, the one the method's class stands on, whatever object `this` is

A node is asked run(an invocation C) if all of:
  - C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`super_read`](js-dataflow.rofl.md#super_read)(N, B, K);
  - [`look`](#look)(B, K, it);
  - it [is a function](js-text.rofl.md#is_fn).

> the nearest one: a class's own hides the one above

<a id="look"></a>`look`(CD, K, M) either:

1. if a class CD [holds for its objects](js-prototypes.rofl.md#field) K and M;
2. if all of:
   - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
   - [`look`](#look)(S, K, M);
   - unless [`own_m`](#own_m)(CD, K).

<a id="own_m"></a>`own_m`(CD, K) if a class CD [holds for its objects](js-prototypes.rofl.md#field) K and some node.

`look_below`(CD, K, M) if a class B [stands on](#above) a class CD, and B [holds for its objects](js-prototypes.rofl.md#field) K and M.

<a id="member_or_fn"></a>`member_or_fn`(M) if some class [holds for its objects](js-prototypes.rofl.md#field) some key and M, and M [is a function](js-text.rofl.md#is_fn).

> (`o.k` with a `set k` of the class is no read of the function that sets it: only a write of `o.k` runs that)

`runs_plain`(C, M) if all of:
  - [`met`](#met)(M, T);
  - [`jobs_in`](#jobs_in)(T, run(C));
  - unless M [is a getter](js-named-calls.rofl.md#getter);
  - unless [`setter`](js-text.rofl.md#setter)(M);
  - unless [`in_box`](js-walk-container.rofl.md#in_box)(C, M).

<a id="met"></a>`met`(M, T) if [`meets`](#meets)(something, M, T).

`gives`(O, M, J) either:

1. if [`meets`](#meets)(O, M, J) and M [is a getter](js-named-calls.rofl.md#getter);
2. if all of:
   - [`meets`](#meets)(O, M, back(J));
   - unless M [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(M);
3. if all of:
   - [`meets`](#meets)(O, M, T);
   - [`jobs_in`](#jobs_in)(T, back(J));
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - unless M [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(M).

`plain_t`(J) either:

1. if [`direct`](js-walk-language.rofl.md#direct)(J);
2. if B [is asked in its frame](js-walk-language.rofl.md#framed) W and some job, and J is fm(B, W);
3. if B [is asked with no call at hand](#loose) some job and J is fm(B, `loose`);
4. if [`lands_key`](#lands_key)(X, K, something) and J is ks(X, K);
5. if an object O [is asked of the object](js-walk-language.rofl.md#of) P and back(something), and J is ob(O, P).

M is asked with no call at hand J if [`given`](js-types.rofl.md#given)(M, T) in the walk and a job T [hands on](js-named-calls.rofl.md#jobs) J.

`given`(M, T), in the walk if [`gives`](js-walk-effects.rofl.md#gives)(something, M, T).

An object O is asked of the object N and J either:

1. if [`gives`](js-walk-effects.rofl.md#gives)(O, M, J) and N is ret(M);
2. if all of:
   - [`runs_on`](#runs_on)(any(CD), C, F);
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) some job;
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - O is any(CD);
   - N is ret(F);
   - J is rs(C).

> the object is found from the result: what is done with `x.k()` is done to x, at k, to what it gives back

`hangs`(C, R, E) either:

1. if all of:
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
   - E is call(K);
   - unless [`from_keeper`](#from_keeper)(C, something, something, something);
2. if all of:
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`reads`](#reads)(C);
   - a node C [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
   - E is read(K).

> a call by an interface runs many functions; on this object only the one its class holds
> (asked of the classes the call is made on, never of every class that holds the key)

<a id="runs_on"></a>`runs_on`(O, C, F) if all of:
  - [`called`](#called)(O, C);
  - an object O [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`runs_of`](#runs_of)(C, CD, F).

<a id="runs_of"></a>`runs_of`(C, CD, F) if all of:
  - [`called_key`](#called_key)(C, K, CD);
  - [`key_run`](#key_run)(C, K, F);
  - [`look`](#look)(CD, K, F).

<a id="called_key"></a>`called_key`(C, K, CD) if all of:
  - [`called`](#called)(O, C);
  - [`call_key`](#call_key)(C, K);
  - an object O [is made of](js-named-calls.rofl.md#class_of) a class CD.

<a id="key_run"></a>`key_run`(C, K, F) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`bound`](js-named-calls.rofl.md#bound)(F);
  - [`call_key`](#call_key)(C, K).

`runs_on`(any(CD), C, F) if all of:
  - [`called`](#called)(any(CD), C);
  - [`key_run`](#key_run)(C, K, F);
  - [`look_below`](js-walk-made.rofl.md#look_below)(CD, K, F).

<a id="call_key"></a>`call_key`(C, K) either:

1. if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N and N [reads the key](js-bundles.rofl.md#mem) of some node a key K;
2. if [`reads`](#reads)(C) and a node C [reads the key](js-bundles.rofl.md#mem) of some node a key K.

`returns_own`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`own_via`](#own_via)(F, something);
4. if [`own_thru`](#own_thru)(F, something, something).

An object

- is asked of the object key(Y, K) and J if all of:
  - [`need`](js-named-calls.rofl.md#need)(it, K, J);
  - [`may_hold`](#may_hold)(it, Y);
  - [`place`](js-types.rofl.md#place)(Y, K) in the walk;
  - unless [`prim_place`](#prim_place)(key(Y, K)).
- is asked of the object key(Y, K) and what(X) if [`prim_need`](#prim_need)(it, Y, K, J) and [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X).

<a id="prim_need"></a>`prim_need`(O, X, K, J) if all of:
  - [`prim_key`](#prim_key)(K);
  - [`may_hold`](#may_hold)(O, X);
  - [`prim_field`](#prim_field)(X, K);
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - [`place`](js-types.rofl.md#place)(X, K) in the walk.

<a id="prim_key"></a>`prim_key`(K) if [`prim_field`](#prim_field)(something, K).

`place`(X, K), in the walk either:

1. if a class X [keeps](js-walk-language.rofl.md#kept) K and some node;
2. if [`ctorp`](js-text.rofl.md#ctorp)(X, K, something).

> from a place of the object to the next one

`need`(O, K, J) either:

1. if an object O [is asked of the object](js-walk-language.rofl.md#of) P and J, and [`from_field`](#from_field)(P, K);
2. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) P and T;
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`from_run`](#from_run)(P, K);
   - J is back(T);
3. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) P and back(something);
   - [`from_run`](#from_run)(P, K);
   - J is back(ob(O, P));
4. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and T;
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`own_via`](#own_via)(M, call(K));
   - J is back(T);
5. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and back(something);
   - [`own_via`](#own_via)(M, call(K));
   - J is back(ob(O, ret(M)));
6. if an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and J, and [`own_via`](#own_via)(M, read(K));
7. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and T;
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - [`own_thru`](#own_thru)(M, K, W);
   - J is th(W, T).

`th`(W, T) if [`need`](js-named-calls.rofl.md#need)(something, something, th(W, T)).

A job N hands on a job E either:

1. if [`th`](js-named-calls.rofl.md#th)(call(K), T), N is th(call(K), T), and E is at(K, back(T));
2. if [`th`](js-named-calls.rofl.md#th)(read(K), T), N is th(read(K), T), and E is at(K, T).

`free`(J) if [`th`](js-named-calls.rofl.md#th)(W, T) and th(W, T) [hands on](js-named-calls.rofl.md#jobs) a job J.

`keyed`(key(A, K), J) if some object [is asked of the object](js-walk-language.rofl.md#of) key(A, K) and J.

<a id="asks_f"></a>`asks_f`(E, P) either:

1. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_else`](#from_else)(P, E);
2. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_new`](#from_new)(P, E).

<a id="place_f"></a>`place_f`(P, T) if [`keyed`](js-text.rofl.md#keyed)(P, T), unless [`prim_place`](#prim_place)(P).

A job N hands on a job E either:

1. if all of:
   - [`prim_place`](#prim_place)(P);
   - [`keyed`](js-text.rofl.md#keyed)(P, T);
   - [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X);
   - N is fd(P);
   - E is what(X);
2. if some node [is asked](js-bundles.rofl.md#does) what(A), N is what(A), and E is what(A).

> A FIELD IS ASKED ONCE too: `fd(P)` is all that is asked of the place P of a class

A node is asked fd(P) if [`asks_f`](#asks_f)(it, P) and fd(P) [is a job of its own](js-walk-throws.rofl.md#tok).

Fd(P) is a door if fd(P) [hands on](js-named-calls.rofl.md#jobs) some job.

A job N hands on a job J either:

1. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) J;
   - [`free`](js-named-calls.rofl.md#free)(J);
   - N is fd(P);
2. if [`place_f`](#place_f)(P, back(T)), N is fd(P), and J is back(T).

<a id="run_f"></a>`run_f`(P, C) if [`place_f`](#place_f)(P, T) and a job T [hands on](js-named-calls.rofl.md#jobs) run(C).

A node E is asked a job N either:

1. if [`run_f`](#run_f)(P, C), [`asks_f`](#asks_f)(E, P), and N is run(C);
2. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) run_on(O, C);
   - [`asks_f`](#asks_f)(E, P);
   - N is run_on(O, C);
3. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) own(O, J);
   - [`asks_f`](#asks_f)(E, P);
   - N is own(O, J).

An invocation is asked of its result J if key(A, K) [comes from the call](#from_call) it and ks(A, K) [hands on](js-named-calls.rofl.md#jobs) J.

<a id="put_on"></a>`put_on`(O, K, V) if an object O [asks of the object](js-named-calls.rofl.md#inst) put(K, V).

`lands`(V, T), in the walk if [`need`](js-named-calls.rofl.md#need)(O, K, T) and [`put_on`](#put_on)(O, K, V).

<a id="need_any"></a>`need_any`(CD, K, T) if [`need`](js-named-calls.rofl.md#need)(any(CD), K, T).

<a id="put_below"></a>`put_below`(CD, K, V) if all of:
  - [`put_on`](#put_on)(O, K, V);
  - an object O [is made of](js-named-calls.rofl.md#class_of) a class B;
  - B [stands on](#above) a class CD.

`asks_f`(V, fk(CD, K)) if [`put_below`](#put_below)(CD, K, V) and [`need_any`](#need_any)(CD, K, something).

`place_f`(fk(CD, K), T) if [`need_any`](#need_any)(CD, K, T), unless [`prim_place`](#prim_place)(fk(CD, K)).

Fd(fk(CD, K)) hands on what(X) if all of:
  - [`prim_place`](#prim_place)(fk(CD, K));
  - [`need_any`](#need_any)(CD, K, T);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X).

> a parameter kept in a field: only what the calls on this object hand in

`fed`(O, M, I, J) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`from_param`](#from_param)(P, M, I);
  - unless [`a_ctor`](#a_ctor)(M).

`fed`(O, M, I, what(X)) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`text_param`](#text_param)(P, M, I);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X);
  - unless [`a_ctor`](#a_ctor)(M).

> a field of the base class is filled by the constructor of every class that stands on it; an object of one of them is made by
> its own constructor, by the nearest above, or by one of a class below, and by no brother's

`fed`(O, M, I, J) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`from_param`](#from_param)(P, M, I);
  - O [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`makes`](#makes)(CD, M).

`fed`(O, M, I, what(X)) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`text_param`](#text_param)(P, M, I);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X);
  - O [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`makes`](#makes)(CD, M).

<a id="makes"></a>`makes`(CD, M) either:

1. if [`builds`](#builds)(CD, M);
2. if a class B [stands on](#above) CD and [`builds`](#builds)(B, M).

`lands`(X, J), in the walk if all of:
  - [`fed`](js-named-calls.rofl.md#fed)(o(X, W, E), M, I, J);
  - [`runs_on`](#runs_on)(o(X, W, E), C, M);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="fed_new"></a>`fed_new`(X, W, E, I, J) if [`fed`](js-named-calls.rofl.md#fed)(o(X, W, E), M, I, J) and [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk.

`lands`(Y, J), in the walk either:

1. if all of:
   - [`fed_new`](#fed_new)(X, something, E, I, J);
   - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - unless [`outer`](#outer)(E, I);
2. if all of:
   - [`fed_new`](#fed_new)(`top`, something, E, I, J);
   - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - [`outer`](#outer)(E, I).

<a id="brought"></a>`brought`(X, W, B, J) if all of:
  - [`fed_new`](#fed_new)(X, W, E, I, J);
  - [`outer_arg`](#outer_arg)(E, I, F, N);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - an invocation X [gets](js-jsx.rofl.md#arg) at an index N a node B.

`lands`(B, T), in the walk if [`brought`](#brought)(something, something, B, T), unless B [is a function](js-text.rofl.md#is_fn).

A node is asked run(C) if all of:
  - [`brought`](#brought)(something, something, it, T);
  - [`jobs_in`](#jobs_in)(T, run(C));
  - it [is a function](js-text.rofl.md#is_fn).

B is asked in its frame W and J either:

1. if all of:
   - [`brought`](#brought)(something, W, B, back(T));
   - B [is a function](js-text.rofl.md#is_fn);
   - a job T [hands on](js-named-calls.rofl.md#jobs) J;
2. if all of:
   - [`brought`](#brought)(something, W, B, T);
   - [`plain_t`](js-walk-language.rofl.md#plain_t)(T);
   - B [is a function](js-text.rofl.md#is_fn);
   - [`jobs_in`](#jobs_in)(T, back(S));
   - a job S [hands on](js-named-calls.rofl.md#jobs) J.

M is asked of its argument at an index I a job J either:

1. if all of:
   - [`fed`](js-named-calls.rofl.md#fed)(any(CD), M, I, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) J;
   - unless [`own_key_fn`](#own_key_fn)(M, I, J);
2. if [`fed`](js-named-calls.rofl.md#fed)(s(CD), M, I, T) and a job T [hands on](js-named-calls.rofl.md#jobs) J.

> A FUNCTION HANDED TO `new` AND RUN BY A METHOD ON WHAT THE METHOD IS HANDED: `new Keyed(k => ..)`, `get(k) { .. this.toKey(k) .. }`.
> `run_on(made(E), C)`: C runs it for the objects made at E, so what it is handed comes from the calls on those and on no others.

<a id="filled_by"></a>`filled_by`(CD, K, M, I) either:

1. if all of:
   - a class CD [keeps](js-walk-language.rofl.md#kept) K and V;
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, M, I) in the walk;
   - [`a_ctor`](#a_ctor)(M);
2. if [`ctorp`](js-text.rofl.md#ctorp)(CD, K, I) and a class CD [is built by](js-prototypes.rofl.md#ctor) M;
3. if all of:
   - [`super_call`](js-walk-language.rofl.md#super_call)(S, G);
   - an invocation S [gets](js-jsx.rofl.md#arg) at an index L a node X;
   - [`filled_by`](#filled_by)(CD, K, G, L);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk;
   - [`a_ctor`](#a_ctor)(M).

`super_call`(S, G) if [`sup`](js-text.rofl.md#sup)(S) and [`settled`](js-jsx.rofl.md#settled)(S, G).

<a id="passes_own"></a>`passes_own`(C, CD, K) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - a class CD [reads its own key](#own_mem) N and K;
  - C [gets](js-jsx.rofl.md#arg) at some index a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
  - F [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="made_run"></a>`made_run`(M, I, C) if [`passes_own`](#passes_own)(C, CD, K) and [`filled_by`](#filled_by)(CD, K, M, I).

<a id="own_key_fn"></a>`own_key_fn`(M, I, run(C)) if [`made_run`](#made_run)(M, I, C).

A node is asked run_on(Z, C) if [`made_run`](#made_run)(M, I, C) and [`handed_new`](#handed_new)(Z, M, I, it).

<a id="handed_new"></a>`handed_new`(made(E), M, I, V) if all of:
  - [`new_at`](js-jsx.rofl.md#new_at)(E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
  - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node V.

`fed`(O, M, I, T) if [`into`](#into)(Z, M, I, T) and [`made_there`](#made_there)(Z, O).

<a id="made_there"></a>`made_there`(made(E), O) if [`obj_new`](#obj_new)(E, O).

> an argument of `new` inside a function that is that function's own parameter

<a id="hand"></a>`hand`(E, I, Y) if [`new_at`](js-jsx.rofl.md#new_at)(E) and an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node Y.

`hand`(E, I, X) if [`hand`](#hand)(E, I, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="outer_arg"></a>`outer_arg`(E, I, F, N) if [`hand`](#hand)(E, I, X) and [`param`](js-named-calls.rofl.md#param)(X, F, N).

<a id="outer"></a>`outer`(E, I) if [`outer_arg`](#outer_arg)(E, I, something, something).

> AN OBJECT WRITTEN AS A LITERAL, OR A MODULE

`holds`(O, J) if [`in_literal`](#in_literal)(T, O) and a node T [is asked](js-bundles.rofl.md#does) a job J.

<a id="in_literal"></a>`in_literal`(T, O) if all of:
  - a node T [is the this of](js-text.rofl.md#this_of) M;
  - [`has`](js-jsx.rofl.md#has)(O, something, M);
  - unless [`describes`](js-named-calls.rofl.md#describes)(M, something).

`holds`(O, N) either:

1. if all of:
   - a node O [is asked](js-bundles.rofl.md#does) at(KK, TT);
   - [`thing`](js-named-calls.rofl.md#thing)(O);
   - N is at(KK, TT);
2. if all of:
   - a node O [is asked](js-bundles.rofl.md#does) put(KK, TT);
   - [`thing`](js-named-calls.rofl.md#thing)(O);
   - N is put(KK, TT).

<a id="asked"></a>`asked`(O, K, J) if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)).

`written`(O, K, V) if [`holds`](js-named-calls.rofl.md#holds)(O, put(K, V)).

`thing`(O) either:

1. if [`has`](js-jsx.rofl.md#has)(O, something, something);
2. if [`modm`](js-text.rofl.md#modm)(O, something, something);
3. if [`spread`](js-jsx.rofl.md#spread)(O, something);
4. if [`elem`](js-jsx.rofl.md#elem)(O, something);
5. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

`lands`(V, J), in the walk either:

1. if all of:
   - [`asked`](#asked)(O, `each`, J);
   - [`elem`](js-jsx.rofl.md#elem)(O, V);
   - unless [`own_part`](#own_part)(O, V);
2. if all of:
   - [`asked`](#asked)(O, nth(K), J);
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(O, K, V) in the walk;
   - unless [`own_part`](#own_part)(O, V);
3. if [`asked`](#asked)(O, K, J) and [`has`](js-jsx.rofl.md#has)(O, K, V);
4. if [`asked`](#asked)(O, K, J) and [`modm`](js-text.rofl.md#modm)(O, K, V);
5. if [`asked`](#asked)(O, K, J) and [`written`](js-text.rofl.md#written)(O, K, V).

A node is asked at(K, J) if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)) and [`spread`](js-jsx.rofl.md#spread)(O, it).

> `globalThis` is one object wherever it is named: what is written on it at one place is read at another

<a id="whole_world"></a>`whole_world`(E) if all of:
  - a node E [refers to the free](js-dataflow.rofl.md#free_global) W in some file;
  - [`names_world`](#names_world)(W);
  - unless some invocation [calls what is at](js-jsx.rofl.md#callee) E.

`names_world` includes "globalThis", "window", "self", "global".

`thing`(E) if [`whole_world`](#whole_world)(E).

`born`(E) if [`whole_world`](#whole_world)(E).

<a id="on_world"></a>`on_world`(K, V) if [`whole_world`](#whole_world)(E) and [`written`](js-text.rofl.md#written)(E, K, V).

`has_k`(E, K) if [`whole_world`](#whole_world)(E) and [`on_world`](#on_world)(K, something).

`lands`(V, J), in the walk if all of:
  - [`asked`](#asked)(E, K, J);
  - [`whole_world`](#whole_world)(E);
  - [`on_world`](#on_world)(K, V);
  - unless [`put_often`](js-text.rofl.md#put_often)(K).

Declared as facts:

- <a id="names_world"></a>`names_world` — rows in this file

> (written at several places it is the place `glob(K)` of js-text.rofl here too: 120 tests keep `globalThis.fetch` to put
> it back, and each of the 389 values put there was asked what each of the 120 is asked)

`lands`(glob(K), J), in the walk if all of:
  - [`asked`](#asked)(E, K, J);
  - [`whole_world`](#whole_world)(E);
  - [`put_often`](js-text.rofl.md#put_often)(K).

A node is asked a job T if [`also_put`](#also_put)(G, it) and a node G [is asked](js-bundles.rofl.md#does) T.

<a id="also_put"></a>`also_put`(G, V) if all of:
  - [`on_world`](#on_world)(K, V);
  - [`put_often`](js-text.rofl.md#put_often)(K);
  - G is glob(K);
  - unless [`global_put`](js-text.rofl.md#global_put)(K, V).

> AN OBJECT A FUNCTION WRITES FOR EACH CALL (`function opts(p) { return { port: p } }`, `const o = {}; o.port = p; return o`):
> it holds under the key what that call hands, not what any call does

<a id="ret_lit"></a>`ret_lit`(F, E) if F [gives back](js-text.rofl.md#ret) a node E.

`ret_lit`(F, X) if [`ret_lit`](#ret_lit)(F, E) and a node E [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="keeps_param"></a>`keeps_param`(O, K, F, I) either:

1. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk;
2. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - [`filled_with`](#filled_with)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk.

`made_with`(F, I, K) either:

1. if [`keeps_param`](#keeps_param)(something, K, F, I);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`made_with`](js-walk-effects.rofl.md#made_with)(G, L, K);
   - E [gets](js-jsx.rofl.md#arg) at an index L a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="filled_with"></a>`filled_with`(O, K, V) if [`puts`](js-bundles.rofl.md#puts)(X, K, V) and [`comes_to`](#comes_to)(X, O).

<a id="comes_to"></a>`comes_to`(X, O) either:

1. if [`puts`](js-bundles.rofl.md#puts)(X, something, something) and a node X [is the value of](js-bundles.rofl.md#takes) a node O;
2. if [`comes_to`](#comes_to)(X, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node O.

<a id="by_call"></a>`by_call`(C, I, K) if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`made_with`](js-walk-effects.rofl.md#made_with)(F, I, K).

<a id="from_out"></a>`from_out`(C, T) if all of:
  - [`by_call`](#by_call)(C, something, something);
  - an invocation C [is asked of its result](js-named-calls.rofl.md#result) T;
  - [`not_back`](#not_back)(T);
  - T [holds work](js-named-calls.rofl.md#full).

`from_out`(C, U) if [`from_out`](#from_out)(C, T) and [`j_lit`](#j_lit)(T, U).

`lands`(X, T), in the walk either:

1. if all of:
   - [`by_call`](#by_call)(C, I, K);
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) at(K, T);
   - C [gets](js-jsx.rofl.md#arg) at an index I a node X;
2. if all of:
   - [`from_out`](#from_out)(C, U);
   - [`by_call`](#by_call)(C, I, K);
   - a job U [asks the key](#j_at) K and T;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

> where C is itself what its function gives back, a parameter of that function is said by `made_with` at the outer call

<a id="from_up"></a>`from_up`(C, N) either:

1. if all of:
   - [`by_call`](#by_call)(C, something, something);
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) rt(F);
   - rt(F) [holds work](js-named-calls.rofl.md#full);
   - N is rt(F);
2. if all of:
   - [`by_call`](#by_call)(C, something, something);
   - a node C [is asked within](#inner) some frame and rt(F);
   - rt(F) [holds work](js-named-calls.rofl.md#full);
   - N is rt(F);
3. if [`from_up`](#from_up)(C, T) and [`j_lit`](#j_lit)(T, N).

`lands`(X, J), in the walk if all of:
  - [`from_up`](#from_up)(C, U);
  - [`by_call`](#by_call)(C, I, K);
  - a job U [asks the key](#j_at) K and J;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`a_param`](#a_param)(X).

> so at the literal itself only what is asked of it in place is asked of every call

<a id="per_call"></a>`per_call`(O, K) if [`keeps_param`](#keeps_param)(O, K, something, something) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

<a id="in_place"></a>`in_place`(O, T) if all of:
  - [`per_call`](#per_call)(O, something);
  - a node O [is asked](js-bundles.rofl.md#does) a job T;
  - [`not_back`](#not_back)(T);
  - T [holds work](js-named-calls.rofl.md#full).

`in_place`(O, U) if [`in_place`](#in_place)(O, T) and [`j_lit`](#j_lit)(T, U).

<a id="not_back"></a>`not_back`(N) either:

1. if as(F, I) [is a job of its own](js-walk-throws.rofl.md#tok) and N is as(F, I);
2. if fd(P) [is a job of its own](js-walk-throws.rofl.md#tok) and N is fd(P);
3. if cp(F, I) [is a job of its own](js-walk-throws.rofl.md#tok) and N is cp(F, I).

A node is asked at(a key K, a job J) if all of:
  - [`in_place`](#in_place)(it, T);
  - [`per_call`](#per_call)(it, K);
  - a job T [asks the key](#j_at) K and J.

`runs_plain`(C, F) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) run(C);
  - F [is a function](js-text.rofl.md#is_fn);
  - unless F [is a getter](js-named-calls.rofl.md#getter);
  - unless [`by_length`](#by_length)(C).

> `if (f.length === 2) f(err, done); else f(err, self, done)`: at each call only a function of so many parameters

`runs_plain`(C, F) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) run(C);
  - [`by_length`](#by_length)(C);
  - [`takes_n`](#takes_n)(F, N);
  - [`fits`](#fits)(C, N);
  - unless F [is a getter](js-named-calls.rofl.md#getter).

<a id="by_length"></a>`by_length`(C) if [`length_said`](#length_said)(C, something, something, something).

<a id="length_said"></a>`length_said`(C, Op, K, How) if all of:
  - [`length_test`](#length_test)(G, Name, File, Op, K);
  - [`holds_at`](#holds_at)(N, G, How);
  - [`named_within`](#named_within)(U, N, Name, File);
  - [`callee`](js-jsx.rofl.md#callee)(C, U) in the value.

<a id="length_test"></a>`length_test`(G, Name, File, Op, K) if all of:
  - [`binary`](#binary)(G, Op, L, R);
  - a node L [names the key](js-structure.rofl.md#prop_name) of a node X "length";
  - X [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - a node R [holds the literal](js-dataflow.rofl.md#lit_of) K;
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
   - F [is a function](js-text.rofl.md#is_fn);
   - E is 0;
   - unless [`counted`](js-prototypes.rofl.md#counted)(F, 0);
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - unless [`counted`](js-prototypes.rofl.md#counted)(F, E).

`counted`(F, E) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - [`param`](js-named-calls.rofl.md#param)(F, 0, P) in the value;
   - E is 0;
   - unless [`has_default`](#has_default)(P);
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - [`param`](js-named-calls.rofl.md#param)(F, E, P) in the value;
   - unless [`has_default`](#has_default)(P).

<a id="has_default"></a>`has_default`(P) if [`decl`](#decl)(P, `param`) and [`assign`](#assign)(something, P, something).

`runs`(C, F), in the walk if [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F).

`runs_plain`(C, F) if [`settled`](js-jsx.rofl.md#settled)(C, F), unless [`plain`](#plain)(C).

<a id="plain"></a>`plain`(C) if an invocation C [calls what is at](js-jsx.rofl.md#callee) some node, unless [`sup`](js-text.rofl.md#sup)(C).

> `new Uri(..)` of a class with no constructor of its own runs the nearest one above it

<a id="no_ctor"></a>`no_ctor`(CD) if a class CD [stands as a class](js-prototypes.rofl.md#cls), unless [`has_ctor`](#has_ctor)(CD).

<a id="has_ctor"></a>`has_ctor`(CD) if a class CD [is built by](js-prototypes.rofl.md#ctor) some function.

<a id="builds"></a>`builds`(CD, M) either:

1. if a class CD [is built by](js-prototypes.rofl.md#ctor) M;
2. if all of:
   - [`no_ctor`](#no_ctor)(CD);
   - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
   - [`builds`](#builds)(S, M).

`runs_plain`(E, M) if all of:
  - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
  - [`builds`](#builds)(CD, M);
  - unless [`made_bare`](js-named-calls.rofl.md#made_bare)(E, something);
  - unless [`box_at`](js-walk-container.rofl.md#box_at)(E).

> A FUNCTION IS ASKED ONCE. All that is asked of its result is one job, `rt(F)`; of its parameter I, `as(F, I)`.
> The job travels as one and is opened only where a value is born, and there only the keys the value
> has are taken: so the askers of a function are not multiplied by the places on the way.

A job is a job of its own if it [is a door](js-walk-paths.rofl.md#tok_b).

A job N is a door either:

1. if rt(F) [hands on](js-named-calls.rofl.md#jobs) some job and N is rt(F);
2. if all of:
   - F [is asked of its argument](#socket) at an index I some job;
   - N is as(F, I);
   - unless F [is kept](#kept_fn).

As(F, an index I) hands on a job J if all of:
  - F [is asked of its argument](#socket) at I J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - unless F [is kept](#kept_fn).

> a job that belongs to one object, `own(O, T)`, and a run travel by themselves: they are few

A node X is asked a job N either:

1. if all of:
   - F [is asked of its argument](#socket) at an index I run(C);
   - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
   - N is run(C);
   - unless F [is kept](#kept_fn);
2. if all of:
   - F [is asked of its argument](#socket) at an index I run_on(O, C);
   - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, X);
   - N is run_on(O, C);
   - unless F [is kept](#kept_fn).

F hands out a job N either:

1. if all of:
   - an invocation X [is asked of its result](js-named-calls.rofl.md#result) run(C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(X);
2. if all of:
   - a node X [is asked within](#inner) some frame and run(C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(X);
3. if F [is asked with no call at hand](#loose) run(C) and N is run(C);
4. if all of:
   - an invocation X [is asked of its result](js-named-calls.rofl.md#result) run_on(O, C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(X);
5. if all of:
   - a node X [is asked within](#inner) some frame and run_on(O, C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(X);
6. if F [is asked with no call at hand](#loose) run_on(O, C) and N is run_on(O, C).

A node E is asked within a frame N and X either:

1. if [`tail`](#tail)(F, E), F [hands out](#out) run(C), N is `none`, and X is run(C);
2. if [`tail`](#tail)(F, E), F [hands out](#out) run_on(O, C), N is `none`, and X is run_on(O, C).

A node is asked own(O, T) if all of:
  - F [is asked of its argument](#socket) at an index I own(O, T);
  - [`handed_by`](js-named-calls.rofl.md#handed_by)(F, I, it);
  - unless F [is kept](#kept_fn).

F hands out a job N either:

1. if all of:
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) own(O, T);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C);
2. if all of:
   - a node C [is asked within](#inner) some frame and own(O, T);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T);
   - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C).

`free`(T) if a job T [is a job of its own](js-walk-throws.rofl.md#tok).

`free`(at(K, T)) if some node [is asked](js-bundles.rofl.md#does) at(K, T).

`free`(at(K, T)) if some function [is asked of its argument](#socket) at some index at(K, T).

`free`(back(T)) if some function [is asked of its argument](#socket) at some index back(T).

`free`(back(T)) if some node [is asked](js-bundles.rofl.md#does) back(T).

`free`(put(K, V)) if some node [is asked](js-bundles.rofl.md#does) put(K, V).

`free`(hrun(M, I)) if some node [is asked](js-bundles.rofl.md#does) hrun(M, I).

`free`(wait(A)) if some node [is asked](js-bundles.rofl.md#does) wait(A).

> opened at X: the jobs inside, one within another

<a id="open"></a>A node opens a job T if all of:
  - it [is asked](js-bundles.rofl.md#does) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - [`runs_out`](#runs_out)(it);
  - unless it [is a function](js-text.rofl.md#is_fn).

<a id="runs_out"></a>`runs_out`(E) either:

1. if [`is_host`](js-walk-effects.rofl.md#is_host)(E, something);
2. if [`settler`](js-walk-throws.rofl.md#settler)(E, something, something).

> THE OBJECT KEEPS THE JOB AS IT CAME. Of all that lies behind T it is asked one thing for each key K it has: who reads K
> there. That is one job, `rd(T, K)`, the same for every object T came to, and it is opened where a value ends.

A node meets a job T if all of:
  - it [is asked](js-bundles.rofl.md#does) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - [`born`](js-named-calls.rofl.md#born)(it);
  - unless it [is a function](js-text.rofl.md#is_fn).

`obj_key`(K) either:

1. if [`has_k`](js-named-calls.rofl.md#has_k)(something, K);
2. if [`class_k`](js-named-calls.rofl.md#class_k)(something, K).

<a id="leads"></a>A job T leads to the key K either:

1. if T [asks the key](#j_at) K and some job, and [`obj_key`](js-libraries.rofl.md#obj_key)(K);
2. if [`handed_to`](#handed_to)(T, U) and a job U [leads to the key](#leads) K.

> (a copy of a copy: what it is handed as, `ro(U)`, asks what U asks)

<a id="handed_to"></a>`handed_to`(T, U) either:

1. if all of:
   - a job T [holds the job](#j_full) U;
   - [`base_t`](js-walk-paths.rofl.md#base_t)(T);
   - [`base_t`](js-walk-paths.rofl.md#base_t)(U);
2. if a job T [holds the job](#j_full) ro(U) and [`base_t`](js-walk-paths.rofl.md#base_t)(T).

> the question asked by a job under a key; a copy asks it as the thing itself does

`asks_by` of T, K and R is read through its rules and never stored.

<a id="asks_by"></a>`asks_by`(T, K, rd(T, K)) if [`base_t`](js-walk-paths.rofl.md#base_t)(T) and a job T [leads to the key](#leads) K.

`asks_by`(ro(T), K, rd(T, K)) if [`ro_from`](#ro_from)(T) and a job T [leads to the key](#leads) K.

<a id="puts_in"></a>`puts_in`(T, K, V) either:

1. if [`j_put`](#j_put)(T, K, V);
2. if all of:
   - T [holds the job](#j_full) U;
   - [`base_t`](js-walk-paths.rofl.md#base_t)(T);
   - [`puts_in`](#puts_in)(U, K, V).

> WHAT IS COPIED FROM IS ASKED WHAT THE COPY IS ASKED, whole, as the one job `ro(T)`: T, but what T writes stays on the copy

A node S is asked a job R either:

1. if all of:
   - [`written`](js-text.rofl.md#written)(O, `copied`, S);
   - a node O [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`ro_of`](#ro_of)(T, R);
2. if all of:
   - [`written`](js-text.rofl.md#written)(O, `copied`, S);
   - [`open_h`](#open_h)(O, T);
   - [`ro_of`](#ro_of)(T, R);
3. if [`put_on`](#put_on)(O, `copied`, S), [`at_job`](#at_job)(O, T), and [`ro_of`](#ro_of)(T, R).

<a id="at_job"></a>`at_job`(O, T) if an object O [asks of the object](js-named-calls.rofl.md#inst) T and T [holds work](js-named-calls.rofl.md#full).

<a id="ro_from"></a>`ro_from`(T) either:

1. if [`written`](js-text.rofl.md#written)(O, `copied`, something) and a node O [meets](js-named-calls.rofl.md#at_obj) a job T;
2. if [`written`](js-text.rofl.md#written)(O, `copied`, something) and [`open_h`](#open_h)(O, T);
3. if [`put_on`](#put_on)(O, `copied`, something) and [`at_job`](#at_job)(O, T).

<a id="ro_of"></a>`ro_of`(T, ro(T)) if [`ro_from`](#ro_from)(T) and [`base_t`](js-walk-paths.rofl.md#base_t)(T).

`ro_of`(ro(T), ro(T)) if [`ro_from`](#ro_from)(ro(T)).

Ro(a job T) hands on T if [`ro_of`](#ro_of)(T, ro(T)) and [`base_t`](js-walk-paths.rofl.md#base_t)(T).

Ro(T) is a door if [`ro_of`](#ro_of)(something, ro(T)).

`base_t`(N) either:

1. if gd(U) [is a door](js-walk-paths.rofl.md#tok_b) and N is gd(U);
2. if gu(U) [is a door](js-walk-paths.rofl.md#tok_b) and N is gu(U);
3. if lo(F) [is a door](js-walk-paths.rofl.md#tok_b) and N is lo(F);
4. if fd(P) [is a door](js-walk-paths.rofl.md#tok_b) and N is fd(P);
5. if rt(F) [is a door](js-walk-paths.rofl.md#tok_b) and N is rt(F);
6. if as(F, I) [is a door](js-walk-paths.rofl.md#tok_b) and N is as(F, I);
7. if ea(J) [is a door](js-walk-paths.rofl.md#tok_b) and N is ea(J).

A job N waits on a key either:

1. if some node [is asked](js-bundles.rofl.md#does) at(K, rd(T, K)) and N is rd(T, K);
2. if some object [asks of the object](js-named-calls.rofl.md#inst) at(K, rd(T, K)) and N is rd(T, K);
3. if [`holds`](js-named-calls.rofl.md#holds)(something, at(K, rd(T, K))) and N is rd(T, K).

A job is a job of its own if it [waits on a key](js-libraries.rofl.md#rd_t).

`plain_t`(R) if a job R [waits on a key](js-libraries.rofl.md#rd_t).

A job hands on it if it [waits on a key](js-libraries.rofl.md#rd_t).

> what stands behind it is read there only: a value on its way is given the question, not its list
> a function there is run, given back from, or handed on: only that is kept of all behind the question

<a id="jobs_in"></a>`jobs_in`(T, J) if [`looked`](js-libraries.rofl.md#looked)(T) and [`runs_in`](#runs_in)(T, J).

> (looked for through the jobs only from where a function came, `wants_run`)

<a id="wants_run"></a>`wants_run`(T) if [`looked`](js-libraries.rofl.md#looked)(T).

`wants_run`(R) if [`comes_in`](#comes_in)(R).

`wants_run`(U) if [`in_job`](#in_job)(something, U).

`wants_run`(T) if a node E [opens](#open) a job T and E [is a function](js-text.rofl.md#is_fn).

`wants_run`(U) if [`wants_run`](#wants_run)(T) and [`j_tok`](#j_tok)(T, U), unless [`shut`](#shut)(T).

`wants_run`(U) if all of:
  - [`wants_run`](#wants_run)(R);
  - [`rd_un`](#rd_un)(R, U);
  - a job U [is a door](js-walk-paths.rofl.md#tok_b).

<a id="runs_in"></a>`runs_in`(R, N) either:

1. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, run(C)), and N is run(C);
2. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, run_on(O, C)), and N is run_on(O, C);
3. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, back(J)), and N is back(J);
4. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, hrun(M, I)), and N is hrun(M, I);
5. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, U), and [`runs_in`](#runs_in)(U, N).

`jobs_in`(T, J) if [`looked`](js-libraries.rofl.md#looked)(T) and a job T [hands on](js-named-calls.rofl.md#jobs) a job J.

<a id="comes_in"></a>`comes_in`(R) if all of:
  - [`looked`](js-libraries.rofl.md#looked)(T);
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t).

`jobs_in`(T, J) if all of:
  - [`looked`](js-libraries.rofl.md#looked)(T);
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t);
  - [`runs_in`](#runs_in)(R, J).

<a id="ends_at"></a>A node E ends at a job R either:

1. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`born`](js-named-calls.rofl.md#born)(E);
2. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`modm`](js-text.rofl.md#modm)(E, something, something);
3. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`pkg`](js-walk-effects.rofl.md#pkg)(E, something);
4. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`by_call`](#by_call)(E, something, something).

> a parameter of a function kept in a field, or of the one that keeps it: there a run of the object's own body goes by the object

A node E ends at a job R either:

1. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`param`](js-named-calls.rofl.md#param)(E, F, something);
   - F [is kept](#kept_fn);
2. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`param`](js-named-calls.rofl.md#param)(E, F, something);
   - [`keeper_fn`](#keeper_fn)(F).

<a id="in_tok"></a>`in_tok`(T, R) if all of:
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job R;
  - T [is a door](js-walk-paths.rofl.md#tok_b);
  - R [waits on a key](js-libraries.rofl.md#rd_t).

`read_open`(R) either:

1. if some node [ends at](#ends_at) a job R;
2. if [`looked`](js-libraries.rofl.md#looked)(R) and a job R [waits on a key](js-libraries.rofl.md#rd_t);
3. if [`in_tok`](#in_tok)(something, R);
4. if [`inst_rd`](#inst_rd)(something, R).

<a id="inst_rd"></a>`inst_rd`(O, R) if an object O [asks of the object](js-named-calls.rofl.md#inst) R and R [waits on a key](js-libraries.rofl.md#rd_t).

`read_open`(R) either:

1. if [`comes_in`](#comes_in)(R);
2. if [`at_this`](#at_this)(something, R).

<a id="stood"></a>`stood`(T, K) if [`read_open`](js-walk-values.rofl.md#read_open)(rd(T, K)).

`step_k` of T, K and U is read through its rules and never stored.

<a id="step_k"></a>`step_k`(T, K, U) if all of:
  - [`handed_to`](#handed_to)(T, U);
  - a job U [leads to the key](#leads) K;
  - [`stood`](#stood)(T, K).

A job N hands on under its key J either:

1. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and X;
   - X [hands on](js-named-calls.rofl.md#jobs) J;
   - N is rd(T, K);
2. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and back(X);
   - N is rd(T, K);
   - J is back(X).

> which reads ask it: only where that is looked at

<a id="read_by"></a>`read_by`(R) if [`looked`](js-libraries.rofl.md#looked)(R) and a job R [waits on a key](js-libraries.rofl.md#rd_t).

> (the steps are in goes_to_rd already)

`read_by`(rd(U, K)) if all of:
  - [`read_by`](#read_by)(rd(T, K));
  - [`handed_to`](#handed_to)(T, U);
  - [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(rd(T, K), rd(U, K));
  - [`stood`](#stood)(T, K).

<a id="reader"></a>`reader`(E, N) either:

1. if [`read_by`](#read_by)(rd(T, K)), a job T [asks the key](#j_at) K and to(N), and E is rd(T, K);
2. if all of:
   - [`reader`](#reader)(rd(U, K), N);
   - [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(rd(T, K), rd(U, K));
   - [`read_by`](#read_by)(rd(T, K));
   - [`handed_to`](#handed_to)(T, U);
   - [`stood`](#stood)(T, K);
   - E is rd(T, K).

<a id="rd_at"></a>`rd_at`(R, K, J) if a job R [hands on under its key](js-named-calls.rofl.md#rd_in) at(K, J).

> A QUESTION THAT LEADS TO ANOTHER ONE HOLDS THE ANSWERS OF BOTH, so what is given it is given the answers, and never the other
> question to open again: in a ring of questions each would open all the others
> (and a job that holds another whole asks what that one is asked: one step, so that a ring of jobs keeps its list once)

`goes_to_rd`(N, E) either:

1. if [`step_k`](#step_k)(T, K, U), N is rd(T, K), and E is rd(U, K);
2. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and E;
   - E [waits on a key](js-libraries.rofl.md#rd_t);
   - N is rd(T, K);
3. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and X;
   - [`hands_rd`](#hands_rd)(X, E);
   - N is rd(T, K).

> (what is not opened where the job is told: `tok_b` has the answers already)

<a id="hands_rd"></a>`hands_rd`(N, U) either:

1. if all of:
   - to(A) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is to(A);
2. if all of:
   - rs(A) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is rs(A);
3. if all of:
   - fr(A) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is fr(A);
4. if all of:
   - fm(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is fm(A, B);
5. if all of:
   - ks(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is ks(A, B);
6. if all of:
   - ob(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is ob(A, B);
7. if all of:
   - par(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is par(A, B);
8. if all of:
   - cp(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is cp(A, B);
9. if all of:
   - dp(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is dp(A, B);
10. if all of:
   - th(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is th(A, B);
11. if all of:
   - me(A, B, C) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is me(A, B, C);
12. if all of:
   - kt(A, B, C) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is kt(A, B, C);
13. if all of:
   - as(X, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - X [is kept](#kept_fn);
   - N is as(X, B).

`read_open`(U) if [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(something, U).

`rd_at`(R, K, J) if [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(R, U) and [`rd_at`](#rd_at)(U, K, J).

<a id="rd_un"></a>`rd_un`(R, J) if [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(R, U) and [`rd_un`](#rd_un)(U, J).

`not_at`(N) either:

1. if some job [hands on](js-named-calls.rofl.md#jobs) to(A) and N is to(A);
2. if some job [hands on](js-named-calls.rofl.md#jobs) rs(A) and N is rs(A);
3. if some job [hands on](js-named-calls.rofl.md#jobs) fr(A) and N is fr(A);
4. if some job [hands on](js-named-calls.rofl.md#jobs) fm(A, B) and N is fm(A, B);
5. if some job [hands on](js-named-calls.rofl.md#jobs) ks(A, B) and N is ks(A, B);
6. if some job [hands on](js-named-calls.rofl.md#jobs) ob(A, B) and N is ob(A, B);
7. if some job [hands on](js-named-calls.rofl.md#jobs) par(A, B) and N is par(A, B);
8. if some job [hands on](js-named-calls.rofl.md#jobs) cp(A, B) and N is cp(A, B);
9. if some job [hands on](js-named-calls.rofl.md#jobs) dp(A, B) and N is dp(A, B);
10. if some job [hands on](js-named-calls.rofl.md#jobs) me(A, B, C) and N is me(A, B, C);
11. if some job [hands on](js-named-calls.rofl.md#jobs) kw(A) and N is kw(A);
12. if some job [hands on](js-named-calls.rofl.md#jobs) th(A, B) and N is th(A, B);
13. if some job [hands on](js-named-calls.rofl.md#jobs) as(A, B) and N is as(A, B);
14. if some job [hands on](js-named-calls.rofl.md#jobs) rt(A) and N is rt(A);
15. if some job [hands on](js-named-calls.rofl.md#jobs) fd(A) and N is fd(A);
16. if some job [hands on](js-named-calls.rofl.md#jobs) run(A) and N is run(A);
17. if some job [hands on](js-named-calls.rofl.md#jobs) run_on(A, B) and N is run_on(A, B);
18. if some job [hands on](js-named-calls.rofl.md#jobs) back(A) and N is back(A);
19. if some job [hands on](js-named-calls.rofl.md#jobs) hrun(A, B) and N is hrun(A, B);
20. if some job [hands on](js-named-calls.rofl.md#jobs) put(A, B) and N is put(A, B);
21. if some job [hands on](js-named-calls.rofl.md#jobs) own(A, B) and N is own(A, B);
22. if some job [hands on](js-named-calls.rofl.md#jobs) gd(A) and N is gd(A);
23. if some job [hands on](js-named-calls.rofl.md#jobs) gu(A) and N is gu(A);
24. if some job [hands on](js-named-calls.rofl.md#jobs) what(A) and N is what(A);
25. if some job [hands on](js-named-calls.rofl.md#jobs) wait(A) and N is wait(A);
26. if some job [hands on](js-named-calls.rofl.md#jobs) els(A) and N is els(A);
27. if some job [hands on](js-named-calls.rofl.md#jobs) ea(A) and N is ea(A);
28. if some job [hands on](js-named-calls.rofl.md#jobs) said(A) and N is said(A);
29. if some job [hands on](js-named-calls.rofl.md#jobs) by(A) and N is by(A);
30. if some job [hands on](js-named-calls.rofl.md#jobs) swap(A) and N is swap(A);
31. if some job [hands on](js-named-calls.rofl.md#jobs) kept(A, B, C) and N is kept(A, B, C);
32. if some job [hands on](js-named-calls.rofl.md#jobs) kt(A, B, C) and N is kt(A, B, C);
33. if some job [asks the key](#j_at) some key and back(X), and N is back(X).

`rd_un`(R, J) if a job R [hands on under its key](js-named-calls.rofl.md#rd_in) J and [`not_at`](js-walk-paths.rofl.md#not_at)(J).

A node

- is asked a job J if it [ends at](#ends_at) a job R and [`rd_un`](#rd_un)(R, J).
- is asked at(K, J) if all of:
  - it [ends at](#ends_at) a job R;
  - [`rd_at`](#rd_at)(R, K, J);
  - [`has_k`](js-named-calls.rofl.md#has_k)(it, K).
- is asked at(K, J) if [`all_at`](js-named-calls.rofl.md#all_at)(it, R) and [`rd_at`](#rd_at)(R, K, J).

`all_at`(E, R) either:

1. if a node E [ends at](#ends_at) a job R and [`pkg`](js-walk-effects.rofl.md#pkg)(E, something);
2. if a node E [ends at](#ends_at) a job R and [`by_call`](#by_call)(E, something, something);
3. if a node E [ends at](#ends_at) a job R and [`param`](js-named-calls.rofl.md#param)(E, something, something);
4. if a node E [ends at](#ends_at) a job R and E [is a function](js-text.rofl.md#is_fn).

A job

- hands on a job J if [`in_tok`](#in_tok)(it, R) and [`rd_un`](#rd_un)(R, J).
- hands on at(K, J) if [`in_tok`](#in_tok)(it, R) and [`rd_at`](#rd_at)(R, K, J).

An object

- asks of the object J if [`inst_rd`](#inst_rd)(it, R) and [`rd_un`](#rd_un)(R, J).
- asks of the object at(K, J) if all of:
  - [`inst_rd`](#inst_rd)(it, R);
  - [`rd_at`](#rd_at)(R, K, J);
  - it [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`class_k`](js-named-calls.rofl.md#class_k)(CD, K).

Any(CD) asks of the object at(K, J) if [`inst_rd`](#inst_rd)(any(CD), R), [`rd_at`](#rd_at)(R, K, J), and [`below_k`](#below_k)(CD, K).

<a id="at_this"></a>`at_this`(X, R) if all of:
  - [`in_literal`](#in_literal)(X, something);
  - a node X [is asked](js-bundles.rofl.md#does) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t).

<a id="of_this"></a>`of_this`(X, J) if [`at_this`](#at_this)(X, R) and [`rd_un`](#rd_un)(R, J).

`of_this`(X, at(K, J)) if [`at_this`](#at_this)(X, R) and [`rd_at`](#rd_at)(R, K, J).

`holds`(O, J) if [`of_this`](#of_this)(X, J) and [`in_literal`](#in_literal)(X, O).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, K);
   - [`asks_by`](#asks_by)(T, K, R);
   - N is at(K, R);
   - unless [`per_call`](#per_call)(E, K);
2. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`puts_in`](#puts_in)(T, K, V);
   - N is put(K, V).

A node opens a job U if all of:
  - it [opens](#open) a job T;
  - T [holds the job](#j_full) U;
  - unless it [is a function](js-text.rofl.md#is_fn).

> through a door: what was made by `new` by its class, a literal and a list only where the test says "not of the class"

A node E opens a job N either:

1. if all of:
   - E [opens](#open) a job T;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - unless E [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - E [opens](#open) a job T;
   - T [holds the door](#doors_in) U;
   - [`host_door`](#host_door)(U);
   - N is gu(U);
   - unless E [is a function](js-text.rofl.md#is_fn).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`of_host_class`](#of_host_class)(E);
   - T [holds the door](#doors_in) U;
   - [`host_door`](#host_door)(U);
   - N is gu(U);
2. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - E [makes an object of](js-jsx.rofl.md#new) a class CD;
   - T [holds the door](#doors_in) U;
   - [`let_in`](#let_in)(CD, U);
   - N is gu(U);
3. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - E [makes an object of](js-jsx.rofl.md#new) a class CD;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - unless [`kept_out`](#kept_out)(CD, U);
4. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless [`no_list`](#no_list)(U);
5. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless [`array`](#array)(E);
6. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`array`](#array)(E);
   - T [holds the door](#doors_in) U;
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, `list`) in the walk;
   - N is gu(U).

<a id="of_host_class"></a>`of_host_class`(E) either:

1. if E [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
2. if E [makes an object of](js-jsx.rofl.md#new) a class CD and [`host_class`](#host_class)(CD).

<a id="plain_door"></a>`plain_door`(U) if [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk, unless [`of_a_kind`](#of_a_kind)(U).

A job N holds the door U either:

1. if [`past_guard`](#past_guard)(U, gd(U)) and N is gd(U);
2. if N [holds the job](#j_full) V and V [holds the door](#doors_in) U.

<a id="shut"></a>`shut`(N) either:

1. if [`of_a_kind`](#of_a_kind)(U) and N is gd(U);
2. if [`by_fn_kind`](#by_fn_kind)(U) and N is gd(U).

A node is asked gu(a node U) if all of:
  - [`fn_came`](#fn_came)(it, T);
  - a job T [holds the door](#doors_in) U;
  - [`lets_fn`](#lets_fn)(it, U).

<a id="fn_came"></a>`fn_came`(F, T) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) a job T;
  - F [is a function](js-text.rofl.md#is_fn);
  - T [is a job of its own](js-walk-throws.rofl.md#tok).

<a id="lets_fn"></a>`lets_fn`(F, U) if [`by_kind`](#by_kind)(U, How) and [`of_fn_kind`](#of_fn_kind)(F, How).

<a id="by_kind"></a>`by_kind`(U, How) either:

1. if [`guard`](js-concurrency.rofl.md#guard)(U, How, `async_fn`) in the walk;
2. if [`back_door`](#back_door)(something, bk(C, How), C, How) and U is bk(C, How).

<a id="of_fn_kind"></a>`of_fn_kind`(F, N) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - [`mark`](#mark)(F, `async`);
   - N is `truthy`;
   - unless [`mark`](#mark)(F, `generator`);
2. if F [is a function](js-text.rofl.md#is_fn) and N is `falsy`, unless [`mark`](#mark)(F, `async`);
3. if [`mark`](#mark)(F, `async`), [`mark`](#mark)(F, `generator`), and N is `falsy`.

> a job that holds nothing to do with a thing is not opened

A job T holds work either:

1. if T [asks the key](#j_at) some key and some job;
2. if [`j_put`](#j_put)(T, something, something);
3. if [`j_run`](#j_run)(T, something);
4. if [`j_run_on`](#j_run_on)(T, something, something);
5. if [`j_own`](#j_own)(T, something).

<a id="j_own"></a>`j_own`(T, own(O, S)) if a job T [is a door](js-walk-paths.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) own(O, S).

<a id="owns_in"></a>`owns_in`(T, J) either:

1. if [`j_own`](#j_own)(T, J);
2. if T [holds the job](#j_full) U and [`owns_in`](#owns_in)(U, J).

A node is asked a job J if all of:
  - it [is asked](js-bundles.rofl.md#does) a job T;
  - [`born`](js-named-calls.rofl.md#born)(it);
  - [`owns_in`](#owns_in)(T, J).

A job T holds work either:

1. if [`j_back`](#j_back)(T, something);
2. if [`j_hrun`](#j_hrun)(T, something, something);
3. if [`j_tok`](#j_tok)(T, U) and a job U [holds work](js-named-calls.rofl.md#full).

<a id="j_full"></a>A job holds the job U if all of:
  - [`j_tok`](#j_tok)(it, U);
  - U [holds work](js-named-calls.rofl.md#full);
  - unless [`door`](#door)(it, something, something).

`j_lit`(T, U) either:

1. if a job T [holds the job](#j_full) U;
2. if all of:
   - [`door`](#door)(T, U, X);
   - a job U [holds work](js-named-calls.rofl.md#full);
   - unless [`of_a_kind`](#of_a_kind)(X).

<a id="j_fn"></a>`j_fn`(T, U) if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U).

> a function is only run or given back from: few jobs hold that

A node opens a job T if all of:
  - it [is asked](js-bundles.rofl.md#does) T;
  - [`fn_tok`](#fn_tok)(T);
  - it [is a function](js-text.rofl.md#is_fn).

<a id="fn_tok"></a>`fn_tok`(T) either:

1. if [`j_back`](#j_back)(T, something);
2. if [`j_hrun`](#j_hrun)(T, something, something);
3. if [`j_run`](#j_run)(T, something);
4. if [`at_door`](#at_door)(T, U, something) and [`fn_tok`](#fn_tok)(gu(U));
5. if [`j_run_on`](#j_run_on)(T, something, something);
6. if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U), unless [`shut`](#shut)(T).

A node E is asked a job N either:

1. if E [opens](#open) a job T, [`j_run`](#j_run)(T, C), and N is run(C);
2. if all of:
   - E [opens](#open) a job T;
   - E [is a function](js-text.rofl.md#is_fn);
   - [`runs_in`](#runs_in)(T, N);
3. if E [opens](#open) a job T, [`j_run_on`](#j_run_on)(T, O, C), and N is run_on(O, C);
4. if E [opens](#open) a job T, [`j_back`](#j_back)(T, J), and N is back(J);
5. if E [opens](#open) a job T, [`j_hrun`](#j_hrun)(T, M, I), and N is hrun(M, I).

> `{ ...meta, k: v }`: meta is given the job as it came, not every job inside it, or each such function would hold a copy of all

A node X is asked a job T either:

1. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) T;
   - T [holds work](js-named-calls.rofl.md#full);
   - [`spread`](js-jsx.rofl.md#spread)(E, X);
2. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) T;
   - T [waits on a key](js-libraries.rofl.md#rd_t);
   - [`spread`](js-jsx.rofl.md#spread)(E, X).

`has_k`(E, K) either:

1. if [`has`](js-jsx.rofl.md#has)(E, K, something);
2. if [`modm`](js-text.rofl.md#modm)(E, K, something);
3. if [`elem`](js-jsx.rofl.md#elem)(E, something) and K is `each`;
4. if [`bag`](#bag)(E) and K is `each`.

> what lies in it at no place said may be the one at any place
> (asked of the job, not kept with each list)

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, `each`);
   - [`asks_by`](#asks_by)(T, nth(K), R);
   - N is at(nth(K), R);
2. if all of:
   - E [ends at](#ends_at) a job R;
   - [`rd_at`](#rd_at)(R, nth(K), J);
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, `each`);
   - N is at(nth(K), J).

`holds`(O, at(nth(K), R)) if all of:
  - [`open_h`](#open_h)(O, T);
  - [`has_k`](js-named-calls.rofl.md#has_k)(O, `each`);
  - [`asks_by`](#asks_by)(T, nth(K), R).

`obj_key`(nth(K)) if [`elof_at`](js-text.rofl.md#elof_at)(something, K).

`has_k`(E, N) either:

1. if [`elem_at`](js-dataflow.rofl.md#elem_at)(E, K, something) in the walk and N is nth(K);
2. if E [is asked](js-bundles.rofl.md#does) put(N, something);
3. if E [makes an object of](js-jsx.rofl.md#new) a class CD and [`class_k`](js-named-calls.rofl.md#class_k)(CD, N);
4. if E [stands as a class](js-prototypes.rofl.md#cls) and [`class_k`](js-named-calls.rofl.md#class_k)(E, N).

`class_k`(CD, K) either:

1. if a class CD [stands on](#above) a class X, and X [holds for its objects](js-prototypes.rofl.md#field) K and some node;
2. if a class CD [stands on](#above) a class X and [`place`](js-types.rofl.md#place)(X, K) in the walk;
3. if [`put_on`](#put_on)(O, K, something) and an object O [is made of](js-named-calls.rofl.md#class_of) a class CD.

<a id="below_k"></a>`below_k`(CD, K) if a class B [stands on](#above) a class CD and [`class_k`](js-named-calls.rofl.md#class_k)(B, K).

> which keys, the class says: every object of it is asked the same of the same job

<a id="class_at"></a>`class_at`(CD, T) if all of:
  - an object O [asks of the object](js-named-calls.rofl.md#inst) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - O [is made of](js-named-calls.rofl.md#class_of) a class CD.

<a id="class_asks"></a>`class_asks`(CD, T, K, R) if all of:
  - [`class_at`](#class_at)(CD, T);
  - [`class_k`](js-named-calls.rofl.md#class_k)(CD, K);
  - [`asks_by`](#asks_by)(T, K, R).

An object asks of the object at(K, R) if all of:
  - it [asks of the object](js-named-calls.rofl.md#inst) T;
  - it [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`class_asks`](#class_asks)(CD, T, K, R).

<a id="any_asks"></a>`any_asks`(CD, K, R) if all of:
  - any(CD) [asks of the object](js-named-calls.rofl.md#inst) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - [`below_k`](#below_k)(CD, K);
  - [`asks_by`](#asks_by)(T, K, R).

An object N asks of the object E either:

1. if [`any_asks`](#any_asks)(CD, K, R), N is any(CD), and E is at(K, R);
2. if all of:
   - N [asks of the object](js-named-calls.rofl.md#inst) T;
   - T [holds work](js-named-calls.rofl.md#full);
   - [`puts_in`](#puts_in)(T, K, V);
   - E is put(K, V).

`open_h`(O, T) either:

1. if all of:
   - a node O [is asked](js-bundles.rofl.md#does) a job T;
   - T [holds work](js-named-calls.rofl.md#full);
   - [`modm`](js-text.rofl.md#modm)(O, something, something);
2. if all of:
   - [`in_literal`](#in_literal)(X, O);
   - a node X [is asked](js-bundles.rofl.md#does) a job T;
   - T [holds work](js-named-calls.rofl.md#full);
3. if all of:
   - [`of_this`](#of_this)(X, T);
   - a job T [holds work](js-named-calls.rofl.md#full);
   - [`in_literal`](#in_literal)(X, O).

`holds`(O, at(K, R)) if all of:
  - [`open_h`](#open_h)(O, T);
  - [`has_k`](js-named-calls.rofl.md#has_k)(O, K);
  - [`asks_by`](#asks_by)(T, K, R).

> which doors, the class says too

`class_door`(CD, T, U) either:

1. if all of:
   - [`class_at`](#class_at)(CD, T);
   - a job T [holds the door](#doors_in) U;
   - [`let_in`](#let_in)(CD, U);
2. if all of:
   - [`class_at`](#class_at)(CD, T);
   - [`host_class`](#host_class)(CD);
   - a job T [holds the door](#doors_in) U;
   - [`host_door`](#host_door)(U);
3. if all of:
   - [`class_at`](#class_at)(CD, T);
   - a job T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - unless [`kept_out`](#kept_out)(CD, U).

An object O asks of the object N either:

1. if all of:
   - O [asks of the object](js-named-calls.rofl.md#inst) T;
   - O [is made of](js-named-calls.rofl.md#class_of) a class CD;
   - [`class_door`](#class_door)(CD, T, U);
   - N is gu(U);
2. if all of:
   - any(a class CD) [asks of the object](js-named-calls.rofl.md#inst) T;
   - T [holds the door](#doors_in) U;
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, X) in the walk;
   - a class X [is said to stand on](#above_said) CD;
   - O is any(CD);
   - N is gu(U).

`open_h`(O, gu(U)) if all of:
  - [`open_h`](#open_h)(O, T);
  - a job T [holds the door](#doors_in) U;
  - [`plain_door`](#plain_door)(U).

A node is asked a job T if all of:
  - [`in_literal`](#in_literal)(X, O);
  - a node X [is asked](js-bundles.rofl.md#does) T;
  - T [is a job of its own](js-walk-throws.rofl.md#tok);
  - [`spread`](js-jsx.rofl.md#spread)(O, it).

`holds`(O, put(K, V)) if [`open_h`](#open_h)(O, T) and [`puts_in`](#puts_in)(T, K, V).

`passes`(F, I, T), in the walk if all of:
  - F [is asked of its argument](#socket) at an index I a job T;
  - T [is a door](js-walk-paths.rofl.md#tok_b);
  - F [is kept](#kept_fn).

<a id="in_job"></a>`in_job`(T, U) if all of:
  - [`looked`](js-libraries.rofl.md#looked)(T);
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job U;
  - U [is a door](js-walk-paths.rofl.md#tok_b).

`jobs_in`(T, J) if [`in_job`](#in_job)(T, U) and [`runs_in`](#runs_in)(U, J).

`runs_in`(T, N) either:

1. if [`wants_run`](#wants_run)(T), [`j_run`](#j_run)(T, C), and N is run(C);
2. if [`wants_run`](#wants_run)(T), [`j_run_on`](#j_run_on)(T, O, C), and N is run_on(O, C);
3. if [`wants_run`](#wants_run)(T), [`j_back`](#j_back)(T, J), and N is back(J);
4. if [`wants_run`](#wants_run)(T), [`j_hrun`](#j_hrun)(T, M, I), and N is hrun(M, I);
5. if all of:
   - [`wants_run`](#wants_run)(T);
   - [`j_tok`](#j_tok)(T, U);
   - [`runs_in`](#runs_in)(U, N);
   - unless [`shut`](#shut)(T).

> a door by the kind of a function goes along as it is: each function that comes to it goes in or not

`runs_in`(T, gd(U)) if all of:
  - [`wants_run`](#wants_run)(T);
  - [`j_tok`](#j_tok)(T, gd(U));
  - [`by_kind`](#by_kind)(U, something).

`looked`(T) either:

1. if [`met`](#met)(something, T);
2. if all of:
   - some object [is asked of the object](js-walk-language.rofl.md#of) key(a class X, a key K) and T;
   - X [keeps](js-walk-language.rofl.md#kept) K and F;
   - F [is kept](#kept_fn);
3. if [`brought`](#brought)(something, something, something, T).

> a job inside a job, by its kind and key

<a id="j_at"></a>A job asks the key K and J if it [is a door](js-walk-paths.rofl.md#tok_b) and it [hands on](js-named-calls.rofl.md#jobs) at(K, J).

<a id="j_run"></a>`j_run`(T, C) if a job T [is a door](js-walk-paths.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) run(C).

<a id="j_run_on"></a>`j_run_on`(T, O, C) if a job T [is a door](js-walk-paths.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) run_on(O, C).

<a id="j_back"></a>`j_back`(T, J) if a job T [is a door](js-walk-paths.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) back(J).

<a id="j_hrun"></a>`j_hrun`(T, M, I) if a job T [is a door](js-walk-paths.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) hrun(M, I).

<a id="j_put"></a>`j_put`(T, K, V) if a job T [is a door](js-walk-paths.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) put(K, V).

<a id="j_tok"></a>`j_tok`(T, U) if all of:
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job U;
  - U [is a door](js-walk-paths.rofl.md#tok_b);
  - T [is a door](js-walk-paths.rofl.md#tok_b).

> THE OTHER HALF OF A CLOSURE: what it hands on. `map(fn) { return derived(() => fn(this.get())) }`: the function that `fn`
> is was handed at a call X of `map`, so the argument beside it is worked out for the same X: `this` is what X is made on,
> a parameter of `map` is X's argument. `cp(F, I)`: all that is asked of the parameter I of F.

<a id="inner_call"></a>An invocation runs the parameter of M at an index J if it [calls what is at](js-jsx.rofl.md#callee) a node N and [`is_param`](js-dataflow.rofl.md#is_param)(N, M, J) in the walk.

> another object of the class of `this` is not `this`: what hangs on it does not hang on the call around

`hung`(C, I, E) if an invocation C [runs the parameter](#inner_call) of some function at some index and C [gets](js-jsx.rofl.md#arg) at an index I a node E.

`hung`(C, I, X) if all of:
  - [`hung`](#hung)(C, I, E);
  - a node E [is the value of](js-bundles.rofl.md#takes) a node X;
  - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
  - unless [`twin_of`](js-named-calls.rofl.md#twin_of)(E, something).

<a id="hangs_on"></a>`hangs_on`(C, I, M, L, Y, E) either:

1. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - [`param`](js-named-calls.rofl.md#param)(E, M, L);
   - Y is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, L) in the walk;
   - Y is `run`;
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is call(K);
   - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
4. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(K);
5. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [is an element of](js-text.rofl.md#elof) a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(`each`).

<a id="hangs_this"></a>`hangs_this`(C, I, M, X) either:

1. if all of:
   - [`hung`](#hung)(C, I, T);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - a node T [is the this of](js-text.rofl.md#this_of) M;
   - X is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) M;
   - X is call(K);
   - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - a node E [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) M;
   - X is read(K).

> `each(f) { for (const [, e] of this.map) f(e.value) }`: what lies in the map of the very object `each` is called on

`hangs_this`(C, I, M, read(K)) if all of:
  - [`hung`](#hung)(C, I, E);
  - an invocation C [runs the parameter](#inner_call) of M at some index;
  - [`in_member`](#in_member)(M, CD);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk.

<a id="in_member"></a>`in_member`(M, CD) if a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M, and M [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="framed_arg"></a>`framed_arg`(C, I) either:

1. if [`hangs_on`](#hangs_on)(C, I, something, something, something, something);
2. if [`hangs_this`](#hangs_this)(C, I, something, something).

> `cloneAndChange(o, fn) { return _clone(o, fn) }`: the function goes on to the one that runs it, and the value goes beside it.
> `on_to(Y, C, M, G, J)`: call Y in M hands M's own parameter J to G, where C runs it

<a id="cb_of"></a>`cb_of`(C, M, J) either:

1. if an invocation C [runs the parameter](#inner_call) of M at an index J;
2. if [`on_to`](#on_to)(something, C, M, something, J).

<a id="on_to"></a>`on_to`(Y, C, M, G, J) if all of:
  - [`cb_of`](#cb_of)(C, G, L);
  - a call Y [resolves to](js-callgraph.rofl.md#resolves) G;
  - Y [gets](js-jsx.rofl.md#arg) at an index L a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, J) in the walk.

<a id="beside"></a>`beside`(C, I, M, L, W) either:

1. if [`hangs_on`](#hangs_on)(C, I, M, L, W, something);
2. if [`with_it`](#with_it)(something, C, I, M, something, something, W, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk.

<a id="with_it"></a>`with_it`(Y, C, I, M, G, L, W, X) if all of:
  - [`on_to`](#on_to)(Y, C, M, G, something);
  - [`beside`](#beside)(C, I, G, L, W);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index L a node X.

> G calls itself for each element of the same value: what fn does to the value it does to all inside it

<a id="again"></a>`again`(Y, C, I, G, L) if [`with_it`](#with_it)(Y, C, I, G, G, L, `it`, X) and [`part_of`](#part_of)(X, G, L).

<a id="deep"></a>`deep`(C, I, G, L) if [`again`](#again)(something, C, I, G, L).

`deep`(C, I, M, N) if all of:
  - [`on_to`](#on_to)(Y, C, M, G, something);
  - [`deep`](#deep)(C, I, G, L);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index L a node X;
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

`handed_at`(F, X) if an invocation X [gets](js-jsx.rofl.md#arg) at some index a node F and F [is a function](js-text.rofl.md#is_fn).

<a id="one_site"></a>`one_site`(F) if [`handed_at`](js-walk-effects.rofl.md#handed_at)(F, something).

<a id="runs_any"></a>`runs_any`(X, G) if [`runs`](js-callgraph.rofl.md#runs)(X, G) in the walk.

<a id="for_call"></a>`for_call`(C, I, F, X, M) if all of:
  - [`covers`](#covers)(C, I, M);
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
  - [`handed_at`](js-walk-effects.rofl.md#handed_at)(F, X);
  - [`runs_any`](#runs_any)(X, M).

`handed_by`(F, I, X) if all of:
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`framed_arg`](#framed_arg)(C, I);
  - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I);
  - unless [`by_maker`](js-named-calls.rofl.md#by_maker)(C, I, F).

> `task(...args, done)`, `args.push(done); task.apply(this, args)`: handed over after a list of unknown length, done is what
> task has last

`handed_by`(F, I, X) if all of:
  - [`after_list`](#after_list)(C, X);
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
  - [`last_param`](#last_param)(F, I).

`lands`(X, T), in the walk if all of:
  - [`rest`](js-text.rofl.md#rest)(U, F, something);
  - a node U [is asked](js-bundles.rofl.md#does) at(`each`, T);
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
   - an invocation C [is given](js-structure.rofl.md#argument_at) at an index I a node X;
   - an index N is I + 1;
   - unless C [is given](js-structure.rofl.md#argument_at) at N some node;
   - unless [`spread_args`](#spread_args)(C, I, something);
2. if all of:
   - [`spread_args`](#spread_args)(C, something, L);
   - [`ends_in`](#ends_in)(L, X);
   - unless [`after_spread_any`](#after_spread_any)(C);
3. if all of:
   - an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by "apply";
   - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
   - [`ends_in`](#ends_in)(L, X).

<a id="after_spread_any"></a>`after_spread_any`(C) if [`after_spread`](js-dataflow.rofl.md#after_spread)(C, something) in the code.

<a id="ends_in"></a>`ends_in`(L, X) either:

1. if all of:
   - an invocation L [calls a member](js-callgraph.rofl.md#member_call) of some node "concat";
   - [`last_arg`](js-callgraph.rofl.md#last_arg)(L, X);
   - X is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`reads_param`](#reads_param)(L, F, N);
   - [`reads_param`](#reads_param)(R, F, N);
   - [`put_in`](js-named-calls.rofl.md#put_in)(R, X);
   - X is a [function](js-callgraph.rofl.md#fn_node).

<a id="reads_param"></a>`reads_param`(L, F, N) if F [uses](js-dataflow.rofl.md#param_use) N at a node L.

`handed_by`(F, I, Y) either:

1. if all of:
   - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - unless [`one_site`](#one_site)(F);
   - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I);
2. if all of:
   - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - [`handed_at`](js-walk-effects.rofl.md#handed_at)(F, X);
   - [`runs_any`](#runs_any)(X, G);
   - unless [`covers`](#covers)(C, I, G);
   - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I).

`onward`(Y, W, E) either:

1. if all of:
   - [`for_call`](#for_call)(C, I, F, X, M);
   - [`beside`](#beside)(C, I, M, L, W);
   - cp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job;
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index L a node Y;
   - E is cp(F, I);
   - unless Y [is the this of some class](#of_scope);
2. if all of:
   - [`for_call`](#for_call)(C, I, F, X, M);
   - [`hangs_this`](#hangs_this)(C, I, M, W);
   - cp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job;
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
   - E is cp(F, I);
   - unless Y [is the this of some class](#of_scope).

`free_this`(CD, W, cp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, X, M);
  - [`hangs_this`](#hangs_this)(C, I, M, W);
  - cp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job;
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
  - R [is the this of the class](js-prototypes.rofl.md#in_class) CD.

Cp(F, an index I) hands on a job J if F [is asked of its argument](#socket) at I J and [`one_site`](#one_site)(F).

`plain_t`(cp(F, I)) if cp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job.

> `dp(F, I)`: the same done to an element, and to each element inside it

`onward`(Y, read(`each`), dp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, X, M);
  - [`deep`](#deep)(C, I, M, L);
  - cp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job;
  - an invocation X [gets](js-jsx.rofl.md#arg) at an index L a node Y;
  - unless Y [is the this of some class](#of_scope).

<a id="deep_fn"></a>`deep_fn`(F, I) if [`for_call`](#for_call)(C, I, F, something, M) and [`deep`](#deep)(C, I, M, something).

A job N hands on a job J either:

1. if all of:
   - [`deep_fn`](#deep_fn)(F, I);
   - cp(F, I) [hands on](js-named-calls.rofl.md#jobs) J;
   - N is dp(F, I);
2. if all of:
   - [`deep_fn`](#deep_fn)(F, I);
   - cp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job;
   - N is dp(F, I);
   - J is at(`each`, dp(F, I)).

`plain_t`(dp(F, I)) if dp(F, I) [hands on](js-named-calls.rofl.md#jobs) some job.

> A LIST OR A MAP KEPT IN A FIELD. What lies in it is a place of its own beside the field, `el(K)`: `this.queue.push(v)`
> writes v to `el(queue)` of this object; `this.queue.shift()`, `for (const v of this.queue)` and `this.queue.map(v => ..)`
> read it there. So what one object holds stays with that object, and `this.queue.clear()` is asked of the list alone.
> A list of the language is known by what the field is given (`= []`, `= new Map()`): `add` of a class of the code goes its own way.

<a id="list_use"></a>`list_use`(X, O, K) either:

1. if all of:
   - a class CD [reads its own key](#own_mem) X and K;
   - [`listed`](#listed)(CD, K);
   - X [reads the key](js-bundles.rofl.md#mem) of a node O K;
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`list_use`](#list_use)(Y, O, K);
3. if [`cut_from`](#cut_from)(X, O, K).

<a id="cut_from"></a>`cut_from`(C, O, K) if [`list_call`](#list_call)(C, G, O, K) and [`gives_list`](js-walk-forms.rofl.md#gives_list)(G).

> what `get`, `shift` or `at` takes out of it may be a map or a list again, with a place of its own (one level: below it, all is one)

`list_use`(C, O, W) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - [`within`](#within)(K, W);
  - unless [`gives_list`](js-walk-forms.rofl.md#gives_list)(G).

> `this.on[ev] = []`, `this.on[ev].push(h)`: a list under each name

`list_use`(U, O, el(K)) if all of:
  - [`rows_kept`](#rows_kept)(CD, K);
  - a class CD [reads its own key](#own_mem) X and K;
  - X [reads the key](js-bundles.rofl.md#mem) of a node O K;
  - a node U [is an element of](js-text.rofl.md#elof) X.

<a id="rows_kept"></a>`rows_kept`(CD, K) if all of:
  - a class B [reads its own key](#own_mem) X and K;
  - a node L [reads a key of](js-structure.rofl.md#object_of) X;
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`host_list`](#host_list)(V);
  - a class CD [is said to stand on](#above_said) B.

> `(this.on[ev] ??= []).push(h)`

`rows_kept`(CD, K) either:

1. if all of:
   - a class B [reads its own key](#own_mem) X and K;
   - a node L [reads a key of](js-structure.rofl.md#object_of) X;
   - [`or_assign`](js-named-calls.rofl.md#or_assign)(something, L, V);
   - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
   - [`host_list`](#host_list)(V);
   - a class CD [is said to stand on](#above_said) B;
2. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(Y, K, V);
   - [`of_rows`](#of_rows)(V);
   - a class B [is said to stand on](#above_said) a class Y;
   - B [is said to stand on](#above_said) a class CD.

<a id="within"></a>`within`(K, el(K)) if [`listed`](#listed)(something, K).

`within`(el(K), el(K)) if [`listed`](#listed)(something, K).

> the list handed on whole, `dispose(this.queue)`, `return this.map.values()`: an element taken out of it there lies here

`need`(O, el(K), ea(J)) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - [`listed`](#listed)(something, K);
  - [`asks_el`](#asks_el)(J).

> `get(n) { return this.rows[n] }`: the list under a name, handed on whole

`need`(O, W, ea(J)) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, R, J);
  - [`row_place`](#row_place)(R, W);
  - [`asks_el`](#asks_el)(J).

<a id="row_place"></a>`row_place`(el(K), el(el(K))) if [`rows_kept`](#rows_kept)(something, K).

> `ea(J)`: what J asks of each element, one job however many places hold a list
> one list deep: a question of the elements is asked of no list within a list, whose nesting has no end

<a id="takes_el"></a>`takes_el`(J) either:

1. if [`list_deep`](js-walk-paths.rofl.md#list_deep)(J), and a job J [asks the key](#j_at) `each` and some job;
2. if all of:
   - [`list_deep`](js-walk-paths.rofl.md#list_deep)(J);
   - [`j_tok`](#j_tok)(J, U);
   - [`takes_el`](#takes_el)(U).

`list_deep`(N) either:

1. if as(F, I) [is a door](js-walk-paths.rofl.md#tok_b) and N is as(F, I);
2. if rt(F) [is a door](js-walk-paths.rofl.md#tok_b) and N is rt(F);
3. if fd(P) [is a door](js-walk-paths.rofl.md#tok_b) and N is fd(P);
4. if lo(F) [is a door](js-walk-paths.rofl.md#tok_b) and N is lo(F).

<a id="ea_of"></a>`ea_of`(J) either:

1. if [`need`](js-named-calls.rofl.md#need)(something, something, ea(J));
2. if some object [is asked of the object](js-walk-language.rofl.md#of) some place and ea(J);
3. if some node [is asked](js-bundles.rofl.md#does) ea(J);
4. if some job [hands on](js-named-calls.rofl.md#jobs) ea(J).

Ea(a job J) hands on a job X if all of:
  - [`ea_of`](#ea_of)(J);
  - J [hands on](js-named-calls.rofl.md#jobs) at(`each`, a job T);
  - T [hands on](js-named-calls.rofl.md#jobs) X.

> (`table.get(m)[0]`: by its place only where a method hands the list out; asked everywhere it doubled the walk of vscode)

Ea(J) hands on a job X if [`asks_nth`](#asks_nth)(J, T) and a job T [hands on](js-named-calls.rofl.md#jobs) X.

<a id="asks_nth"></a>`asks_nth`(J, T) if [`by_nth`](#by_nth)(J) and a job J [hands on](js-named-calls.rofl.md#jobs) at(nth(something), T).

<a id="by_nth"></a>`by_nth`(J) if all of:
  - [`direct`](js-walk-language.rofl.md#direct)(J);
  - some object [is asked of the object](js-walk-language.rofl.md#of) ret(F) and J;
  - [`hands_list`](#hands_list)(F).

<a id="hands_list"></a>`hands_list`(F) if F [gives back](js-text.rofl.md#ret) a node E and [`list_use`](#list_use)(E, something, something).

Ea(a job J) hands on ea(a job U) if [`ea_of`](#ea_of)(J), J [hands on](js-named-calls.rofl.md#jobs) U, and [`takes_el`](#takes_el)(U).

Ea(J) is a door if [`ea_of`](#ea_of)(J).

`plain_t`(ea(J)) if [`ea_of`](#ea_of)(J).

<a id="asks_el"></a>`asks_el`(J) either:

1. if [`direct`](js-walk-language.rofl.md#direct)(J) and a job J [hands on](js-named-calls.rofl.md#jobs) at(`each`, something);
2. if [`asks_nth`](#asks_nth)(J, something);
3. if all of:
   - [`direct`](js-walk-language.rofl.md#direct)(J);
   - a job J [hands on](js-named-calls.rofl.md#jobs) a job U;
   - [`takes_el`](#takes_el)(U).

> a question asked once, `rd(T, K)`, is opened here: what stands behind it asks for the elements

<a id="el_rd"></a>`el_rd`(R) either:

1. if all of:
   - [`need`](js-named-calls.rofl.md#need)(something, K, R);
   - [`listed`](#listed)(something, K);
   - a job R [waits on a key](js-libraries.rofl.md#rd_t);
2. if all of:
   - some object [is asked of the object](js-walk-language.rofl.md#of) ret(F) and R;
   - [`yielded`](js-text.rofl.md#yielded)(F, something);
   - R [waits on a key](js-libraries.rofl.md#rd_t);
3. if all of:
   - [`ea_of`](#ea_of)(J);
   - a job J [hands on](js-named-calls.rofl.md#jobs) a job R;
   - R [waits on a key](js-libraries.rofl.md#rd_t).

`read_open`(R) if [`el_rd`](#el_rd)(R).

<a id="ask_el"></a>`ask_el`(R, T) either:

1. if [`el_rd`](#el_rd)(R) and [`rd_at`](#rd_at)(R, `each` or nth(something), T);
2. if [`el_rd`](#el_rd)(R), [`rd_un`](#rd_un)(R, U), [`takes_el`](#takes_el)(U), and T is ea(U).

`ea_of`(U) if [`ask_el`](#ask_el)(something, ea(U)).

`need`(O, el(K), X) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, R);
  - [`listed`](#listed)(something, K);
  - [`ask_el`](#ask_el)(R, X).

An object is asked of the object gv(F) and X if all of:
  - it [is asked of the object](js-walk-language.rofl.md#of) ret(F) and R;
  - [`yielded`](js-text.rofl.md#yielded)(F, something);
  - [`ask_el`](#ask_el)(R, X).

`asks_el`(J) if all of:
  - [`direct`](js-walk-language.rofl.md#direct)(J);
  - a job J [hands on](js-named-calls.rofl.md#jobs) a job R;
  - [`ask_el`](#ask_el)(R, something).

Ea(J) hands on a job X if [`el_of`](#el_of)(J, T) and a job T [hands on](js-named-calls.rofl.md#jobs) X.

<a id="el_of"></a>`el_of`(J, T) if all of:
  - [`ea_of`](#ea_of)(J);
  - a job J [hands on](js-named-calls.rofl.md#jobs) a job R;
  - [`ask_el`](#ask_el)(R, T).

Ea(a job J) hands on ea(U) if all of:
  - [`ea_of`](#ea_of)(J);
  - J [hands on](js-named-calls.rofl.md#jobs) a job R;
  - [`ask_el`](#ask_el)(R, ea(U)).

`direct`(E) either:

1. if a node N [is asked something](js-walk-effects.rofl.md#busy) and E is to(N);
2. if an invocation C [is asked of its result](js-named-calls.rofl.md#result) some job and E is rs(C);
3. if a node C [is asked within](#inner) some frame and some job, and E is fr(C).

> `let m = this.data; .. m = m.get(k); .. m.set(k, v)`: m is the map itself, or a map within it, and `set` is the map's own,
> not the `set` of whatever object of the code lies in it

<a id="own_list"></a>`own_list`(X) if all of:
  - a class CD [reads its own key](#own_mem) X and K;
  - [`listed`](#listed)(CD, K);
  - unless [`else_kept`](#else_kept)(CD, K).

<a id="else_kept"></a>`else_kept`(CD, K) either:

1. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, something, something) in the walk;
   - a class B [is said to stand on](#above_said) a class X;
   - B [is said to stand on](#above_said) a class CD;
2. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
   - a class B [is said to stand on](#above_said) a class X;
   - B [is said to stand on](#above_said) a class CD;
   - unless [`host_list`](#host_list)(V);
   - unless [`dictionary`](#dictionary)(V).

`own_list`(X) if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`own_list`](#own_list)(Y).

<a id="on_list"></a>`on_list`(C) if all of:
  - [`own_list`](#own_list)(X);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key G;
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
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
  - a class B [is said to stand on](#above_said) a class X;
  - B [is said to stand on](#above_said) a class CD.

<a id="host_list"></a>`host_list`(V) either:

1. if [`array`](#array)(V);
2. if V [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
3. if V [is the value of](js-bundles.rofl.md#takes) a node X and [`host_list`](#host_list)(X).

`listed`(CD, K) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
  - [`dictionary`](#dictionary)(V);
  - a class B [is said to stand on](#above_said) a class X;
  - B [is said to stand on](#above_said) a class CD.

<a id="dictionary"></a>`dictionary`(V) either:

1. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(V), unless [`has_own`](#has_own)(V);
2. if [`empty_object`](#empty_object)(V).

> `this.on = { all: [] }`: a list under each name, one of them there from the start

`dictionary`(V) if [`of_rows`](#of_rows)(V).

<a id="of_rows"></a>`of_rows`(V) if all of:
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(V);
  - [`has`](js-jsx.rofl.md#has)(V, something, something);
  - unless [`no_row`](#no_row)(V).

<a id="no_row"></a>`no_row`(V) if [`has`](js-jsx.rofl.md#has)(V, something, X), unless [`array`](#array)(X).

<a id="has_own"></a>`has_own`(V) if [`has`](js-jsx.rofl.md#has)(V, something, something).

<a id="list_call"></a>`list_call`(C, G, O, K) if all of:
  - [`list_use`](#list_use)(X, O, K);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key G;
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N.

`gives_out`(C, O, K) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](js-walk-forms.rofl.md#gives_list)(G).

> `this.now = this.next`: what lay in the list lies in it under the other name too

`need`(O, N, T) either:

1. if all of:
   - [`need`](js-named-calls.rofl.md#need)(O, el(K), T);
   - an object O [is made of](js-named-calls.rofl.md#class_of) a class B;
   - B [stands on](#above) a class CD;
   - [`moved`](#moved)(CD, K, L);
   - N is el(L);
2. if all of:
   - [`need`](js-named-calls.rofl.md#need)(any(B), el(K), T);
   - a class B [stands on](#above) a class CD;
   - [`moved`](#moved)(CD, K, L);
   - O is any(B);
   - N is el(L).

<a id="moved"></a>`moved`(CD, K, L) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(CD, K, V);
  - [`field_said`](#field_said)(CD, V, L);
  - L differs from K.

<a id="field_said"></a>`field_said`(CD, V, L) either:

1. if a class CD [reads its own key](#own_mem) V and L, and [`listed`](#listed)(CD, L);
2. if a node V [is the value of](js-bundles.rofl.md#takes) a node X and [`field_said`](#field_said)(CD, X, L).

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
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
   - [`list_use`](#list_use)(X, O, K);
   - N is el(K).

> what the list or the map is made with lies in it too: `tasks = [first]`, `new Set([a])`, `new Map([["add", f]])`

A class keeps el(K) and V if [`sets_this`](js-text.rofl.md#sets_this)(it, K, L) and [`lies_from`](#lies_from)(L, V).

El(K) is asked for if [`sets_this`](js-text.rofl.md#sets_this)(something, K, L) and [`lies_from`](#lies_from)(L, something).

<a id="lies_from"></a>`lies_from`(L, V) either:

1. if [`elem`](js-jsx.rofl.md#elem)(L, V);
2. if [`made_whole`](#made_whole)(L, "Set", X) and [`elem`](js-jsx.rofl.md#elem)(X, V);
3. if all of:
   - [`made_whole`](#made_whole)(L, "Map", X);
   - [`elem`](js-jsx.rofl.md#elem)(X, P);
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(P, 1, V) in the walk.

<a id="made_whole"></a>`made_whole`(L, W, X) if all of:
  - an invocation L [is an instance](js-globals.rofl.md#es_instance) of a name W from some release;
  - L [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`array`](#array)(X).

> a computed key that is a symbol (`o[kReady] = v`) names one member, as a written name does

`open_key`(L), in the walk if a node L [has the computed key](js-dataflow.rofl.md#computed_key) Q, unless [`symbol_key`](js-dataflow.rofl.md#symbol_key)(Q, something).

`el_mem`(C, O, N) either:

1. if [`gives_out`](js-walk-effects.rofl.md#gives_out)(C, O, K) and N is el(K);
2. if [`list_use`](#list_use)(X, O, K), [`loop_use`](js-text.rofl.md#loop_use)(C, X), and N is el(K);
3. if all of:
   - [`list_use`](#list_use)(X, O, K);
   - C [is an element of](js-text.rofl.md#elof) a node X;
   - N is el(K);
   - unless [`by_key`](js-named-calls.rofl.md#by_key)(C).

> (`get(n) { return this.rows[n] }` where `this.rows[n] = []` made it: the list, whatever name is said)

`el_mem`(U, O, el(K)) if all of:
  - [`by_key`](js-named-calls.rofl.md#by_key)(U);
  - a node U [is an element of](js-text.rofl.md#elof) a node X;
  - [`list_use`](#list_use)(X, O, K);
  - a class CD [reads its own key](#own_mem) X and K;
  - [`rows_kept`](#rows_kept)(CD, K).

> `for (const [k, v] of this.map)`: v

`el_mem`(U, O, N) either:

1. if all of:
   - [`list_call`](#list_call)(something, "set", something, K);
   - [`list_use`](#list_use)(X, O, K);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, X);
   - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node U;
   - N is el(K);
2. if [`list_call`](#list_call)(C, G, O, K), [`given_el`](#given_el)(C, G, U), and N is el(K).

> A LIST, A MAP OR A DICTIONARY WRITTEN IN A FUNCTION (`const r = []; r.push(x); return r`, `d[key] = v`): what is put in it
> where it is in sight lies in it under `each`, and whoever takes an element out, there or far from there, asks it so.

<a id="bag"></a>`bag`(B) either:

1. if [`host_list`](#host_list)(B), unless a node B [is the value of](js-bundles.rofl.md#takes) some node;
2. if [`empty_object`](#empty_object)(B).

<a id="in_bag"></a>`in_bag`(X, B) either:

1. if a node X [is the value of](js-bundles.rofl.md#takes) a node B and [`bag`](#bag)(B);
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`in_bag`](#in_bag)(Y, B);
3. if a node X [is the value of](js-bundles.rofl.md#takes) a node B and [`literal_obj`](js-bundles.rofl.md#literal_obj)(B).

`puts`(X, `each`, V) if all of:
  - [`in_bag`](#in_bag)(X, something);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - unless [`part_out`](#part_out)(X, V).

> `const on = { open: [], close: [] }`, `on[ev].push(h)`: into the lists it holds

`puts`(X, `each`, V) if all of:
  - a node X [is an element of](js-text.rofl.md#elof) a node T;
  - [`row_of`](#row_of)(T, something);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V).

`comes_to`(X, Y) if all of:
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, something);
  - a node X [is an element of](js-text.rofl.md#elof) a node T;
  - [`row_of`](#row_of)(T, Y).

<a id="row_of"></a>`row_of`(T, Y) either:

1. if all of:
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(T);
   - [`has`](js-jsx.rofl.md#has)(T, something, Y);
   - [`array`](#array)(Y);
2. if T [is the value of](js-bundles.rofl.md#takes) a node X and [`row_of`](#row_of)(X, Y).

`put_in`(X, V) if all of:
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key P;
  - [`adds`](js-text.rofl.md#adds)(P, I);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index I.

> (`handlers[name] = handler` of a function's own two parameters is said by key at each call, store_pkey, and not of any key)

`put_in`(X, V) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - unless [`entry_write`](js-dataflow.rofl.md#entry_write)(L, something);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(Y).

> A COPY IS ASKED AS THE ORIGINAL. `clone(o)` that fills a new object with parts of `o` (`r[k] = o[k]`, `r[k] = clone(o[k])`,
> `for (const e of o) r.push(clone(e))`) gives back what `o` holds at the key it is asked at: of the call's own argument,
> not of every object ever cloned, and not of every key of it.

<a id="part_of"></a>`part_of`(U, F, I) either:

1. if a node U [is an element of](js-text.rofl.md#elof) a node X and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
2. if [`far_el`](js-walk-forms.rofl.md#far_el)(U, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
3. if a node U [is the value of](js-bundles.rofl.md#takes) a node X and [`part_of`](#part_of)(X, F, I).

<a id="copied_again"></a>`copied_again`(C, X, F, I) if all of:
  - [`part_of`](#part_of)(X, F, I);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - C [resolves to](js-callgraph.rofl.md#resolves) F.

<a id="copy_of"></a>`copy_of`(V, F, I) either:

1. if [`part_of`](#part_of)(V, F, I);
2. if [`copied_again`](#copied_again)(V, something, F, I);
3. if V [is the value of](js-bundles.rofl.md#takes) a node X and [`copy_of`](#copy_of)(X, F, I).

`copies`(F, I) if all of:
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`in_bag`](#in_bag)(E, B);
  - [`in_bag`](#in_bag)(X, B);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - [`copy_of`](#copy_of)(V, F, I);
  - unless [`renamed`](#renamed)(X, V).

> (`r[name_of(x)] = x` puts them under other names than they had: a table made of `o`, and no copy)

<a id="renamed"></a>`renamed`(X, V) either:

1. if all of:
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - [`assign`](#assign)(something, L, V);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
   - L [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - [`call`](#call)(N);
2. if all of:
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - [`assign`](#assign)(something, L, V);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
   - L [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - N [reads the key](js-bundles.rofl.md#mem) of some node some key.

`copies`(F, I) if all of:
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`in_bag`](#in_bag)(E, B);
  - [`in_bag`](#in_bag)(X, B);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - [`entry_write`](js-dataflow.rofl.md#entry_write)(L, Y);
  - [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

`gives_back`(F, I) if [`copies`](js-named-calls.rofl.md#copies)(F, I).

> ...and where the function lays nothing of its own on it, the copy is an object made at the call C: what is written on it
> (`Object.assign(clone(base), more)`) is written there, and the function is not told what is done with every copy

<a id="pure_copy"></a>`pure_copy`(F) if [`copies`](js-named-calls.rofl.md#copies)(F, something), unless [`adds_own`](#adds_own)(F).

<a id="adds_own"></a>`adds_own`(F) either:

1. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - unless [`copied`](#copied)(E);
2. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`in_bag`](#in_bag)(E, B);
   - [`has`](js-jsx.rofl.md#has)(B, something, something);
3. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`in_bag`](#in_bag)(E, B);
   - [`in_bag`](#in_bag)(X, B);
   - a node L [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`assign`](#assign)(something, L, something);
4. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`in_bag`](#in_bag)(E, B);
   - [`in_bag`](#in_bag)(X, B);
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - unless [`copy_part`](#copy_part)(V).

<a id="copied"></a>`copied`(E) either:

1. if [`in_bag`](#in_bag)(E, something);
2. if [`a_param`](#a_param)(E);
3. if [`copy_part`](#copy_part)(E).

<a id="copy_part"></a>`copy_part`(V) if [`copy_of`](#copy_of)(V, something, something).

<a id="copy_call"></a>`copy_call`(C, F) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`pure_copy`](#pure_copy)(F);
  - unless [`laid_back`](#laid_back)(C).

<a id="laid_back"></a>`laid_back`(C) if [`put_back`](#put_back)(C, something).

`born`(C) if [`copy_call`](#copy_call)(C, something).

`thing`(C) if [`copy_call`](#copy_call)(C, something).

`is_host`(C, G) if all of:
  - [`copy_call`](#copy_call)(C, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`in_bag`](#in_bag)(E, B);
  - [`is_host`](js-walk-effects.rofl.md#is_host)(B, G).

<a id="part_out"></a>`part_out`(X, V) if all of:
  - [`copies`](js-named-calls.rofl.md#copies)(F, I);
  - [`part_of`](#part_of)(V, F, I);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V).

`put_back`(C, X) if [`copied_again`](#copied_again)(C, X, something, something).

<a id="empty_object"></a>`empty_object`(C) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "create".

`thing`(B) if [`bag`](#bag)(B).

`born`(B) if [`bag`](#bag)(B).

`lands`(V, J), in the walk if [`asked`](#asked)(B, nth(something), J) and [`written`](js-text.rofl.md#written)(B, `each`, V).

> `xs.pop()`, `for (const x of xs)`, `xs.forEach(x => ..)`, `m.get(k)` take one out; `xs.slice()`, `xs.filter(f)`, `Object.values(d)`
> give a list of the same; what `xs.map(f)` holds is what f gives back

<a id="list_op"></a>`list_op`(C, X, G) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key G, unless [`list_use`](#list_use)(X, something, something).

`far_el`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](js-walk-forms.rofl.md#gives_list)(G);
  - unless [`keyless`](#keyless)(C, G);
  - unless [`other_key`](js-walk-language.rofl.md#other_key)(C).

> `Array.prototype.slice.call(arguments, 1)`, `Array.from(arguments)`

`list_op`(C, X, G) either:

1. if all of:
   - an invocation C [runs through](js-named-calls.rofl.md#invokes) a node M by "call";
   - M [names the key](js-structure.rofl.md#prop_name) of some node a key G;
   - [`gives_list`](js-walk-forms.rofl.md#gives_list)(G);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
2. if all of:
   - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Array" at "from";
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - G is "slice".

> `observable.get()`: a map is never read without a key

<a id="keyless"></a>`keyless`(C, "get") if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "get", unless C [passes](js-dataflow.rofl.md#arg_at) some node at 0.

`far_el`(U, X) either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, X), unless [`list_use`](#list_use)(X, something, something);
2. if [`list_op`](#list_op)(C, X, G) and [`given_el`](#given_el)(C, G, U).

> the parameter an element comes to: the first, and in `xs.reduce((all, x) => .., from)` the second (the first too where no `from` is)

<a id="given_el"></a>`given_el`(C, G, U) either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
   - [`listed_cb`](js-text.rofl.md#listed_cb)(G, 0, something);
   - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`param`](js-named-calls.rofl.md#param)(U, F, 0);
   - unless [`folds`](#folds)(G);
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
   - [`folds`](#folds)(G);
   - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`param`](js-named-calls.rofl.md#param)(U, F, 1);
3. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
   - [`folds`](#folds)(G);
   - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`param`](js-named-calls.rofl.md#param)(U, F, 0);
   - unless C [passes](js-dataflow.rofl.md#arg_at) some node at 1.

`folds` includes "reduce", "reduceRight".

`far_el`(U, X) if all of:
  - [`loop_decl`](js-text.rofl.md#loop_decl)(D, X);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node U;
  - unless [`walked_list`](js-walk-language.rofl.md#walked_list)(X, something, something).

Declared as facts:

- <a id="folds"></a>`folds` — rows in this file

> `[...xs]` holds what xs holds

A node X is asked a job N either:

1. if all of:
   - [`asked`](#asked)(B, `each`, J);
   - [`spread_elems`](#spread_elems)(B, something, X);
   - N is at(`each`, J);
2. if all of:
   - [`asked`](#asked)(B, nth(something), J);
   - [`spread_elems`](#spread_elems)(B, something, X);
   - N is at(`each`, J).

`asker`(U) if [`far_el`](js-walk-forms.rofl.md#far_el)(U, something).

A node is asked at(`each`, to(a node U)) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, it);
  - U [is asked something](js-walk-effects.rofl.md#busy);
  - [`used_here`](js-walk-language.rofl.md#used_here)(U).

> (an element is asked for where it is used as an object: `x.hit()`, `x()`, `return x`. Where it is only handed on, `use(x)`,
> it is most often a string, an id, and asking every list of ids for objects made six times the links between searches:
> vscode, 2405 files, for 85 calls of 30 575; what `use` does to it there stays unknown)

`used_here`(U) either:

1. if some node [reads the key](js-bundles.rofl.md#mem) of a node U some key;
2. if some invocation [calls what is at](js-jsx.rofl.md#callee) a node U;
3. if some node [is an element of](js-text.rofl.md#elof) a node U;
4. if some function [gives back](js-text.rofl.md#ret) a node U;
5. if [`loop_use`](js-text.rofl.md#loop_use)(something, U);
6. if [`list_op`](#list_op)(something, U, something).

`same`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_list`](js-walk-forms.rofl.md#gives_list)(G);
  - unless [`spelled`](js-walk-language.rofl.md#spelled)(X);
  - unless [`a_text`](#a_text)(X).

> `match(method: string, path: string) { .. path.slice(1) .. }`: a piece of a text is a new text, a plain one even where the
> whole is an object, `new String(s)`; so nothing done to it is done to what was handed in

<a id="a_text"></a>`a_text`(U) either:

1. if all of:
   - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
   - [`names_lib`](js-callgraph.rofl.md#names_lib)(P, `string`);
   - [`param`](js-named-calls.rofl.md#param)(U, F, I);
2. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(U, C) and [`a_piece`](#a_piece)(C).

<a id="a_piece"></a>`a_piece`(C) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key W;
  - [`a_text`](#a_text)(X);
  - [`lib_instance_returns`](#lib_instance_returns)("String", W, "String").

> `const done = args.pop(); done(v)`: used by its name

`used_here`(U) if all of:
  - a node N [is the value of](js-bundles.rofl.md#takes) a node U;
  - [`used_here`](js-walk-language.rofl.md#used_here)(N);
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, X);
  - [`given_list`](#given_list)(X).

> what a call was handed is few: `const done = args.pop(); after(p, done)` is asked as a parameter is, where the text says
> whom it is handed to. Through a function that is itself handed in (`fn(args, done)`) the calls of all its makers would meet

`used_here`(U) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, X);
  - [`given_list`](#given_list)(X);
  - [`named_taker`](#named_taker)(U).

<a id="named_taker"></a>`named_taker`(X) either:

1. if a call C [resolves to](js-callgraph.rofl.md#resolves) some function and C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
2. if a node N [is the value of](js-bundles.rofl.md#takes) a node X and [`named_taker`](#named_taker)(N).

<a id="given_list"></a>`given_list`(X) if [`rest`](js-text.rofl.md#rest)(X, something, something).

`given_list`(X) if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`given_list`](#given_list)(Y).

`given_list`(C) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_list`](js-walk-forms.rofl.md#gives_list)(G);
  - [`given_list`](#given_list)(X).

> (`args.slice(-1)[0]`: what is first there need not be first in args)

A node is asked at(`each`, J) if all of:
  - [`list_op`](#list_op)(C, it, G);
  - [`gives_list`](js-walk-forms.rofl.md#gives_list)(G);
  - a node C [is asked](js-bundles.rofl.md#does) at(nth(something), J).

`same`(C, X) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "values" and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`lands`(E, T), in the walk if [`map_gives`](#map_gives)(C, E) and a node C [is asked](js-bundles.rofl.md#does) at(`each`, T) or at(nth(something), T).

> (`ts.map((t) => wrap(t))`, `ts.map(wrap)`; the list is a thing of its own, and may be handed on whole)

<a id="map_gives"></a>`map_gives`(C, E) if all of:
  - [`maps`](#maps)(C, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - F [gives back](js-text.rofl.md#ret) a node E.

<a id="maps"></a>`maps`(C, X) if [`list_op`](#list_op)(C, X, "map").

> (`this.rows.map(([p, h]) => h)`: what it gives is no list of the field any more)

`maps`(C, X) if [`list_call`](#list_call)(C, "map", something, something) and an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "map".

> ...and `ts.map(wrap)` is one call of `wrap` for each element, `each(C)`: handed what lies in ts, `el(C)`, it gives what C holds

`runs_plain`(each(C), G) if [`mapped`](#mapped)(C, something, G).

<a id="el_does"></a>`el_does`(C, T) if el(C) [is asked](js-bundles.rofl.md#does) a job T.

A node is asked at(`each`, T) if [`el_does`](#el_does)(C, T) and [`mapped`](#mapped)(C, it, something).

A job N hands on a job E either:

1. if [`el_does`](#el_does)(something, run(C)), N is run(C), and E is run(C);
2. if [`el_does`](#el_does)(something, run_on(O, C)), N is run_on(O, C), and E is run_on(O, C);
3. if [`el_does`](#el_does)(something, own(O, T)), N is own(O, T), and E is own(O, T);
4. if [`el_does`](#el_does)(something, hrun(M, I)), N is hrun(M, I), and E is hrun(M, I);
5. if [`el_does`](#el_does)(something, at(K, T)), N is at(K, T), and E is at(K, T);
6. if [`el_does`](#el_does)(something, put(K, V)), N is put(K, V), and E is put(K, V);
7. if [`el_does`](#el_does)(something, back(T)), N is back(T), and E is back(T).

An invocation N is asked of its result T either:

1. if all of:
   - [`mapped`](#mapped)(C, something, something);
   - a node C [is asked](js-bundles.rofl.md#does) at(`each`, T) or at(nth(something), T);
   - N is each(C);
2. if all of:
   - [`mapped`](#mapped)(C, something, something);
   - [`map_asks`](#map_asks)(C, R);
   - [`ask_el`](#ask_el)(R, T);
   - N is each(C).

<a id="a_list"></a>`a_list`(C) either:

1. if [`map_gives`](#map_gives)(C, something);
2. if [`mapped`](#mapped)(C, something, something).

> `all = (...hs) => hs.filter((h) => !!h)`

`a_list`(C) if all of:
  - [`list_op`](#list_op)(C, something, G);
  - [`gives_list`](js-walk-forms.rofl.md#gives_list)(G);
  - [`given_list`](#given_list)(C).

<a id="mapped"></a>`mapped`(C, X, G) if all of:
  - [`maps`](#maps)(C, X);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - F [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - F differs from G;
  - unless [`of_itself`](#of_itself)(C, G).

> (`copy(v) { .. v.children.map(copy) }`, by itself or through the functions it calls, walks a tree of any depth: its lists
> within lists are not told apart)

<a id="of_itself"></a>`of_itself`(C, G) if all of:
  - [`goes_to`](#goes_to)(G, H);
  - H [is nearest to](#nearest_v) a node C;
  - [`list_op`](#list_op)(C, something, "map").

<a id="goes_to"></a>`goes_to`(G, N) either:

1. if all of:
   - [`list_op`](#list_op)(X, something, "map");
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - F [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a function value](js-surface.rofl.md#fn_value);
   - N is G;
2. if [`goes_to`](#goes_to)(G, M) and [`leads_to`](#leads_to)(M, N).

<a id="leads_to"></a>`leads_to`(M, H) either:

1. if a call B [resolves to](js-callgraph.rofl.md#resolves) H and M [is nearest to](#nearest_v) B;
2. if H [is a function value](js-surface.rofl.md#fn_value) and M [is nearest to](#nearest_v) H.

`born`(C) if [`a_list`](#a_list)(C).

`has_k`(C, `each`) if [`a_list`](#a_list)(C).

A node is asked at(nth(K), R) if all of:
  - [`a_list`](#a_list)(it);
  - it [meets](js-named-calls.rofl.md#at_obj) a job T;
  - [`asks_by`](#asks_by)(T, nth(K), R).

`from_else`(ret(F), C) if ret(F) [is filled from](js-walk-language.rofl.md#src) a node C and [`a_list`](#a_list)(C).

<a id="map_asks"></a>`map_asks`(C, R) if all of:
  - [`a_list`](#a_list)(C);
  - a node C [is asked](js-bundles.rofl.md#does) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t).

> put into another list, it is asked for by whoever takes it out there

`used_here`(U) if [`puts`](js-bundles.rofl.md#puts)(something, el(something), U).

`used_here`(X) if a node U [is the value of](js-bundles.rofl.md#takes) a node X and [`used_here`](js-walk-language.rofl.md#used_here)(U).

`el_rd`(R) if [`map_asks`](#map_asks)(something, R).

`lands`(E, X), in the walk if [`map_asks`](#map_asks)(C, R), [`ask_el`](#ask_el)(R, X), and [`map_gives`](#map_gives)(C, E).

`gives_list` includes "slice", "filter", "values", "reverse", "sort", "concat".

Declared as facts:

- `gives_list` — rows in this file

> WHAT A PLACE RUNS, over the calls the walk found: `enters(X, F)`, X a call, a `new`, a read of a getter. A class stands
> for the first values of its fields, which every `new` of it or of a class below it works out.

`enters`(C, F) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if C [makes an object of](js-jsx.rofl.md#new) a class CD and CD [stands on](#above) F;
3. if [`settled`](js-jsx.rofl.md#settled)(C, F) and F [is a getter](js-named-calls.rofl.md#getter).

> a getter found through the object: `rd(N)` asks only which one it is, nothing more is done with it

<a id="getkey"></a>`getkey`(K) either:

1. if some class [holds for its objects](js-prototypes.rofl.md#field) K and G, and G [is a getter](js-named-calls.rofl.md#getter);
2. if [`has`](js-jsx.rofl.md#has)(something, K, G) and G [is a getter](js-named-calls.rofl.md#getter).

<a id="sure"></a>`sure`(N) if [`settled`](js-jsx.rofl.md#settled)(N, something).

A node is asked something if all of:
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`getkey`](#getkey)(K);
  - unless [`sure`](#sure)(it).

> (a method that gives back what the read came for, `readonly x = this.keep(new X())`, ran where the field was filled)

`enters`(N, G) either:

1. if all of:
   - [`gives`](js-walk-effects.rofl.md#gives)(something, G, to(N));
   - G [is a getter](js-named-calls.rofl.md#getter);
   - unless a member N [is only written](js-controlflow.rofl.md#only_written);
2. if all of:
   - [`met`](#met)(G, R);
   - G [is a getter](js-named-calls.rofl.md#getter);
   - [`reader`](#reader)(R, N);
   - unless a member N [is only written](js-controlflow.rofl.md#only_written).

> `o.k = v` where k is a setter runs it, and v is its argument

<a id="setkey"></a>`setkey`(K) if some class [holds for its objects](js-prototypes.rofl.md#field) K and S, and [`setter`](js-text.rofl.md#setter)(S).

A node is asked something if all of:
  - [`written`](js-text.rofl.md#written)(it);
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`setkey`](#setkey)(K).

`sets`(N, S) either:

1. if all of:
   - [`meets`](#meets)(something, S, to(N));
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-text.rofl.md#written)(N);
2. if all of:
   - [`met`](#met)(S, R);
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`reader`](#reader)(R, N);
   - [`written`](js-text.rofl.md#written)(N);
3. if all of:
   - [`settled`](js-jsx.rofl.md#settled)(N, S);
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-text.rofl.md#written)(N).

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
   - [`met`](#met)(F, T);
   - [`jobs_in`](#jobs_in)(T, hrun(M, I));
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

