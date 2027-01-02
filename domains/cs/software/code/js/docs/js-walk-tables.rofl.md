---
world: js-walk-tables
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-tables

> js-walk-tables.rofl — FUNCTIONS KEPT IN A TABLE OR A LIST THAT SOMEBODY ELSE MADE, for the walk of values (js-walk.rofl)
> (world js_by_name, examples/checks/by-name/src/tables.js).

> A TABLE WALKED BY ITS OWN NAMES: `Object.keys(tasks).forEach(k => tasks[k](cb))`, `for (k in map) map[k]`, `Object.entries(o).forEach(([k, f]) => f())`.
> Every name of the table is said there, so all it holds is asked for, under the one key `own`, and a table answers it with all
> it was written with. (Asked under a name not said, `each`, a table handed in answers nothing: one `o[k]` would open all options there are)

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [ctor_method](js-callgraph.rofl.md#ctor_method), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked), [gives_list](js-concurrency.rofl.md#gives_list)
- from js-dataflow, in the code: [bare_binder](js-dataflow.rofl.md#bare_binder), [binder_at_top](js-dataflow.rofl.md#binder_at_top), [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [class_slot](js-dataflow.rofl.md#class_slot), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [entry_wrapped](js-dataflow.rofl.md#entry_wrapped), [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in), [neg_key](js-dataflow.rofl.md#neg_key), [param_rest](js-dataflow.rofl.md#param_rest), [plain_call](js-dataflow.rofl.md#plain_call), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_node](js-dataflow.rofl.md#arg_node), [array_elem](js-dataflow.rofl.md#array_elem), [elem_at](js-dataflow.rofl.md#elem_at), [lit_of](js-dataflow.rofl.md#lit_of), [member_key](js-dataflow.rofl.md#member_key), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [super_of](js-dataflow.rofl.md#super_of)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [defaulted](js-guards.rofl.md#defaulted), [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [own_runtime](js-jsx.rofl.md#own_runtime), [spread](js-jsx.rofl.md#spread)
- from js-modules, in the code: [depends](js-modules.rofl.md#depends)
- from js-named-calls: [by_table](js-named-calls.rofl.md#by_table), [class_else](js-named-calls.rofl.md#class_else), [could_enter](js-named-calls.rofl.md#could_enter), [gives_fn](js-named-calls.rofl.md#gives_fn), [goes_deep](js-named-calls.rofl.md#goes_deep), [invokes](js-named-calls.rofl.md#invokes), [or_assign](js-named-calls.rofl.md#or_assign), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in)
- from js-prototypes: [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [inherits_call](js-prototypes.rofl.md#inherits_call), [proto](js-prototypes.rofl.md#proto)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text, in the main: [adds](js-text.rofl.md#adds), [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [elof](js-text.rofl.md#elof), [is_fn](js-text.rofl.md#is_fn), [loop_decl](js-text.rofl.md#loop_decl), [modm](js-text.rofl.md#modm), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [sets_this](js-text.rofl.md#sets_this), [this_of](js-text.rofl.md#this_of)
- from js-walk: [holds_at](js-walk.rofl.md#holds_at), [tested_at](js-walk.rofl.md#tested_at)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said), [names_all](js-walk-derived.rofl.md#names_all)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-language: [makes_list](js-walk-language.rofl.md#makes_list), [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [given_el](js-walk-lists.rofl.md#given_el), [list_op](js-walk-lists.rofl.md#list_op), [list_use](js-walk-lists.rofl.md#list_use), [made_whole](js-walk-lists.rofl.md#made_whole), [named_taker](js-walk-lists.rofl.md#named_taker), [of_rows](js-walk-lists.rofl.md#of_rows)
- from js-walk-literals: [length_test](js-walk-literals.rofl.md#length_test)
- from js-walk-objects: [meets](js-walk-objects.rofl.md#meets), [own_mem](js-walk-objects.rofl.md#own_mem)
- from js-walk-own-names: [in_names](js-walk-own-names.rofl.md#in_names)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [jobs_in](js-walk-questions.rofl.md#jobs_in)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="lib_instance_member"></a>`lib_instance_member`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="extends"></a>`extends`
  - <a id="key"></a>`key`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="member"></a>`member`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="value"></a>`value`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- An invocation gets at an index I among(Y) if [`strewn`](#strewn)(it, I, Y).
- A class keeps el(rw(K, W)) and V if [`first_row`](#first_row)(it, K, W, V).

<a id="own_walk"></a>`own_walk`(U, X) either:

1. if all of:
   - a node U [is an element of](js-text.rofl.md#elof) a node X;
   - U [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - [`named_from`](#named_from)(N, Y);
   - [`one_table`](#one_table)(X, Y);
2. if [`of_values`](#of_values)(C, X) and [`far_el`](js-walk-forms.rofl.md#far_el)(U, C);
3. if all of:
   - [`of_entries`](#of_entries)(C, X);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, C);
   - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node U;
4. if all of:
   - [`of_entries`](#of_entries)(C, X);
   - [`given_el`](js-walk-lists.rofl.md#given_el)(M, something, P);
   - an invocation M [calls a member](js-callgraph.rofl.md#member_call) of a node C some key;
   - [`pattern_elem`](#pattern_elem)(P, 1, U).

<a id="of_values"></a>`of_values`(C, X) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "values" and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

<a id="of_entries"></a>`of_entries`(C, X) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "entries" and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

> N is a name of what X holds, one after another

<a id="named_from"></a>`named_from`(N, X) either:

1. if [`in_names`](js-walk-own-names.rofl.md#in_names)(D, X) and a node D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node N;
2. if all of:
   - [`names_all`](js-walk-derived.rofl.md#names_all)(C, X);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, C);
   - a node D [declares without a value](js-dataflow.rofl.md#bare_binder) some name in some file;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node N;
3. if all of:
   - [`names_all`](js-walk-derived.rofl.md#names_all)(C, X);
   - an invocation M [calls a member](js-callgraph.rofl.md#member_call) of a node C some key;
   - [`given_el`](js-walk-lists.rofl.md#given_el)(M, something, N).

`names_all`(C, X) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "keys" and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

<a id="one_table"></a>`one_table`(X, Y) either:

1. if all of:
   - [`named_from`](#named_from)(something, Y);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node Y;
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node X;
2. if all of:
   - [`named_from`](#named_from)(something, Y);
   - a node Y [sees](js-dataflow.rofl.md#sees_binder) D;
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D.

> ...a function made for a name of the table lies under any name the other table does not say: `out[name] = operator(op)`

`under_a_name`(V) if [`entry_wrapped`](js-dataflow.rofl.md#entry_wrapped)(L) and [`assign`](#assign)(something, L, V).

> (asked only where what lies there is run, as the text shows it: by its name, an element or a member of it, or what a function is handed.
> Every loop over what may be any props, `for (k in props) el[k] = props[k]`, would ask every object there is, and vue did not end)

<a id="led"></a>`led`(U) either:

1. if [`callee`](js-jsx.rofl.md#callee)(something, U) in the value;
2. if a node V [is the value of](js-bundles.rofl.md#takes) U and [`led`](#led)(V);
3. if all of:
   - a node V [reads a key of](js-structure.rofl.md#object_of) U;
   - [`led`](#led)(V);
   - unless [`of_things`](#of_things)(V);
4. if all of:
   - [`given_el`](js-walk-lists.rofl.md#given_el)(M, something, P);
   - an invocation M [calls a member](js-callgraph.rofl.md#member_call) of U some key;
   - [`led`](#led)(P).

> (`v.trim()`, `v.forEach(x => ..)` run nothing v holds but where x is run)

<a id="of_things"></a>`of_things`(V) either:

1. if [`member`](#member)(V, something, "forEach");
2. if all of:
   - [`member`](#member)(V, something, K);
   - [`lib_instance_member`](#lib_instance_member)("String", K);
   - unless [`lib_instance_member`](#lib_instance_member)("Array", K).

`led`(X) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`param`](js-named-calls.rofl.md#param)(U, F, I);
  - [`led`](#led)(U).

`led`(X) if all of:
  - [`led`](#led)(C);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`param`](js-named-calls.rofl.md#param)(U, F, I);
  - [`told_back`](#told_back)(F, U).

`led`(E) if a node X [has the element](js-dataflow.rofl.md#array_elem) at some index a node E and [`led`](#led)(X).

<a id="told_back"></a>`told_back`(F, U) either:

1. if F [returns](js-dataflow.rofl.md#returns) a node U;
2. if all of:
   - [`param`](js-named-calls.rofl.md#param)(U, F, something);
   - [`inside`](#inside)(R, U);
   - F [returns](js-dataflow.rofl.md#returns) a node R.

> (`to[k] = from[k]`: a copy, said as one already)

<a id="goes_under"></a>`goes_under`(U) either:

1. if [`assign`](#assign)(something, L, U) and a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
2. if all of:
   - [`goes_under`](#goes_under)(V);
   - a node V [is the value of](js-bundles.rofl.md#takes) U;
   - U [has the computed key](js-dataflow.rofl.md#computed_key) some node.

> (`to[k] = wrap(k, from[k])`: name by name too, and whose slot it is would be lost: every table of slots vue is given)

`goes_under`(U) if all of:
  - [`goes_under`](#goes_under)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`came_by_key`](#came_by_key)(X, U).

<a id="came_by_key"></a>`came_by_key`(U, N) either:

1. if a node U [has the computed key](js-dataflow.rofl.md#computed_key) some node and N is U;
2. if a node U [is the value of](js-bundles.rofl.md#takes) N and N [has the computed key](js-dataflow.rofl.md#computed_key) some node.

> (`to[k] = merge(to[k], from[k])` puts together two tables, and either may be any there is)

`goes_under`(U) if [`two_under`](#two_under)(something, U).

<a id="two_under"></a>`two_under`(C, U) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node U at an index I;
  - U [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - N [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index J;
  - I differs from J;
  - V [has the computed key](js-dataflow.rofl.md#computed_key) M;
  - M [reads](js-dataflow.rofl.md#ident_in) Name in File.

<a id="own_led"></a>`own_led`(U, X) if all of:
  - [`own_walk`](#own_walk)(U, X);
  - [`led`](#led)(U);
  - unless [`goes_deep`](js-named-calls.rofl.md#goes_deep)(U);
  - unless [`goes_under`](#goes_under)(U).

> (one run on the spot too is asked, wherever else it goes: `newTasks[k] = deps.concat(task)` and `wrap(task)(..args)`)

`own_led`(U, X) if all of:
  - [`own_walk`](#own_walk)(U, X);
  - [`run_here`](#run_here)(U);
  - unless [`goes_deep`](js-named-calls.rofl.md#goes_deep)(U).

<a id="run_here"></a>`run_here`(U) if [`callee`](js-jsx.rofl.md#callee)(something, U) in the value.

`run_here`(U) if a node V [is the value of](js-bundles.rofl.md#takes) a node U and [`run_here`](#run_here)(V).

`run_here`(X) if all of:
  - [`run_here`](#run_here)(C);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`param`](js-named-calls.rofl.md#param)(U, F, I);
  - [`told_back`](#told_back)(F, U).

`asker`(U) if [`own_led`](#own_led)(U, something).

A node is asked at(`own`, to(a node U)) if [`own_led`](#own_led)(U, it) and U [is asked something](js-walk-effects.rofl.md#busy).

`own` is asked for if [`own_walk`](#own_walk)(something, something).

`obj_key`(`own`) if [`own_walk`](#own_walk)(something, something).

`has_k`(O, `own`) if [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

`lands`(V, J), in the walk either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(O, `own`, J) in the walk;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - [`has`](js-jsx.rofl.md#has)(O, something, V);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(O, `own`, J) in the walk;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - [`written`](js-guards.rofl.md#written)(O, `each`, V) in the walk;
3. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(O, `own`, J) in the walk;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - [`written`](js-guards.rofl.md#written)(O, K, V) in the walk;
   - `string` is type_of(K).

> WHICH THINGS OF A LIST COME PAST A TEST OF ITS LENGTH: `const f = task[task.length - 1]; if (task.length > 1) f(done, cb); else f(cb)`. A function
> written in a list of two is run by the first call alone. One written in no list came in a list the code put it in, `run([task])`, and
> goes by the length of that, but for a wrapper's closure, `wrap(task[task.length - 1])`, which may stand for either

`runs_plain`(C, F) either:

1. if all of:
   - a node F [is asked](js-bundles.rofl.md#does) run(C);
   - [`by_list_n`](#by_list_n)(C);
   - [`written_n`](#written_n)(F, N);
   - unless [`off_n`](#off_n)(C, N);
2. if all of:
   - a node F [is asked](js-bundles.rofl.md#does) run(C);
   - [`by_list_n`](#by_list_n)(C);
   - F [is a function](js-text.rofl.md#is_fn);
   - [`put_n`](#put_n)(C, N);
   - unless [`in_a_list`](#in_a_list)(F);
   - unless [`gives_fn`](js-named-calls.rofl.md#gives_fn)(something, F);
   - unless [`off_n`](#off_n)(C, N);
3. if all of:
   - a node F [is asked](js-bundles.rofl.md#does) run(C);
   - [`by_list_n`](#by_list_n)(C);
   - [`gives_fn`](js-named-calls.rofl.md#gives_fn)(something, F);
   - unless [`in_a_list`](#in_a_list)(F);
4. if all of:
   - a node F [is asked](js-bundles.rofl.md#does) run(C);
   - [`by_list_n`](#by_list_n)(C);
   - F [is a function](js-text.rofl.md#is_fn);
   - unless [`in_a_list`](#in_a_list)(F);
   - unless [`put_known`](#put_known)(C).

<a id="put_known"></a>`put_known`(C) if [`put_n`](#put_n)(C, something).

<a id="by_list_n"></a>`by_list_n`(C) if [`list_said`](#list_said)(C, something, something, something).

<a id="list_said"></a>`list_said`(C, Op, K, How) either:

1. if all of:
   - [`el_run`](#el_run)(C, X);
   - X [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`length_test`](js-walk-literals.rofl.md#length_test)(G, Name, File, Op, K);
   - [`holds_at`](js-walk.rofl.md#holds_at)(N, G, How);
   - [`inside`](#inside)(N, C);
2. if all of:
   - [`el_run`](#el_run)(C, X);
   - X [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`length_test`](js-walk-literals.rofl.md#length_test)(G, Name, File, Op, K);
   - [`holds_at`](js-walk.rofl.md#holds_at)(C, G, How).

<a id="off_n"></a>`off_n`(C, N) either:

1. if all of:
   - [`list_said`](#list_said)(C, Op, K, `truthy`);
   - [`list_n`](#list_n)(N);
   - unless [`n_is`](#n_is)(N, Op, K);
2. if [`list_said`](#list_said)(C, Op, K, `falsy`) and [`n_is`](#n_is)(N, Op, K).

<a id="n_asked"></a>`n_asked`(Op, K) if [`list_said`](#list_said)(something, Op, K, something).

<a id="n_is"></a>`n_is`(N, Op, K) either:

1. if all of:
   - [`n_asked`](#n_asked)(Op, K);
   - [`list_n`](#list_n)(N);
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - N is K;
2. if all of:
   - [`n_asked`](#n_asked)(Op, K);
   - [`list_n`](#list_n)(N);
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - N differs from K;
3. if [`n_asked`](#n_asked)(">", K), [`list_n`](#list_n)(N), N > K, and Op is ">";
4. if [`n_asked`](#n_asked)("<", K), [`list_n`](#list_n)(N), N < K, and Op is "<";
5. if [`n_asked`](#n_asked)(">=", K), [`list_n`](#list_n)(N), N >= K, and Op is ">=";
6. if [`n_asked`](#n_asked)("<=", K), [`list_n`](#list_n)(N), N <= K, and Op is "<=".

<a id="list_n"></a>`list_n`(N) either:

1. if [`written_n`](#written_n)(something, N);
2. if [`put_n`](#put_n)(something, N).

> C runs a thing of the list X, as it lay there or in a wrapper

<a id="el_run"></a>`el_run`(C, X) if [`callee`](js-jsx.rofl.md#callee)(C, U) in the value and [`came_from`](#came_from)(U, X).

<a id="came_from"></a>`came_from`(E, X) either:

1. if all of:
   - [`length_named`](#length_named)(X);
   - a node E [reads a key of](js-structure.rofl.md#object_of) a node X;
   - E [has the computed key](js-dataflow.rofl.md#computed_key) some node;
2. if a node E [is the value of](js-bundles.rofl.md#takes) a node V and [`came_from`](#came_from)(V, X);
3. if all of:
   - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node V at 0;
   - [`came_from`](#came_from)(V, X);
   - E [resolves to](js-callgraph.rofl.md#resolves) some function.

<a id="length_named"></a>`length_named`(X) if [`length_test`](js-walk-literals.rofl.md#length_test)(something, Name, File, something, something) and X [reads](js-dataflow.rofl.md#ident_in) Name in File.

<a id="written_n"></a>`written_n`(F, N) if all of:
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at some index a node F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - [`list_len`](#list_len)(X, N).

<a id="in_a_list"></a>`in_a_list`(F) if some node [has the element](js-dataflow.rofl.md#array_elem) at some index a node F and F [is a function value](js-surface.rofl.md#fn_value).

> the one length of the lists the function around C is handed in the text, by its calls or through the functions that hand one on

<a id="put_n"></a>`put_n`(C, N) if all of:
  - [`el_run`](#el_run)(C, X);
  - G [uses](js-dataflow.rofl.md#param_use) Name at a node X;
  - G [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - [`list_here`](#list_here)(G, I, N);
  - unless [`two_lengths`](#two_lengths)(G, I).

<a id="two_lengths"></a>`two_lengths`(G, I) if [`list_here`](#list_here)(G, I, N), [`list_here`](#list_here)(G, I, M), and N differs from M.

<a id="list_wanted"></a>`list_wanted`(G, I) if all of:
  - [`el_run`](#el_run)(something, X);
  - G [uses](js-dataflow.rofl.md#param_use) Name at a node X;
  - G [takes](js-dataflow.rofl.md#param_of) Name at an index I.

`list_wanted`(H, J) if all of:
  - [`list_wanted`](#list_wanted)(G, I);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - H [uses](js-dataflow.rofl.md#param_use) Name at Y;
  - H [takes](js-dataflow.rofl.md#param_of) Name at an index J.

<a id="list_here"></a>`list_here`(G, I, N) either:

1. if all of:
   - [`list_wanted`](#list_wanted)(G, I);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`list_len`](#list_len)(X, N);
2. if all of:
   - [`list_wanted`](#list_wanted)(G, I);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - H [uses](js-dataflow.rofl.md#param_use) Name at X;
   - H [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`list_here`](#list_here)(H, J, N).

<a id="list_len"></a>`list_len`(X, N) if all of:
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at an index I some node;
  - [`array`](#array)(X);
  - an index N is I + 1;
  - unless X [has the element](js-dataflow.rofl.md#array_elem) at N some node;
  - unless [`spread_elems`](#spread_elems)(X, something, something).

> A TEST WRITTEN ONCE FOR A TABLE OF ROWS: `it.each([{ name, move }, ..])('$name', ({ move }) => move(doc))` runs the function for every row, and a
> row that is itself a list is spread over the parameters, `describe.each([['mount()', (app) => ..], ..])('%s', (_, register) => ..)`

`hands`(F, 0, W) if all of:
  - [`by_rows`](#by_rows)(F, X);
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at some index a node W;
  - unless [`array`](#array)(W).

`hands`(F, I, E) if all of:
  - [`by_rows`](#by_rows)(F, X);
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at some index a node W;
  - W [has the element](js-dataflow.rofl.md#array_elem) at an index I a node E.

<a id="by_rows"></a>`by_rows`(F, X) if [`by_table`](js-named-calls.rofl.md#by_table)(F, X) and [`array`](#array)(X).

`by_table`(F, R) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, T) in the value;
  - [`callee`](js-jsx.rofl.md#callee)(T, N) in the value;
  - [`member`](#member)(N, O, "each");
  - [`of_tests`](#of_tests)(O);
  - an invocation T [passes](js-dataflow.rofl.md#arg_at) a node R at 0;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 1;
  - F [is a function value](js-surface.rofl.md#fn_value).

`by_table`(F, X) if [`by_table`](js-named-calls.rofl.md#by_table)(F, R) and a node R [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="of_tests"></a>`of_tests`(O) either:

1. if O [reads](js-dataflow.rofl.md#ident_in) Name in some file and [`test_word`](#test_word)(Name);
2. if [`member`](#member)(O, P, something) and [`of_tests`](#of_tests)(P).

`test_word` includes "it", "test", "describe", "suite", "bench".

Declared as facts:

- <a id="test_word"></a>`test_word` — rows in this file

> WHAT ONE TEST MAKES IS NOT MET BY ANOTHER. `test('a', () => boot({ after() {} }))`, `test('b', () => boot().use((s) => s.after(f)))`: the library is
> one text, so the walk hands the server of one test to the plug-in of the other; the run never does. A function written in a test is run by a
> call written in a test only where the test is the same. (A test that writes to a name around it, `handler = () => ..`, `routes.push(..)`,
> `console.log = ..`, or hands a thing to a function that does, `keep(f)`, may leave it to the next one, and is not held to this.)
>   test_body[walk](G)   the function G is the body of one test      held_by_test[walk](N, G)  the call or the function N is written in it
>   spills[walk](G)      G leaves something to the next one       kept_to[walk](F, G)  the function F, written in G, stays there
>   run_there[walk](C, F)  C may run F, which stays in its test

<a id="test_body"></a>`test_body`(G) if all of:
  - [`of_one_test`](#of_one_test)(N);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - unless C [resolves to](js-callgraph.rofl.md#resolves) some function.

<a id="of_one_test"></a>`of_one_test`(N) if all of:
  - N [reads](js-dataflow.rofl.md#ident_in) Name in some file;
  - [`one_test`](#one_test)(Name);
  - unless [`param`](js-named-calls.rofl.md#param)(N, something, something).

`of_one_test`(N) if [`member`](#member)(N, O, something) and [`of_one_test`](#of_one_test)(O).

`of_one_test`(T) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(T, N) in the value;
  - [`member`](#member)(N, O, "each");
  - [`of_one_test`](#of_one_test)(O).

`one_test` includes "it", "test", "specify".

<a id="held_by_test"></a>`held_by_test`(C, G) either:

1. if all of:
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, C);
   - [`plain_call`](js-dataflow.rofl.md#plain_call)(C);
2. if all of:
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, C);
   - C [is a function value](js-surface.rofl.md#fn_value).

<a id="in_a_test"></a>`in_a_test`(C) if [`held_by_test`](#held_by_test)(C, something).

<a id="spills"></a>`spills`(G) either:

1. if all of:
   - [`writes_at`](#writes_at)(L);
   - [`written_name`](#written_name)(L, X);
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, X);
   - unless [`of_the_test`](#of_the_test)(X, G);
2. if all of:
   - [`held_by_test`](#held_by_test)(C, G);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
   - [`keeps_it`](#keeps_it)(H, I);
   - C [passes](js-dataflow.rofl.md#arg_at) some node at an index I.

<a id="keeps_it"></a>`keeps_it`(H, I) if all of:
  - [`sets_down`](#sets_down)(L, V);
  - [`param`](js-named-calls.rofl.md#param)(V, H, I);
  - [`written_name`](#written_name)(L, X);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
  - D [is at the top](js-dataflow.rofl.md#binder_at_top).

<a id="sets_down"></a>`sets_down`(L, V) either:

1. if [`assign`](#assign)(Y, L, V) and Y [is plain](js-dataflow.rofl.md#plain_assign);
2. if [`put_in`](js-named-calls.rofl.md#put_in)(L, V).

<a id="of_the_test"></a>`of_the_test`(X, G) either:

1. if all of:
   - [`writes_at`](#writes_at)(L);
   - [`written_name`](#written_name)(L, X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, D);
2. if all of:
   - [`writes_at`](#writes_at)(L);
   - [`written_name`](#written_name)(L, X);
   - [`param`](js-named-calls.rofl.md#param)(X, F, something);
   - [`held_by_test`](#held_by_test)(F, G);
3. if all of:
   - [`writes_at`](#writes_at)(L);
   - [`written_name`](#written_name)(L, X);
   - [`param`](js-named-calls.rofl.md#param)(X, G, something);
   - [`test_body`](#test_body)(G).

<a id="writes_at"></a>`writes_at`(L) either:

1. if all of:
   - [`sets_down`](#sets_down)(L, something);
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, L);
2. if all of:
   - [`sets_down`](#sets_down)(L, something);
   - [`run_by_test`](#run_by_test)(H);
   - [`inside`](#inside)(H, L).

<a id="run_by_test"></a>`run_by_test`(H) if [`in_a_test`](#in_a_test)(C) and a call C [resolves to](js-callgraph.rofl.md#resolves) H.

<a id="written_name"></a>`written_name`(L, N) either:

1. if all of:
   - [`writes_at`](#writes_at)(L);
   - L [reads](js-dataflow.rofl.md#ident_in) some name in some file;
   - N is L;
2. if [`written_part`](#written_part)(L, N) and N [reads](js-dataflow.rofl.md#ident_in) some name in some file.

<a id="written_part"></a>`written_part`(L, O) either:

1. if [`writes_at`](#writes_at)(L) and a node L [reads a key of](js-structure.rofl.md#object_of) a node O;
2. if [`written_part`](#written_part)(L, P) and a node P [reads a key of](js-structure.rofl.md#object_of) a node O.

<a id="kept_to"></a>`kept_to`(F, G) if all of:
  - [`held_by_test`](#held_by_test)(F, G);
  - F [is a function value](js-surface.rofl.md#fn_value);
  - unless [`spills`](#spills)(G).

<a id="stays_in"></a>`stays_in`(F) if [`kept_to`](#kept_to)(F, something).

<a id="run_there"></a>`run_there`(C, F) either:

1. if all of:
   - [`stays_in`](#stays_in)(F);
   - a node F [is asked](js-bundles.rofl.md#does) run(C);
   - unless [`in_a_test`](#in_a_test)(C);
   - unless [`in_off`](#in_off)(C);
2. if all of:
   - [`kept_to`](#kept_to)(F, G);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(F, run(C));
   - [`held_by_test`](#held_by_test)(C, G).

Declared as facts:

- <a id="one_test"></a>`one_test` — rows in this file

> the same of an object: what one test made with `new`, or by a call that did, is not what a call in another runs a method of (met_for, js-walk-objects.rofl)
>   made_apart[walk](C, G)  the call or `new` C stands in the test G, which leaves nothing
>   met_by_test[walk](M, T, G)  the method M is met with the job T at an object of the test G    met_free[walk](M, T)  .. at one of no test

<a id="made_apart"></a>`made_apart`(C, G) either:

1. if [`held_by_test`](#held_by_test)(C, G) and [`call`](#call)(C), unless [`spills`](#spills)(G);
2. if all of:
   - [`construct`](#construct)(C);
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, C);
   - unless [`spills`](#spills)(G).

<a id="of_tests_calls"></a>`of_tests_calls`(T) if [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C)) and [`in_a_test`](#in_a_test)(C).

<a id="met_by_test"></a>`met_by_test`(M, T, G) either:

1. if all of:
   - [`of_tests_calls`](#of_tests_calls)(T);
   - [`meets`](js-walk-objects.rofl.md#meets)(o(C, something, something), M, T);
   - [`made_apart`](#made_apart)(C, G);
2. if all of:
   - [`of_tests_calls`](#of_tests_calls)(T);
   - [`meets`](js-walk-objects.rofl.md#meets)(o(something, something, E), M, T);
   - [`made_apart`](#made_apart)(E, G).

<a id="met_free"></a>`met_free`(M, T) either:

1. if all of:
   - [`of_tests_calls`](#of_tests_calls)(T);
   - [`meets`](js-walk-objects.rofl.md#meets)(o(C, something, E), M, T);
   - unless [`made_apart`](#made_apart)(C, something);
   - unless [`made_apart`](#made_apart)(E, something);
2. if all of:
   - [`of_tests_calls`](#of_tests_calls)(T);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, M, T);
   - [`class_else`](js-named-calls.rofl.md#class_else)(O, something);
   - unless [`of_else`](#of_else)(O).

<a id="of_else"></a>`of_else`(else_this(T)) if [`apart_this`](#apart_this)(T).

> AN ARM NO CALL OF THE TEST TAKES. `function Boot(server, opts) { opts.timeout = Number(opts.timeout) || 0; this._opts = opts; if (server) this._expose() }`, and
> further on `if (this._opts.timeout === 0) .. else timeoutCall(..)`: a test that only says `boot()` comes neither into `_expose` nor into
> `timeoutCall`. So a call written in it runs no function there, and a call that stands there runs no function written in it. Only of a maker
> called by its name, in tests alone.
>   off_arm[walk](N, F, I, K)  N is entered where the argument I of F says K (`it`: where there is one)
>   shut_in[walk](G, N)        no call of F in the test G says so      off_part[walk](H, N)  the call or the function H stands behind N

<a id="made_by_test"></a>`made_by_test`(G, F, C) either:

1. if [`held_by_test`](#held_by_test)(C, G) and a call C [resolves to](js-callgraph.rofl.md#resolves) F;
2. if all of:
   - [`construct`](#construct)(C);
   - [`test_body`](#test_body)(G);
   - [`inside`](#inside)(G, C);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F.

<a id="maker_of"></a>`maker_of`(F) if [`made_by_test`](#made_by_test)(something, F, something).

> (a call of F beside the tests of the file, or in a file that has none, may be the one a test works with)

<a id="made_beside"></a>`made_beside`(F, File) if all of:
  - [`maker_of`](#maker_of)(F);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`at`](#at)(C, File, something);
  - unless [`made_in_one`](#made_in_one)(C);
  - unless [`inside`](#inside)(F, C).

<a id="made_in_one"></a>`made_in_one`(C) if [`made_by_test`](#made_by_test)(something, something, C).

> (`wrap(boot)`, `class My extends Boot`, `const make = boot`: called where nobody sees the arguments)

<a id="lent_away"></a>`lent_away`(F) if all of:
  - [`maker_of`](#maker_of)(F);
  - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at an index I a node F;
  - unless [`inherits_first`](#inherits_first)(C, I).

<a id="inherits_first"></a>`inherits_first`(C, 0) if [`inherits_call`](js-prototypes.rofl.md#inherits_call)(C).

`lent_away`(F) if all of:
  - [`maker_of`](#maker_of)(F);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`extends`](#extends)(something, X).

<a id="holds_tests"></a>`holds_tests`(File) if [`test_body`](#test_body)(G) and [`at`](#at)(G, File, something).

<a id="lent_beside"></a>`lent_beside`(G, F) either:

1. if all of:
   - [`made_by_test`](#made_by_test)(G, F, something);
   - [`at`](#at)(G, File, something);
   - [`made_beside`](#made_beside)(F, File);
2. if all of:
   - [`made_by_test`](#made_by_test)(G, F, something);
   - [`made_beside`](#made_beside)(F, File);
   - unless [`holds_tests`](#holds_tests)(File).

<a id="maker_param"></a>`maker_param`(U, F, I) if all of:
  - [`maker_of`](#maker_of)(F);
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

<a id="off_arm"></a>`off_arm`(N, F, I, `it`) if all of:
  - [`maker_param`](#maker_param)(U, F, I);
  - [`tested_at`](js-walk.rofl.md#tested_at)(N, U, `truthy`);
  - unless [`filled_param`](#filled_param)(F, I).

<a id="filled_param"></a>`filled_param`(F, I) if all of:
  - [`maker_param`](#maker_param)(L, F, I);
  - [`assign`](#assign)(something, L, V);
  - unless [`nothing_said`](#nothing_said)(V).

<a id="nothing_said"></a>`nothing_said`(V) either:

1. if [`literal`](#literal)(V, X) and [`says_nothing`](#says_nothing)(X);
2. if V [refers to the free](js-dataflow.rofl.md#free_global) "undefined" in some file.

`says_nothing` includes `null`, `undefined`, `false`.

Declared as facts:

- <a id="says_nothing"></a>`says_nothing` — rows in this file

> (`opts.timeout = Number(opts.timeout) || 0`, `this._opts = opts`, and nobody else writes either)

`defaulted`(L, F, I, K, V), in the walk if all of:
  - [`maker_param`](#maker_param)(U, F, I);
  - [`member_key`](js-dataflow.rofl.md#member_key)(L, U, K);
  - [`assign`](#assign)(something, L, E);
  - [`logical`](#logical)(E, "||", X, D);
  - [`literal`](#literal)(D, V);
  - [`of_same_key`](#of_same_key)(X, F, I, K).

<a id="left_out"></a>`left_out`(F, I, K, V) if all of:
  - [`defaulted`](js-guards.rofl.md#defaulted)(something, F, I, K, V) in the walk;
  - unless [`opts_made`](#opts_made)(F, I);
  - unless [`set_beside`](#set_beside)(K).

<a id="set_beside"></a>`set_beside`(K) if all of:
  - [`defaulted`](js-guards.rofl.md#defaulted)(something, something, something, K, something) in the walk;
  - [`assign`](#assign)(something, L, something);
  - [`member_key`](js-dataflow.rofl.md#member_key)(L, X, K);
  - unless [`defaulted`](js-guards.rofl.md#defaulted)(L, something, something, something, something) in the walk;
  - unless a node X [is the this of](js-text.rofl.md#this_of) some function.

<a id="opts_made"></a>`opts_made`(F, I) if all of:
  - [`maker_param`](#maker_param)(L, F, I);
  - [`assign`](#assign)(something, L, V);
  - unless [`bare_opts`](#bare_opts)(V).

<a id="bare_opts"></a>`bare_opts`(V) either:

1. if [`nothing_said`](#nothing_said)(V);
2. if all of:
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(V);
   - unless [`has`](js-jsx.rofl.md#has)(V, something, something);
   - unless [`poured_opt`](#poured_opt)(V);
3. if all of:
   - [`logical`](#logical)(V, something, U, W);
   - [`maker_param`](#maker_param)(U, something, something);
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(W);
   - unless [`has`](js-jsx.rofl.md#has)(W, something, something);
   - unless [`poured_opt`](#poured_opt)(W).

<a id="of_same_key"></a>`of_same_key`(X, F, I, K) either:

1. if [`maker_param`](#maker_param)(U, F, I) and [`member_key`](js-dataflow.rofl.md#member_key)(X, U, K);
2. if all of:
   - [`of_same_key`](#of_same_key)(Y, F, I, K);
   - X [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
   - [`callee`](js-jsx.rofl.md#callee)(X, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) "Number" in some file.

<a id="kept_opts"></a>`kept_opts`(F, I, L) if all of:
  - [`left_out`](#left_out)(F, I, something, something);
  - [`maker_param`](#maker_param)(U, F, I);
  - [`assign`](#assign)(something, T, U);
  - [`member_key`](js-dataflow.rofl.md#member_key)(T, S, L);
  - a node S [is the this of](js-text.rofl.md#this_of) F;
  - unless [`put_twice`](#put_twice)(T, L).

<a id="put_twice"></a>`put_twice`(T, L) if all of:
  - [`left_out`](#left_out)(F, something, something, something);
  - a node S [is the this of](js-text.rofl.md#this_of) F;
  - [`member_key`](js-dataflow.rofl.md#member_key)(T, S, L);
  - T2 [selects](js-dataflow.rofl.md#selects) L;
  - [`assign`](#assign)(something, T2, something);
  - T differs from T2.

<a id="opts_read"></a>`opts_read`(R, F, I, K, V) if all of:
  - [`kept_opts`](#kept_opts)(F, I, L);
  - [`left_out`](#left_out)(F, I, K, V);
  - M [selects](js-dataflow.rofl.md#selects) L;
  - [`member_key`](js-dataflow.rofl.md#member_key)(R, M, K).

`off_arm`(N, F, I, K) either:

1. if all of:
   - [`opts_read`](#opts_read)(R, F, I, K, V);
   - [`binary`](#binary)(G, Op, R, S);
   - [`literal`](#literal)(S, V);
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `falsy`);
2. if all of:
   - [`opts_read`](#opts_read)(R, F, I, K, V);
   - [`binary`](#binary)(G, Op, R, S);
   - [`literal`](#literal)(S, V);
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `truthy`).

<a id="told_in_test"></a>`told_in_test`(G, F, I, N) either:

1. if all of:
   - [`made_by_test`](#made_by_test)(G, F, C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - N is `it`;
   - unless [`nothing_said`](#nothing_said)(X);
2. if all of:
   - [`made_by_test`](#made_by_test)(G, F, C);
   - [`left_out`](#left_out)(F, I, N, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - unless [`nothing_said`](#nothing_said)(X);
   - unless [`says_no`](#says_no)(X, N);
3. if all of:
   - [`made_by_test`](#made_by_test)(G, F, C);
   - [`off_arm`](#off_arm)(something, F, I, N);
   - [`spread_args`](#spread_args)(C, something, something).

<a id="says_no"></a>`says_no`(X, K) if all of:
  - [`made_by_test`](#made_by_test)(something, F, C);
  - [`left_out`](#left_out)(F, I, K, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(X);
  - unless [`names_opt`](#names_opt)(X, K);
  - unless [`poured_opt`](#poured_opt)(X).

<a id="names_opt"></a>`names_opt`(X, K) if all of:
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(X);
  - [`left_out`](#left_out)(something, something, K, something);
  - [`has`](js-jsx.rofl.md#has)(X, K, something).

<a id="poured_opt"></a>`poured_opt`(X) if [`spread`](js-jsx.rofl.md#spread)(X, something).

<a id="shut_in"></a>`shut_in`(G, N) if all of:
  - [`made_by_test`](#made_by_test)(G, F, something);
  - [`off_arm`](#off_arm)(N, F, I, K);
  - unless [`lent_away`](#lent_away)(F);
  - unless [`lent_beside`](#lent_beside)(G, F);
  - unless [`told_in_test`](#told_in_test)(G, F, I, K).

> (behind N stands what is written in it, and a function named nowhere else)

<a id="arm_fn"></a>`arm_fn`(N, H) either:

1. if all of:
   - [`off_arm`](#off_arm)(N, something, something, something);
   - [`inside`](#inside)(N, X);
   - X [sees the declaration](js-dataflow.rofl.md#sees_decl) H;
   - H [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`off_arm`](#off_arm)(N, something, something, something);
   - [`inside`](#inside)(N, X);
   - X [selects](js-dataflow.rofl.md#selects) K;
   - [`fn_put_at`](#fn_put_at)(K, H).

<a id="fn_put_at"></a>`fn_put_at`(K, H) if all of:
  - H [is a function value](js-surface.rofl.md#fn_value);
  - [`assign`](#assign)(something, L, H);
  - L [selects](js-dataflow.rofl.md#selects) K.

<a id="named_too"></a>`named_too`(N, H) either:

1. if all of:
   - [`arm_fn`](#arm_fn)(N, H);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
   - unless [`inside`](#inside)(N, C);
   - unless [`inside`](#inside)(H, C);
2. if all of:
   - [`arm_fn`](#arm_fn)(N, H);
   - X [sees the declaration](js-dataflow.rofl.md#sees_decl) H;
   - unless [`inside`](#inside)(N, X);
   - unless [`inside`](#inside)(H, X);
3. if all of:
   - [`arm_fn`](#arm_fn)(N, H);
   - [`assign`](#assign)(something, L, H);
   - L [selects](js-dataflow.rofl.md#selects) K;
   - X [selects](js-dataflow.rofl.md#selects) K;
   - X differs from L;
   - unless [`inside`](#inside)(N, X);
   - unless [`inside`](#inside)(H, X).

<a id="off_tree"></a>`off_tree`(N, E) either:

1. if [`off_arm`](#off_arm)(N, something, something, something) and E is N;
2. if [`arm_fn`](#arm_fn)(E, N), unless [`named_too`](#named_too)(E, N).

<a id="off_part"></a>`off_part`(H, N) either:

1. if all of:
   - [`off_tree`](#off_tree)(T, N);
   - [`inside`](#inside)(T, H);
   - H [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`off_tree`](#off_tree)(T, N);
   - [`inside`](#inside)(T, H);
   - [`plain_call`](js-dataflow.rofl.md#plain_call)(H);
3. if [`off_tree`](#off_tree)(H, N) and H [is a function value](js-surface.rofl.md#fn_value).

<a id="in_off"></a>`in_off`(H) if [`off_part`](#off_part)(H, something).

<a id="shut_part"></a>`shut_part`(G, H) if [`shut_in`](#shut_in)(G, N) and [`off_part`](#off_part)(H, N).

`run_there`(C, F) either:

1. if all of:
   - [`in_off`](#in_off)(F);
   - F [is a function](js-text.rofl.md#is_fn);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(F, run(C));
   - unless [`in_a_test`](#in_a_test)(C);
2. if all of:
   - [`in_off`](#in_off)(F);
   - F [is a function](js-text.rofl.md#is_fn);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(F, run(C));
   - [`held_by_test`](#held_by_test)(C, G);
   - unless [`shut_part`](#shut_part)(G, F);
3. if all of:
   - [`kept_to`](#kept_to)(F, G);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(F, run(C));
   - [`in_off`](#in_off)(C);
   - unless [`shut_part`](#shut_part)(G, C).

> `this._server = server || this`: at an object made with nothing handed there the field is the object itself, at the others what was handed. What is
> asked of the field is asked of the class through that one `this`, so it is an object of its own, else_this(T), and a call in a test
> whose every call of the maker hands an object runs no method of it.
>   self_else[walk](T, F, I)  T is the `this` taken where the argument I of F is not there    hides_from[walk](T, C)  the call C does not come to it

<a id="self_else"></a>`self_else`(T, F, I) if all of:
  - [`maker_param`](#maker_param)(P, F, I);
  - [`logical`](#logical)(something, "||", P, T);
  - a node T [is the this of](js-text.rofl.md#this_of) F;
  - T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - unless [`has_heir`](#has_heir)(CD).

<a id="has_heir"></a>`has_heir`(CD) either:

1. if [the super](js-dataflow.rofl.md#super_of) of some class is a class CD;
2. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node Q at 0;
   - [`proto`](js-prototypes.rofl.md#proto)(Q, CD);
3. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node Q at 1;
   - [`proto`](js-prototypes.rofl.md#proto)(Q, CD).

<a id="apart_this"></a>`apart_this`(T) if [`self_else`](#self_else)(T, something, something).

`class_else`(else_this(T), CD) if [`apart_this`](#apart_this)(T) and a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

Else_this(T) asks of the object J if [`apart_this`](#apart_this)(T) and [`does_few`](js-walk-questions.rofl.md#does_few)(T, J).

<a id="hands_object"></a>`hands_object`(C, I) if all of:
  - [`made_by_test`](#made_by_test)(something, F, C);
  - [`self_else`](#self_else)(something, F, I);
  - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at an index I a node O;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

<a id="calls_bare"></a>`calls_bare`(G, F, I) if all of:
  - [`made_by_test`](#made_by_test)(G, F, C);
  - [`self_else`](#self_else)(something, F, I);
  - unless [`hands_object`](#hands_object)(C, I).

<a id="hides_from"></a>`hides_from`(T, C) if all of:
  - [`self_else`](#self_else)(T, F, I);
  - [`made_by_test`](#made_by_test)(G, F, something);
  - [`held_by_test`](#held_by_test)(C, G);
  - unless [`calls_bare`](#calls_bare)(G, F, I);
  - unless [`lent_beside`](#lent_beside)(G, F);
  - unless [`lent_away`](#lent_away)(F);
  - unless [`spills`](#spills)(G).

> A LIST POURED INTO ANOTHER: `all.push(...more)`, `Array.prototype.push.apply(all, more)`, and into the arguments of a call, `seq(...fs.reverse())`.
> What lies in it at a place not known is one thing of it, `among(more)` (of a call, only where the text shows it run a function that
> gathers its arguments again: `fn(...args)` of any fn at all made the walk of vue endless; and not of a part of a list, whose things are not told
> from the rest, but for all of it save the last, below)

<a id="poured"></a>`poured`(C, X, Y) either:

1. if all of:
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key P;
   - [`adds`](js-text.rofl.md#adds)(P, something);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
   - [`spread_args`](#spread_args)(C, something, Y);
2. if all of:
   - an invocation C [runs through](js-named-calls.rofl.md#invokes) a node M by "apply";
   - M [names the key](js-structure.rofl.md#prop_name) of some node a key P;
   - [`adds`](js-text.rofl.md#adds)(P, something);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) Y at 1.

`puts`(O, el(K), among(Y)) if [`poured`](#poured)(something, X, Y) and [`list_use`](js-walk-lists.rofl.md#list_use)(X, O, K).

<a id="strewn"></a>`strewn`(C, I, Y) if all of:
  - [`spread_args`](#spread_args)(C, I, Y);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [has the rest parameter](js-dataflow.rofl.md#param_rest) at some index some node and some name;
  - unless [`rest`](js-text.rofl.md#rest)(Y, something, something);
  - unless an invocation Y [calls a member](js-callgraph.rofl.md#member_call) of some node "slice".

A node N is an element of a node Y either:

1. if all of:
   - [`strewn`](#strewn)(something, something, Y);
   - N is among(Y);
   - unless [`but_last`](#but_last)(Y, something);
2. if all of:
   - [`poured`](#poured)(something, X, Y);
   - [`list_use`](js-walk-lists.rofl.md#list_use)(X, something, something);
   - N is among(Y).

`used_here`(among(Y)) if among(a node Y) [is an element of](js-text.rofl.md#elof) Y.

> `h(...args.slice(0, -1), last)`: all save the last, under a key of its own, `early`

<a id="but_last"></a>`but_last`(Y, X) if all of:
  - an invocation Y [calls a member](js-callgraph.rofl.md#member_call) of a node X "slice";
  - Y [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
  - [`literal`](#literal)(Z, 0);
  - Y [passes](js-dataflow.rofl.md#arg_at) a node B at 1;
  - [`neg_key`](js-dataflow.rofl.md#neg_key)(B, -1).

`strewn`(C, I, Y) if all of:
  - [`spread_args`](#spread_args)(C, I, Y);
  - [`but_last`](#but_last)(Y, something);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [has the rest parameter](js-dataflow.rofl.md#param_rest) at some index some node and some name.

Among(Y) reads the key of a node X `early` if [`strewn`](#strewn)(something, something, Y) and [`but_last`](#but_last)(Y, X).

`used_here`(among(Y)) if [`strewn`](#strewn)(something, something, Y) and [`but_last`](#but_last)(Y, something).

`obj_key`(`early`) if [`but_last`](#but_last)(something, something).

`has_k`(U, N) either:

1. if all of:
   - [`but_last`](#but_last)(something, something);
   - [`rest`](js-text.rofl.md#rest)(U, something, something);
   - N is `early`;
2. if [`but_last`](#but_last)(something, something), [`array`](#array)(U), and N is `early`.

`lands`(X, T), in the walk either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(U, `early`, T) in the walk;
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - I >= P;
   - an index N is I + 1;
   - C [gets](js-jsx.rofl.md#arg) at N some node;
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(L, `early`, T) in the walk;
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(L, I, X) in the walk;
   - N is I + 1;
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(L, N, something) in the walk.

> WHAT A FUNCTION GIVES BACK OF A LIST: a thing of it, `(type) => kinds.get(type)`; the list sifted, `(hs) => hs.filter(Boolean)`; and what a closure
> of its own, run there, gives: `match() { const m = () => this.rows; return m() }`

`from_else`(ret(F), C) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node C;
  - [`far_el`](js-walk-forms.rofl.md#far_el)(C, X);
  - C [calls a member](js-callgraph.rofl.md#member_call) of a node X "get";
  - [`plain_map`](#plain_map)(X).

<a id="plain_map"></a>`plain_map`(X) either:

1. if X [is an instance](js-globals.rofl.md#es_instance) of "Map" from some release;
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`plain_map`](#plain_map)(Y).

Ret(F) is filled from a node X if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node C;
  - [`list_op`](js-walk-lists.rofl.md#list_op)(C, X, G);
  - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main;
  - [`param`](js-named-calls.rofl.md#param)(X, F, something);
  - unless [`rest`](js-text.rofl.md#rest)(X, something, something);
  - unless [`of_the_code`](#of_the_code)(G).

> (a word the code gives a method of its own may be that one: cheerio has a `filter`)

<a id="of_the_code"></a>`of_the_code`(G) either:

1. if [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main, and some class [holds for its objects](js-prototypes.rofl.md#field) G and some node;
2. if [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main and [`has`](js-jsx.rofl.md#has)(something, G, something);
3. if [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main and [`modm`](js-text.rofl.md#modm)(something, G, something).

F gives back a node X if all of:
  - [`ran_inside`](#ran_inside)(F, C, G);
  - G [gives back](js-text.rofl.md#ret) X;
  - [`of_this_fn`](#of_this_fn)(X, F).

<a id="ran_inside"></a>`ran_inside`(F, C, G) if all of:
  - F [gives back](js-text.rofl.md#ret) a node C;
  - C [resolves to](js-callgraph.rofl.md#resolves) G;
  - [`inside`](#inside)(F, G).

<a id="of_this_fn"></a>`of_this_fn`(X, F) if a node X [reads the key](js-bundles.rofl.md#mem) of a node T some key and T [is the this of](js-text.rofl.md#this_of) F.

> `const kinds = new Map([['ssh', ssh], ['ws', ws]])`: under its word, or any

`lands`(V, J), in the walk either:

1. if [`asked`](js-concurrency.rofl.md#asked)(M, `each`, J) in the walk and [`row_said`](#row_said)(M, something, V);
2. if [`asked`](js-concurrency.rofl.md#asked)(M, nth(W), J) in the walk and [`row_under`](#row_under)(M, W, V).

<a id="row_under"></a>`row_under`(M, W, V) if [`row_said`](#row_said)(M, K, V) and a node K [holds the literal](js-dataflow.rofl.md#lit_of) W.

<a id="row_said"></a>`row_said`(M, K, V) if all of:
  - [`made_whole`](js-walk-lists.rofl.md#made_whole)(M, "Map", X);
  - [`elem`](js-jsx.rofl.md#elem)(X, P);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(P, 0, K) in the walk;
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(P, 1, V) in the walk.

> LISTS UNDER THE WORDS OF AN OBJECT KEPT IN A FIELD: `this.listeners = { data: [], error: [] }`, `this.listeners.data.push(f)`: a list of its own
> under each word, `rw(listeners, data)`. (Where one of them is taken by a name not said, `this.listeners[kind].push(f)`, all are one, js-walk-lists.rofl)

`list_use`(U, O, rw(K, W)) if all of:
  - [`row_word`](#row_word)(CD, K, W);
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - X [reads the key](js-bundles.rofl.md#mem) of a node O K;
  - a node U [reads the key](js-bundles.rofl.md#mem) of X a key W.

<a id="row_word"></a>`row_word`(CD, K, W) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(X, K, V);
  - [`of_rows`](js-walk-lists.rofl.md#of_rows)(V);
  - [`has`](js-jsx.rofl.md#has)(V, W, something);
  - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD;
  - unless [`rows_open`](#rows_open)(CD, K).

<a id="rows_open"></a>`rows_open`(CD, K) if all of:
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
  - a node E [reads a key of](js-structure.rofl.md#object_of) X;
  - E [has the computed key](js-dataflow.rofl.md#computed_key) some node.

El(rw(K, W)) is asked for if [`first_row`](#first_row)(something, K, W, something).

<a id="first_row"></a>`first_row`(X, K, W, V) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(X, K, L);
  - [`of_rows`](js-walk-lists.rofl.md#of_rows)(L);
  - [`has`](js-jsx.rofl.md#has)(L, W, R);
  - [`elem`](js-jsx.rofl.md#elem)(R, V).

> `(matched ??= []).push(reducer)`, then `for (const r of matched) state = apply(state, r, action)`: a list the function makes when it has what to put
> there; its things are few, so one only handed on is followed too

`used_here`(U) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, X);
  - [`made_late`](#made_late)(X);
  - [`named_taker`](js-walk-lists.rofl.md#named_taker)(U).

<a id="made_late"></a>`made_late`(X) if all of:
  - [`or_assign`](js-named-calls.rofl.md#or_assign)(something, L, V);
  - [`array`](#array)(V);
  - a node L [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D.

> `constructor(jobs) { jobs.forEach((job) => this.keeper.keep(job)) }`, `new Client([SEND, SEAL])`: a list written out at the call, of objects the program
> writes. These are few and are objects, so one only handed on is followed too. Not where another call hands a list nobody sees here, nor where the one it is
> handed to was handed in itself, `index(xs, (x) => x.id)`: there the things of every call would meet the functions of every other

`used_here`(U) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, X);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I);
  - [`things_handed`](#things_handed)(F, I);
  - unless [`else_handed`](#else_handed)(F, I);
  - unless [`to_a_handed`](#to_a_handed)(U).

<a id="things_handed"></a>`things_handed`(F, I) if [`hands_things`](#hands_things)(something, F, I).

<a id="hands_things"></a>`hands_things`(C, F, I) if all of:
  - [`things_listed`](#things_listed)(X);
  - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at an index I a node X;
  - C [resolves to](js-callgraph.rofl.md#resolves) F.

<a id="things_listed"></a>`things_listed`(X) if all of:
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at some index a node E;
  - [`array`](#array)(X);
  - E [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

<a id="else_handed"></a>`else_handed`(F, I) if all of:
  - [`things_handed`](#things_handed)(F, I);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) some node at an index I;
  - unless [`hands_things`](#hands_things)(C, F, I).

<a id="to_a_handed"></a>`to_a_handed`(U) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(U, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node U at some index;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`param`](js-named-calls.rofl.md#param)(N, something, something).

> `this.h.s = (this.h.s || []).concat(f)`: what is joined on is a thing of the list, or a list of such things

`map_gives`(C, X) either:

1. if [`joins_list`](#joins_list)(C, X) and X [is a function value](js-surface.rofl.md#fn_value);
2. if [`joins_list`](#joins_list)(C, X) and [`param`](js-named-calls.rofl.md#param)(X, something, something).

<a id="joins_list"></a>`joins_list`(C, Y) if all of:
  - [`list_op`](js-walk-lists.rofl.md#list_op)(C, X, "concat");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at some index;
  - [`makes_list`](js-walk-language.rofl.md#makes_list)(X).

`makes_list`(X) either:

1. if [`array`](#array)(X);
2. if [`logical`](#logical)(X, something, something, R) and [`array`](#array)(R).

> A FUNCTION OF ONE TEST IS RUN ONLY FROM WHERE THAT TEST COMES. `test('text', () => drawText(() => ..))`, `test('page', () => drawPage(() => ..))`: both
> renderers run what they are handed, and the walk names each function at both. So the way of each test is gone from its body, call by call, and a call that
> lies off the way of the test a function stays in does not run it. A function written in another is there only once the other ran. (Only where another call that runs it is on the way: else the walk has lost the way, and nothing is said.)
>   ran_always[walk](F)       the program runs F when it is loaded, whatever the test
>   ran_file[walk](F, File)   the tests of File run F, all of them    ran_in[walk](F, G)  .. and this one, the test G
>   off_its_test[walk](C, F)  the call C is not on the way of the test F stays in

<a id="off_its_test"></a>`off_its_test`(C, F) if all of:
  - [`doubted`](#doubted)(C, F, something);
  - [`has_way`](#has_way)(F);
  - unless [`along_test`](#along_test)(C, F);
  - unless [`spared`](#spared)(C, F).

<a id="has_way"></a>`has_way`(F) if [`along_test`](#along_test)(something, F).

> (and where no call that runs it is on the way: `app.get('/', (c) => c.json({}))` in a test that only looks at types and asks nothing. The way may have been lost, so it is
> gone once more with everything the test may reach: a function made there, a method it names and nobody saw run, `{ fetch: app.request }`, and all of an object
> that is handed to nobody knows whom, `$app?.(this)`. Off that way too, nothing runs the function.)
>   strayed[walk](F, G)   F stays in the test G, and none of its calls is on G's way      wide_in[walk](H, G)  H is on G's way, taken wide

`off_its_test`(C, F) if all of:
  - [`doubted`](#doubted)(C, F, G);
  - [`strayed`](#strayed)(F, G);
  - unless [`wide_met`](#wide_met)(F);
  - unless [`spared`](#spared)(C, F).

<a id="strayed"></a>`strayed`(F, G) if [`doubted`](#doubted)(something, F, G), unless [`has_way`](#has_way)(F).

<a id="stray_test"></a>`stray_test`(G, File) if [`strayed`](#strayed)(something, G) and [`at`](#at)(G, File, something).

>   wide_all[walk](H)  .. on the way of every test, taken wide     wide_file[walk](H, File)  .. of the tests of File

<a id="wide_met"></a>`wide_met`(F) either:

1. if all of:
   - [`strayed`](#strayed)(F, something);
   - [`leads_fn`](#leads_fn)(H, F);
   - [`wide_all`](#wide_all)(H);
2. if all of:
   - [`strayed`](#strayed)(F, G);
   - [`leads_fn`](#leads_fn)(H, F);
   - [`stray_test`](#stray_test)(G, File);
   - [`wide_file`](#wide_file)(H, File);
3. if [`strayed`](#strayed)(F, G), [`leads_fn`](#leads_fn)(H, F), and [`wide_in`](#wide_in)(H, G);
4. if [`strayed`](#strayed)(F, something) and [`met_always`](#met_always)(F).

<a id="wide_in"></a>`wide_in`(G, N) either:

1. if [`stray_test`](#stray_test)(G, something) and N is G;
2. if all of:
   - [`stray_test`](#stray_test)(N, something);
   - [`held_by_test`](#held_by_test)(G, N);
   - [`test_body`](#test_body)(G);
3. if [`stray_test`](#stray_test)(N, something) and [`ran_near`](#ran_near)(G, N);
4. if all of:
   - [`wide_next`](#wide_next)(G, N);
   - [`stray_test`](#stray_test)(N, File);
   - unless [`wide_all`](#wide_all)(G);
   - unless [`wide_file`](#wide_file)(G, File).

<a id="wide_next"></a>`wide_next`(F, G) either:

1. if [`wide_in`](#wide_in)(H, G) and [`wide_code`](#wide_code)(H, F);
2. if all of:
   - [`wide_in`](#wide_in)(H, G);
   - [`wide_home`](#wide_home)(H, F);
   - [`stray_test`](#stray_test)(G, File);
   - [`home_fn`](#home_fn)(F, File).

<a id="wide_all"></a>`wide_all`(H) if [`any_stray`](#any_stray)(`yes`) and [`ran_always`](#ran_always)(H).

`wide_all`(F) if [`wide_all`](#wide_all)(H) and [`wide_code`](#wide_code)(H, F).

<a id="wide_file"></a>`wide_file`(H, File) if all of:
  - [`stray_test`](#stray_test)(something, File);
  - [`ran_file`](#ran_file)(H, File);
  - unless [`wide_all`](#wide_all)(H).

`wide_file`(F, File) if all of:
  - [`wide_all`](#wide_all)(H);
  - [`wide_home`](#wide_home)(H, F);
  - [`home_fn`](#home_fn)(F, File);
  - [`stray_test`](#stray_test)(something, File).

`wide_file`(F, File) if all of:
  - [`wide_file`](#wide_file)(H, File);
  - [`wide_code`](#wide_code)(H, F);
  - unless [`wide_all`](#wide_all)(F).

`wide_file`(F, File) if all of:
  - [`wide_file`](#wide_file)(H, File);
  - [`wide_home`](#wide_home)(H, F);
  - [`home_fn`](#home_fn)(F, File).

<a id="wide_code"></a>`wide_code`(H, F) either:

1. if [`any_stray`](#any_stray)(`yes`) and [`leads_code`](#leads_code)(H, F);
2. if [`leads_wide`](#leads_wide)(H, F), unless [`in_tests`](#in_tests)(F).

<a id="wide_home"></a>`wide_home`(H, F) either:

1. if [`any_stray`](#any_stray)(`yes`) and [`leads_home`](#leads_home)(H, F);
2. if [`leads_wide`](#leads_wide)(H, F) and [`in_tests`](#in_tests)(F).

<a id="leads_wide"></a>`leads_wide`(H, F) either:

1. if all of:
   - [`any_stray`](#any_stray)(`yes`);
   - [`fn_in`](#fn_in)(F, H);
   - unless [`class_part`](#class_part)(F);
   - unless [`beside_tests`](#beside_tests)(F);
2. if [`said_name`](#said_name)(H, K) and [`slot_named`](#slot_named)(K, F);
3. if all of:
   - [`hands_self`](#hands_self)(H, CD);
   - [`class_slot`](js-dataflow.rofl.md#class_slot)(CD, P);
   - [`slot_runs`](#slot_runs)(P, F).

<a id="beside_tests"></a>`beside_tests`(F) if [`of_test_file`](#of_test_file)(F, File) and [`holds_tests`](#holds_tests)(File).

<a id="any_stray"></a>`any_stray`(`yes`) if [`stray_test`](#stray_test)(something, something).

<a id="said_name"></a>`said_name`(H, K) if all of:
  - [`any_stray`](#any_stray)(`yes`);
  - [`name_at_in`](#name_at_in)(H, X, K);
  - unless [`runs_known`](#runs_known)(X).

<a id="name_at_in"></a>`name_at_in`(H, X, K) if all of:
  - [`member`](#member)(X, something, K);
  - H [is nearest to](#nearest_v) a node X;
  - [`in_tests`](#in_tests)(H).

<a id="runs_known"></a>`runs_known`(X) if [`callee`](js-jsx.rofl.md#callee)(C, X) in the value and [`could_enter`](js-named-calls.rofl.md#could_enter)(C, something).

<a id="slot_named"></a>`slot_named`(K, F) if all of:
  - [`word_said`](#word_said)(K);
  - a node P [spells](js-structure.rofl.md#key_name) K;
  - [`slot_runs`](#slot_runs)(P, F).

<a id="word_said"></a>`word_said`(K) if [`said_name`](#said_name)(something, K).

<a id="slot_runs"></a>`slot_runs`(P, N) either:

1. if all of:
   - [`any_stray`](#any_stray)(`yes`);
   - [`key`](#key)(P, something);
   - P [is a function](js-text.rofl.md#is_fn);
   - N is P;
2. if all of:
   - [`any_stray`](#any_stray)(`yes`);
   - [`key`](#key)(P, something);
   - [`value`](#value)(P, N);
   - N [is a function](js-text.rofl.md#is_fn).

<a id="class_part"></a>`class_part`(F) if [`class_slot`](js-dataflow.rofl.md#class_slot)(something, P) and [`slot_runs`](#slot_runs)(P, F).

<a id="hands_self"></a>`hands_self`(H, CD) if all of:
  - [`any_stray`](#any_stray)(`yes`);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at some index;
  - T [is the this of](js-text.rofl.md#this_of) M;
  - [`class_slot`](js-dataflow.rofl.md#class_slot)(CD, M);
  - H [is nearest to](#nearest_v) C;
  - unless [`could_enter`](js-named-calls.rofl.md#could_enter)(C, something);
  - unless C [calls the static](js-globals.rofl.md#es_static_call) some key of some name from some release.

> (the same of a call written in a test: it runs only what is there in that test, and not a method of a class nobody makes an object of on its way)

`off_its_test`(C, F) if all of:
  - [`here_only`](#here_only)(C, F, something);
  - [`some_here`](#some_here)(C);
  - unless [`along_here`](#along_here)(C, F).

<a id="here_only"></a>`here_only`(C, F, G) if all of:
  - [`held_by_test`](#held_by_test)(C, G);
  - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F);
  - [`needs_object`](#needs_object)(F, something).

<a id="along_here"></a>`along_here`(C, F) either:

1. if [`here_only`](#here_only)(C, F, something) and [`ran_always`](#ran_always)(F);
2. if all of:
   - [`here_only`](#here_only)(C, F, G);
   - [`way_of`](#way_of)(G, File);
   - [`ran_file`](#ran_file)(F, File);
3. if [`here_only`](#here_only)(C, F, G) and [`ran_near`](#ran_near)(F, G).

<a id="some_here"></a>`some_here`(C) if [`along_here`](#along_here)(C, something).

<a id="along_test"></a>`along_test`(C, F) either:

1. if all of:
   - [`doubted`](#doubted)(C, F, something);
   - H [is nearest to](#nearest_v) a node C;
   - [`ran_always`](#ran_always)(H);
2. if all of:
   - [`doubted`](#doubted)(C, F, G);
   - H [is nearest to](#nearest_v) a node C;
   - [`way_of`](#way_of)(G, File);
   - [`ran_file`](#ran_file)(H, File);
3. if all of:
   - [`doubted`](#doubted)(C, F, G);
   - H [is nearest to](#nearest_v) a node C;
   - [`ran_near`](#ran_near)(H, G).

<a id="doubted"></a>`doubted`(C, F, G) if all of:
  - [`kept_to`](#kept_to)(F, G);
  - [`several_run`](#several_run)(F);
  - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F);
  - some function [is nearest to](#nearest_v) a node C.

<a id="several_run"></a>`several_run`(F) if [`kept_from`](#kept_from)(F, H), [`kept_from`](#kept_from)(F, K), and H differs from K.

<a id="kept_from"></a>`kept_from`(F, H) if all of:
  - [`stays_in`](#stays_in)(F);
  - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F);
  - H [is nearest to](#nearest_v) a node C.

> (`const add = produce((d, n) => ..)`: what a call of the test itself gives back, the test holds, and may run)

<a id="spared"></a>`spared`(C, F) if [`doubted`](#doubted)(C, F, G), [`got_back`](#got_back)(G, H), and [`inside`](#inside)(H, C).

<a id="got_back"></a>`got_back`(G, F) if all of:
  - [`way_of`](#way_of)(G, something);
  - [`held_by_test`](#held_by_test)(C, G);
  - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, H);
  - [`held_out`](#held_out)(H, F).

<a id="held_out"></a>`held_out`(H, F) if all of:
  - [`fn_in`](#fn_in)(F, H);
  - H [gives back](js-text.rofl.md#ret) a node X;
  - X [holds the node](js-dataflow.rofl.md#node_of) F.

<a id="way_of"></a>`way_of`(G, File) either:

1. if [`doubted`](#doubted)(something, something, G) and [`at`](#at)(G, File, something);
2. if [`here_only`](#here_only)(something, something, G) and [`at`](#at)(G, File, something).

> (a test written in another stands on what that one made)

`way_of`(K, File) if [`way_of`](#way_of)(G, File) and [`held_by_test`](#held_by_test)(G, K).

<a id="way_file"></a>`way_file`(File) if [`way_of`](#way_of)(something, File).

> (what every test runs, ran_always, and what those of a file do, ran_file, are never written out test by test: over vscode 14 000 tests by 10 000 functions)

<a id="ran_near"></a>`ran_near`(H, G) either:

1. if [`ran_in`](#ran_in)(H, G);
2. if [`within_way`](#within_way)(G, K) and [`ran_in`](#ran_in)(H, K).

<a id="within_way"></a>`within_way`(G, K) if [`way_of`](#way_of)(G, something), [`held_by_test`](#held_by_test)(G, K), and K differs from G.

> one step: what a function calls, and what is written in it and nobody is seen to run

<a id="leads_fn"></a>`leads_fn`(H, F) either:

1. if [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F) and H [is nearest to](#nearest_v) a node C;
2. if all of:
   - [`term_at`](#term_at)(C, X);
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F);
   - H [is nearest to](#nearest_v) a node X;
3. if all of:
   - [`fn_in`](#fn_in)(F, H);
   - unless [`could_enter`](js-named-calls.rofl.md#could_enter)(something, F);
   - unless [`test_body`](#test_body)(F).

> (told apart: into the code, and into the files of tests)

<a id="leads_code"></a>`leads_code`(H, F) if [`leads_fn`](#leads_fn)(H, F), unless [`in_tests`](#in_tests)(F).

<a id="leads_home"></a>`leads_home`(H, F) if [`leads_fn`](#leads_fn)(H, F) and [`in_tests`](#in_tests)(F).

<a id="fn_in"></a>`fn_in`(F, H) if a node F [is a function](js-text.rofl.md#is_fn) and H [is nearest to](#nearest_v) F.

<a id="in_other"></a>`in_other`(F) if [`fn_in`](#fn_in)(F, something).

<a id="some_test"></a>`some_test`(`yes`) if [`test_body`](#test_body)(something).

> (what is there only once another ran: what is written in it, and the methods of a class whose objects it makes)

<a id="there_by"></a>`there_by`(F, H) either:

1. if [`fn_in`](#fn_in)(F, H);
2. if [`needs_object`](#needs_object)(F, CD) and [`makes_one`](#makes_one)(CD, H).

<a id="needs_maker"></a>`needs_maker`(F) if [`there_by`](#there_by)(F, something).

<a id="needs_object"></a>`needs_object`(M, CD) if all of:
  - [`some_test`](#some_test)(`yes`);
  - a class CD [has the open method](js-dataflow.rofl.md#class_method) M;
  - some node [is the this of](js-text.rofl.md#this_of) M;
  - [`makes_one`](#makes_one)(CD, something);
  - unless M [is a constructor](js-callgraph.rofl.md#ctor_method);
  - unless [`made_free`](#made_free)(CD).

<a id="makes_one"></a>`makes_one`(CD, H) if all of:
  - [`some_test`](#some_test)(`yes`);
  - [`new_of`](js-callgraph.rofl.md#new_of)(C, D) in the flow;
  - a class D [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD;
  - H [is nearest to](#nearest_v) a node C.

<a id="made_free"></a>`made_free`(CD) if all of:
  - [`some_test`](#some_test)(`yes`);
  - [`new_of`](js-callgraph.rofl.md#new_of)(C, D) in the flow;
  - a class D [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD;
  - unless some function [is nearest to](#nearest_v) a node C.

<a id="at_load"></a>`at_load`(F, File) either:

1. if all of:
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F);
   - [`at`](#at)(C, File, something);
   - unless some function [is nearest to](#nearest_v) a node C;
2. if all of:
   - [`of_test_file`](#of_test_file)(F, File);
   - [`holds_tests`](#holds_tests)(File);
   - unless [`in_other`](#in_other)(F);
   - unless [`could_enter`](js-named-calls.rofl.md#could_enter)(something, F);
   - unless [`test_body`](#test_body)(F).

> (a call the walk made up, `cl(X, D)`, stands where X does, or nobody knows where; and a function of a file of tests is met by the tests of another only where that one imports it)

<a id="term_at"></a>`term_at`(N, X) either:

1. if all of:
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(cl(X, D), something);
   - some function [is nearest to](#nearest_v) a node X;
   - N is cl(X, D);
2. if all of:
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(each(X), something);
   - some function [is nearest to](#nearest_v) a node X;
   - N is each(X).

<a id="of_test_file"></a>`of_test_file`(F, File) if all of:
  - [`of_tests_only`](#of_tests_only)(File);
  - [`at`](#at)(F, File, something);
  - F [is a function](js-text.rofl.md#is_fn).

> (and so is a file that only tests import, `signal/index.ts`: in the tests of another file it is not even loaded)

<a id="of_tests_only"></a>`of_tests_only`(File) either:

1. if [`holds_tests`](#holds_tests)(File);
2. if [`pulls_in`](#pulls_in)(something, File), unless [`lib_file`](#lib_file)(File).

<a id="lib_file"></a>`lib_file`(X) if all of:
  - [`pulls_in`](#pulls_in)(X, something);
  - unless [`holds_tests`](#holds_tests)(X);
  - unless [`pulls_in`](#pulls_in)(something, X).

> (and the module a compiler imports by itself wherever there is JSX)

`lib_file`(X) either:

1. if [`some_test`](#some_test)(`yes`) and [`own_runtime`](js-jsx.rofl.md#own_runtime)(X);
2. if all of:
   - [`lib_file`](#lib_file)(Y);
   - [`pulls_in`](#pulls_in)(Y, X);
   - unless [`holds_tests`](#holds_tests)(X).

<a id="any_way"></a>`any_way`(`yes`) if [`way_file`](#way_file)(something).

<a id="pulls_in"></a>`pulls_in`(Y, X) if all of:
  - [`any_way`](#any_way)(`yes`);
  - a file Y [depends on](js-modules.rofl.md#depends) a file X;
  - X differs from Y.

<a id="in_tests"></a>`in_tests`(F) if [`of_test_file`](#of_test_file)(F, something).

<a id="tied"></a>`tied`(File, N) either:

1. if [`way_file`](#way_file)(File) and N is File;
2. if [`tied`](#tied)(File, Y) and [`pulls`](#pulls)(Y, N).

<a id="pulls"></a>`pulls`(Y, X) if all of:
  - [`pulls_in`](#pulls_in)(Y, X);
  - [`of_tests_only`](#of_tests_only)(Y);
  - [`of_tests_only`](#of_tests_only)(X).

<a id="home_fn"></a>`home_fn`(F, File) if [`tied`](#tied)(File, X) and [`of_test_file`](#of_test_file)(F, X).

<a id="met_always"></a>`met_always`(F) either:

1. if all of:
   - [`at_load`](#at_load)(F, File);
   - unless [`of_tests_only`](#of_tests_only)(File);
   - unless [`in_tests`](#in_tests)(F);
2. if all of:
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, F);
   - unless [`at`](#at)(C, something, something);
   - unless [`term_at`](#term_at)(C, something);
   - unless [`in_tests`](#in_tests)(F);
3. if [`ran_always`](#ran_always)(H) and [`leads_code`](#leads_code)(H, F).

<a id="ran_always"></a>`ran_always`(F) either:

1. if [`met_always`](#met_always)(F), unless [`needs_maker`](#needs_maker)(F);
2. if [`met_always`](#met_always)(F), [`there_by`](#there_by)(F, H), and [`ran_always`](#ran_always)(H).

<a id="met_file"></a>`met_file`(F, File) either:

1. if all of:
   - [`tied`](#tied)(File, X);
   - [`at_load`](#at_load)(F, X);
   - unless [`in_tests`](#in_tests)(F);
   - unless [`ran_always`](#ran_always)(F);
2. if all of:
   - [`ran_file`](#ran_file)(H, File);
   - [`leads_code`](#leads_code)(H, F);
   - unless [`ran_always`](#ran_always)(F);
3. if [`tied`](#tied)(File, X), [`at_load`](#at_load)(F, X), and [`home_fn`](#home_fn)(F, File);
4. if all of:
   - [`ran_file`](#ran_file)(H, File);
   - [`leads_home`](#leads_home)(H, F);
   - [`home_fn`](#home_fn)(F, File);
5. if all of:
   - [`ran_always`](#ran_always)(H);
   - [`leads_home`](#leads_home)(H, F);
   - [`home_fn`](#home_fn)(F, File).

<a id="ran_file"></a>`ran_file`(F, File) either:

1. if [`met_file`](#met_file)(F, File), unless [`needs_maker`](#needs_maker)(F);
2. if [`part_met`](#part_met)(F, H, File) and [`ran_always`](#ran_always)(H);
3. if [`part_met`](#part_met)(F, H, File) and [`ran_file`](#ran_file)(H, File).

<a id="part_met"></a>`part_met`(F, H, File) if [`met_file`](#met_file)(F, File) and [`there_by`](#there_by)(F, H).

`ran_file`(F, File) if all of:
  - [`met_unmade`](#met_unmade)(F);
  - [`there_by`](#there_by)(F, H);
  - [`ran_file`](#ran_file)(H, File).

<a id="ran_in"></a>`ran_in`(G, G) if [`way_of`](#way_of)(G, something).

<a id="met_in"></a>`met_in`(F, G) either:

1. if all of:
   - [`ran_in`](#ran_in)(H, G);
   - [`leads_code`](#leads_code)(H, F);
   - unless [`ran_always`](#ran_always)(F);
2. if [`ran_in`](#ran_in)(H, G), [`way_of`](#way_of)(G, File), and [`leads_in`](#leads_in)(H, File, F).

<a id="leads_in"></a>`leads_in`(H, File, F) if [`leads_home`](#leads_home)(H, F) and [`home_fn`](#home_fn)(F, File).

<a id="new_in"></a>`new_in`(F, G) if all of:
  - [`met_in`](#met_in)(F, G);
  - [`way_of`](#way_of)(G, File);
  - unless [`ran_file`](#ran_file)(F, File).

`ran_in`(F, G) either:

1. if [`new_in`](#new_in)(F, G), unless [`needs_maker`](#needs_maker)(F);
2. if [`part_new`](#part_new)(F, G, H) and [`ran_always`](#ran_always)(H);
3. if all of:
   - [`part_new`](#part_new)(F, G, H);
   - [`way_of`](#way_of)(G, File);
   - [`ran_file`](#ran_file)(H, File);
4. if [`part_new`](#part_new)(F, G, H) and [`ran_near`](#ran_near)(H, G).

<a id="part_new"></a>`part_new`(F, G, H) if [`new_in`](#new_in)(F, G) and [`fn_in`](#fn_in)(F, H).

`ran_in`(M, G) either:

1. if [`lacks_one`](#lacks_one)(M, G, CD) and [`made_always`](#made_always)(CD);
2. if all of:
   - [`lacks_one`](#lacks_one)(M, G, CD);
   - [`way_of`](#way_of)(G, File);
   - [`made_file`](#made_file)(CD, File);
3. if [`lacks_one`](#lacks_one)(M, G, CD) and [`one_was_made`](#one_was_made)(CD, G).

<a id="lacks_one"></a>`lacks_one`(M, G, CD) if [`new_in`](#new_in)(M, G) and [`needs_object`](#needs_object)(M, CD).

<a id="one_was_made"></a>`one_was_made`(CD, G) if [`makes_one`](#makes_one)(CD, H) and [`ran_near`](#ran_near)(H, G).

<a id="made_always"></a>`made_always`(CD) if [`makes_one`](#makes_one)(CD, H) and [`ran_always`](#ran_always)(H).

<a id="made_file"></a>`made_file`(CD, File) if [`makes_one`](#makes_one)(CD, H) and [`ran_file`](#ran_file)(H, File).

> (met before the one it is written in ran)

<a id="met_unmade"></a>`met_unmade`(F) if all of:
  - [`met_always`](#met_always)(F);
  - [`needs_maker`](#needs_maker)(F);
  - unless [`ran_always`](#ran_always)(F).

`ran_in`(F, G) either:

1. if [`met_unmade`](#met_unmade)(F), [`there_by`](#there_by)(F, H), and [`ran_in`](#ran_in)(H, G);
2. if all of:
   - [`file_unmade`](#file_unmade)(F, File);
   - [`there_by`](#there_by)(F, H);
   - [`ran_in`](#ran_in)(H, G);
   - [`way_of`](#way_of)(G, File).

<a id="file_unmade"></a>`file_unmade`(F, File) if all of:
  - [`met_file`](#met_file)(F, File);
  - [`needs_maker`](#needs_maker)(F);
  - unless [`ran_file`](#ran_file)(F, File).

