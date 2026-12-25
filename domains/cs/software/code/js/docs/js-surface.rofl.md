---
world: js-surface
books: code, flow, main, tree, value
default: flow
---

# js-surface

> domains/cs/software/code/js/rules/js-surface.rofl — WHAT A FILE OFFERS THE OTHERS (exports, what a call hands a function, the
> nodes that leave their file), as relations of [flow] like any other. There is no book of what crosses files: the
> engine finds that from the rules' keys and reads another file's fact as a lemma where a rule reads it
> (f_surface_is_replaced_by_lemmas_by_keys). A call of a function whose return is its own parameter takes that call's
> argument (`ret_param_at`), not every caller's.

> ---------------------------------------------------------------- what escapes

Reads:

- from js-answers, in the code: [external_call](js-answers.rofl.md#external_call), [may_run](js-answers.rofl.md#may_run), [runs_here](js-answers.rofl.md#runs_here)
- from js-callgraph, in the code: [await_arg](js-callgraph.rofl.md#await_arg), [call_spreads](js-callgraph.rofl.md#call_spreads), [calls_back](js-callgraph.rofl.md#calls_back), [fn_name](js-callgraph.rofl.md#fn_name), [fn_node](js-callgraph.rofl.md#fn_node), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [resolves](js-callgraph.rofl.md#resolves)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body), [caught_here](js-controlflow.rofl.md#caught_here), [guarded](js-controlflow.rofl.md#guarded), [in_fn](js-controlflow.rofl.md#in_fn), [reachable](js-controlflow.rofl.md#reachable), [sync_body](js-controlflow.rofl.md#sync_body)
- from js-controlflow: [executor](js-controlflow.rofl.md#executor), [passes_rejection](js-controlflow.rofl.md#passes_rejection), [reject_origin](js-controlflow.rofl.md#reject_origin), [then_call](js-controlflow.rofl.md#then_call), [throw_origin](js-controlflow.rofl.md#throw_origin)
- from js-dataflow, in the code: [assigned](js-dataflow.rofl.md#assigned), [call_like](js-dataflow.rofl.md#call_like), [computed_key](js-dataflow.rofl.md#computed_key), [corpus_file](js-dataflow.rofl.md#corpus_file), [exports_default](js-dataflow.rofl.md#exports_default), [exports_name](js-dataflow.rofl.md#exports_name), [exports_value](js-dataflow.rofl.md#exports_value), [param_wrap](js-dataflow.rofl.md#param_wrap), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [assign_param](js-dataflow.rofl.md#assign_param), [cjs_exports](js-dataflow.rofl.md#cjs_exports), [entry_misses](js-dataflow.rofl.md#entry_misses), [external_value](js-dataflow.rofl.md#external_value), [inst_of](js-dataflow.rofl.md#inst_of), [isa](js-dataflow.rofl.md#isa), [keyed_put](js-dataflow.rofl.md#keyed_put), [lit_of](js-dataflow.rofl.md#lit_of), [member_value](js-dataflow.rofl.md#member_value), [module_object](js-dataflow.rofl.md#module_object), [next_send](js-dataflow.rofl.md#next_send), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [sub_inst](js-dataflow.rofl.md#sub_inst), [yields](js-dataflow.rofl.md#yields)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-named-calls, in the walk: [param](js-named-calls.rofl.md#param)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [object_of](js-structure.rofl.md#object_of)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from outside these files:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="generator"></a>`generator`
  - <a id="spread_args"></a>`spread_args`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="fn_value"></a>A [function](js-callgraph.rofl.md#fn_node) is a function value.

<a id="handed_out"></a>A node N is handed out either:

1. if N [is exported as](js-dataflow.rofl.md#exports_name) some name from some file;
2. if N [is the default export of](js-dataflow.rofl.md#exports_default) some file;
3. if some file [exports by commonjs](js-dataflow.rofl.md#cjs_exports) N;
4. if [`module_value`](#module_value)(something, N);
5. if all of:
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - C [may run](js-answers.rofl.md#may_run) some function;
   - X [holds the node](js-dataflow.rofl.md#node_of) N;
6. if some function [returns](js-dataflow.rofl.md#returns) a node E and E [holds the node](js-dataflow.rofl.md#node_of) N;
7. if [`gen_ret`](#gen_ret)(something, N);
8. if some function [is sent](js-dataflow.rofl.md#next_send) N;
9. if [`cb_fn`](#cb_fn)(N, something);
10. if all of:
   - an invocation C [calls the library](js-answers.rofl.md#external_call) some module;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - X [holds the node](js-dataflow.rofl.md#node_of) N;
   - N [is a function value](#fn_value);
11. if a node C [is handed out](#handed_out) and [`sub_inst`](js-dataflow.rofl.md#sub_inst)(C, N);
12. if a node C [is handed out](#handed_out) and N [stands for an instance of](js-dataflow.rofl.md#inst_of) C;
13. if a node I [is handed out](#handed_out) and I [stands for an instance of](js-dataflow.rofl.md#inst_of) N;
14. if a node I [is handed out](#handed_out) and [`isa`](js-dataflow.rofl.md#isa)(I, N).

> ... and what an escaping node holds

A node M is handed out either:

1. if a node N [is handed out](#handed_out) and N [holds the node](js-dataflow.rofl.md#node_of) M;
2. if a node O [is handed out](#handed_out) and [the member](js-dataflow.rofl.md#member_value) some key of O holds M;
3. if a node Y [is handed out](#handed_out) and Y [has the element](js-dataflow.rofl.md#array_elem) at some index M;
4. if a node Y [is handed out](#handed_out) and Y [is past a spread](js-dataflow.rofl.md#after_spread) at M;
5. if a node X [is handed out](#handed_out) and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, something, M).

> ... and what an escaping function lets out by a throw: a throw escapes where the way it goes up (the edges
> `thrown_by` follows, without the value) reaches an escaping function. Read as `thrown_by`, each
> of a value's functions up to the top was walked (f_a_catch_read_every_throw_up_to_the_top)

A node V is handed out either:

1. if [`throw_origin`](js-controlflow.rofl.md#throw_origin)(N, V) and [`esc_up`](#esc_up)(N);
2. if [`reject_origin`](js-controlflow.rofl.md#reject_origin)(X, V) and [`esc_up`](#esc_up)(X).

> down from an escaping function along each way a throw goes up, the edge itself unstored

<a id="esc_up"></a>`esc_up`(N) either:

1. if N [is handed out](#handed_out) and N is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`esc_up`](#esc_up)(F);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [ends up running](js-answers.rofl.md#runs_here) N;
   - N [runs its body at once](js-controlflow.rofl.md#sync_body);
   - unless C [is caught here](js-controlflow.rofl.md#caught_here);
3. if all of:
   - [`esc_up`](#esc_up)(F);
   - F [is nearest to](#nearest_v) a node Z;
   - Z [awaits](js-callgraph.rofl.md#await_arg) a node C;
   - C [may run](js-answers.rofl.md#may_run) N;
   - N [is async](js-controlflow.rofl.md#async_body);
   - unless Z [is caught here](js-controlflow.rofl.md#caught_here);
4. if all of:
   - [`esc_up`](#esc_up)(F);
   - F [is async](js-controlflow.rofl.md#async_body);
   - F [returns](js-dataflow.rofl.md#returns) a node C;
   - C [may run](js-answers.rofl.md#may_run) N;
   - N [is async](js-controlflow.rofl.md#async_body);
5. if all of:
   - [`esc_up`](#esc_up)(F);
   - F [is nearest to](#nearest_v) a node Z;
   - Z [awaits](js-callgraph.rofl.md#await_arg) N;
   - unless Z [is caught here](js-controlflow.rofl.md#caught_here);
6. if all of:
   - [`esc_up`](#esc_up)(F);
   - F [is async](js-controlflow.rofl.md#async_body);
   - F [returns](js-dataflow.rofl.md#returns) N;
7. if [`esc_up`](#esc_up)(X) and [`executor`](js-controlflow.rofl.md#executor)(X, N);
8. if all of:
   - [`esc_up`](#esc_up)(X);
   - an invocation X [may run](js-answers.rofl.md#may_run) N;
   - N [is async](js-controlflow.rofl.md#async_body);
9. if all of:
   - [`esc_up`](#esc_up)(X);
   - an invocation X [may run](js-answers.rofl.md#may_run) G;
   - G [runs its body at once](js-controlflow.rofl.md#sync_body);
   - G [returns](js-dataflow.rofl.md#returns) N;
10. if [`esc_up`](#esc_up)(X) and [`passes_rejection`](js-controlflow.rofl.md#passes_rejection)(X, N);
11. if all of:
   - [`esc_up`](#esc_up)(X);
   - an invocation X [calls a then](js-controlflow.rofl.md#then_call) on some node some key;
   - X [calls back](js-callgraph.rofl.md#calls_back) N `later`.

A node is handed out if a node G [is handed out](#handed_out) and G [yields](js-dataflow.rofl.md#yields) it.

> ---------------------------------------------------------------- a function as a value
> `fn_node`, `fn_name` and `in_fn` are syntax and are negated below the flow, so a function read as a VALUE is asked
> in [flow]: `fn_value`, `fn_label`, `fn_nested`.

`fn_value` of A is read through its rules and never stored.

<a id="fn_label"></a>`fn_label`(F, X) if F [answers to](js-callgraph.rofl.md#fn_name) a name X.

<a id="fn_nested"></a>`fn_nested`(a [function](js-callgraph.rofl.md#fn_node) F) if F [is inside a function](js-controlflow.rofl.md#in_fn).

> ---------------------------------------------------------------- exports, by the module's path

<a id="export_lit"></a>`export_lit`(File, Name, V) if [`exports_value`](js-dataflow.rofl.md#exports_value)(X, Name, File) and a node X [holds the literal](js-dataflow.rofl.md#lit_of) V.

<a id="module_value"></a>`module_value`(File, P) if File [is in the corpus](js-dataflow.rofl.md#corpus_file) and a node P [is the module object of](js-dataflow.rofl.md#module_object) File.

> ---------------------------------------------------------------- what a call hands its callee
> a view: stored, it was input_lit of the parameter again, row for row, the widest pair of relations over whole vscode

`handed_lit` of A, B and C is read through its rules and never stored.

`called_fn` of A is read through its rules and never stored.

<a id="called_fn"></a>`called_fn`(F) if some invocation [may run](js-answers.rofl.md#may_run) F.

> how many arguments a call hands over, where it is known (no spread): a parameter past them is `undefined`

`arg_given` of A is read through its rules and never stored.

In the code:

<a id="arg_given"></a>`arg_given`(C) if an invocation C [is given](js-structure.rofl.md#argument_at) at some index some node.

<a id="arg_count"></a>An invocation C has the number of arguments E either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, something) in the value;
   - E is 0;
   - unless [`arg_given`](#arg_given)(C);
2. if all of:
   - C [is given](js-structure.rofl.md#argument_at) at an index I some node;
   - E is I + 1;
   - unless C [is given](js-structure.rofl.md#argument_at) at E some node;
   - unless [`call_spreads`](js-callgraph.rofl.md#call_spreads)(C).

In the flow:

<a id="handed_short"></a>`handed_short`(F, N) if a call C [resolves to](js-callgraph.rofl.md#resolves) F and C [has the number of arguments](#arg_count) N.

A node may be as `lit` `undefined` if all of:
  - [`handed_short`](#handed_short)(F, N);
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - I >= N;
  - F [uses](js-dataflow.rofl.md#param_use) Name at it;
  - unless [`entry_misses`](js-dataflow.rofl.md#entry_misses)(F, Name, it);
  - unless [`param_wrap`](js-dataflow.rofl.md#param_wrap)(F, I, something, something).

In the code:

<a id="reached_unguarded"></a>F is reached unguarded if an invocation C [may run](js-answers.rofl.md#may_run) F, unless C [is guarded](js-controlflow.rofl.md#guarded).

F is reachable either:

1. if an invocation C [may run](js-answers.rofl.md#may_run) F and C neither [is guarded](js-controlflow.rofl.md#guarded) nor [is inside a function](js-controlflow.rofl.md#in_fn);
2. if all of:
   - G [is reachable](js-controlflow.rofl.md#reachable);
   - G [is nearest to](#nearest_v) a node C;
   - C [may run](js-answers.rofl.md#may_run) F;
   - unless C [is guarded](js-controlflow.rofl.md#guarded).

> a function handed to an external call is called back by code the corpus cannot see
> (the calls' arguments first, a relation of their own: node_of is a view, and read twice in one rule it was
> unfolded into 36 copies that each walked back from every new node_of row; vscode/src/vs/base 347 M steps)

In the flow:

<a id="cb_call"></a>`cb_call`(C, Spec) if all of:
  - a node X [comes out of](js-dataflow.rofl.md#external_value) a module Spec;
  - a node G [holds the node](js-dataflow.rofl.md#node_of) X;
  - [`callee`](js-jsx.rofl.md#callee)(C, G) in the value.

<a id="cb_arg"></a>`cb_arg`(X, Spec) if all of:
  - [`cb_call`](#cb_call)(C, Spec);
  - an invocation C [is a call](js-dataflow.rofl.md#call_like);
  - [`nth`](#nth)(C, something, X);
  - unless [`spread_args`](#spread_args)(C, something, X).

<a id="cb_fn"></a>`cb_fn`(F, Spec) if all of:
  - [`cb_arg`](#cb_arg)(X, Spec);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](#fn_value).

> ---------------------------------------------------------------- what a call gets back
> A return that is the function's own parameter, read as nothing else: a plain identifier parameter, never assigned,
> not redeclared where it is read. Its value at a call is that call's argument; the other returns are the summary.

<a id="param_assigned"></a>`param_assigned`(F, Name) if X [is written into a parameter of](js-dataflow.rofl.md#assign_param) F, and X [is written by](js-dataflow.rofl.md#assigned) some target and Name value some node in some file.

> A generator's call is a generator object (domains/cs/software/code/js/rules/js-dataflow.rofl, `gen_of`): its `return` is what `yield*` gets, not
> what the call is.

<a id="call_returns"></a>F returns to its call E if F [returns](js-dataflow.rofl.md#returns) E, unless [`generator`](#generator)(F).

<a id="param_read"></a>F reads the parameter at an index I a node E if all of:
  - F [uses](js-dataflow.rofl.md#param_use) Name at E;
  - F [takes](js-dataflow.rofl.md#param_of) Name at I;
  - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
  - [`parent`](#parent)(F, P);
  - [`binds`](js-walk.rofl.md#binds)(P, something) in the value;
  - unless [`param_assigned`](#param_assigned)(F, Name);
  - unless E [sees](js-dataflow.rofl.md#sees_binder) some declarator.

> a function that may end without a value: its body may complete normally (`completes_abruptly` names those that
> cannot), or a `return` has no argument. Its call is `undefined` there; a constructor's `new` is the instance.

<a id="gen_ret"></a>`gen_ret`(F, N) if all of:
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`generator`](#generator)(F);
  - E [holds the node](js-dataflow.rofl.md#node_of) N.

<a id="gen_rlit"></a>`gen_rlit`(F, V) if all of:
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`generator`](#generator)(F);
  - E [holds the literal](js-dataflow.rofl.md#lit_of) V.

> ---------------------------------------------------------------- what a call writes
> `o[k] = v` with k and v the function's own parameters (`on(name, handler)`): at a call, THAT call's value under
> THAT call's key, not every value under every key.

<a id="store_pkey"></a>`store_pkey`(F, J, I, X) if all of:
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) Q;
  - F [reads the parameter](#param_read) at an index J Q;
  - F [reads the parameter](#param_read) at an index I a node V.

<a id="store_sym"></a>`store_sym`(X) if [`store_pkey`](#store_pkey)(something, something, something, X).

<a id="store_pkey_obj"></a>`store_pkey_obj`(F, J, I, O) if all of:
  - [`store_pkey`](#store_pkey)(F, J, I, X);
  - [`assign`](#assign)(X, L, something);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - Obj [holds the node](js-dataflow.rofl.md#node_of) O.

`mwrite`(O, K, X) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`store_pkey_obj`](#store_pkey_obj)(F, J, I, O);
  - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index J;
  - B [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

> every value the function's returns may be, whoever called it: the iterator protocol and `yield*` read this

<a id="ret_node_any"></a>`ret_node_any`(F, N) if [`gen_ret`](#gen_ret)(F, N).

`imports` lists:

| book | book |
|---|---|
| `flow` | `code` |
| `code` | `flow` |
| `audit` | `flow` |

