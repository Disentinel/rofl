---
world: js-walk-lists
books: code, flow, main, value, walk
default: walk
---

# js-walk-lists

> js-walk-lists.rofl — WHAT LIES IN A LIST, A MAP, A WRAPPER OR A CHAIN OF NODES, and what takes it out. A part of the walk (js-walk.rofl says what a job is).

> A GENERATOR GIVES BACK A LIST: what is done with an element of it is done with what is yielded, `gv(M)`, and where that is a
> field of its object, with the field of the very object it is run on: `for (const e of this.map.values()) yield e.value`

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [last_arg](js-callgraph.rofl.md#last_arg), [member_call](js-callgraph.rofl.md#member_call), [names_lib](js-callgraph.rofl.md#names_lib)
- from js-concurrency, in the main: [by_key](js-concurrency.rofl.md#by_key)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked), [gives_list](js-concurrency.rofl.md#gives_list)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [entry_write](js-dataflow.rofl.md#entry_write), [fixed_read](js-dataflow.rofl.md#fixed_read), [symbol_key](js-dataflow.rofl.md#symbol_key)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_node](js-dataflow.rofl.md#arg_node), [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [own_key](js-dataflow.rofl.md#own_key), [plain_assign](js-dataflow.rofl.md#plain_assign), [super_of](js-dataflow.rofl.md#super_of)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [direct](js-guards.rofl.md#direct), [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result)
- from js-libraries: [jobs](js-libraries.rofl.md#jobs), [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [at_obj](js-named-calls.rofl.md#at_obj), [getter](js-named-calls.rofl.md#getter), [invokes](js-named-calls.rofl.md#invokes), [named_store](js-named-calls.rofl.md#named_store), [need](js-named-calls.rofl.md#need), [or_assign](js-named-calls.rofl.md#or_assign), [param](js-named-calls.rofl.md#param), [popped_twice](js-named-calls.rofl.md#popped_twice), [pops_rest](js-named-calls.rofl.md#pops_rest), [put_in](js-named-calls.rofl.md#put_in)
- from js-prototypes: [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [new_said](js-prototypes.rofl.md#new_said)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [store_sym](js-surface.rofl.md#store_sym)
- from js-text, in the main: [adds](js-text.rofl.md#adds), [gives_el](js-text.rofl.md#gives_el)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [is_fn](js-text.rofl.md#is_fn), [listed_cb](js-text.rofl.md#listed_cb), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [sets_this](js-text.rofl.md#sets_this), [this_of](js-text.rofl.md#this_of), [yielded](js-text.rofl.md#yielded)
- from js-walk: [jobs_to](js-walk.rofl.md#jobs_to), [past_guard](js-walk.rofl.md#past_guard)
- from js-walk-closures: [after_list](js-walk-closures.rofl.md#after_list)
- from js-walk-copies: [empty_object](js-walk-copies.rofl.md#empty_object), [part_out](js-walk-copies.rofl.md#part_out)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy), [gives_out](js-walk-effects.rofl.md#gives_out)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-language: [kept](js-walk-language.rofl.md#kept), [keyed_by](js-walk-language.rofl.md#keyed_by), [of](js-walk-language.rofl.md#of), [other_key](js-walk-language.rofl.md#other_key), [spelled](js-walk-language.rofl.md#spelled), [src](js-walk-language.rofl.md#src), [stirred](js-walk-language.rofl.md#stirred), [sure_key](js-walk-language.rofl.md#sure_key), [used_here](js-walk-language.rofl.md#used_here), [walked_list](js-walk-language.rofl.md#walked_list)
- from js-walk-objects: [above](js-walk-objects.rofl.md#above), [class_of](js-walk-objects.rofl.md#class_of), [filled_by](js-walk-objects.rofl.md#filled_by), [out](js-walk-objects.rofl.md#out), [own_m](js-walk-objects.rofl.md#own_m), [own_mem](js-walk-objects.rofl.md#own_mem)
- from js-walk-questions: [asks_by](js-walk-questions.rofl.md#asks_by), [does_rd](js-walk-questions.rofl.md#does_rd), [j_at](js-walk-questions.rofl.md#j_at), [j_tok](js-walk-questions.rofl.md#j_tok), [jobs_few](js-walk-questions.rofl.md#jobs_few), [rd_at](js-walk-questions.rofl.md#rd_at), [rd_un](js-walk-questions.rofl.md#rd_un)
- from js-walk-sources: [a_ctor](js-walk-sources.rofl.md#a_ctor), [by_param](js-walk-sources.rofl.md#by_param), [from_field](js-walk-sources.rofl.md#from_field), [inner](js-walk-sources.rofl.md#inner), [of_own](js-walk-sources.rofl.md#of_own), [of_param](js-walk-sources.rofl.md#of_param), [thru](js-walk-sources.rofl.md#thru)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="lib_instance_returns"></a>`lib_instance_returns`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- `own_key`(CD, N, in(K, K2)), in the walk if [`own_in`](#own_in)(CD, N, K, K2).
- <a id="tok_b"></a>Ea(J) is a door if [`ea_of`](#ea_of)(J).
- Each(C) gets at 0 el(C) if [`mapped`](#mapped)(C, something, something).
- Each(C) is asked of its result J if each(C) [is asked](js-bundles.rofl.md#does) J.

Gv(F) is filled from a node E if [`yielded`](js-text.rofl.md#yielded)(F, E).

`bound`(F) if [`from_field`](js-walk-sources.rofl.md#from_field)(gv(F), something).

`returns_own`(F) if [`from_field`](js-walk-sources.rofl.md#from_field)(gv(F), something).

An object is asked of the object gv(F) and ea(a job J) if all of:
  - it [is asked of the object](js-walk-language.rofl.md#of) ret(F) and J;
  - [`yielded`](js-text.rofl.md#yielded)(F, something);
  - [`asks_el`](#asks_el)(J).

> `yield [e.uri, e.value]`: each place of what is yielded is a place too, `gp(M, I)`, and what is done with it is asked of the object walked

Gp(F, I) is filled from a node E if [`yielded`](js-text.rofl.md#yielded)(F, X) and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, E) in the walk.

`bound`(F) if [`from_field`](js-walk-sources.rofl.md#from_field)(gp(F, something), something).

`returns_own`(F) if [`from_field`](js-walk-sources.rofl.md#from_field)(gp(F, something), something).

An object is asked of the object gp(F, I) and J if all of:
  - it [is asked of the object](js-walk-language.rofl.md#of) gv(F) and T;
  - [`own_place`](#own_place)(F, I);
  - [`at_place`](#at_place)(T, I, J).

<a id="own_place"></a>`own_place`(F, I) if [`from_field`](js-walk-sources.rofl.md#from_field)(gp(F, I), something).

<a id="at_place"></a>`at_place`(T, I, J) if all of:
  - some object [is asked of the object](js-walk-language.rofl.md#of) gv(F) and T;
  - [`own_place`](#own_place)(F, I);
  - T [asks the key](js-walk-questions.rofl.md#j_at) nth(I) or `each` and J.

<a id="own_part"></a>`own_part`(X, E) if all of:
  - [`yielded`](js-text.rofl.md#yielded)(something, X);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(X, something, E) in the walk;
  - [`of_own`](js-walk-sources.rofl.md#of_own)(E).

<a id="yields_free"></a>`yields_free`(F, E) if all of:
  - [`yielded`](js-text.rofl.md#yielded)(F, E);
  - E neither [calls what is at](js-jsx.rofl.md#callee) some node nor [is the this of](js-text.rofl.md#this_of) some function;
  - unless a node E [is the value of](js-bundles.rofl.md#takes) some node;
  - unless [`new_at`](js-jsx.rofl.md#new_at)(E);
  - unless [`of_own`](js-walk-sources.rofl.md#of_own)(E);
  - unless [`of_param`](js-walk-sources.rofl.md#of_param)(E);
  - unless [`by_param`](js-walk-sources.rofl.md#by_param)(E, something);
  - unless [`thru`](js-walk-sources.rofl.md#thru)(E).

A node is asked ea(a job J) if all of:
  - [`yields_free`](#yields_free)(F, it);
  - F [hands out](js-walk-objects.rofl.md#out) J;
  - [`takes_el`](#takes_el)(J).

> A WRAPPER MADE IN THE CLASS: `this.map.set(k, new Entry(k, value))`, `return this.map.get(k)?.value`. What lies in the wrapper is
> a place of the object itself, `in(K, K2)`: what one map was given is asked of that map, and not of every map of the class.

<a id="own_in"></a>`own_in`(CD, N, K, K2) either:

1. if all of:
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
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

<a id="ctor_hands"></a>`ctor_hands`(X) if [`param`](js-named-calls.rofl.md#param)(X, F, something) and [`a_ctor`](js-walk-sources.rofl.md#a_ctor)(F).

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

`knot`(X, Z, W) if a class Z [reads its own key](js-walk-objects.rofl.md#own_mem) X and K, and [`knot_at`](#knot_at)(Z, K, W).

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
  - [`filled_by`](js-walk-objects.rofl.md#filled_by)(W, K, something, something);
  - unless [`knot_link`](#knot_link)(X, W, K);
  - unless [`stray_knot`](#stray_knot)(W).

Key(Y, in(W, K)) is filled from a node X if [`laid_in`](#laid_in)(Y, W, K, X).

<a id="laid_in"></a>`laid_in`(Z, W, K, X) either:

1. if all of:
   - [`in_knot`](#in_knot)(Z, W, K);
   - [`filled_by`](js-walk-objects.rofl.md#filled_by)(W, K, M, I);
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

1. if a class Y [reads its own key](js-walk-objects.rofl.md#own_mem) X and K, and some function [gives back](js-text.rofl.md#ret) X;
2. if a class Y [reads its own key](js-walk-objects.rofl.md#own_mem) X and K, and some node [is the value of](js-bundles.rofl.md#takes) X;
3. if a class Y [reads its own key](js-walk-objects.rofl.md#own_mem) X and K, and [`puts`](js-bundles.rofl.md#puts)(something, something, X);
4. if a class Y [reads its own key](js-walk-objects.rofl.md#own_mem) X and K, and [`has`](js-jsx.rofl.md#has)(something, something, X);
5. if all of:
   - a class Y [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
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
  - a class Y [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - [`keeper`](#keeper)(Y, K, C);
  - [`has_method`](#has_method)(C, G, M);
  - M [is a function](js-text.rofl.md#is_fn).

<a id="has_method"></a>`has_method`(C, G, M) either:

1. if a class C [holds for its objects](js-prototypes.rofl.md#field) G and M;
2. if all of:
   - [the super](js-dataflow.rofl.md#super_of) of a class C is a class B;
   - [`has_method`](#has_method)(B, G, M);
   - unless [`own_m`](js-walk-objects.rofl.md#own_m)(C, G).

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
  - a class C [reads its own key](js-walk-objects.rofl.md#own_mem) N and K;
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

> A LIST OR A MAP KEPT IN A FIELD. What lies in it is a place of its own beside the field, `el(K)`: `this.queue.push(v)`
> writes v to `el(queue)` of this object; `this.queue.shift()`, `for (const v of this.queue)` and `this.queue.map(v => ..)`
> read it there. So what one object holds stays with that object, and `this.queue.clear()` is asked of the list alone.
> A list of the language is known by what the field is given (`= []`, `= new Map()`): `add` of a class of the code goes its own way.

<a id="list_use"></a>`list_use`(X, O, K) either:

1. if all of:
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
   - [`listed`](#listed)(CD, K);
   - X [reads the key](js-bundles.rofl.md#mem) of a node O K;
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`list_use`](#list_use)(Y, O, K);
3. if [`cut_from`](#cut_from)(X, O, K).

<a id="cut_from"></a>`cut_from`(C, O, K) if [`list_call`](#list_call)(C, G, O, K) and [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main.

> what `get`, `shift` or `at` takes out of it may be a map or a list again, with a place of its own (one level: below it, all is one)

`list_use`(C, O, W) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - [`within`](#within)(K, W);
  - unless [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main.

> `this.on[ev] = []`, `this.on[ev].push(h)`: a list under each name

`list_use`(U, O, el(K)) if all of:
  - [`rows_kept`](#rows_kept)(CD, K);
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - X [reads the key](js-bundles.rofl.md#mem) of a node O K;
  - a node U [is an element of](js-text.rofl.md#elof) X.

<a id="rows_kept"></a>`rows_kept`(CD, K) if all of:
  - a class B [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - a node L [reads a key of](js-structure.rofl.md#object_of) X;
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`host_list`](#host_list)(V);
  - a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) B.

> `(this.on[ev] ??= []).push(h)`

`rows_kept`(CD, K) either:

1. if all of:
   - a class B [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
   - a node L [reads a key of](js-structure.rofl.md#object_of) X;
   - [`or_assign`](js-named-calls.rofl.md#or_assign)(something, L, V);
   - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
   - [`host_list`](#host_list)(V);
   - a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) B;
2. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(Y, K, V);
   - [`of_rows`](#of_rows)(V);
   - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class Y;
   - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD.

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

1. if [`list_deep`](#list_deep)(J), and a job J [asks the key](js-walk-questions.rofl.md#j_at) `each` and some job;
2. if all of:
   - [`list_deep`](#list_deep)(J);
   - [`j_tok`](js-walk-questions.rofl.md#j_tok)(J, U);
   - [`takes_el`](#takes_el)(U).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `list_deep` | `as` |
| `list_deep` | `rt` |
| `list_deep` | `fd` |
| `list_deep` | `lo` |

<a id="list_deep"></a>`list_deep`(J) if all of:
  - a job J [is a door](#tok_b);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`list_deep`, Kind).

> (`if (Array.isArray(s)) return this.each(s)`: a list goes through that test with all that is asked of its elements)

`list_deep`(N) either:

1. if all of:
   - [`past_guard`](js-walk.rofl.md#past_guard)(U, gd(U));
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, `list`) in the walk;
   - N is gd(U);
2. if all of:
   - [`past_guard`](js-walk.rofl.md#past_guard)(U, gd(U));
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, `list`) in the walk;
   - N is gu(U).

<a id="ea_of"></a>`ea_of`(J) either:

1. if [`need`](js-named-calls.rofl.md#need)(something, something, ea(J));
2. if some object [is asked of the object](js-walk-language.rofl.md#of) some place and ea(J);
3. if some node [is asked](js-bundles.rofl.md#does) ea(J);
4. if some job [hands on](js-libraries.rofl.md#jobs) ea(J).

<a id="ea_jobs"></a>`ea_jobs`(J, R) if [`ea_of`](#ea_of)(J) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(J, R).

Ea(J) hands on a job X if [`ea_jobs`](#ea_jobs)(J, at(`each`, T)) and a job T [hands on](js-libraries.rofl.md#jobs) X.

> (`table.get(m)[0]`: by its place only where a method hands the list out; asked everywhere it doubled the walk of vscode)

Ea(J) hands on a job X if [`asks_nth`](#asks_nth)(J, T) and [`jobs_to`](js-walk.rofl.md#jobs_to)(T, X).

<a id="asks_nth"></a>`asks_nth`(J, T) if [`by_nth`](#by_nth)(J) and a job J [hands on](js-libraries.rofl.md#jobs) at(nth(something), T).

> (`run(b.toSQL())`, where `run(list) { list[0].h() }`: handed on, the list is taken by its place in the function it came to)

`asks_nth`(J, T) if all of:
  - [`by_nth`](#by_nth)(J);
  - a job J [hands on](js-libraries.rofl.md#jobs) a job U;
  - [`nth_of`](#nth_of)(U, T).

<a id="nth_from"></a>`nth_from`(U) if all of:
  - [`by_nth`](#by_nth)(J);
  - a job J [hands on](js-libraries.rofl.md#jobs) a job U;
  - [`list_deep`](#list_deep)(U).

`nth_from`(V) if all of:
  - [`nth_from`](#nth_from)(U);
  - [`j_tok`](js-walk-questions.rofl.md#j_tok)(U, V);
  - [`list_deep`](#list_deep)(V).

<a id="nth_of"></a>`nth_of`(U, T) either:

1. if [`nth_from`](#nth_from)(U), and a job U [asks the key](js-walk-questions.rofl.md#j_at) nth(something) and T;
2. if all of:
   - [`nth_from`](#nth_from)(U);
   - [`j_tok`](js-walk-questions.rofl.md#j_tok)(U, V);
   - [`nth_of`](#nth_of)(V, T).

<a id="by_nth"></a>`by_nth`(J) if all of:
  - [`direct`](js-guards.rofl.md#direct)(J) in the walk;
  - some object [is asked of the object](js-walk-language.rofl.md#of) ret(F) and J;
  - [`hands_list`](#hands_list)(F).

<a id="hands_list"></a>`hands_list`(F) if F [gives back](js-text.rofl.md#ret) a node E and [`list_use`](#list_use)(E, something, something).

Ea(J) hands on ea(U) if [`ea_jobs`](#ea_jobs)(J, U) and [`takes_el`](#takes_el)(U).

`plain_t`(ea(J)) if [`ea_of`](#ea_of)(J).

<a id="asks_el"></a>`asks_el`(J) either:

1. if [`direct`](js-guards.rofl.md#direct)(J) in the walk and a job J [hands on](js-libraries.rofl.md#jobs) at(`each`, something);
2. if [`asks_nth`](#asks_nth)(J, something);
3. if all of:
   - [`direct`](js-guards.rofl.md#direct)(J) in the walk;
   - a job J [hands on](js-libraries.rofl.md#jobs) a job U;
   - [`wants_el`](#wants_el)(U).

<a id="wants_el"></a>`wants_el`(U) if [`takes_el`](#takes_el)(U).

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
3. if [`ea_jobs`](#ea_jobs)(something, R) and a job R [waits on a key](js-libraries.rofl.md#rd_t).

<a id="read_open"></a>`read_open`(R) if [`el_rd`](#el_rd)(R).

<a id="ask_el"></a>`ask_el`(R, T) either:

1. if [`el_rd`](#el_rd)(R) and [`rd_at`](js-walk-questions.rofl.md#rd_at)(R, `each` or nth(something), T);
2. if all of:
   - [`el_rd`](#el_rd)(R);
   - [`rd_un`](js-walk-questions.rofl.md#rd_un)(R, U);
   - [`takes_el`](#takes_el)(U);
   - T is ea(U).

`ea_of`(U) if [`ask_el`](#ask_el)(something, ea(U)).

`need`(O, el(K), X) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, R);
  - [`listed`](#listed)(something, K);
  - [`ask_el`](#ask_el)(R, X).

An object is asked of the object gv(F) and X if all of:
  - it [is asked of the object](js-walk-language.rofl.md#of) ret(F) and R;
  - [`yielded`](js-text.rofl.md#yielded)(F, something);
  - [`ask_el`](#ask_el)(R, X).

`wants_el`(R) if [`has_el`](#has_el)(R).

<a id="has_el"></a>`has_el`(R) if [`ask_el`](#ask_el)(R, something).

Ea(J) hands on a job X if [`el_of`](#el_of)(J, T) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, X).

<a id="el_of"></a>`el_of`(J, T) if [`ea_jobs`](#ea_jobs)(J, R) and [`ask_el`](#ask_el)(R, T).

Ea(J) hands on ea(U) if [`ea_jobs`](#ea_jobs)(J, R) and [`ask_el`](#ask_el)(R, ea(U)).

`direct`(E), in the walk either:

1. if a node N [is asked something](js-walk-effects.rofl.md#busy) and E is to(N);
2. if an invocation C [is asked of its result](js-jsx.rofl.md#result) some job and E is rs(C);
3. if a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and some job, and E is fr(C).

> `let m = this.data; .. m = m.get(k); .. m.set(k, v)`: m is the map itself, or a map within it, and `set` is the map's own,
> not the `set` of whatever object of the code lies in it

<a id="own_list"></a>`own_list`(X) if all of:
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - [`listed`](#listed)(CD, K);
  - unless [`else_kept`](#else_kept)(CD, K).

<a id="else_kept"></a>`else_kept`(CD, K) either:

1. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, something, something) in the walk;
   - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
   - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD;
2. if all of:
   - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
   - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
   - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD;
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
  - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD.

<a id="host_list"></a>`host_list`(V) either:

1. if [`array`](#array)(V);
2. if V [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
3. if V [is the value of](js-bundles.rofl.md#takes) a node X and [`host_list`](#host_list)(X).

`listed`(CD, K) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
  - [`dictionary`](#dictionary)(V);
  - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD.

<a id="dictionary"></a>`dictionary`(V) either:

1. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(V), unless [`has_own`](#has_own)(V);
2. if [`empty_object`](js-walk-copies.rofl.md#empty_object)(V).

> `this.on = { all: [] }`: a list under each name, one of them there from the start

`dictionary`(V) if [`of_rows`](#of_rows)(V).

<a id="of_rows"></a>`of_rows`(V) if all of:
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(V);
  - [`has`](js-jsx.rofl.md#has)(V, something, something);
  - unless [`no_row`](#no_row)(V).

<a id="no_row"></a>`no_row`(V) if [`has`](js-jsx.rofl.md#has)(V, something, X), unless [`array`](#array)(X).

`has_own` of A is read through its rules and never stored.

<a id="has_own"></a>`has_own`(V) if [`has`](js-jsx.rofl.md#has)(V, something, something).

<a id="list_call"></a>`list_call`(C, G, O, K) if all of:
  - [`list_use`](#list_use)(X, O, K);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key G;
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N.

`gives_out`(C, O, K) if all of:
  - [`list_call`](#list_call)(C, G, O, K);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main.

> `this.now = this.next`: what lay in the list lies in it under the other name too

`need`(O, N, T) either:

1. if all of:
   - [`need`](js-named-calls.rofl.md#need)(O, el(K), T);
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class B;
   - B [stands on](js-walk-objects.rofl.md#above) a class CD;
   - [`moved`](#moved)(CD, K, L);
   - N is el(L);
2. if all of:
   - [`need`](js-named-calls.rofl.md#need)(any(B), el(K), T);
   - a class B [stands on](js-walk-objects.rofl.md#above) a class CD;
   - [`moved`](#moved)(CD, K, L);
   - O is any(B);
   - N is el(L).

<a id="moved"></a>`moved`(CD, K, L) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(CD, K, V);
  - [`field_said`](#field_said)(CD, V, L);
  - L differs from K.

<a id="field_said"></a>`field_said`(CD, V, L) either:

1. if a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) V and L, and [`listed`](#listed)(CD, L);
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

> `this.clients = agent.clients`: the list is the other's, and what is put in it here lies there

`puts`(Y, el(L), V) if all of:
  - [`lent_list`](#lent_list)(CD, K, Y, L);
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - a node N [reads the key](js-bundles.rofl.md#mem) of X a key P;
  - [`adds`](js-text.rofl.md#adds)(P, I);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index I.

<a id="lent_list"></a>`lent_list`(CD, K, Y, L) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(CD, K, V);
  - a node V [reads the key](js-bundles.rofl.md#mem) of a node Y a key L;
  - [`listed`](#listed)(something, L);
  - unless Y [is the this of](js-text.rofl.md#this_of) some function.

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
   - unless [`by_key`](js-concurrency.rofl.md#by_key)(C) in the walk.

> (`get(n) { return this.rows[n] }` where `this.rows[n] = []` made it: the list, whatever name is said)

`el_mem`(U, O, el(K)) if all of:
  - [`by_key`](js-concurrency.rofl.md#by_key)(U) in the walk;
  - a node U [is an element of](js-text.rofl.md#elof) a node X;
  - [`list_use`](#list_use)(X, O, K);
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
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
2. if [`empty_object`](js-walk-copies.rofl.md#empty_object)(B).

<a id="in_bag"></a>`in_bag`(X, B) either:

1. if a node X [is the value of](js-bundles.rofl.md#takes) a node B and [`bag`](#bag)(B);
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`in_bag`](#in_bag)(Y, B);
3. if a node X [is the value of](js-bundles.rofl.md#takes) a node B and [`literal_obj`](js-bundles.rofl.md#literal_obj)(B).

`puts`(X, `each`, V) if all of:
  - [`in_bag`](#in_bag)(X, something);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - unless [`part_out`](js-walk-copies.rofl.md#part_out)(X, V);
  - unless [`put_named`](#put_named)(X, V).

> `for (const type of ['any', 'string']) root[type] = f`: under those names, and not under any

<a id="put_named"></a>`put_named`(X, V) if [`named_store`](js-named-calls.rofl.md#named_store)(X, something, V) and V [is a function value](js-surface.rofl.md#fn_value).

> `slot[1] = f`, `slot[0] ??= make()`: at that place of the list, and `slot[0]()` runs no f. Where the list is sorted, cut or
> shifted the place says nothing

`puts`(X, nth(I), V) if [`put_place`](#put_place)(X, I, V).

`put_named`(X, V) if [`put_place`](#put_place)(X, something, V).

<a id="put_place"></a>`put_place`(X, I, V) if all of:
  - [`in_bag`](#in_bag)(X, B);
  - [`elof_at`](js-text.rofl.md#elof_at)(L, I);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - [`assign`](#assign)(Y, L, V);
  - [`sets_place`](#sets_place)(Y);
  - unless [`stirred`](js-walk-language.rofl.md#stirred)(B).

<a id="sets_place"></a>`sets_place`(X) either:

1. if X [is plain](js-dataflow.rofl.md#plain_assign);
2. if [`or_assign`](js-named-calls.rofl.md#or_assign)(X, something, something).

> `m.set('add', f)`, `m.get('add')`: under its word, met by a question of that word and by one of any

`puts`(X, nth(W), V) if [`in_bag`](#in_bag)(X, something) and [`put_word`](#put_word)(X, W, V).

<a id="put_word"></a>`put_word`(X, W, V) if all of:
  - [`keyed_by`](js-walk-language.rofl.md#keyed_by)(C, something, `put`, Y);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X some key;
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
  - a node Y [holds the literal](js-dataflow.rofl.md#lit_of) W;
  - [`sure_key`](js-walk-language.rofl.md#sure_key)(Y).

`put_named`(X, V) if [`put_word`](#put_word)(X, something, V).

<a id="get_word"></a>`get_word`(C, X, W) if all of:
  - [`keyed_by`](js-walk-language.rofl.md#keyed_by)(C, something, `get`, Y);
  - a node Y [holds the literal](js-dataflow.rofl.md#lit_of) W;
  - [`sure_key`](js-walk-language.rofl.md#sure_key)(Y);
  - [`far_el`](js-walk-forms.rofl.md#far_el)(C, X).

<a id="by_word"></a>`by_word`(C) if [`get_word`](#get_word)(C, something, something).

A node is asked at(nth(W), to(a node C)) if all of:
  - [`get_word`](#get_word)(C, it, W);
  - C [is asked something](js-walk-effects.rofl.md#busy);
  - [`used_here`](js-walk-language.rofl.md#used_here)(C).

`obj_key`(nth(W)) if [`get_word`](#get_word)(something, something, W).

`lands`(V, J), in the walk if [`asked`](js-concurrency.rofl.md#asked)(B, `each`, J) in the walk and [`written`](js-guards.rofl.md#written)(B, nth(something), V) in the walk.

> `const on = { open: [], close: [] }`, `on[ev].push(h)`: into the lists it holds

`puts`(X, `each`, V) if all of:
  - a node X [is an element of](js-text.rofl.md#elof) a node T;
  - [`row_of`](#row_of)(T, something);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V).

`comes_to`(X, Y), in the walk if all of:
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

> `xs.pop()`, `for (const x of xs)`, `xs.forEach(x => ..)`, `m.get(k)` take one out; `xs.slice()`, `xs.filter(f)`, `Object.values(d)`
> give a list of the same; what `xs.map(f)` holds is what f gives back

<a id="list_op"></a>`list_op`(C, X, G) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key G, unless [`list_use`](#list_use)(X, something, something).

`far_el`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - unless [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
  - unless [`keyless`](#keyless)(C, G);
  - unless [`other_key`](js-walk-language.rofl.md#other_key)(C).

> `Array.prototype.slice.call(arguments, 1)`, `Array.from(arguments)`

`list_op`(C, X, G) either:

1. if all of:
   - an invocation C [runs through](js-named-calls.rofl.md#invokes) a node M by "call";
   - M [names the key](js-structure.rofl.md#prop_name) of some node a key G;
   - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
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
   - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, J) in the walk;
   - [`spread_elems`](#spread_elems)(B, something, X);
   - N is at(`each`, J);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(B, nth(something), J) in the walk;
   - [`spread_elems`](#spread_elems)(B, something, X);
   - N is at(`each`, J).

`asker`(U) if [`far_el`](js-walk-forms.rofl.md#far_el)(U, something).

A node is asked at(`each`, to(a node U)) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, it);
  - U [is asked something](js-walk-effects.rofl.md#busy);
  - [`used_here`](js-walk-language.rofl.md#used_here)(U);
  - unless [`by_word`](#by_word)(U);
  - unless [`takes_last`](#takes_last)(U, something).

> (an element is asked for where it is used as an object: `x.hit()`, `x()`, `return x`. Where it is only handed on, `use(x)`,
> it is most often a string, an id, and asking every list of ids for objects made six times the links between searches:
> vscode, 2405 files, for 85 calls of 30 575; what `use` does to it there stays unknown)
> `function (...args) { const done = args.pop(); .. }`: done is what each call of it handed last, and not any thing it handed

<a id="takes_last"></a>`takes_last`(U, F) if [`pops_rest`](js-named-calls.rofl.md#pops_rest)(U, F), unless [`popped_twice`](js-named-calls.rofl.md#popped_twice)(F).

`lands`(X, N), in the walk either:

1. if all of:
   - [`takes_last`](#takes_last)(U, F);
   - a node U [is asked something](js-walk-effects.rofl.md#busy);
   - [`used_here`](js-walk-language.rofl.md#used_here)(U);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`hands_last`](#hands_last)(C, X);
   - N is to(U);
2. if all of:
   - [`takes_last`](#takes_last)(U, F);
   - a node U [is asked something](js-walk-effects.rofl.md#busy);
   - [`used_here`](js-walk-language.rofl.md#used_here)(U);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`rest`](js-text.rofl.md#rest)(something, F, P);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I X;
   - I >= P;
   - N is to(U);
   - unless [`says_last`](#says_last)(C).

<a id="hands_last"></a>`hands_last`(C, X) either:

1. if [`last_arg`](js-callgraph.rofl.md#last_arg)(C, X), unless [`strewn_last`](#strewn_last)(C);
2. if [`after_list`](js-walk-closures.rofl.md#after_list)(C, X).

<a id="strewn_last"></a>`strewn_last`(C) either:

1. if an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by "apply";
2. if [`last_arg`](js-callgraph.rofl.md#last_arg)(C, X) and [`spread_args`](#spread_args)(C, something, X).

`says_last` of A is read through its rules and never stored.

<a id="says_last"></a>`says_last`(C) if [`hands_last`](#hands_last)(C, something).

`used_here`(U) either:

1. if some node [reads the key](js-bundles.rofl.md#mem) of a node U some key;
2. if some invocation [calls what is at](js-jsx.rofl.md#callee) a node U;
3. if some node [is an element of](js-text.rofl.md#elof) a node U;
4. if some function [gives back](js-text.rofl.md#ret) a node U;
5. if [`loop_use`](js-text.rofl.md#loop_use)(something, U);
6. if [`list_op`](#list_op)(something, U, something).

`same`(C, X) if all of:
  - [`list_op`](#list_op)(C, X, G);
  - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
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
  - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
  - [`given_list`](#given_list)(X).

> (`args.slice(-1)[0]`: what is first there need not be first in args)

A node is asked at(`each`, J) if all of:
  - [`list_op`](#list_op)(C, it, G);
  - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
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

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `el_does` | `run` |
| `el_does` | `run_on` |
| `el_does` | `own` |
| `el_does` | `hrun` |
| `el_does` | `at` |
| `el_does` | `put` |
| `el_does` | `back` |

A job J hands on a job N either:

1. if all of:
   - [`el_does`](#el_does)(something, J);
   - Kind is functor_of(J);
   - [`kind_at`](js-dataflow.rofl.md#kind_at)(`el_does`, Kind);
   - N is J;
2. if [`el_does`](#el_does)(something, gd(bk(C, How))), J is gd(bk(C, How)), and N is gd(bk(C, How)).

`lands`(N, T), in the walk either:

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
  - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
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
   - an invocation X [is handed](js-dataflow.rofl.md#arg_node) at 0 a node G;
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
  - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, nth(K), R).

<a id="from_else"></a>`from_else`(ret(F), C) if ret(F) [is filled from](js-walk-language.rofl.md#src) a node C and [`a_list`](#a_list)(C).

<a id="map_asks"></a>`map_asks`(C, R) if [`a_list`](#a_list)(C) and [`does_rd`](js-walk-questions.rofl.md#does_rd)(C, R).

> put into another list, it is asked for by whoever takes it out there

`used_here`(U) if [`puts`](js-bundles.rofl.md#puts)(something, el(something), U).

`used_here`(X) if a node U [is the value of](js-bundles.rofl.md#takes) a node X and [`used_here`](js-walk-language.rofl.md#used_here)(U).

`el_rd`(R) if [`map_asks`](#map_asks)(something, R).

`lands`(E, X), in the walk if [`map_asks`](#map_asks)(C, R), [`ask_el`](#ask_el)(R, X), and [`map_gives`](#map_gives)(C, E).

`gives_list` includes "slice", "filter", "values", "reverse", "sort", "concat".

Declared as facts:

- `gives_list` — rows in this file

