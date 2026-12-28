---
world: js-named-calls
books: code, flow, main, tree, value, walk
default: walk
---

# js-named-calls

> js-named-calls.rofl — A METHOD CALLED BY A NAME THAT IS A VALUE, for the walk of values: the name is found by the walk,
> through lists of names and lists of records; and a function run by `call` or `apply`, or with the arguments its caller was
> handed.
>   key_came[walk](N, K)      the member N is read under the name K, which came from further than its text
>   invokes[walk](C, F, W)    the call C runs F by F's own member W, `call` or `apply`
>   hands_on[walk](C, D, F, P) C hands on from its place D what the function F was handed from its place P
> A METHOD CALLED BY A NAME THAT IS A VALUE: `this[part](x)`, `this[query.method].apply(this, query.args)`. The names the
> text around the key gives are read there; a name that came from further (a record's field, a parameter) is asked of the
> walk, and only a name the object's members have is one

Reads:

- from js-api-effects, in the effect: [one_of](js-api-effects.rofl.md#one_of)
- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [packs](js-bundles.rofl.md#packs), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [fn_node](js-callgraph.rofl.md#fn_node), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [last_arg](js-callgraph.rofl.md#last_arg), [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [counts](js-dataflow.rofl.md#counts), [declarator_id](js-dataflow.rofl.md#declarator_id), [destructures_at](js-dataflow.rofl.md#destructures_at), [obj_method](js-dataflow.rofl.md#obj_method), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [decl_value](js-dataflow.rofl.md#decl_value), [ext_call](js-dataflow.rofl.md#ext_call), [is_param](js-dataflow.rofl.md#is_param), [key_at](js-dataflow.rofl.md#key_at), [lit_of](js-dataflow.rofl.md#lit_of), [member_at](js-dataflow.rofl.md#member_at), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [this_host](js-dataflow.rofl.md#this_host)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-guards, in the gate: [asks_at](js-guards.rofl.md#asks_at), [hands_on](js-guards.rofl.md#hands_on), [tells](js-guards.rofl.md#tells), [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [new](js-jsx.rofl.md#new), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result), [runs_plain](js-jsx.rofl.md#runs_plain)
- from js-libraries: [jobs](js-libraries.rofl.md#jobs), [rd_t](js-libraries.rofl.md#rd_t)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [copy_made](js-prototypes.rofl.md#copy_made), [created_from](js-prototypes.rofl.md#created_from), [ctor](js-prototypes.rofl.md#ctor), [described](js-prototypes.rofl.md#described), [field](js-prototypes.rofl.md#field), [fn_class](js-prototypes.rofl.md#fn_class), [in_class](js-prototypes.rofl.md#in_class), [key_text_of](js-prototypes.rofl.md#key_text_of), [names_in](js-prototypes.rofl.md#names_in), [new_said](js-prototypes.rofl.md#new_said), [one_name](js-prototypes.rofl.md#one_name), [proto](js-prototypes.rofl.md#proto), [proto_read](js-prototypes.rofl.md#proto_read), [walks_all](js-prototypes.rofl.md#walks_all)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [store_sym](js-surface.rofl.md#store_sym)
- from js-taint, in the main: [puts_in](js-taint.rofl.md#puts_in)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [elof](js-text.rofl.md#elof), [is_fn](js-text.rofl.md#is_fn), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [says_symbol](js-text.rofl.md#says_symbol), [this_of](js-text.rofl.md#this_of)
- from js-walk: [kind_test](js-walk.rofl.md#kind_test), [tested_at](js-walk.rofl.md#tested_at)
- from js-walk-arms: [back_part](js-walk-arms.rofl.md#back_part), [by_call](js-walk-arms.rofl.md#by_call)
- from js-walk-closures: [framed_arg](js-walk-closures.rofl.md#framed_arg), [inner_call](js-walk-closures.rofl.md#inner_call)
- from js-walk-derived: [class_by_call](js-walk-derived.rofl.md#class_by_call), [class_maker](js-walk-derived.rofl.md#class_maker)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy), [gives](js-walk-effects.rofl.md#gives)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-language: [of](js-walk-language.rofl.md#of), [src](js-walk-language.rofl.md#src), [used_here](js-walk-language.rofl.md#used_here)
- from js-walk-lists: [in_bag](js-walk-lists.rofl.md#in_bag), [list_op](js-walk-lists.rofl.md#list_op), [row_of](js-walk-lists.rofl.md#row_of), [takes_last](js-walk-lists.rofl.md#takes_last), [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-literals: [in_literal](js-walk-literals.rofl.md#in_literal)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param), [above](js-walk-objects.rofl.md#above), [class_of](js-walk-objects.rofl.md#class_of), [look](js-walk-objects.rofl.md#look), [makes](js-walk-objects.rofl.md#makes), [obj_new](js-walk-objects.rofl.md#obj_new), [of_scope](js-walk-objects.rofl.md#of_scope), [own_mem](js-walk-objects.rofl.md#own_mem), [put_on](js-walk-objects.rofl.md#put_on), [super_stands](js-walk-objects.rofl.md#super_stands)
- from js-walk-paths: [base_t](js-walk-paths.rofl.md#base_t)
- from js-walk-questions: [asks_by](js-walk-questions.rofl.md#asks_by), [by_kind](js-walk-questions.rofl.md#by_kind), [doors_in](js-walk-questions.rofl.md#doors_in), [ends_at](js-walk-questions.rofl.md#ends_at), [handed_to](js-walk-questions.rofl.md#handed_to), [hands_rd](js-walk-questions.rofl.md#hands_rd), [j_at](js-walk-questions.rofl.md#j_at), [j_full](js-walk-questions.rofl.md#j_full), [jobs_in](js-walk-questions.rofl.md#jobs_in), [leads](js-walk-questions.rofl.md#leads), [of_fn_kind](js-walk-questions.rofl.md#of_fn_kind), [open](js-walk-questions.rofl.md#open), [open_h](js-walk-questions.rofl.md#open_h), [rd_at](js-walk-questions.rofl.md#rd_at), [stood](js-walk-questions.rofl.md#stood), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [back_to](js-walk-sources.rofl.md#back_to), [inner](js-walk-sources.rofl.md#inner)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="fn_invoker"></a>`fn_invoker`
- from outside these files, in the tree:
  - <a id="edge"></a>`edge`
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="enumerates"></a>`enumerates`
  - <a id="executes_if"></a>`executes_if`
  - <a id="iterates"></a>`iterates`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="ref"></a>`ref`
  - <a id="spread_args"></a>`spread_args`
  - <a id="static"></a>`static`
  - <a id="template"></a>`template`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

<a id="key_open"></a>`key_open`(N, KN) if all of:
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - [`run_as`](#run_as)(N);
  - unless N [selects](js-dataflow.rofl.md#selects) some key.

<a id="run_as"></a>`run_as`(N) either:

1. if [`call`](#call)(C) and an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
2. if [`construct`](#construct)(C) and [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
3. if all of:
   - [`run_as`](#run_as)(U);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node N.

A node reads the key of a node O a key K if all of:
  - [`key_open`](#key_open)(it, KN);
  - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, K);
  - it [reads a key of](js-structure.rofl.md#object_of) O.

<a id="named_near"></a>`named_near`(KN) if [`key_open`](#key_open)(something, KN) and [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, something).

`key_at`(KN), in the walk if [`key_open`](#key_open)(something, KN).

In the flow:

`value_asked`(KN) if [`for_a_call`](#for_a_call)(KN) and [`key_at`](js-dataflow.rofl.md#key_at)(KN) in the walk.

In the walk:

<a id="key_came"></a>`key_came`(N, K) if all of:
  - [`key_open`](#key_open)(N, KN);
  - a node KN [is found to be](js-walk-values.rofl.md#lit_at) K;
  - K [is asked for](js-jsx.rofl.md#known);
  - unless [`named_near`](#named_near)(KN).

A node is asked at(K, to(a node N)) if all of:
  - [`key_came`](#key_came)(N, K);
  - N [reads a key of](js-structure.rofl.md#object_of) it;
  - N [is asked something](js-walk-effects.rofl.md#busy);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope).

<a id="need"></a>`need`(any(CD), K, to(N)) if all of:
  - [`key_came`](#key_came)(N, K);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - N [is asked something](js-walk-effects.rofl.md#busy).

> WHAT A LIST HOLDS, asked where a name is looked for in it: `for (const q of this.queue) this[q.method]()`,
> `queue[i].method`. `els(T)` asks of each element what T asks; it goes back with the list to the literal that lists them, or
> to the field that keeps the list, whose elements stand at `el(K)` beside it (js-walk-lists.rofl, A LIST OR A MAP KEPT IN A FIELD).
> Only of a list whose element names what a call runs: every list asked everything is the whole walk again

A node is asked els(to(E)) if [`names_a`](#names_a)(to(E)) and [`element_of`](#element_of)(E, it).

<a id="asker"></a>`asker`(E) if [`element_of`](#element_of)(E, something).

<a id="element_of"></a>`element_of`(E, X) either:

1. if [`one_of`](js-api-effects.rofl.md#one_of)(E, X) in the walk;
2. if E [is an element of](js-text.rofl.md#elof) X.

A node is asked at(el(a key K), T) if all of:
  - a node X [reads the key](js-bundles.rofl.md#mem) of it K;
  - X [is asked](js-bundles.rofl.md#does) els(T);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope).

`need`(any(CD), el(K), T) if a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K, and X [is asked](js-bundles.rofl.md#does) els(T).

<a id="els_at"></a>`els_at`(L, T) if a node L [is asked](js-bundles.rofl.md#does) els(T).

`els_at`(L, T) if a node L [opens](js-walk-questions.rofl.md#open) a job U and [`j_els`](#j_els)(U, T).

`els_at`(L, X) if a node L [meets](#at_obj) a job T and [`els_in`](#els_in)(T, X).

<a id="els_in"></a>`els_in`(T, X) either:

1. if [`j_els`](#j_els)(T, X);
2. if T [holds the job](js-walk-questions.rofl.md#j_full) U and [`els_in`](#els_in)(U, X).

<a id="j_els"></a>`j_els`(U, T) if a job U [is a door](js-walk-lists.rofl.md#tok_b) and U [hands on](js-libraries.rofl.md#jobs) els(T).

<a id="full"></a>A job holds work if [`j_els`](#j_els)(it, something).

<a id="free"></a>`free`(els(T)) if some node [is asked](js-bundles.rofl.md#does) els(T).

`lands`(V, T), in the walk if [`els_at`](#els_at)(L, T) and [`elem`](js-jsx.rofl.md#elem)(L, V).

> the names stand in the list itself, `this.parts = ["a", "b"]`

<a id="born"></a>`born`(L) if [`names_in`](js-prototypes.rofl.md#names_in)(L, something).

<a id="value_of"></a>`value_of`(X, N, K) either:

1. if all of:
   - [`els_at`](#els_at)(L, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) what(A);
   - [`names_in`](js-prototypes.rofl.md#names_in)(L, K);
   - N is `lit`;
2. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) what(A);
   - [`one_name`](js-prototypes.rofl.md#one_name)(E, K);
   - N is `lit`.

<a id="value_end"></a>`value_end`(E) if [`one_name`](js-prototypes.rofl.md#one_name)(E, something).

> a list made of the elements of another

A node is asked els(T) if [`picked`](#picked)(C, it) and [`given_back`](#given_back)(C, els(T)).

<a id="picked"></a>`picked`(C, X) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key W;
  - [`picks_elements`](#picks_elements)(W);
  - C [passes](js-dataflow.rofl.md#arg_at) some node at 0.

<a id="picks_elements"></a>`picks_elements` includes "filter", "slice", "sort", "concat".

> `groupBy(list, "kind")`: under a key K of what it gives stands a list of the elements whose `kind` is K, `kt(K, "kind", T)`.
> An element written with another name there is not in it

A node L is asked a job N either:

1. if all of:
   - [`grouped_by`](#grouped_by)(C, L, By);
   - [`given_back`](#given_back)(C, at(K, U));
   - a job U [hands on](js-libraries.rofl.md#jobs) els(T);
   - N is els(kt(K, By, T));
2. if all of:
   - [`grouped_freely`](#grouped_freely)(C, L);
   - [`given_back`](#given_back)(C, at(something, U));
   - a job U [hands on](js-libraries.rofl.md#jobs) els(T);
   - N is els(T).

Kt(K, By, T) hands on kept(K, By, T) if some node [is asked](js-bundles.rofl.md#does) els(kt(K, By, T)).

`looked`(R) if [`grouped`](#grouped)(C, something) and [`given_back`](#given_back)(C, at(something, R)).

<a id="grouped_by"></a>`grouped_by`(C, L, By) if all of:
  - [`grouped`](#grouped)(C, L);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node B at 1;
  - B [holds the literal](js-dataflow.rofl.md#lit_of) By.

<a id="grouped_freely"></a>`grouped_freely`(C, L) if [`grouped`](#grouped)(C, L), unless [`grouped_by`](#grouped_by)(C, L, something).

A node E is asked a job J either:

1. if all of:
   - [`sorted`](#sorted)(E, K, By, T);
   - [`kind_is`](#kind_is)(E, By, K);
   - a job T [hands on](js-libraries.rofl.md#jobs) J;
2. if all of:
   - [`sorted`](#sorted)(E, something, By, T);
   - [`has_kind`](#has_kind)(E, By, V);
   - a job T [hands on](js-libraries.rofl.md#jobs) J;
   - unless a node V [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

<a id="sorted"></a>`sorted`(E, K, By, T) either:

1. if a node E [is asked](js-bundles.rofl.md#does) kept(K, By, T) and [`has_kind`](#has_kind)(E, By, something);
2. if all of:
   - a node E [opens](js-walk-questions.rofl.md#open) a job U;
   - [`j_kept`](#j_kept)(U, K, By, T);
   - [`has_kind`](#has_kind)(E, By, something).

`free`(kept(K, By, T)) if some node [is asked](js-bundles.rofl.md#does) els(kt(K, By, T)).

`sorted`(E, K, By, X) if all of:
  - [`has_kind`](#has_kind)(E, By, something);
  - a node E [meets](#at_obj) a job T;
  - [`kept_in`](#kept_in)(T, K, By, X).

<a id="kept_in"></a>`kept_in`(T, K, By, X) either:

1. if [`j_kept`](#j_kept)(T, K, By, X);
2. if T [holds the job](js-walk-questions.rofl.md#j_full) U and [`kept_in`](#kept_in)(U, K, By, X).

<a id="j_kept"></a>`j_kept`(U, K, By, T) if a job U [hands on](js-libraries.rofl.md#jobs) kept(K, By, T) and U [is a door](js-walk-lists.rofl.md#tok_b).

A job holds work if [`j_kept`](#j_kept)(it, something, something, something).

<a id="kind_is"></a>`kind_is`(E, By, K) if [`has_kind`](#has_kind)(E, By, V) and a node V [holds the literal](js-dataflow.rofl.md#lit_of) K.

> written in the object, or a field of the class it was made of, `Object.assign(Join.prototype, { grouping: "join" })`

<a id="has_kind"></a>`has_kind`(E, By, V) either:

1. if [`grouped_by`](#grouped_by)(something, something, By) and [`has`](js-jsx.rofl.md#has)(E, By, V);
2. if all of:
   - [`grouped_by`](#grouped_by)(something, something, By);
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) By and V;
   - E [makes an object of](js-jsx.rofl.md#new) CD.

<a id="grouped"></a>`grouped`(C, L) if all of:
  - [`call`](#call)(C);
  - [`groups_a_list`](#groups_a_list)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node L at 0.

<a id="groups_a_list"></a>`groups_a_list`(C) either:

1. if [`callee`](js-jsx.rofl.md#callee)(C, F) in the value and [`ref`](#ref)(F, "groupBy");
2. if [`callee`](js-jsx.rofl.md#callee)(C, F) in the value and a node F [names the key](js-structure.rofl.md#prop_name) of some node "groupBy".

<a id="given_back"></a>`given_back`(C, J) either:

1. if a node C [is asked](js-bundles.rofl.md#does) a job J and [`by_table`](#by_table)(C);
2. if an invocation C [is asked of its result](js-jsx.rofl.md#result) J and [`by_table`](#by_table)(C).

<a id="by_table"></a>`by_table`(C) either:

1. if [`grouped`](#grouped)(C, something);
2. if [`picked`](#picked)(C, something);
3. if [`small_of`](#small_of)(C, something).

> the jobs in which a name is looked for, however deep

<a id="names_a"></a>`names_a`(T) if [`for_a_call`](#for_a_call)(X) and a job T [hands on](js-libraries.rofl.md#jobs) what(X).

<a id="for_a_call"></a>`for_a_call`(KN) either:

1. if [`key_at`](js-dataflow.rofl.md#key_at)(KN) in the walk, unless [`named_near`](#named_near)(KN);
2. if all of:
   - [`small_of`](#small_of)(C, KN);
   - a node C [is asked](js-bundles.rofl.md#does) what(X);
   - [`for_a_call`](#for_a_call)(X).

`names_a`(T) if [`names_a`](#names_a)(U) and [`asks_at`](js-guards.rofl.md#asks_at)(T, something, U) in the walk.

`names_a`(T) if [`names_a`](#names_a)(U) and a job T [hands on](js-libraries.rofl.md#jobs) a job U.

`names_a`(T) if a job T [hands on](js-libraries.rofl.md#jobs) els(something).

`names_a`(rd(T, K)) if rd(T, K) [waits on a key](js-libraries.rofl.md#rd_t) and [`names_k`](#names_k)(T, K).

<a id="names_k"></a>`names_k`(T, K) either:

1. if [`names_a`](#names_a)(U) and [`asks_at`](js-guards.rofl.md#asks_at)(T, K, U) in the walk;
2. if T [holds the job](js-walk-questions.rofl.md#j_full) U and [`names_k`](#names_k)(U, K).

`asks_at`(T, K, U), in the walk if a job T [hands on](js-libraries.rofl.md#jobs) at(K, U).

> `kind.toLowerCase()` of a name is the name in small letters

A node is asked what(C) if [`given_back`](#given_back)(C, what(something)) and [`small_of`](#small_of)(C, it).

`value_of`(X, `lit`, K) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - N is the length of S;
  - [`small_to`](#small_to)(S, K, N).

<a id="small_of"></a>`small_of`(C, X) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "toLowerCase".

> a name with no capital in it is its own small form

`value_of`(X, `lit`, S) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(a key S);
  - [`no_capital`](#no_capital)(S);
  - S [is asked for](js-jsx.rofl.md#known).

<a id="no_capital"></a>`no_capital`(S) if all of:
  - [`to_small`](#to_small)(S);
  - 1 is the number of segments of S split by "A";
  - 1 is the number of segments of S split by "B";
  - 1 is the number of segments of S split by "C";
  - 1 is the number of segments of S split by "D";
  - 1 is the number of segments of S split by "E";
  - 1 is the number of segments of S split by "F";
  - 1 is the number of segments of S split by "G";
  - 1 is the number of segments of S split by "H";
  - 1 is the number of segments of S split by "I";
  - 1 is the number of segments of S split by "J";
  - 1 is the number of segments of S split by "K";
  - 1 is the number of segments of S split by "L";
  - 1 is the number of segments of S split by "M";
  - 1 is the number of segments of S split by "N";
  - 1 is the number of segments of S split by "O";
  - 1 is the number of segments of S split by "P";
  - 1 is the number of segments of S split by "Q";
  - 1 is the number of segments of S split by "R";
  - 1 is the number of segments of S split by "S";
  - 1 is the number of segments of S split by "T";
  - 1 is the number of segments of S split by "U";
  - 1 is the number of segments of S split by "V";
  - 1 is the number of segments of S split by "W";
  - 1 is the number of segments of S split by "X";
  - 1 is the number of segments of S split by "Y";
  - 1 is the number of segments of S split by "Z".

<a id="to_small"></a>`to_small`(S) if all of:
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - S differs from "".

> of one with a capital it is a name the members have, as long, with the same first and last letter, and then met letter by letter

<a id="small_to"></a>`small_to`(S, K, E) either:

1. if [`small_key`](#small_key)(S, N, L, Z), [`known_as`](#known_as)(N, L, Z, K), and E is 1;
2. if all of:
   - [`small_to`](#small_to)(S, K, I);
   - N is the length of S;
   - I < N;
   - H is the character I of S;
   - L is the character I of K;
   - [`small`](#small)(H, L);
   - E is I + 1.

<a id="small_key"></a>`small_key`(S, N, L, Z) if all of:
  - [`capital_in`](#capital_in)(S);
  - N is the length of S;
  - H is the character 0 of S;
  - [`small`](#small)(H, L);
  - E is N - 1;
  - G is the character E of S;
  - [`small`](#small)(G, Z).

<a id="capital_in"></a>`capital_in`(S) if all of:
  - [`to_small`](#to_small)(S);
  - [`small_letter`](#small_letter)(H, something);
  - N is the number of segments of S split by H;
  - N > 1.

<a id="known_as"></a>`known_as`(N, L, Z, K) if all of:
  - a key K [is asked for](js-jsx.rofl.md#known);
  - `string` is type_of(K);
  - K differs from "";
  - N is the length of K;
  - L is the character 0 of K;
  - E is N - 1;
  - Z is the character E of K.

<a id="small"></a>`small`(H, L) either:

1. if [`small_letter`](#small_letter)(H, L);
2. if [`small_letter`](#small_letter)(something, H) and L is H;
3. if [`digit_char`](#digit_char)(H) and L is H.

`digit_char` includes "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "_".

`small_letter` lists:

| arg 1 | arg 2 |
|---|---|
| "A" | "a" |
| "B" | "b" |
| "C" | "c" |
| "D" | "d" |
| "E" | "e" |
| "F" | "f" |
| "G" | "g" |
| "H" | "h" |
| "I" | "i" |
| "J" | "j" |
| "K" | "k" |
| "L" | "l" |
| "M" | "m" |
| "N" | "n" |
| "O" | "o" |
| "P" | "p" |
| "Q" | "q" |
| "R" | "r" |
| "S" | "s" |
| "T" | "t" |
| "U" | "u" |
| "V" | "v" |
| "W" | "w" |
| "X" | "x" |
| "Y" | "y" |
| "Z" | "z" |

Declared as facts:

- <a id="digit_char"></a>`digit_char` — rows in this file
- <a id="small_letter"></a>`small_letter` — rows in this file

> `f.call(o, a)`, `f.apply(o, [a])` RUN f WITH `this` SAID BY HAND. The call is a call of f: its arguments are those after
> the first, and the first is what `this` is in a function that belongs to no class, a parameter written `self`

<a id="invokes"></a>An invocation C runs through a node F by a name W either:

1. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) F;
   - N [names the key](js-structure.rofl.md#prop_name) of some node W;
   - [`fn_invoker`](#fn_invoker)(W);
   - unless C [resolves to](js-callgraph.rofl.md#resolves) some function;
   - unless [`a_method_too`](#a_method_too)(W);
2. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) F;
   - N [names the key](js-structure.rofl.md#prop_name) of some node W;
   - [`fn_invoker`](#fn_invoker)(W);
   - [`a_method_too`](#a_method_too)(W);
   - F [has the computed key](js-dataflow.rofl.md#computed_key) some node;
3. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) F;
   - N [names the key](js-structure.rofl.md#prop_name) of some node W;
   - [`fn_invoker`](#fn_invoker)(W);
   - [`a_method_too`](#a_method_too)(W);
   - F [holds the node](js-dataflow.rofl.md#node_of) G;
   - G is a [function](js-callgraph.rofl.md#fn_node).

> a class of the program with a method so named, `channel.call(command, arg)`: only what the text shows to be a function is run

<a id="a_method_too"></a>`a_method_too`(W) if all of:
  - [`fn_invoker`](#fn_invoker)(W);
  - a node M [spells](js-structure.rofl.md#key_name) W;
  - some class [has the method](js-dataflow.rofl.md#class_method_of) M.

An invocation calls what is at a node F if it [runs through](#invokes) F by some name.

An invocation C gets at an index J a node X either:

1. if all of:
   - C [runs through](#invokes) some node by "call";
   - C [passes](js-dataflow.rofl.md#arg_at) X at an index I;
   - I > 0;
   - J is I - 1;
   - unless [`packs`](js-bundles.rofl.md#packs)(C);
2. if all of:
   - C [runs through](#invokes) some node by "apply";
   - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
   - L [holds the node](js-dataflow.rofl.md#node_of) R;
   - R [has the element](js-dataflow.rofl.md#array_elem) at J X;
   - [`array`](#array)(R);
3. if all of:
   - C [runs through](#invokes) some node by some name;
   - C [passes](js-dataflow.rofl.md#arg_at) X at 0;
   - J is -1;
4. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) X;
   - [`given_member`](#given_member)(N);
   - J is -1;
   - unless C [runs through](#invokes) some node by some name.

> a function put on an object by a write, `api.send = function () { this.x }`: `this` is what the member is read from

<a id="given_member"></a>`given_member`(N) either:

1. if all of:
   - [`given_this`](#given_this)(F);
   - [`assign`](#assign)(something, M, F);
   - a node M [names the key](js-structure.rofl.md#prop_name) of some node a key K;
   - a node N [reads the key](js-bundles.rofl.md#mem) of some node K;
2. if all of:
   - [`given_this`](#given_this)(F);
   - [`assign`](#assign)(something, M, F);
   - a node M [reads the key](js-bundles.rofl.md#mem) of some node a key K;
   - a node N [reads the key](js-bundles.rofl.md#mem) of some node K.

<a id="param"></a>`param`(T, F, -1) if [`given_this`](#given_this)(F) and a node T [is the this of](js-text.rofl.md#this_of) F.

> `this` of a static method is the class the call names: `Value.extend('Lit')` hands Value to `static extend(n) { return mk(this, n) }`

`param`(T, F, -1) if [`static_fn`](#static_fn)(F, something) and a node T [is the this of](js-text.rofl.md#this_of) F.

`given_member`(N) if [`static_fn`](#static_fn)(something, K) and a node N [reads the key](js-bundles.rofl.md#mem) of some node a key K.

<a id="static_fn"></a>`static_fn`(F, K) if all of:
  - some class [has the open method](js-dataflow.rofl.md#class_method) F;
  - [`static`](#static)(F);
  - F [spells](js-structure.rofl.md#key_name) K.

> ...and with no call in sight, of the object it was put on: `res.json = function () { this.send() }`

A node is asked as(F, -1) if [`put_at`](#put_at)(F, it) and as(F, -1) [is a job of its own](js-walk-questions.rofl.md#tok).

<a id="put_at"></a>`put_at`(F, O) if all of:
  - [`given_this`](#given_this)(F);
  - [`assign`](#assign)(something, M, F);
  - a node M [reads a key of](js-structure.rofl.md#object_of) a node O.

> ...or put there by its name, `app.start = start`, `const app = { start }`

`put_at`(F, O) if [`by_name`](#by_name)(F, something, O).

`given_member`(N) if [`by_name`](#by_name)(something, K, something) and a node N [reads the key](js-bundles.rofl.md#mem) of some node a key K.

<a id="by_name"></a>`by_name`(F, K, O) either:

1. if all of:
   - [`given_this`](#given_this)(F);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - V differs from F;
2. if all of:
   - [`given_this`](#given_this)(F);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`assign`](#assign)(something, M, V);
   - V differs from F;
   - a node M [reads a key of](js-structure.rofl.md#object_of) O;
   - M [names the key](js-structure.rofl.md#prop_name) of some node K.

> `Object.defineProperties(o, { k: { get() { this.x } } })`: a member of o by a description; `this` in it is o

`put_at`(F, O) if [`describes`](#describes)(F, O).

`param`(T, F, -1) if [`describes`](#describes)(F, something) and a node T [is the this of](js-text.rofl.md#this_of) F.

<a id="describes"></a>`describes`(F, O) if all of:
  - [`description`](#description)(O, D);
  - [`described`](js-prototypes.rofl.md#described)(D, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="description"></a>`description`(O, D) either:

1. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - unless O [names the key](js-structure.rofl.md#prop_name) of some node "prototype";
2. if [`described_by`](#described_by)(C, O, something, D), unless a node O [names the key](js-structure.rofl.md#prop_name) of some node "prototype".

> the descriptions of `Object.defineProperties(o, L)`: written in place, or in a constant and filled later, `L[m] = { value: f }`

<a id="described_by"></a>`described_by`(C, O, K, D) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - L [holds the node](js-dataflow.rofl.md#node_of) N;
  - [`described_in`](#described_in)(N, K, D).

<a id="described_in"></a>`described_in`(N, K, D) either:

1. if [`list_of_these`](#list_of_these)(N) and [`has`](js-jsx.rofl.md#has)(N, K, D);
2. if all of:
   - [`list_of_these`](#list_of_these)(N);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) N;
   - [`named_store`](#named_store)(X, K, D).

<a id="list_of_these"></a>`list_of_these`(N) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - L [holds the node](js-dataflow.rofl.md#node_of) N.

> `o[m] = v`, the names m is by the text around it

<a id="named_store"></a>`named_store`(O, K, V) if all of:
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, K);
  - `string` is type_of(K).

`puts`(O, K, V) if [`by_description`](#by_description)(O, K, D) and [`described`](js-prototypes.rofl.md#described)(D, V).

> a function that only describes what it is handed, `function getter(o, name, get) { Object.defineProperty(o, name, { get }) }`, is at
> each call of it that description, of that call's object under that call's name

<a id="describer"></a>`describer`(H, I, N, J, P) if all of:
  - [`describes_with`](#describes_with)(M, D);
  - [`has`](js-jsx.rofl.md#has)(D, P, V);
  - [`param`](#param)(V, H, J);
  - an invocation M [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - [`param`](#param)(O, H, I);
  - M [passes](js-dataflow.rofl.md#arg_at) a node KN at 1;
  - [`param`](#param)(KN, H, N).

<a id="describes_with"></a>`describes_with`(M, D) if a call M [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and M [passes](js-dataflow.rofl.md#arg_at) a node D at 2.

<a id="said_by_call"></a>`said_by_call`(O, K, V, P) if all of:
  - [`describer`](#describer)(H, I, N, J, P);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at an index I;
  - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index N;
  - B [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index J.

`puts`(O, K, V) if [`said_by_call`](#said_by_call)(O, K, V, something).

`describes`(F, O) if all of:
  - [`said_by_call`](#said_by_call)(O, something, V, something);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="getter"></a>A node is a getter if all of:
  - [`said_by_call`](#said_by_call)(something, something, V, "get");
  - a node V [holds the node](js-dataflow.rofl.md#node_of) it;
  - it [is a function value](js-surface.rofl.md#fn_value).

> a function put on o is run, too, on what is made from o: `const res = Object.create(base)`, `this` in `base.send` is res

`put_at`(F, C) if all of:
  - [`put_at`](#put_at)(F, O);
  - a node O [holds the node](js-dataflow.rofl.md#node_of) N;
  - [`base_node`](#base_node)(C, N).

<a id="base_node"></a>`base_node`(C, N) if [`created_from`](js-prototypes.rofl.md#created_from)(C, P) and a node P [holds the node](js-dataflow.rofl.md#node_of) N.

<a id="by_description"></a>`by_description`(C, K, D) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`has`](js-jsx.rofl.md#has)(L, K, D).

A node is a getter if all of:
  - [`by_description`](#by_description)(something, something, D);
  - [`has`](js-jsx.rofl.md#has)(D, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) it;
  - it [is a function value](js-surface.rofl.md#fn_value).

`by_description`(O, K, D) either:

1. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) a node N at 1;
   - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(N, K);
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - unless [`proto`](js-prototypes.rofl.md#proto)(O, something);
2. if [`described_as`](#described_as)(O, K, D), unless [`proto`](js-prototypes.rofl.md#proto)(O, something).

<a id="described_as"></a>`described_as`(O, K, D) if [`described_by`](#described_by)(something, O, K, D).

`puts`(O, K, V) if [`named_store`](#named_store)(O, K, V), unless [`one_of_each`](#one_of_each)(V).

<a id="given_this"></a>`given_this`(F) if all of:
  - [`says_this`](#says_this)(F);
  - unless some class [has the open method](js-dataflow.rofl.md#class_method) F;
  - unless [`obj_method`](js-dataflow.rofl.md#obj_method)(something, F);
  - unless [`fn_class`](js-prototypes.rofl.md#fn_class)(F).

<a id="says_this"></a>`says_this`(F) if some node [is the this of](js-text.rofl.md#this_of) F.

> WHAT A FUNCTION WAS HANDED IS HANDED ON WHOLE: `g(...args)` with its rest parameter, `g.apply(this, arguments)`. The
> argument I of the inner call is what stood at I of the outer one, `nth(F, I)`

An invocation gets at an index J nth(F, N) if all of:
  - [`hands_on`](js-guards.rofl.md#hands_on)(it, D, F, P) in the walk;
  - [`place_no`](#place_no)(K);
  - J is D + K;
  - N is P + K.

`param`(nth(F, N), F, N) if all of:
  - [`hands_on`](js-guards.rofl.md#hands_on)(something, something, F, P) in the walk;
  - [`place_no`](#place_no)(K);
  - N is P + K.

> only where the call says whom it runs: a function that is itself handed in (`run(fn, ...args) { fn(...args) }`) runs with
> the arguments of its own call and no other's, and this one name for all of them would mix the calls of `run`

`hands_on`(C, D, F, P), in the walk if all of:
  - [`hands_all`](#hands_all)(C, D, F, P);
  - [`runs_what`](#runs_what)(C, N);
  - [`names_whom`](#names_whom)(N).

<a id="runs_what"></a>`runs_what`(C, N) either:

1. if all of:
   - [`hands_all`](#hands_all)(C, something, something, something);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - unless [`invoker`](#invoker)(N);
2. if all of:
   - [`hands_all`](#hands_all)(C, something, something, something);
   - [`construct`](#construct)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

<a id="invoker"></a>`invoker`(N) if an invocation C [runs through](#invokes) some node by some name and [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

> (`list.push(...items)` is no such call: it fills a list, js-text.rofl, A CONTAINER BY KEY)

<a id="names_whom"></a>`names_whom`(N) if all of:
  - [`runs_what`](#runs_what)(something, N);
  - a node N [reads a key of](js-structure.rofl.md#object_of) some node;
  - unless [`fills`](#fills)(N).

<a id="fills"></a>`fills`(N) if a node N [names the key](js-structure.rofl.md#prop_name) of some node a key W and [`adds`](js-text.rofl.md#adds)(W, something).

`names_whom`(N) either:

1. if all of:
   - [`runs_what`](#runs_what)(something, N);
   - a node N [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a function value](js-surface.rofl.md#fn_value);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at N;
2. if all of:
   - [`runs_what`](#runs_what)(something, N);
   - a node N [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a class](js-dataflow.rofl.md#class_like);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at N;
3. if [`runs_what`](#runs_what)(something, N) and a class N [stands as a class](js-prototypes.rofl.md#cls).

<a id="hands_all"></a>`hands_all`(C, D, F, P) if all of:
  - [`spread_args`](#spread_args)(C, D, X);
  - [`rest`](js-text.rofl.md#rest)(X, F, P);
  - unless an invocation C [runs through](#invokes) some node by some name.

`hands_all`(C, 0, F, P) if all of:
  - an invocation C [runs through](#invokes) some node by "apply";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`hands_all`(C, J, F, P) if all of:
  - an invocation C [runs through](#invokes) some node by "call";
  - [`spread_args`](#spread_args)(C, D, X);
  - D > 0;
  - J is D - 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`place_no` includes 0, 1, 2, 3, 4, 5.

Declared as facts:

- <a id="place_no"></a>`place_no` — rows in this file

> THE CLASS OF A `new` THAT CAME FROM FURTHER: `new context.Reply(res)`, `new this.runnerClass(suite)`, `new this.constructor(x)`. The
> walk asks what is made as it asks what is run

An invocation calls what is at a node X if [`new_open`](#new_open)(it, X).

`new_at`(E) if [`new_open`](#new_open)(E, something), unless [`made_as_this`](#made_as_this)(E, something).

> `new this.constructor(this.client)` is another object of the class of `this`, asked as `this` is

A node is the value of a node T if [`made_as_this`](#made_as_this)(it, T).

<a id="made_as_this"></a>`made_as_this`(E, T) if all of:
  - [`new_open`](#new_open)(E, X);
  - a node X [names the key](js-structure.rofl.md#prop_name) of a node T "constructor";
  - T [is the this of](js-text.rofl.md#this_of) some function.

> `Object.create(Object.getPrototypeOf(x))` is another object as x is

A node is the value of a node T if [`twin_of`](#twin_of)(it, T).

<a id="twin_of"></a>`twin_of`(C, T) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
  - [`got_proto`](#got_proto)(P, T).

<a id="got_proto"></a>`got_proto`(P, T) either:

1. if a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release and P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
2. if a node P [is the value of](js-bundles.rofl.md#takes) a node X and [`got_proto`](#got_proto)(X, T).

> ...and what is asked of the prototype itself is asked of x

A node is asked at(K, J) if all of:
  - a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release;
  - P [passes](js-dataflow.rofl.md#arg_at) it at 0;
  - P [is asked](js-bundles.rofl.md#does) at(K, J);
  - unless [`made_proto`](#made_proto)(P).

> (where a class is made on a copy of it, what the class stands on is said, js-walk-derived.rofl: what is read there by name goes on, no more)

A node is asked at(K, J) if all of:
  - [`made_proto`](#made_proto)(P);
  - [`got_proto`](#got_proto)(P, it);
  - a node P [is asked](js-bundles.rofl.md#does) at(K, J);
  - `string` is type_of(K).

<a id="made_proto"></a>`made_proto`(X) either:

1. if [`class_maker`](js-walk-derived.rofl.md#class_maker)(something, something, P) and [`copy_made`](js-prototypes.rofl.md#copy_made)(P, X);
2. if all of:
   - [`class_maker`](js-walk-derived.rofl.md#class_maker)(something, something, P);
   - a call P [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) X at 0.

A node T is asked a job J either:

1. if all of:
   - a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) T at 0;
   - P [is asked](js-bundles.rofl.md#does) J;
   - J [holds work](#full);
   - unless [`made_proto`](#made_proto)(P);
2. if all of:
   - a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) T at 0;
   - P [is asked](js-bundles.rofl.md#does) J;
   - J [waits on a key](js-libraries.rofl.md#rd_t);
   - unless [`made_proto`](#made_proto)(P).

> ...and what it is handed of `this` is what `this` was made with

<a id="own_again"></a>`own_again`(E, X) if all of:
  - [`made_as_this`](#made_as_this)(E, something);
  - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - X [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [is the this of](js-text.rofl.md#this_of) some function.

<a id="new_open"></a>`new_open`(E, X) either:

1. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
   - a node X [reads a key of](js-structure.rofl.md#object_of) some node;
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
2. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`decl`](#decl)(D, How);
   - [`of_a_name`](#of_a_name)(How);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E).

`of_a_name` includes `const`, `let`, `var`.

`new_open`(E, X) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
  - [`param`](#param)(X, something, something);
  - unless [`new_said`](js-prototypes.rofl.md#new_said)(E).

Declared as facts:

- <a id="of_a_name"></a>`of_a_name` — rows in this file

> `Object.create(x.constructor.prototype)` is a new object of the class of x, whose constructor nobody ran

An invocation calls what is at a node X if [`made_bare`](#made_bare)(it, X).

`new_at`(E) if [`by_ctor`](#by_ctor)(E).

> (a function that gives such an object back gives a thing it made, and not what a call of `constructor` gives)

<a id="by_ctor"></a>`by_ctor`(E) either:

1. if [`made_bare`](#made_bare)(E, something);
2. if all of:
   - [`new_open`](#new_open)(E, X);
   - a node X [names the key](js-structure.rofl.md#prop_name) of some node "constructor";
   - unless [`made_as_this`](#made_as_this)(E, something).

<a id="class_k"></a>`class_k`(CD, "constructor") if a class CD [stands as a class](js-prototypes.rofl.md#cls).

<a id="made_bare"></a>`made_bare`(E, X) if all of:
  - a call E [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - E [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
  - [`proto_read`](js-prototypes.rofl.md#proto_read)(P, X);
  - a node X [names the key](js-structure.rofl.md#prop_name) of some node "constructor".

<a id="new_met"></a>`new_met`(E, CD) if all of:
  - [`class_met`](#class_met)(CD, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(E));
  - [`made_bare`](#made_bare)(E, something).

<a id="new_seen"></a>`new_seen`(E, CD) if all of:
  - a node CD [is asked](js-bundles.rofl.md#does) run(E);
  - CD [stands as a class](js-prototypes.rofl.md#cls);
  - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(CD).

A node makes an object of a class CD if [`new_seen`](#new_seen)(it, CD).

> ...or it came by way of a parameter, a result or a field, and the `new` lies behind the question asked there. One such `new`
> makes things of many classes, `register(ctor) { new ctor() }`: what it makes of each class is an object of its own, `m(E, CD)`,
> so that no class is asked for a field of its neighbour

`new_met`(E, CD) if all of:
  - [`class_met`](#class_met)(CD, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(E));
  - [`construct`](#construct)(E).

A node makes an object of a class CD if [`new_met`](#new_met)(it, CD).

<a id="inst"></a>M(E, CD) asks of the object J if [`new_met`](#new_met)(E, CD) and [`made_one`](#made_one)(E, J).

<a id="made_one"></a>`made_one`(E, J) if all of:
  - [`new_met`](#new_met)(E, something);
  - [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, O);
  - an object O [asks of the object](#inst) J.

<a id="class_else"></a>`class_else`(m(E, CD), CD) if [`new_met`](#new_met)(E, CD).

`lands`(X, J), in the walk if all of:
  - [`fed`](#fed)(m(E, something), M, I, J);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
  - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="class_met"></a>`class_met`(CD, T) if all of:
  - a node CD [is asked](js-bundles.rofl.md#does) a job T;
  - CD [stands as a class](js-prototypes.rofl.md#cls);
  - T [is a job of its own](js-walk-questions.rofl.md#tok).

`looked`(T) if [`class_met`](#class_met)(something, T).

`lands`(CD, J), in the walk if all of:
  - [`need`](#need)(O, "constructor", J);
  - an object O [is made of](js-walk-objects.rofl.md#class_of) a class B;
  - [`stands_as`](#stands_as)(O, B, CD).

<a id="stands_as"></a>`stands_as`(O, B, N) either:

1. if an object O [is made of](js-walk-objects.rofl.md#class_of) a class B and N is B;
2. if N [stands on](js-walk-objects.rofl.md#above) a class B and O is any(B).

> A FUNCTION WITH FUNCTIONS OF ITS OWN: `create.match = (a) => ..`, `Object.assign(reducer, { peek })`. What is written on a function is
> read off it as off any object

<a id="thing"></a>`thing`(F) if [`filled_fn`](#filled_fn)(F).

<a id="filled_fn"></a>`filled_fn`(F) either:

1. if a node F [is asked](js-bundles.rofl.md#does) put(something, something) and F [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - a node F [is asked](js-bundles.rofl.md#does) a job T;
   - F [is a function](js-text.rofl.md#is_fn);
   - [`puts_in`](js-taint.rofl.md#puts_in)(T, something, something) in the walk.

<a id="at_obj"></a>A node meets a job T if all of:
  - [`filled_fn`](#filled_fn)(it);
  - it [is asked](js-bundles.rofl.md#does) T;
  - T [holds work](#full).

> MEMBERS COPIED FROM ONE OBJECT ONTO ANOTHER: `Object.assign(api.util, { reset }, more)`. A member asked of the first is asked of
> each of the others. A function of the program that only copies what it is handed is, at each call of it, that copy

`puts`(T, `copied`, S) if [`copies`](#copies)(something, T, S), unless [`far_thing`](#far_thing)(T).

<a id="copies"></a>`copies`(C, T, S) either:

1. if all of:
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, C);
   - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C);
   - unless [`copier`](#copier)(C);
2. if all of:
   - [`copier_of`](#copier_of)(something, F, I, J);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) T at an index I;
   - C [passes](js-dataflow.rofl.md#arg_at) S at an index N;
   - N >= J;
3. if all of:
   - [`copier_one`](#copier_one)(something, F, I, J);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) T at an index I;
   - C [passes](js-dataflow.rofl.md#arg_at) S at an index J.

<a id="copier"></a>`copier`(M) either:

1. if [`copier_of`](#copier_of)(M, something, something, something);
2. if [`copier_one`](#copier_one)(M, something, something, something).

<a id="copier_of"></a>`copier_of`(M, F, I, J) if all of:
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, M);
  - [`param`](#param)(T, F, I);
  - [`spread_args`](#spread_args)(M, something, X);
  - [`rest`](js-text.rofl.md#rest)(X, F, J).

<a id="copier_one"></a>`copier_one`(M, F, I, J) if all of:
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, M);
  - [`param`](#param)(T, F, I);
  - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(X, M);
  - [`param`](#param)(X, F, J).

> ...by descriptions, one name at a time: `Object.defineProperty(to, k, Object.getOwnPropertyDescriptor(from, k))`

`copies`(M, T, S) if [`copies_described`](#copies_described)(M, T, S), unless [`copier`](#copier)(M).

`copier_one`(M, F, I, J) if all of:
  - [`copies_described`](#copies_described)(M, T, S);
  - [`param`](#param)(T, F, I);
  - [`param`](#param)(S, F, J).

<a id="copies_described"></a>`copies_described`(M, T, S) if all of:
  - a call M [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
  - M [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
  - [`described_at`](#described_at)(D, S);
  - M [passes](js-dataflow.rofl.md#arg_at) a node T at 0.

<a id="described_at"></a>`described_at`(D, S) either:

1. if a call D [calls the static](js-globals.rofl.md#es_static_call) "getOwnPropertyDescriptor" of "Object" from some release and D [passes](js-dataflow.rofl.md#arg_at) a node S at 0;
2. if a node D [is the value of](js-bundles.rofl.md#takes) a node X and [`described_at`](#described_at)(X, S).

> ...or by a plain write under the name in turn: `for (const k of Object.keys(from)) to[k] = from[k]`, `Object.keys(from).forEach(k => ..)`

`copies_described`(M, T, S) if all of:
  - [`under_name`](#under_name)(M, T, B);
  - [`row_at`](#row_at)(M, V);
  - a node V [reads a key of](js-structure.rofl.md#object_of) a node S;
  - V [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`name_of`](#name_of)(N, B);
  - S differs from T;
  - unless [`merges_deep`](#merges_deep)(M).

> (a function that goes on into itself merges whole trees, `merge(to, from.extends)`: there everything ever merged would meet)

<a id="merges_deep"></a>`merges_deep`(M) if all of:
  - [`under_name`](#under_name)(M, something, something);
  - F [is nearest to](#nearest_v) a node M;
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [is nearest to](#nearest_v) C.

<a id="under_name"></a>`under_name`(M, T, B) if all of:
  - [`assign`](#assign)(M, L, something);
  - M [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - L [reads a key of](js-structure.rofl.md#object_of) a node T;
  - [`name_of`](#name_of)(N, B).

> ...onto an object the text shows. A loop that fills what the function was handed, or what a call gave back (`mixin(data, common)`),
> puts every member at once, by no name, wherever that object was made: there all who fill one another's objects would meet.
> `mixin(to[key], from[key])` inside mixin is that again: a member of anything, for a member of anything

<a id="far_thing"></a>`far_thing`(T) either:

1. if [`filled_here`](#filled_here)(T) and [`a_param`](js-walk-objects.rofl.md#a_param)(T);
2. if all of:
   - [`filled_here`](#filled_here)(T);
   - [`ref`](#ref)(T, something);
   - unless [`in_the_text`](#in_the_text)(T);
3. if all of:
   - [`filled_here`](#filled_here)(T);
   - T [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - [`name_of`](#name_of)(N, something).

<a id="in_the_text"></a>`in_the_text`(T) if [`filled_here`](#filled_here)(T) and a node T [holds the node](js-dataflow.rofl.md#node_of) some node.

<a id="filled_here"></a>`filled_here`(T) either:

1. if [`under_name`](#under_name)(something, T, something);
2. if all of:
   - [`copier_one`](#copier_one)(M, F, I, something);
   - [`under_name`](#under_name)(M, something, something);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) T at an index I.

<a id="row_at"></a>`row_at`(M, V) if [`under_name`](#under_name)(M, something, something) and [`assign`](#assign)(M, something, V).

`row_at`(M, X) if [`row_at`](#row_at)(M, V) and a node V [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="name_of"></a>`name_of`(N, D) if [`in_turn`](#in_turn)(N) and a node N [sees](js-dataflow.rofl.md#sees_binder) D.

> (a function handed one name, `get(target, key) { target[key] = made[key] }`, copies one member and no object)

`name_of`(N, at(F, 0)) if all of:
  - some node [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`param`](#param)(N, F, 0);
  - [`run_for_each`](#run_for_each)(F).

<a id="run_for_each"></a>`run_for_each`(F) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key W;
  - [`walks_all`](js-prototypes.rofl.md#walks_all)(W);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> ...or one member of each: `for (const name of Object.keys(rules)) proto[name] = rules[name].method`. What is asked of `proto.min` is
> asked of `rules.min`, at `method`

`puts`(T, each_at(M), S) if [`copies_member`](#copies_member)(something, T, M, S).

<a id="by_member"></a>`by_member`(X) if [`copies_member`](#copies_member)(X, something, something, something).

<a id="copies_member"></a>`copies_member`(X, T, M, S) if all of:
  - [`under_name`](#under_name)(X, T, B);
  - [`member_at`](js-dataflow.rofl.md#member_at)(X, M, S, N) in the walk;
  - [`name_of`](#name_of)(N, B).

<a id="one_of_each"></a>`one_of_each`(V) if [`by_member`](#by_member)(X) and [`assign`](#assign)(X, something, V).

`member_at`(X, M, S, N), in the walk if all of:
  - [`part_at`](#part_at)(X, M, R);
  - a node R [reads a key of](js-structure.rofl.md#object_of) a node S;
  - R [has the computed key](js-dataflow.rofl.md#computed_key) N.

<a id="part_at"></a>`part_at`(Y, M, R) either:

1. if all of:
   - [`row_at`](#row_at)(Y, V);
   - a node V [reads the key](js-bundles.rofl.md#mem) of a node R a key M;
   - `string` is type_of(M);
2. if [`part_at`](#part_at)(Y, M, X) and a node X [is the value of](js-bundles.rofl.md#takes) a node R.

> (the table is found first, once: `rows(O, M)` goes from O to where the table is written, and only the names it holds are asked of O)

A node is asked put(rows(O, M), it) if [`each_put`](#each_put)(O, M, it).

<a id="rows_of"></a>`rows_of`(O, M, K, V) if a node B [is asked](js-bundles.rofl.md#does) put(rows(O, M), something) and [`has`](js-jsx.rofl.md#has)(B, K, V).

`lands`(V, pk(O, M, K)), in the walk if [`rows_of`](#rows_of)(O, M, K, V) and [`each_asked`](#each_asked)(O, K, something).

Pk(O, M, K) hands on at(M, J) if [`each_asked`](#each_asked)(O, K, J) and [`rows_of`](#rows_of)(O, M, K, something).

<a id="each_asked"></a>`each_asked`(O, K, J) either:

1. if [`rows_of`](#rows_of)(O, something, K, something) and [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk;
2. if [`rows_of`](#rows_of)(O, something, K, something) and O [is asked](js-bundles.rofl.md#does) at(K, J);
3. if all of:
   - [`rows_of`](#rows_of)(O, something, K, something);
   - O [meets](#at_obj) a job T;
   - T [leads to the key](js-walk-questions.rofl.md#leads) K;
   - J is rd(T, K).

Rd(T, K) waits on a key if [`each_asked`](#each_asked)(something, K, rd(T, K)).

<a id="each_put"></a>`each_put`(O, M, S) if a node O [is asked](js-bundles.rofl.md#does) put(each_at(M), S) and [`born`](#born)(O).

> ...and `this` in such a member is whoever it is called on

A node R is asked a job N either:

1. if all of:
   - [`laid_call`](#laid_call)(R, X);
   - a node X [is asked](js-bundles.rofl.md#does) at(K2, J);
   - N is at(K2, J);
2. if all of:
   - [`laid_call`](#laid_call)(R, X);
   - a node X [is asked](js-bundles.rofl.md#does) as(G, I);
   - N is as(G, I).

<a id="laid_call"></a>`laid_call`(R, X) if all of:
  - [`this_laid`](#this_laid)(X, F, M);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`member_called`](#member_called)(C, R, K);
  - K differs from M.

<a id="this_laid"></a>`this_laid`(X, F, M) if all of:
  - [`each_put`](#each_put)(something, M, something);
  - [`has`](js-jsx.rofl.md#has)(something, M, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - a node X [is the this of](js-text.rofl.md#this_of) F.

<a id="member_called"></a>`member_called`(C, R, K) if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N and N [reads the key](js-bundles.rofl.md#mem) of a node R a key K.

> ...or by a package that does nothing else

`copies`(C, T, S) if all of:
  - [`copying_package`](#copying_package)(P);
  - a node N [holds the node](js-dataflow.rofl.md#node_of) P;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node S at an index I;
  - I > 0.

`copying_package` includes "merge-descriptors", "utils-merge", "object-assign", "lodash.assign".

Declared as facts:

- <a id="copying_package"></a>`copying_package` — rows in this file

> (a question that came whole goes on whole, as `ro(T)`; here is what was asked of the copy in place)

A node S is asked a job N either:

1. if all of:
   - [`written`](js-guards.rofl.md#written)(O, `copied`, S) in the walk;
   - [`asked_in_place`](#asked_in_place)(O, K, J);
   - N is at(K, J);
2. if all of:
   - [`put_on`](js-walk-objects.rofl.md#put_on)(O, `copied`, S);
   - [`asked_in_place`](#asked_in_place)(O, K, J);
   - N is at(K, J).

<a id="at_copy"></a>`at_copy`(O, K, J) either:

1. if [`written`](js-guards.rofl.md#written)(O, `copied`, something) in the walk and [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk;
2. if [`put_on`](js-walk-objects.rofl.md#put_on)(O, `copied`, something) and [`need`](#need)(O, K, J).

<a id="asked_in_place"></a>`asked_in_place`(O, K, E) either:

1. if [`at_copy`](#at_copy)(O, K, to(N)) and E is to(N);
2. if [`at_copy`](#at_copy)(O, K, back(T)) and E is back(T);
3. if [`at_copy`](#at_copy)(O, K, rs(C)) and E is rs(C);
4. if [`at_copy`](#at_copy)(O, K, th(W, T)) and E is th(W, T);
5. if [`at_copy`](#at_copy)(O, K, ea(T)) and E is ea(T);
6. if [`at_copy`](#at_copy)(O, K, fr(C)) and E is fr(C);
7. if [`at_copy`](#at_copy)(O, K, by(X)) and E is by(X);
8. if [`at_copy`](#at_copy)(O, K, fm(A, B)) and E is fm(A, B);
9. if [`at_copy`](#at_copy)(O, K, ob(A, B)) and E is ob(A, B);
10. if [`at_copy`](#at_copy)(O, K, cp(A, B)) and E is cp(A, B);
11. if [`at_copy`](#at_copy)(O, K, ks(A, B)) and E is ks(A, B);
12. if [`at_copy`](#at_copy)(O, K, as(A, B)) and E is as(A, B);
13. if [`at_copy`](#at_copy)(O, K, rt(A)) and E is rt(A);
14. if [`at_copy`](#at_copy)(O, K, fd(A)) and E is fd(A).

<a id="copied_on"></a>`copied_on`(E) if a node E [is asked](js-bundles.rofl.md#does) put(`copied`, something) and [`born`](#born)(E).

<a id="all_at"></a>`all_at`(E, R) if [`copied_on`](#copied_on)(E) and a node E [ends at](js-walk-questions.rofl.md#ends_at) a job R.

> A LIST GIVEN BACK AND TAKEN APART BY PLACE: `const [map, extra] = build(cb)`, where build ends in `return [map, extra]`

A node reads the key of a node C nth(an index I) if all of:
  - [`apart`](#apart)(D, C);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at I in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at it.

Nth(an index I) is asked for if [`apart`](#apart)(D, something) and D [destructures](js-dataflow.rofl.md#destructures_at) some name at I in some file.

<a id="apart"></a>`apart`(D, C) if all of:
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node C;
  - C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [returns](js-dataflow.rofl.md#returns) a node X;
  - [`array`](#array)(X).

> `f.bind(o)` IS f, and `this` in it is o whoever runs it; `f.bind(o, a)` is f with its first arguments said: a call C of it runs f as
> the call `bd(C, B)`, whose arguments are those of the bind B and then those of C

A node is the value of a node F if [`binds_fn`](#binds_fn)(it, F, N) and N < 2.

`put_at`(F, O) if all of:
  - [`binds_fn`](#binds_fn)(B, X, something);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`given_this`](#given_this)(F);
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node O at 0.

<a id="binds_fn"></a>`binds_fn`(B, F, N) if an invocation B [calls a member](js-callgraph.rofl.md#member_call) of a node F "bind" and B [has the number of arguments](js-surface.rofl.md#arg_count) N.

> a function that is only ever bound keeps that `this`, whatever `f.apply(o, args)` says of it later

<a id="bound_so"></a>`bound_so`(F, -1) if all of:
  - [`binds_fn`](#binds_fn)(something, X, something);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - unless [`unbound`](#unbound)(F).

<a id="unbound"></a>`unbound`(F) if all of:
  - a node Y [is the value of](js-bundles.rofl.md#takes) a node F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - [`ref`](#ref)(Y, something);
  - unless [`object_bound`](#object_bound)(Y).

<a id="object_bound"></a>`object_bound`(Y) if [`binds_fn`](#binds_fn)(something, Y, something).

`born`(B) if [`says_args`](#says_args)(B, something, something).

<a id="says_args"></a>`says_args`(B, F, S) if [`binds_fn`](#binds_fn)(B, F, N), N > 1, and S is N - 1.

A node is asked run(bd(C, B)) if [`bound_call`](#bound_call)(C, B) and [`says_args`](#says_args)(B, it, something).

<a id="bound_call"></a>`bound_call`(C, B) either:

1. if all of:
   - a node B [is asked](js-bundles.rofl.md#does) run(an invocation C);
   - [`says_args`](#says_args)(B, something, something);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - a node B [is asked within](js-walk-sources.rofl.md#inner) some frame and run(an invocation C);
   - [`says_args`](#says_args)(B, something, something);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
3. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="bind_asks"></a>`bind_asks`(B, T) either:

1. if all of:
   - a node B [is asked](js-bundles.rofl.md#does) a job T;
   - [`says_args`](#says_args)(B, something, something);
   - T [is a job of its own](js-walk-questions.rofl.md#tok);
2. if all of:
   - a node B [is asked within](js-walk-sources.rofl.md#inner) some frame and T;
   - [`says_args`](#says_args)(B, something, something);
   - T [is a job of its own](js-walk-questions.rofl.md#tok).

`looked`(T) if [`bind_asks`](#bind_asks)(something, T).

> a bound function is of the kind of what it binds

A node B is asked a job N either:

1. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`binds_kind`](#binds_kind)(B, How);
   - [`by_kind`](js-walk-questions.rofl.md#by_kind)(U, How);
   - N is gu(U);
2. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, gd(U));
   - [`binds_kind`](#binds_kind)(B, How);
   - [`by_kind`](js-walk-questions.rofl.md#by_kind)(U, How);
   - N is gu(U).

<a id="binds_kind"></a>`binds_kind`(B, How) if all of:
  - [`says_args`](#says_args)(B, X, something);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`of_fn_kind`](js-walk-questions.rofl.md#of_fn_kind)(F, How).

<a id="lent"></a>`lent`(N, J, X) either:

1. if all of:
   - [`bound_call`](#bound_call)(C, B);
   - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - J is I - 1;
   - N is bd(C, B);
2. if all of:
   - [`bound_call`](#bound_call)(C, B);
   - [`says_args`](#says_args)(B, something, S);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - J is S + I;
   - N is bd(C, B).

<a id="handed_far"></a>`handed_far`(F, J, Y) if [`lent`](#lent)(X, J, Y) and [`runs_plain`](js-jsx.rofl.md#runs_plain)(X, F).

Bd(an invocation C, B) is asked of its result J if [`bound_call`](#bound_call)(C, B) and C [is asked of its result](js-jsx.rofl.md#result) J.

<a id="could_enter"></a>`could_enter`(C, F) if [`runs`](js-callgraph.rofl.md#runs)(bd(C, something), F) in the walk.

> A FUNCTION WRAPPED IN ANOTHER: `const map = awaitify(plain, 3)`, where awaitify gives back `(...args) => f.apply(this, args)`. What
> `map(xs, cb)` is handed, `plain` gets, of that call alone: `wr(C)`, whose arguments are those of C. (That the wrapper runs
> `plain` is said where it does; to join the two there would give each wrapped function what every other one was called with)

<a id="wrapper"></a>`wrapper`(F, I) if all of:
  - [`hands_all`](#hands_all)(M, 0, G, 0);
  - [`hands_to`](#hands_to)(M, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - [`gives_fn`](#gives_fn)(F, G);
  - unless [`shortened`](#shortened)(G).

> `(...args) => { const cb = args.pop(); .. f.apply(this, args) }`: f is not handed the last

<a id="shortened"></a>`shortened`(G) if all of:
  - [`rest`](js-text.rofl.md#rest)(X, G, something);
  - [`list_op`](js-walk-lists.rofl.md#list_op)(something, X, W);
  - [`takes_out`](#takes_out)(W).

`takes_out` includes "pop", "shift", "splice", "unshift".

Declared as facts:

- <a id="takes_out"></a>`takes_out` — rows in this file

> `wrap = (f) => slow(f) ? awaitify(f) : f`: a wrapper too

`wrapper`(F, I) if all of:
  - [`gives_written`](#gives_written)(F, S);
  - [`wraps_fn`](#wraps_fn)(S, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="within_wrapper"></a>`within_wrapper`(X) if all of:
  - [`wraps_fn`](#wraps_fn)(S, X);
  - [`gives_written`](#gives_written)(F, S);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

<a id="gives_written"></a>`gives_written`(F, E) if F [gives back](js-text.rofl.md#ret) a node E.

`gives_written`(F, S) if [`gives_written`](#gives_written)(F, E) and a node E [is the value of](js-bundles.rofl.md#takes) a node S.

<a id="hands_to"></a>`hands_to`(M, X) either:

1. if an invocation M [runs through](#invokes) a node X by "apply";
2. if [`runs_what`](#runs_what)(M, X).

<a id="gives_fn"></a>`gives_fn`(F, a [function](js-callgraph.rofl.md#fn_node) G) if F [gives back](js-text.rofl.md#ret) a node E and E [holds the node](js-dataflow.rofl.md#node_of) G.

<a id="wraps_fn"></a>`wraps_fn`(S, X) if all of:
  - [`wrapper`](#wrapper)(F, I);
  - a call S [resolves to](js-callgraph.rofl.md#resolves) F;
  - S [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="wrapped_call"></a>`wrapped_call`(C, S) either:

1. if all of:
   - a node S [is asked](js-bundles.rofl.md#does) run(an invocation C);
   - [`wraps_fn`](#wraps_fn)(S, something);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - a node S [is asked within](js-walk-sources.rofl.md#inner) some frame and run(an invocation C);
   - [`wraps_fn`](#wraps_fn)(S, something);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
3. if all of:
   - [`wrap_asks`](#wrap_asks)(S, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="wrap_asks"></a>`wrap_asks`(S, T) either:

1. if all of:
   - a node S [is asked](js-bundles.rofl.md#does) a job T;
   - [`wraps_fn`](#wraps_fn)(S, something);
   - T [is a job of its own](js-walk-questions.rofl.md#tok);
2. if all of:
   - a node S [is asked within](js-walk-sources.rofl.md#inner) some frame and T;
   - [`wraps_fn`](#wraps_fn)(S, something);
   - T [is a job of its own](js-walk-questions.rofl.md#tok).

`looked`(T) if [`wrap_asks`](#wrap_asks)(something, T).

A node X is asked a job N either:

1. if all of:
   - [`wrapped_call`](#wrapped_call)(C, S);
   - [`wraps_fn`](#wraps_fn)(S, X);
   - N is run(wr(C));
   - unless [`within_wrapper`](#within_wrapper)(X);
2. if all of:
   - a node S [is asked](js-bundles.rofl.md#does) run(wr(C));
   - [`wraps_fn`](#wraps_fn)(S, X);
   - N is run(wr(C));
   - unless [`within_wrapper`](#within_wrapper)(X).

`lent`(wr(C), J, X) if [`wrapped_call`](#wrapped_call)(C, something) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J.

> A CLOSURE IS OF THE CALL THAT MADE IT. `withLast(fn)` gives back `(...args) => { const cb = args.pop(); return
> fn.call(this, args, cb) }`: each `fn` is handed what the closure made of it was called with, and not what every closure of `withLast`
> was. A call X of the closure runs that `fn` as the call `cl(X, D)`, D the call written in the closure, whose arguments are those of X:
> a parameter of the closure, the last of its list (`args.pop()`), or the list itself, `al(X, D)`.

> F gives back G, and in G the call D runs F's own parameter I

<a id="closes_over"></a>`closes_over`(F, I, G, D) if all of:
  - [`gives_fn`](#gives_fn)(F, G);
  - an invocation D [runs the parameter](js-walk-closures.rofl.md#inner_call) of F at an index I;
  - [`inside`](#inside)(G, D);
  - [`of_frame`](#of_frame)(D, G);
  - unless [`wrapper`](#wrapper)(F, I).

<a id="of_frame"></a>`of_frame`(D, G) if [`from_frame`](#from_frame)(D, something, G, something).

<a id="from_frame"></a>`from_frame`(D, J, G, N) either:

1. if all of:
   - an invocation D [gets](js-jsx.rofl.md#arg) at an index J a node X;
   - [`param`](#param)(X, G, K);
   - N is at(K);
2. if all of:
   - an invocation D [gets](js-jsx.rofl.md#arg) at an index J a node X;
   - [`last_given`](#last_given)(X, G);
   - N is `last`;
3. if all of:
   - an invocation D [gets](js-jsx.rofl.md#arg) at an index J a node X;
   - [`rest`](js-text.rofl.md#rest)(X, G, P);
   - N is all(P).

<a id="last_given"></a>`last_given`(E, G) either:

1. if [`takes_last`](js-walk-lists.rofl.md#takes_last)(E, G);
2. if E [is the value of](js-bundles.rofl.md#takes) a node X and [`last_given`](#last_given)(X, G).

<a id="pops_rest"></a>`pops_rest`(E, G) if [`list_op`](js-walk-lists.rofl.md#list_op)(E, X, "pop") and [`rest`](js-text.rofl.md#rest)(X, G, something).

<a id="popped_twice"></a>`popped_twice`(G) if [`pops_rest`](#pops_rest)(E, G), [`pops_rest`](#pops_rest)(X, G), and X differs from E.

> S made a closure of A

<a id="closed"></a>`closed`(S, X, D, G) if all of:
  - [`closes_over`](#closes_over)(F, I, G, D);
  - a call S [resolves to](js-callgraph.rofl.md#resolves) F;
  - S [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - unless [`a_param`](js-walk-objects.rofl.md#a_param)(X).

<a id="closing"></a>`closing`(S) if [`closed`](#closed)(S, something, something, something).

<a id="closed_call"></a>`closed_call`(C, S) either:

1. if all of:
   - a node S [is asked](js-bundles.rofl.md#does) run(an invocation C);
   - [`closing`](#closing)(S);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - a node S [is asked within](js-walk-sources.rofl.md#inner) some frame and run(an invocation C);
   - [`closing`](#closing)(S);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
3. if all of:
   - [`closed_asks`](#closed_asks)(S, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="closed_asks"></a>`closed_asks`(S, T) either:

1. if all of:
   - a node S [is asked](js-bundles.rofl.md#does) a job T;
   - [`closing`](#closing)(S);
   - T [is a job of its own](js-walk-questions.rofl.md#tok);
2. if all of:
   - a node S [is asked within](js-walk-sources.rofl.md#inner) some frame and T;
   - [`closing`](#closing)(S);
   - T [is a job of its own](js-walk-questions.rofl.md#tok).

`looked`(T) if [`closed_asks`](#closed_asks)(something, T).

A node is asked run(cl(C, D)) if [`closed_call`](#closed_call)(C, S) and [`closed`](#closed)(S, it, D, something).

<a id="by_closure"></a>`by_closure`(C, D, G) if [`closed_call`](#closed_call)(C, S) and [`closed`](#closed)(S, something, D, G).

`lent`(cl(C, D), J, X) if all of:
  - [`by_closure`](#by_closure)(C, D, G);
  - [`from_frame`](#from_frame)(D, J, G, at(K));
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index K;
  - unless [`framed_arg`](js-walk-closures.rofl.md#framed_arg)(D, J).

> (what hangs on the call that handed fn is looked for there, js-walk-closures.rofl)

<a id="run_afar"></a>`run_afar`(D, F, J, X) if all of:
  - [`by_closure`](#by_closure)(C, D, G);
  - [`from_frame`](#from_frame)(D, J, G, at(K));
  - [`framed_arg`](js-walk-closures.rofl.md#framed_arg)(D, J);
  - [`runs`](js-callgraph.rofl.md#runs)(cl(C, D), F) in the walk;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index K.

`lent`(N, J, X) either:

1. if all of:
   - [`by_closure`](#by_closure)(C, D, G);
   - [`from_frame`](#from_frame)(D, J, G, `last`);
   - [`last_arg`](js-callgraph.rofl.md#last_arg)(C, X);
   - N is cl(C, D);
2. if all of:
   - [`by_closure`](#by_closure)(C, D, G);
   - [`from_frame`](#from_frame)(D, J, G, all(P));
   - N is cl(C, D);
   - X is al(C, P).

> the list a closure hands on: what X was called with, from the place P on

<a id="list_given"></a>`list_given`(al(C, P), C, P) if [`lent`](#lent)(something, something, al(C, P)).

`born`(U) if [`list_given`](#list_given)(U, something, something).

`thing`(U) if [`list_given`](#list_given)(U, something, something).

<a id="has_k"></a>`has_k`(U, `each`) if [`list_given`](#list_given)(U, something, something).

`lands`(X, T), in the walk either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(U, `each`, T) in the walk;
   - [`list_given`](#list_given)(U, C, P);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - I >= P;
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(U, nth(K), T) in the walk;
   - [`list_given`](#list_given)(U, C, P);
   - an index I is P + K;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at I.

> (so what D hands is not said again for all closures of the maker together)

<a id="by_maker"></a>`by_maker`(D, J, H) if all of:
  - [`closed`](#closed)(something, X, D, G);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) H;
  - [`from_frame`](#from_frame)(D, J, G, something).

> `function asyncify(f) { if (isAsync(f)) return (...a) => ..; return withLast(..) }`: what is given back past the test on the kind of f
> does not come back to a call that hands the other kind, `isAsync(f) ? asyncify(f) : f`

<a id="kind_arm"></a>`kind_arm`(N, F, I, How) if all of:
  - [`kind_test`](js-walk.rofl.md#kind_test)(G, O, `async_fn`);
  - [`param`](#param)(O, F, I);
  - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, How).

<a id="kind_ret"></a>`kind_ret`(F, E, I, How) if all of:
  - [`kind_arm`](#kind_arm)(N, F, I, How);
  - [`inside`](#inside)(N, E);
  - F [gives back](js-text.rofl.md#ret) a node E.

<a id="other_way"></a>`other_way`(C, E) if all of:
  - [`kind_ret`](#kind_ret)(F, E, I, How);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`hands_kind`](#hands_kind)(X, H);
  - H differs from How.

<a id="hands_kind"></a>`hands_kind`(X, How) either:

1. if [`guard`](js-concurrency.rofl.md#guard)(X, How, `async_fn`) in the walk;
2. if all of:
   - [`kind_ret`](#kind_ret)(F, something, I, something);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) X at an index I;
   - X [holds the node](js-dataflow.rofl.md#node_of) G;
   - [`of_fn_kind`](js-walk-questions.rofl.md#of_fn_kind)(G, How).

<a id="fn_by_kind"></a>`fn_by_kind`(E) either:

1. if [`kind_ret`](#kind_ret)(something, E, something, something) and E is a [function](js-callgraph.rofl.md#fn_node);
2. if [`by_call`](js-walk-arms.rofl.md#by_call)(E) and E is a [function](js-callgraph.rofl.md#fn_node);
3. if [`by_call`](js-walk-arms.rofl.md#by_call)(E) and [`literal`](#literal)(E, something);
4. if [`by_call`](js-walk-arms.rofl.md#by_call)(E) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(E).

> (and an expression it is a side of says no word for it: each side says its own)

`fn_by_kind`(E) if all of:
  - [`fn_by_kind`](#fn_by_kind)(X);
  - [`back_part`](js-walk-arms.rofl.md#back_part)(something, E);
  - [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value.

<a id="kind_given"></a>`kind_given`(F, E) if all of:
  - [`fn_by_kind`](#fn_by_kind)(E);
  - [`back_part`](js-walk-arms.rofl.md#back_part)(F, E);
  - unless [`split_back`](#split_back)(E).

A node E is asked a job J either:

1. if all of:
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`kind_given`](#kind_given)(F, E);
   - unless [`other_way`](#other_way)(C, E);
2. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`kind_given`](#kind_given)(F, E);
   - unless [`other_way`](#other_way)(C, E).

<a id="split_back"></a>`split_back`(E) if [`back_part`](js-walk-arms.rofl.md#back_part)(something, E) and [`gives`](js-walk-effects.rofl.md#gives)(E, something) in the value.

> `Object.assign(create(), { more })` is the object it copied onto

A node is the value of a node T if [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, it).

> `this` in a method written in an object that is copied is what it was copied onto: `Object.assign(o, { m() { this.x } })`

A node is asked a job J if [`copied_here`](#copied_here)(X, it) and a node X [is asked](js-bundles.rofl.md#does) J.

> (a copy of `this` is made only where the method that makes it is run)

A node is asked a job J if all of:
  - [`copied_this`](#copied_this)(X, it);
  - [`copied_in`](#copied_in)(it, F);
  - [`runs`](js-callgraph.rofl.md#runs)(something, F) in the walk;
  - a node X [is asked](js-bundles.rofl.md#does) J.

> the methods written in the very call, `Object.assign(context, { run() { .. this .. } })`. What `this` does in a table laid by its name,
> `Object.assign(root, methods)`, is not asked of root: w_js_this_of_a_table_laid_by_name

<a id="copied_here"></a>`copied_here`(X, T) if [`copies`](#copies)(something, T, O) and [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O).

<a id="copied_in"></a>`copied_in`(T, F) if [`copies`](#copies)(something, T, S) and a node S [is the this of](js-text.rofl.md#this_of) F.

<a id="copied_this"></a>`copied_this`(X, T) if all of:
  - [`copies`](#copies)(something, T, S);
  - a node S [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O).

> A FIELD FILLED FROM AN OBJECT OF OPTIONS: `constructor({ server }) { this.server = server }`, `this.server = opts.server`. What one
> object holds there is what the call that made it handed under that key

<a id="fed"></a>`fed`(O, M, I, th(read(K), J)) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`from_option`](#from_option)(P, M, I, K);
  - O [is made of](js-walk-objects.rofl.md#class_of) a class CD;
  - [`makes`](js-walk-objects.rofl.md#makes)(CD, M).

<a id="th"></a>`th`(read(K), J) if some object [is asked of the object](js-walk-language.rofl.md#of) P and J, and [`from_option`](#from_option)(P, something, something, K).

<a id="from_option"></a>`from_option`(key(A, F), M, I, K) if all of:
  - key(A, F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
  - [`is_param`](js-dataflow.rofl.md#is_param)(R, M, I) in the walk;
  - some class [is built by](js-prototypes.rofl.md#ctor) M.

<a id="bound"></a>`bound`(M) if [`from_option`](#from_option)(something, M, something, something).

> A TABLE FILLED UNDER NAMES THAT CAME: `made[name] = f` in a function, `made.reset()` far from there. What was put under a name not
> said may stand under any the table does not say itself

`lands`(V, J), in the walk if all of:
  - [`tabled`](#tabled)(B, V);
  - [`asked`](js-concurrency.rofl.md#asked)(B, K, J) in the walk;
  - `string` is type_of(K);
  - unless [`says_key`](#says_key)(B, K).

A node is asked at(K, R) if all of:
  - [`said_table`](#said_table)(it);
  - it [meets](#at_obj) a job T;
  - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, R);
  - `string` is type_of(K);
  - unless [`says_key`](#says_key)(it, K).

`all_at`(B, R) if [`tabled`](#tabled)(B, something) and a node B [ends at](js-walk-questions.rofl.md#ends_at) a job R.

> A TABLE THAT SAYS NO NAME ITSELF gives what it holds to every reader under every name: one question, `rd(T, named)`, for all the
> names T is read by, not a question for each of them

<a id="said_table"></a>`said_table`(B) if [`tabled`](#tabled)(B, something) and [`says_key`](#says_key)(B, something).

<a id="bare_table"></a>`bare_table`(B) if [`tabled`](#tabled)(B, something), unless [`says_some`](#says_some)(B).

<a id="says_some"></a>`says_some`(B) if [`says_key`](#says_key)(B, something).

`lands`(V, rd(T, `named`)), in the walk if [`tabled`](#tabled)(B, V) and [`bare_at`](#bare_at)(B, T).

Rd(T, `named`) waits on a key if [`bare_at`](#bare_at)(something, T).

<a id="bare_at"></a>`bare_at`(B, T) either:

1. if all of:
   - [`bare_table`](#bare_table)(B);
   - a node B [meets](#at_obj) a job T;
   - [`base_t`](js-walk-paths.rofl.md#base_t)(T);
2. if all of:
   - [`bare_table`](#bare_table)(B);
   - a node B [meets](#at_obj) ro(T);
   - [`base_t`](js-walk-paths.rofl.md#base_t)(T).

Rd(U, `named`) waits on a key if [`goes_to_rd`](#goes_to_rd)(something, rd(U, `named`)).

`by_name`(T, X) if all of:
  - [`stood`](js-walk-questions.rofl.md#stood)(T, `named`);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X;
  - `string` is type_of(K).

<a id="rd_in"></a>A job N hands on under its key J either:

1. if all of:
   - [`by_name`](#by_name)(T, X);
   - a job X [hands on](js-libraries.rofl.md#jobs) J;
   - N is rd(T, `named`);
2. if [`by_name`](#by_name)(T, back(X)), N is rd(T, `named`), and J is back(X).

<a id="goes_to_rd"></a>`goes_to_rd`(N, E) either:

1. if all of:
   - [`stood`](js-walk-questions.rofl.md#stood)(T, `named`);
   - [`handed_to`](js-walk-questions.rofl.md#handed_to)(T, U);
   - N is rd(T, `named`);
   - E is rd(U, `named`);
2. if all of:
   - [`by_name`](#by_name)(T, E);
   - E [waits on a key](js-libraries.rofl.md#rd_t);
   - N is rd(T, `named`);
3. if all of:
   - [`by_name`](#by_name)(T, X);
   - [`hands_rd`](js-walk-questions.rofl.md#hands_rd)(X, E);
   - N is rd(T, `named`).

> (a table's names are written nowhere: any name the program reads may be one)

`obj_key`(K) if all of:
  - [`at_table`](#at_table)(T);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and some job;
  - `string` is type_of(K).

<a id="at_table"></a>`at_table`(T) if [`said_table`](#said_table)(B) and a node B [meets](#at_obj) a job T.

`at_table`(U) if [`at_table`](#at_table)(T) and a job T [holds the job](js-walk-questions.rofl.md#j_full) U.

<a id="tabled"></a>`tabled`(B, V) if all of:
  - [`written`](js-guards.rofl.md#written)(B, `each`, V) in the walk;
  - [`under_a_name`](#under_a_name)(V);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B);
  - unless [`literal`](#literal)(V, something);
  - unless a node V [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - unless [`copied_row`](#copied_row)(V).

> (`const v = from[k]; to[k] = v`: said once already, as the copy of from)

<a id="copied_row"></a>`copied_row`(V) if [`copies_described`](#copies_described)(M, something, something) and [`assign`](#assign)(M, something, V).

> (`client[kQueue] = q` names its key, a constant of the program: only a key a call or a loop brought is not said)

<a id="under_a_name"></a>`under_a_name`(V) either:

1. if [`name_came`](#name_came)(something, V);
2. if [`key_open_put`](#key_open_put)(something, V).

<a id="name_came"></a>`name_came`(X, V) if all of:
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`key_came`](#key_came)(N);
  - [`assign`](#assign)(Y, L, V);
  - L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(Y);
  - unless L [selects](js-dataflow.rofl.md#selects) some key;
  - unless [`by_member`](#by_member)(Y).

`key_came`(N) either:

1. if [`a_param`](js-walk-objects.rofl.md#a_param)(N);
2. if N [is an element of](js-text.rofl.md#elof) some node;
3. if [`far_el`](js-walk-forms.rofl.md#far_el)(N, something);
4. if [`template`](#template)(N);
5. if [`binary`](#binary)(N, something, something, something);
6. if [`call`](#call)(N).

<a id="says_key"></a>`says_key`(B, K) either:

1. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(B) and [`has`](js-jsx.rofl.md#has)(B, K, something);
2. if [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, B) and [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, K, something).

> ...the table a member of another object, `ctx.made[name] = f`, `api.ends[name] ??= {}`

`puts`(X, `each`, V) if all of:
  - [`name_came`](#name_came)(X, V);
  - [`in_sight_of`](#in_sight_of)(X, V);
  - a node X [reads the key](js-bundles.rofl.md#mem) of some node some key;
  - [`put_in`](#put_in)(X, V);
  - unless [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, something);
  - unless X [is the this of some class](js-walk-objects.rofl.md#of_scope).

> `o[k] ??= {}` is what lay there or what is put there now
> (only where the object that holds the table is written in sight, or the table's entry is made at that very place: a member of what
> anyone hands in, `el.props[key] = v`, is a table of no one object, and every value of the program would meet there)

<a id="in_sight_of"></a>`in_sight_of`(X, V) either:

1. if [`name_came`](#name_came)(X, V) and [`owner_seen`](#owner_seen)(X);
2. if [`name_came`](#name_came)(X, V) and [`or_assign`](#or_assign)(something, something, V).

<a id="owner_seen"></a>`owner_seen`(X) if all of:
  - a node X [reads the key](js-bundles.rofl.md#mem) of a node R some key;
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(R, B);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B).

<a id="put_in"></a>`put_in`(X, V) if all of:
  - [`or_assign`](#or_assign)(Y, L, V);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - L [reads a key of](js-structure.rofl.md#object_of) a node X.

A node X is the value of a node V either:

1. if [`or_assign`](#or_assign)(X, something, V);
2. if [`or_assign`](#or_assign)(X, V, something).

<a id="or_assign"></a>`or_assign`(X, L, V) if [`logical`](#logical)(X, something, something, something) and [`assign`](#assign)(X, L, V).

> `this.use = (h) => { .. return this }` gives back the object it is a member of: its `this` is the one it was put on

<a id="gives_self"></a>`gives_self`(F) if all of:
  - [`put_on_self`](#put_on_self)(F, M);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node T;
  - T [is the this of](js-text.rofl.md#this_of) M.

<a id="put_on_self"></a>`put_on_self`(F, M) if all of:
  - [`assign`](#assign)(something, L, F);
  - F [is a function value](js-surface.rofl.md#fn_value);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [is the this of](js-text.rofl.md#this_of) M.

> A NAME THE CALL SAYS: `set(name, v) { this.settings[name] = v }`, `get(name) { return this.settings[name] }`. What `set('view', View)`
> puts lies under 'view', what `get('view')` gives back is what lies there; a function that only hands its name on says it at its own calls
> (a table held in a field or written in sight; `const t = this.byRoot.get(root); t[name] = v` is any table that was ever kept)

<a id="stores_key"></a>`stores_key`(F, J, I, X) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`param`](#param)(N, F, J);
  - [`param`](#param)(V, F, I);
  - L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - X [reads the key](js-bundles.rofl.md#mem) of some node some key;
  - unless [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk;
  - unless [`walks_down`](#walks_down)(F).

`stores_key`(F, J, I, X) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`param`](#param)(N, F, J);
  - [`param`](#param)(V, F, I);
  - L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - X [holds the node](js-dataflow.rofl.md#node_of) some node;
  - unless [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk;
  - unless [`walks_down`](#walks_down)(F).

`stores_key`(G, N, M, X) if all of:
  - [`stores_key`](#stores_key)(F, J, I, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node B;
  - [`is_param`](js-dataflow.rofl.md#is_param)(B, G, N) in the walk;
  - C [gets](js-jsx.rofl.md#arg) at an index I a node V;
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, G, M) in the walk.

> (put there once for all the calls, `said(X)`, and told apart by their names at the table itself)

A node is asked put(`each`, said(it)) if [`put_said`](#put_said)(it, something, something).

<a id="put_said"></a>`put_said`(X, K, V) if [`key_put`](#key_put)(X, B, V) and a node B [holds the literal](js-dataflow.rofl.md#lit_of) K.

`lands`(V, J), in the walk if all of:
  - [`keeps_said`](#keeps_said)(B, X);
  - [`asked`](js-concurrency.rofl.md#asked)(B, K, J) in the walk;
  - [`put_said`](#put_said)(X, K, V).

> (asked under a name nobody said: whatever was put there)

`lands`(V, rs(C)), in the walk if all of:
  - [`keeps_said`](#keeps_said)(B, X);
  - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, rs(C)) in the walk;
  - [`put_said`](#put_said)(X, something, V).

<a id="keeps_said"></a>`keeps_said`(B, X) if [`written`](js-guards.rofl.md#written)(B, `each`, said(X)) in the walk.

`has_k`(B, K) if [`keeps_said`](#keeps_said)(B, X) and [`put_said`](#put_said)(X, K, something).

<a id="outside_put"></a>`outside_put`(C, K, V) if [`outside_put`](#outside_put)(C, `each`, said(X)) and [`put_said`](#put_said)(X, K, V).

A node is asked put(`each`, V) if [`key_open_put`](#key_open_put)(it, V).

<a id="names_it"></a>`names_it`(B) if a node B [holds the literal](js-dataflow.rofl.md#lit_of) K and K differs from `undefined`.

<a id="key_open_put"></a>`key_open_put`(X, V) either:

1. if all of:
   - [`owner_seen`](#owner_seen)(X);
   - [`key_put`](#key_put)(X, B, V);
   - unless [`names_it`](#names_it)(B);
   - unless [`a_param`](js-walk-objects.rofl.md#a_param)(B);
2. if all of:
   - [`owner_seen`](#owner_seen)(X);
   - [`key_put`](#key_put)(X, B, V);
   - [`a_param`](js-walk-objects.rofl.md#a_param)(B);
   - unless [`a_param`](js-walk-objects.rofl.md#a_param)(V).

<a id="key_put"></a>`key_put`(X, B, V) if all of:
  - [`stores_key`](#stores_key)(F, J, I, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node B;
  - C [gets](js-jsx.rofl.md#arg) at an index I a node V.

<a id="reads_key"></a>`reads_key`(F, J, X) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`under_param`](#under_param)(E, F, J);
  - E [is an element of](js-text.rofl.md#elof) a node X;
  - unless [`walks_down`](#walks_down)(F).

> (no table: `read(at, path) { return more ? read(at[first], rest) : at[path] }` goes down into any object whatever)

<a id="walks_down"></a>`walks_down`(F) if [`goes_deep`](#goes_deep)(N) and F [is nearest to](#nearest_v) a node N.

`reads_key`(G, N, X) if all of:
  - [`reads_key`](#reads_key)(F, J, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - ret(G) [is filled from](js-walk-language.rofl.md#src) a node C;
  - C [gets](js-jsx.rofl.md#arg) at an index J a node B;
  - [`is_param`](js-dataflow.rofl.md#is_param)(B, G, N) in the walk.

<a id="under_param"></a>`under_param`(E, F, J) if a node E [has the computed key](js-dataflow.rofl.md#computed_key) N and [`param`](#param)(N, F, J).

<a id="by_key"></a>`by_key`(E) if [`under_param`](#under_param)(E, F, something) and [`gives_written`](#gives_written)(F, E).

> (asked once for all the calls, `by(X)`, and told apart by their names only at the table itself, for the names it has)

A node

- is asked at(`each`, by(it)) if [`reads_by`](#reads_by)(C, something, it) and an invocation C [is asked of its result](js-jsx.rofl.md#result) some job.
- is asked at(`each`, by(X)) if it [meets](#at_obj) a job T, [`by_in`](#by_in)(T, X), and [`thing`](#thing)(it).
- is asked at(`each`, by(X)) if all of:
  - it [ends at](js-walk-questions.rofl.md#ends_at) a job R;
  - [`rd_at`](js-walk-questions.rofl.md#rd_at)(R, `each`, by(X));
  - [`thing`](#thing)(it).

<a id="by_in"></a>`by_in`(T, X) either:

1. if a job T [asks the key](js-walk-questions.rofl.md#j_at) `each` and by(X);
2. if a job T [holds the job](js-walk-questions.rofl.md#j_full) U and [`by_in`](#by_in)(U, X).

<a id="holds"></a>`holds`(B, N) either:

1. if all of:
   - [`open_h`](js-walk-questions.rofl.md#open_h)(B, T);
   - a job T [asks the key](js-walk-questions.rofl.md#j_at) `each` and by(X);
   - N is at(`each`, by(X));
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, by(X)) in the walk;
   - [`reads_name`](#reads_name)(X, K, C);
   - [`has_k`](#has_k)(B, K);
   - N is at(K, rs(C));
3. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, by(X)) in the walk;
   - [`reads_any`](#reads_any)(X, C);
   - N is at(`each`, rs(C)).

<a id="reads_name"></a>`reads_name`(X, K, C) if all of:
  - [`reads_by`](#reads_by)(C, B, X);
  - a node B [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) some job.

<a id="reads_any"></a>`reads_any`(X, C) either:

1. if all of:
   - [`reads_by`](#reads_by)(C, B, X);
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) some job;
   - unless [`names_it`](#names_it)(B);
   - unless [`a_param`](js-walk-objects.rofl.md#a_param)(B);
2. if all of:
   - [`reads_by`](#reads_by)(C, B, X);
   - [`a_param`](js-walk-objects.rofl.md#a_param)(B);
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) some job;
   - unless some function [gives back](js-text.rofl.md#ret) C.

<a id="reads_by"></a>`reads_by`(C, B, X) if all of:
  - [`reads_key`](#reads_key)(F, J, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node B.

Rs(an invocation C) hands on a job T if [`reads_by`](#reads_by)(C, something, something) and C [is asked of its result](js-jsx.rofl.md#result) T.

A key K is asked for if [`put_said`](#put_said)(something, K, something).

> A FUNCTION RUN UNDER A NAME THAT IS NOT SAID, FROM A TABLE WITH NAMES OF ITS OWN: `const methods = { info: (h) => .. }`, far from
> there `methods[key](h)`: any of them

A node is asked run(C) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, to(N)) in the walk;
  - [`by_a_name`](#by_a_name)(N);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B);
  - to(N) [hands on](js-libraries.rofl.md#jobs) run(C);
  - [`has`](js-jsx.rofl.md#has)(B, something, it);
  - it [is a function](js-text.rofl.md#is_fn);
  - unless [`key_said`](#key_said)(N).

> (`for (const alias of Object.keys(aliases)) root[alias] = root[aliases[alias]]`: the names are in the text, only those)

A node is asked run(C) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, to(N)) in the walk;
  - [`key_says`](#key_says)(N, K);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B);
  - to(N) [hands on](js-libraries.rofl.md#jobs) run(C);
  - [`has`](js-jsx.rofl.md#has)(B, K, it);
  - it [is a function](js-text.rofl.md#is_fn).

<a id="key_says"></a>`key_says`(N, K) if a node N [has the computed key](js-dataflow.rofl.md#computed_key) P and [`key_text_of`](js-prototypes.rofl.md#key_text_of)(P, K).

<a id="key_said"></a>`key_said`(N) if [`key_says`](#key_says)(N, something).

> ...or a list from a table of lists: `on[ev].forEach(h => h())`

`lands`(X, to(N)), in the walk if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, to(N)) in the walk;
  - [`row_of`](js-walk-lists.rofl.md#row_of)(B, X);
  - [`used_here`](js-walk-language.rofl.md#used_here)(N);
  - [`by_a_name`](#by_a_name)(N);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B).

> ...or an object from a table of objects: `types[name].parse(v)`

`lands`(V, to(N)), in the walk if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, to(N)) in the walk;
  - [`at_hand`](#at_hand)(N);
  - [`by_a_name`](#by_a_name)(N);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B);
  - [`has`](js-jsx.rofl.md#has)(B, something, V);
  - unless V [is a function](js-text.rofl.md#is_fn).

<a id="by_a_name"></a>`by_a_name`(N) if all of:
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) P;
  - unless [`says_symbol`](js-text.rofl.md#says_symbol)(P);
  - unless P [holds the literal](js-dataflow.rofl.md#lit_of) some literal;
  - unless [`counts`](js-dataflow.rofl.md#counts)(P);
  - unless [`reckoned`](#reckoned)(P);
  - unless [`goes_deep`](#goes_deep)(N).

> (`xs[xs.length - 1]`, `xs[i + 1]` are places, no names)

<a id="reckoned"></a>`reckoned`(P) either:

1. if all of:
   - some node [has the computed key](js-dataflow.rofl.md#computed_key) P;
   - [`binary`](#binary)(P, Op, something, something);
   - [`number_op`](#number_op)(Op);
2. if all of:
   - some node [has the computed key](js-dataflow.rofl.md#computed_key) P;
   - [`binary`](#binary)(P, "+", something, X);
   - [`literal`](#literal)(X, I);
   - `int` is type_of(I);
3. if some node [has the computed key](js-dataflow.rofl.md#computed_key) P and P [is a callback site](js-callgraph.rofl.md#callback_site) of "Math" at some key.

`number_op` includes "-", "*", "/", "%".

Declared as facts:

- <a id="number_op"></a>`number_op` — rows in this file

> (no table: `equals(a[k], b[k])` inside equals, `at = at[part]` in a loop, which go into any object whatever)

<a id="goes_deep"></a>`goes_deep`(N) either:

1. if all of:
   - [`itself_on`](#itself_on)(F, E);
   - [`of_member`](#of_member)(E, N);
   - F [is nearest to](#nearest_v) a node N;
2. if all of:
   - [`part_read`](#part_read)(N, X);
   - [`holds_read`](#holds_read)(V, N);
   - [`assign`](#assign)(something, L, V);
   - a node L [sees](js-dataflow.rofl.md#sees_binder) D;
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="part_read"></a>`part_read`(N, X) if a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node and N [reads a key of](js-structure.rofl.md#object_of) a node X.

`part_read`(N, Y) if [`part_read`](#part_read)(N, X) and [`passes`](js-fields.rofl.md#passes)(X, Y) in the value.

<a id="holds_read"></a>`holds_read`(N, E) either:

1. if a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node and E is N;
2. if [`passes`](js-fields.rofl.md#passes)(N, X) in the value and [`holds_read`](#holds_read)(X, E).

<a id="itself_on"></a>`itself_on`(F, E) if a call C [resolves to](js-callgraph.rofl.md#resolves) F and C [passes](js-dataflow.rofl.md#arg_at) a node E at some index.

<a id="of_member"></a>`of_member`(N, X) either:

1. if a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node and X is N;
2. if a node N [is the value of](js-bundles.rofl.md#takes) X and X [has the computed key](js-dataflow.rofl.md#computed_key) some node.

<a id="at_hand"></a>`at_hand`(N) either:

1. if [`by_a_name`](#by_a_name)(N) and some node [reads the key](js-bundles.rofl.md#mem) of a node N some key;
2. if [`by_a_name`](#by_a_name)(N) and some function [gives back](js-text.rofl.md#ret) a node N;
3. if [`by_a_name`](#by_a_name)(N) and [`back_to`](js-walk-sources.rofl.md#back_to)(something, N).

> ...and the same of an object made by `new`: `const r = new Renderer()`, `const was = r[name]`, `r[name] = (...a) => was.apply(r, a)`
> (the object made in sight of the read: what a program merges by its keys, `into[k] = merge(into[k], from[k])`, holds things of any class)

A node M is asked a job X either:

1. if all of:
   - [`made_near`](#made_near)(N, CD);
   - to(N) [hands on](js-libraries.rofl.md#jobs) run(C);
   - [`look`](js-walk-objects.rofl.md#look)(CD, something, M);
   - M [is a function](js-text.rofl.md#is_fn);
   - X is run(C);
2. if all of:
   - [`read_off`](#read_off)(N, E);
   - to(N) [hands on](js-libraries.rofl.md#jobs) run(C);
   - [`swapped`](#swapped)(E, M);
   - X is run(C).

<a id="made_near"></a>`made_near`(N, CD) if [`read_off`](#read_off)(N, E) and a node E [makes an object of](js-jsx.rofl.md#new) a class CD.

<a id="read_off"></a>`read_off`(N, O) either:

1. if all of:
   - a node N [has the computed key](js-dataflow.rofl.md#computed_key) P;
   - [`in_turn`](#in_turn)(P);
   - N [reads a key of](js-structure.rofl.md#object_of) a node O;
2. if [`read_off`](#read_off)(N, X) and a node X [is the value of](js-bundles.rofl.md#takes) a node O.

`lands`(V, J), in the walk if all of:
  - [`swapped`](#swapped)(E, V);
  - [`need`](#need)(o(something, something, E), K, J);
  - `string` is type_of(K).

<a id="swapped"></a>`swapped`(E, V) if a node E [is asked](js-bundles.rofl.md#does) swap(V) and [`new_at`](js-jsx.rofl.md#new_at)(E).

A node is asked swap(V) if [`set_in_turn`](#set_in_turn)(it, V).

<a id="set_in_turn"></a>`set_in_turn`(X, V) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`in_turn`](#in_turn)(N);
  - L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - V [is a function value](js-surface.rofl.md#fn_value).

> a name the loop walks: `for (const k in o)`, and its second name, `const p = k`

<a id="in_turn"></a>`in_turn`(N) either:

1. if [`walked_name`](#walked_name)(D) and a node D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node N;
2. if [`second_name`](#second_name)(N, M) and [`in_turn`](#in_turn)(M).

<a id="second_name"></a>`second_name`(N, M) either:

1. if some node [has the computed key](js-dataflow.rofl.md#computed_key) N and N [is the value of](js-bundles.rofl.md#takes) a node M;
2. if [`second_name`](#second_name)(something, N) and a node N [is the value of](js-bundles.rofl.md#takes) a node M.

<a id="walked_name"></a>`walked_name`(D) either:

1. if all of:
   - [`enumerates`](#enumerates)(something, T, something);
   - [`edge`](#edge)(T, D);
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) some node;
2. if all of:
   - [`iterates`](#iterates)(S, T, something);
   - [`edge`](#edge)(T, D);
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) some node.

> AN OBJECT THAT KEEPS LISTENERS (`EventEmitter` of node, and what extends it). `s.on('open', h)` keeps h in s under the event's name,
> `s.emit('open', a)` on that same object runs it with a: the call `em(C)`, whose arguments are those of C past the name.
> `const tell = s.emit.bind(s, 'open')`: each call of `tell` is such an emit

`listening_verb` includes "on", "once", "addListener", "prependListener", "prependOnceListener".

<a id="on_at"></a>`on_at`(C, X, Y, H) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key W;
  - [`listening_verb`](#listening_verb)(W);
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
  - unless C [resolves to](js-callgraph.rofl.md#resolves) some function.

A node is the value of a node X if [`on_at`](#on_at)(it, X, something, something).

<a id="hears"></a>`hears`(C, X, E, H) if [`on_at`](#on_at)(C, X, Y, H) and a node Y [holds the literal](js-dataflow.rofl.md#lit_of) E.

`puts`(X, ev(E), H) if [`hears`](#hears)(something, X, E, H).

Declared as facts:

- <a id="listening_verb"></a>`listening_verb` — rows in this file

> (a name that is no text there: `says_event`, below)

<a id="hears_far"></a>`hears_far`(C, X, E, H) if all of:
  - [`on_call`](#on_call)(C, X, Y, H);
  - [`says_event`](#says_event)(Y, E);
  - unless [`hears`](#hears)(C, X, E, H).

A node is asked put(ev(E), H) if [`hears_far`](#hears_far)(something, it, E, H).

Ev(E) is asked for if [`hears_far`](#hears_far)(something, something, E, something).

`put_at`(F, X) either:

1. if all of:
   - [`hears_far`](#hears_far)(something, X, something, H);
   - a node H [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`given_this`](#given_this)(F);
2. if all of:
   - [`hears`](#hears)(something, X, something, H);
   - a node H [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`given_this`](#given_this)(F).

`tells`(C, X, E), in the walk if [`emit_call`](#emit_call)(C, X, Y) and [`says_event`](#says_event)(Y, E).

`tells`(bd(C, B), X, E), in the walk if [`bound_emit`](#bound_emit)(B, X, E) and [`bound_call`](#bound_call)(C, B).

<a id="bound_emit"></a>`bound_emit`(B, X, E) if all of:
  - [`says_args`](#says_args)(B, F, something);
  - a node F [reads the key](js-bundles.rofl.md#mem) of some node "emit";
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - B [passes](js-dataflow.rofl.md#arg_at) a node Y at 1;
  - Y [holds the literal](js-dataflow.rofl.md#lit_of) E.

A node is asked at(ev(E), tl(C)) if all of:
  - [`tells`](js-guards.rofl.md#tells)(C, it, E) in the walk;
  - ev(E) [is asked for](js-jsx.rofl.md#known);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope).

`need`(any(CD), ev(E), tl(C)) if all of:
  - [`tells`](js-guards.rofl.md#tells)(C, X, E) in the walk;
  - a node X [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - ev(E) [is asked for](js-jsx.rofl.md#known).

Tl(C) hands on run(em(C)) if [`tells`](js-guards.rofl.md#tells)(C, something, something) in the walk.

`lent`(N, J, X) either:

1. if all of:
   - [`tells`](js-guards.rofl.md#tells)(C, something, something) in the walk;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - I > 0;
   - J is I - 1;
   - N is em(C);
2. if all of:
   - [`tells`](js-guards.rofl.md#tells)(bd(C, B), something, something) in the walk;
   - [`lent`](#lent)(bd(C, B), I, X);
   - I > 0;
   - J is I - 1;
   - N is em(bd(C, B)).

<a id="told_at"></a>`told_at`(N, C) either:

1. if all of:
   - [`tells`](js-guards.rofl.md#tells)(C, something, something) in the walk;
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node some key;
   - N is em(C);
2. if [`tells`](js-guards.rofl.md#tells)(bd(C, B), something, something) in the walk and N is em(bd(C, B));
3. if [`told_at`](#told_at)(X, C), [`bound_call`](#bound_call)(X, B), and N is bd(X, B).

`could_enter`(C, F) if [`told_at`](#told_at)(X, C) and [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk.

> a listener with its first arguments said, `s.on('drain', this.drained.bind(this, s))`

`bound_call`(N, B) either:

1. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(em(C)));
   - N is em(C);
2. if all of:
   - B [is asked](js-bundles.rofl.md#does) run(em(C));
   - [`says_args`](#says_args)(B, something, something);
   - N is em(C);
3. if all of:
   - B [is asked within](js-walk-sources.rofl.md#inner) some frame and run(em(C));
   - [`says_args`](#says_args)(B, something, something);
   - N is em(C).

`lent`(bd(X, B), J, Y) if all of:
  - [`bound_call`](#bound_call)(X, B);
  - [`told_at`](#told_at)(X, something);
  - [`lent`](#lent)(X, I, Y);
  - [`says_args`](#says_args)(B, something, S);
  - J is S + I.

> the event's name is a text, or what the walk finds: a name off a list, a constant out of a table

<a id="says_event"></a>`says_event`(X, E) either:

1. if [`event_name`](#event_name)(X) and a node X [holds the literal](js-dataflow.rofl.md#lit_of) E;
2. if [`event_open`](#event_open)(X) and a node X [is found to be](js-walk-values.rofl.md#lit_at) E.

In the flow:

`value_asked`(X) if [`event_open`](#event_open)(X).

In the walk:

<a id="event_open"></a>`event_open`(X) if [`event_name`](#event_name)(X), unless a node X [holds the literal](js-dataflow.rofl.md#lit_of) some literal or some function [uses](js-dataflow.rofl.md#param_use) some name at X.

<a id="event_name"></a>`event_name`(X) either:

1. if [`on_call`](#on_call)(something, something, X, something);
2. if [`emit_call`](#emit_call)(something, something, X).

> ...or a helper was handed it: `function listen(o, name, f) { o.on(name, f) }`, `emit(name, a) { super.emit(name, a) }`. Then the name,
> the object and the listener are those of one call D of the helper F, and no name of one call meets the object of another

<a id="on_call"></a>`on_call`(C, X, Z, H) if [`on_at`](#on_at)(C, X, Z, H).

`on_call`(D, Y, B, V) if all of:
  - [`on_call`](#on_call)(something, X, Z, H);
  - [`helped`](#helped)(Z, F, D, B);
  - [`given_at`](#given_at)(X, F, D, Y);
  - [`given_at`](#given_at)(H, F, D, V);
  - unless [`by_event`](#by_event)(H, something, something).

> (`if (type === 'open') h = function () {..} else if (type === 'close') h = ..; this.on(type, h)`: each under its own name)

`on_call`(D, Y, B, V) if all of:
  - [`on_call`](#on_call)(something, X, Z, H);
  - [`by_event`](#by_event)(H, E, V);
  - [`helped`](#helped)(Z, F, D, B);
  - a node B [holds the literal](js-dataflow.rofl.md#lit_of) E;
  - [`given_at`](#given_at)(X, F, D, Y).

<a id="by_event"></a>`by_event`(H, E, V) if all of:
  - [`on_at`](#on_at)(something, something, X, H);
  - a node H [is the value of](js-bundles.rofl.md#takes) a node V;
  - [`inside`](#inside)(S, V);
  - [`executes_if`](#executes_if)(S, G, `truthy`);
  - [`binary`](#binary)(G, "===", P, L);
  - F [uses](js-dataflow.rofl.md#param_use) N at a node X;
  - F [uses](js-dataflow.rofl.md#param_use) N at a node P;
  - [`literal`](#literal)(L, E).

<a id="emit_call"></a>`emit_call`(C, X, Z) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "emit" and C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0.

`emit_call`(C, Y, B) if all of:
  - [`emit_call`](#emit_call)(C, X, Z);
  - [`helped`](#helped)(Z, F, D, B);
  - [`given_at`](#given_at)(X, F, D, Y).

<a id="helped"></a>`helped`(X, F, D, B) if all of:
  - [`handed_name`](#handed_name)(X, F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(D, F) in the walk;
  - an invocation D [gets](js-jsx.rofl.md#arg) at an index I a node B.

<a id="handed_name"></a>`handed_name`(X, F, I) if [`event_name`](#event_name)(X) and [`param`](#param)(X, F, I).

<a id="helper_uses"></a>`helper_uses`(X, F) either:

1. if [`on_call`](#on_call)(something, X, Y, something) and [`handed_name`](#handed_name)(Y, F, something);
2. if [`on_call`](#on_call)(something, something, Y, X) and [`handed_name`](#handed_name)(Y, F, something);
3. if [`emit_call`](#emit_call)(something, X, Y) and [`handed_name`](#handed_name)(Y, F, something);
4. if [`helper_part`](#helper_part)(something, X, something, F).

<a id="given_at"></a>`given_at`(X, F, D, Y) either:

1. if all of:
   - [`helper_uses`](#helper_uses)(X, F);
   - [`param`](#param)(X, F, J);
   - an index J >= 0;
   - [`helped`](#helped)(something, F, D, something);
   - an invocation D [gets](js-jsx.rofl.md#arg) at J a node Y;
2. if all of:
   - [`helper_uses`](#helper_uses)(X, F);
   - [`this_or_super`](#this_or_super)(F, X);
   - [`helped`](#helped)(something, F, D, something);
   - an invocation D [calls a member](js-callgraph.rofl.md#member_call) of a node Y some key;
3. if all of:
   - [`helper_uses`](#helper_uses)(X, F);
   - [`helped`](#helped)(something, F, D, something);
   - Y is X;
   - unless [`own_to`](#own_to)(X, F).

<a id="own_to"></a>`own_to`(X, F) either:

1. if [`own_name_of`](#own_name_of)(X, F);
2. if all of:
   - X [selects](js-dataflow.rofl.md#selects) some key;
   - X [reads a key of](js-structure.rofl.md#object_of) a node R;
   - [`own_name_of`](#own_name_of)(R, F).

<a id="own_name_of"></a>`own_name_of`(R, F) either:

1. if F [uses](js-dataflow.rofl.md#param_use) some name at a node R;
2. if [`this_or_super`](#this_or_super)(F, R).

<a id="this_or_super"></a>`this_or_super`(F, X) either:

1. if a node F [hosts](js-dataflow.rofl.md#this_host) X;
2. if [`super_stands`](js-walk-objects.rofl.md#super_stands)(F, something, X, something).

> `knex.client.on(name, f)`: a member of what the helper was handed, `hp(D, X)` at the call D

<a id="helper_part"></a>`helper_part`(X, R, K, F) if all of:
  - [`helper_uses`](#helper_uses)(X, F);
  - a node X [selects](js-dataflow.rofl.md#selects) K;
  - X [reads a key of](js-structure.rofl.md#object_of) a node R;
  - [`own_name_of`](#own_name_of)(R, F).

<a id="helps_at"></a>`helps_at`(X, F, D) if [`helper_part`](#helper_part)(X, something, something, F) and [`helped`](#helped)(something, F, D, something).

A node is asked at(K, hp(D, X)) if all of:
  - [`helper_part`](#helper_part)(X, R, K, F);
  - [`given_at`](#given_at)(R, F, D, it);
  - unless it [is the this of some class](js-walk-objects.rofl.md#of_scope).

`need`(any(CD), K, hp(D, X)) if all of:
  - [`helper_part`](#helper_part)(X, R, K, F);
  - [`given_at`](#given_at)(R, F, D, Y);
  - a node Y [is the this of the class](js-prototypes.rofl.md#in_class) CD.

A job N hands on a job Y either:

1. if all of:
   - [`on_call`](#on_call)(something, X, Z, H);
   - [`helped`](#helped)(Z, F, D, B);
   - [`helps_at`](#helps_at)(X, F, D);
   - [`says_event`](#says_event)(B, E);
   - [`given_at`](#given_at)(H, F, D, V);
   - N is hp(D, X);
   - Y is put(ev(E), V);
2. if all of:
   - [`emit_call`](#emit_call)(C, X, Z);
   - [`helped`](#helped)(Z, F, D, B);
   - [`helps_at`](#helps_at)(X, F, D);
   - [`says_event`](#says_event)(B, E);
   - N is hp(D, X);
   - Y is at(ev(E), tl(C)).

`event_name`(B) if [`helped`](#helped)(something, something, something, B).

> A QUEUE OF A PACKAGE RUNS ITS WORKER ON WHAT IS PUSHED: `const q = fastq(o, work, 1)`, `q.push(job, cb)` runs `work.call(o, job, ..)`.
> The run is `qu(C)`, C the call that made this queue: its worker gets what is pushed into it and into no other

`queue_package` includes "fastq".

<a id="queue_of"></a>`queue_of`(C, W, I) if all of:
  - an invocation C [is an external call of](js-dataflow.rofl.md#ext_call) a module P;
  - [`queue_package`](#queue_package)(P);
  - C [has the number of arguments](js-surface.rofl.md#arg_count) N;
  - an index I is N - 2;
  - C [passes](js-dataflow.rofl.md#arg_at) a node W at I.

A node is asked run(qu(C)) if [`queue_of`](#queue_of)(C, it, something).

`born`(C) if [`queue_of`](#queue_of)(C, something, something).

A node is asked a job J if [`queue_of`](#queue_of)(it, something, something) and it [is asked of its result](js-jsx.rofl.md#result) J.

`lent`(N, E, O) either:

1. if all of:
   - [`queue_of`](#queue_of)(C, something, 1);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - N is qu(C);
   - E is -1;
2. if all of:
   - [`queue_of`](#queue_of)(C, something, something);
   - a node C [is asked](js-bundles.rofl.md#does) put(`queued`, O);
   - N is qu(C);
   - E is 0.

`puts`(X, `queued`, V) if all of:
  - [`queue_of`](#queue_of)(something, something, something);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key W;
  - [`enqueues`](#enqueues)(W);
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

`enqueues` includes "push", "unshift".

Declared as facts:

- <a id="queue_package"></a>`queue_package` — rows in this file
- <a id="enqueues"></a>`enqueues` — rows in this file

