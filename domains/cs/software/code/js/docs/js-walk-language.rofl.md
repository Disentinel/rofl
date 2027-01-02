---
world: js-walk-language
books: code, execution, flow, main, tree, value, walk
default: walk
---

# js-walk-language

> js-walk-language.rofl — WHAT THE LANGUAGE AND ITS HOST DO WITH A VALUE, one step each, for the walk of values (js-walk.rofl): what a promise
> settles to, what a handler is given of a rejection, what an error holds, what `this` is in a function the host runs, the
> place of an element, what a generator is sent. Checked against V8 by the world js_v8 (examples/checks/v8).
> 
>   fulfils(C, X)        the promise made at C is settled with X
>   rejects_at(U, X, V)  U, in a handler or a catch, is the V thrown, by way of the call or promise X
>   worth(E, V)          E is the literal V by what the language does there, though no expression writes it
>   lists(X, A)          X is the list written at A, by the names alone
>   lv(V)                a value of the host that no expression writes: the literal V

> A PROMISE MADE BY HAND. `new Promise((ok) => setTimeout(() => ok(v)))` is worth v, for the call that made it

Reads:

- from js-answers, in the code: [unsure](js-answers.rofl.md#unsure)
- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be), [value_asked](js-api-effects.rofl.md#value_asked)
- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [await_arg](js-callgraph.rofl.md#await_arg), [callback_site](js-callgraph.rofl.md#callback_site), [fn_node](js-callgraph.rofl.md#fn_node), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs), [type_word](js-callgraph.rofl.md#type_word)
- from js-callgraph, in the flow: [call_open](js-callgraph.rofl.md#call_open), [member_call](js-callgraph.rofl.md#member_call)
- from js-concat, in the code: [plus_operand](js-concat.rofl.md#plus_operand)
- from js-concat, in the flow: [composed](js-concat.rofl.md#composed), [concat_wanted](js-concat.rofl.md#concat_wanted), [may_be_form](js-concat.rofl.md#may_be_form), [may_be_text](js-concat.rofl.md#may_be_text), [parts](js-concat.rofl.md#parts)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked), [gives_list](js-concurrency.rofl.md#gives_list)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [sync_body](js-controlflow.rofl.md#sync_body), [try_walk](js-controlflow.rofl.md#try_walk)
- from js-controlflow, in the flow: [rejected_need](js-controlflow.rofl.md#rejected_need), [then_call](js-controlflow.rofl.md#then_call), [thrown_need](js-controlflow.rofl.md#thrown_need)
- from js-dataflow, in the code: [bare_binder](js-dataflow.rofl.md#bare_binder), [bin_op](js-dataflow.rofl.md#bin_op), [binder](js-dataflow.rofl.md#binder), [binder_read](js-dataflow.rofl.md#binder_read), [binds_name](js-dataflow.rofl.md#binds_name), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [fixed_read](js-dataflow.rofl.md#fixed_read), [free_global](js-dataflow.rofl.md#free_global), [holds_break](js-dataflow.rofl.md#holds_break), [ident_in](js-dataflow.rofl.md#ident_in), [interpolated](js-dataflow.rofl.md#interpolated), [obj_lit](js-dataflow.rofl.md#obj_lit), [obj_method](js-dataflow.rofl.md#obj_method), [obj_prop](js-dataflow.rofl.md#obj_prop), [own_name](js-dataflow.rofl.md#own_name), [param_wrap](js-dataflow.rofl.md#param_wrap), [pat_computed](js-dataflow.rofl.md#pat_computed), [pat_default](js-dataflow.rofl.md#pat_default), [pat_in](js-dataflow.rofl.md#pat_in), [pat_local](js-dataflow.rofl.md#pat_local), [pattern_source](js-dataflow.rofl.md#pattern_source), [pattern_takes](js-dataflow.rofl.md#pattern_takes), [private_binds](js-dataflow.rofl.md#private_binds), [rest_at](js-dataflow.rofl.md#rest_at), [sees_binder](js-dataflow.rofl.md#sees_binder), [sw_case](js-dataflow.rofl.md#sw_case), [symbol_ref](js-dataflow.rofl.md#symbol_ref), [un_op](js-dataflow.rofl.md#un_op), [yield_back](js-dataflow.rofl.md#yield_back)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_lit](js-dataflow.rofl.md#arg_lit), [arg_node](js-dataflow.rofl.md#arg_node), [array_elem](js-dataflow.rofl.md#array_elem), [both_arms](js-dataflow.rofl.md#both_arms), [catch_of](js-dataflow.rofl.md#catch_of), [catch_param](js-dataflow.rofl.md#catch_param), [class_like](js-dataflow.rofl.md#class_like), [converts](js-dataflow.rofl.md#converts), [decl_value](js-dataflow.rofl.md#decl_value), [delegates](js-dataflow.rofl.md#delegates), [elem_at](js-dataflow.rofl.md#elem_at), [entry_of](js-dataflow.rofl.md#entry_of), [ext_call](js-dataflow.rofl.md#ext_call), [external_value](js-dataflow.rofl.md#external_value), [gen_of](js-dataflow.rofl.md#gen_of), [host_src](js-dataflow.rofl.md#host_src), [keyed_on](js-dataflow.rofl.md#keyed_on), [keyed_put](js-dataflow.rofl.md#keyed_put), [lit_of](js-dataflow.rofl.md#lit_of), [member_key](js-dataflow.rofl.md#member_key), [mwrite_sum](js-dataflow.rofl.md#mwrite_sum), [next_send](js-dataflow.rofl.md#next_send), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [own_ctor](js-dataflow.rofl.md#own_ctor), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [returns](js-dataflow.rofl.md#returns), [super_of](js-dataflow.rofl.md#super_of), [thrown_in](js-dataflow.rofl.md#thrown_in), [write_misses](js-dataflow.rofl.md#write_misses), [write_of](js-dataflow.rofl.md#write_of), [yields](js-dataflow.rofl.md#yields)
- from js-dataflow, in the main: [keyed_store](js-dataflow.rofl.md#keyed_store), [reorders](js-dataflow.rofl.md#reorders)
- from js-effects, in the execution: [coerces](js-effects.rofl.md#coerces)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [compares](js-guards.rofl.md#compares), [defaulted](js-guards.rofl.md#defaulted), [leads_on](js-guards.rofl.md#leads_on), [unsaid](js-guards.rofl.md#unsaid), [written](js-guards.rofl.md#written)
- from js-guards, in the main: [either](js-guards.rofl.md#either)
- from js-host, in the code: [host_global_call](js-host.rofl.md#host_global_call)
- from js-host, in the flow: [builtin_member](js-host.rofl.md#builtin_member)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [result](js-jsx.rofl.md#result), [spread](js-jsx.rofl.md#spread)
- from js-libraries: [same](js-libraries.rofl.md#same)
- from js-named-calls, in the main: [place_no](js-named-calls.rofl.md#place_no)
- from js-named-calls: [asker](js-named-calls.rofl.md#asker), [at_obj](js-named-calls.rofl.md#at_obj), [binds_fn](js-named-calls.rofl.md#binds_fn), [bound](js-named-calls.rofl.md#bound), [class_k](js-named-calls.rofl.md#class_k), [getter](js-named-calls.rofl.md#getter), [given_this](js-named-calls.rofl.md#given_this), [inst](js-named-calls.rofl.md#inst), [invokes](js-named-calls.rofl.md#invokes), [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param), [rd_in](js-named-calls.rofl.md#rd_in), [thing](js-named-calls.rofl.md#thing), [value_end](js-named-calls.rofl.md#value_end), [value_of](js-named-calls.rofl.md#value_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [fn_class](js-prototypes.rofl.md#fn_class), [in_class](js-prototypes.rofl.md#in_class), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-races, in the late: [said](js-races.rofl.md#said)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [key_index](js-structure.rofl.md#key_index), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [open_write](js-structure.rofl.md#open_write), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [call_returns](js-surface.rofl.md#call_returns), [handed_out](js-surface.rofl.md#handed_out)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [is_fn](js-text.rofl.md#is_fn), [loop_decl](js-text.rofl.md#loop_decl), [ret](js-text.rofl.md#ret), [supm](js-text.rofl.md#supm), [this_of](js-text.rofl.md#this_of), [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_pdef](js-text.rofl.md#x_pdef)
- from js-walk: [binds](js-walk.rofl.md#binds), [brings](js-walk.rofl.md#brings), [hruns](js-walk.rofl.md#hruns), [no_object](js-walk.rofl.md#no_object)
- from js-walk-closures: [captures](js-walk-closures.rofl.md#captures), [captures_this](js-walk-closures.rofl.md#captures_this)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-lists: [given_list](js-walk-lists.rofl.md#given_list)
- from js-walk-literals: [builds](js-walk-literals.rofl.md#builds), [has_ctor](js-walk-literals.rofl.md#has_ctor), [ret_lit](js-walk-literals.rofl.md#ret_lit)
- from js-walk-objects: [asked_lit](js-walk-objects.rofl.md#asked_lit), [class_of](js-walk-objects.rofl.md#class_of), [look](js-walk-objects.rofl.md#look), [obj_new](js-walk-objects.rofl.md#obj_new), [out](js-walk-objects.rofl.md#out), [super_in](js-walk-objects.rofl.md#super_in)
- from js-walk-questions: [below_k](js-walk-questions.rofl.md#below_k), [does_few](js-walk-questions.rofl.md#does_few), [does_full](js-walk-questions.rofl.md#does_full), [does_lit](js-walk-questions.rofl.md#does_lit), [j_at](js-walk-questions.rofl.md#j_at), [j_tok](js-walk-questions.rofl.md#j_tok), [jobs_few](js-walk-questions.rofl.md#jobs_few), [leads](js-walk-questions.rofl.md#leads), [open](js-walk-questions.rofl.md#open), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner), [via](js-walk-sources.rofl.md#via)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at), [node_at](js-walk-values.rofl.md#node_at)
- from js-walk-values: [asks_what](js-walk-values.rofl.md#asks_what), [j_what](js-walk-values.rofl.md#j_what), [lit_k](js-walk-values.rofl.md#lit_k), [lit_tok](js-walk-values.rofl.md#lit_tok)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="host_passes"></a>`host_passes`
  - <a id="host_returns"></a>`host_returns`
  - <a id="lib_instance_member"></a>`lib_instance_member`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="extends"></a>`extends`
  - <a id="generator"></a>`generator`
  - <a id="iterates"></a>`iterates`
  - <a id="key_expr"></a>`key_expr`
  - <a id="literal"></a>`literal`
  - <a id="optional"></a>`optional`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="ref"></a>`ref`
  - <a id="regexp"></a>`regexp`
  - <a id="repeats"></a>`repeats`
  - <a id="rest_elems"></a>`rest_elems`
  - <a id="rest_props"></a>`rest_props`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="spread_props"></a>`spread_props`
  - <a id="super"></a>`super`
  - <a id="template"></a>`template`
  - <a id="template_part"></a>`template_part`
  - <a id="tries"></a>`tries`
  - <a id="unary"></a>`unary`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- An invocation calls what is at a node F if [`reflected`](#reflected)(it, F).
- A key K is asked for if [`stream_does`](#stream_does)(something, K, something).

<a id="fulfils"></a>`fulfils`(C, X) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, E);
  - E [takes](js-dataflow.rofl.md#param_of) Name at 0;
  - E [uses](js-dataflow.rofl.md#param_use) Name at a node N;
  - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

> `const { promise, resolve } = Promise.withResolvers()`, `const d = Promise.withResolvers()`

`fulfils`(T, X) either:

1. if all of:
   - [`pair_of`](#pair_of)(P, something);
   - [`pattern_prop`](#pattern_prop)(P, "promise", T);
   - [`pattern_prop`](#pattern_prop)(P, "resolve", R);
   - [`names_a_use`](#names_a_use)(R, N);
   - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
2. if all of:
   - [`pair_held`](#pair_held)(D, T, "promise");
   - [`pair_held`](#pair_held)(D, M, "resolve");
   - [`callee`](js-jsx.rofl.md#callee)(S, M) in the value;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

<a id="pair_of"></a>`pair_of`(P, C) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "withResolvers" and [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is C.

<a id="pair_held"></a>`pair_held`(D, N, K) if all of:
  - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "withResolvers";
  - D [takes its value from](js-dataflow.rofl.md#decl_value) C;
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node N [names the key](js-structure.rofl.md#prop_name) of O a key K.

<a id="names_a_use"></a>`names_a_use`(T, N) if a node D [binds in its pattern](js-dataflow.rofl.md#pat_local) L at a node T in File and D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node N.

`hands_q`(C, X) if [`fulfils`](#fulfils)(C, X), unless [`by_caller`](#by_caller)(C, X).

> (a promise a function gives back is worth X for each caller by itself: `src`)

<a id="by_caller"></a>`by_caller`(C, X) if [`fulfils`](#fulfils)(C, X) and [`ret_lit`](js-walk-literals.rofl.md#ret_lit)(something, C).

<a id="src"></a>A place is filled from a node X if it [is filled from](#src) a node C and [`fulfils`](#fulfils)(C, X).

> `await Promise.all(xs)` is xs with every element waited for; `race` and `any` are one of them

`same`(C, X) if [`x_comb`](js-text.rofl.md#x_comb)(C, "all") and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

A node is asked at(`each`, to(a node C)) if [`one_settles`](#one_settles)(C, it) and C [is asked something](js-walk-effects.rofl.md#busy).

`asker`(C) if [`one_settles`](#one_settles)(C, something).

<a id="one_settles"></a>`one_settles`(C, X) if [`races`](#races)(C, X), unless [`array`](#array)(X).

> (where the promises are written in sight the call is each of them, so that `return Promise.race([p, late])` gives each caller its own p)

A node is the value of a node X if [`x_comb`](js-text.rofl.md#x_comb)(it, "resolve") and it [passes](js-dataflow.rofl.md#arg_at) X at 0.

In the flow:

A node may be as `node` it if [`x_comb`](js-text.rofl.md#x_comb)(it, "resolve").

In the walk:

A node is the value of a node E if all of:
  - [`races`](#races)(it, X);
  - [`array`](#array)(X);
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at an index I E;
  - unless [`spread_elems`](#spread_elems)(X, I, E).

<a id="races"></a>`races`(C, X) if [`x_comb`](js-text.rofl.md#x_comb)(C, "race" or "any") and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

> WHAT A `catch (e)` AROUND A CALL CATCHES: the value rejected or thrown (what `p.catch((e) => ..)` is given: js-walk-forms.rofl, `rejected`). Where that value is a parameter of the function called, it is the argument of this call

<a id="rejects_at"></a>`rejects_at`(P, X, V) either:

1. if all of:
   - [the catch](js-dataflow.rofl.md#catch_of) of a node T is H;
   - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
   - T [holds within its try](js-controlflow.rofl.md#try_walk) Y;
   - Y [awaits](js-callgraph.rofl.md#await_arg) a node X;
   - [`rejected_need`](js-controlflow.rofl.md#rejected_need)(X, V);
2. if all of:
   - [the catch](js-dataflow.rofl.md#catch_of) of a node T is H;
   - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
   - T [holds within its try](js-controlflow.rofl.md#try_walk) X;
   - X [runs the function](js-callgraph.rofl.md#runs) G;
   - G [runs its body at once](js-controlflow.rofl.md#sync_body);
   - [`thrown_need`](js-controlflow.rofl.md#thrown_need)(G, V);
3. if all of:
   - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
   - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
   - T [throws](js-dataflow.rofl.md#thrown_in) a node X;
   - V is X.

A node is the value of a node P if all of:
  - [the param](js-dataflow.rofl.md#catch_param) of H is P;
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - [`at`](#at)(P, F, something);
  - it [reads](js-dataflow.rofl.md#ident_in) Name in a file F;
  - it differs from P;
  - [`inside`](#inside)(H, it);
  - [`rejects_at`](#rejects_at)(P, something, something).

<a id="handed_there"></a>`handed_there`(X, V, Y) if all of:
  - [`rejects_at`](#rejects_at)(something, X, V);
  - a call X [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node V;
  - X [passes](js-dataflow.rofl.md#arg_at) a node Y at I.

<a id="by_this_call"></a>`by_this_call`(X, V) if [`handed_there`](#handed_there)(X, V, something).

A node

- is the value of a node V if [`rejects_at`](#rejects_at)(it, X, V), unless [`by_this_call`](#by_this_call)(X, V).
- is the value of a node Y if [`rejects_at`](#rejects_at)(it, X, V) and [`handed_there`](#handed_there)(X, V, Y).

> AN ERROR OF THE LANGUAGE holds its message, its cause and its name

`error_name` includes "Error", "TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError".

<a id="error_made"></a>`error_made`(E, Name) either:

1. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
   - [`error_name`](#error_name)(Name);
2. if all of:
   - [`call`](#call)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
   - [`error_name`](#error_name)(Name).

`has`(E, N, M) either:

1. if all of:
   - [`error_made`](#error_made)(E, something);
   - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node M at 0;
   - N is "message";
2. if [`error_made`](#error_made)(E, Name), N is "name", and M is lv(Name);
3. if all of:
   - [`error_made`](#error_made)(E, something);
   - an invocation E [is handed](js-dataflow.rofl.md#arg_node) at 1 a node L;
   - [`has`](js-jsx.rofl.md#has)(L, "cause", M);
   - N is "cause".

In the flow:

Lv(Name) may be as `lit` Name if [`error_name`](#error_name)(Name).

Declared as facts:

- <a id="error_name"></a>`error_name` — rows in this file

> of a class that stands on one, `class Lost extends Error { constructor(m) { super(m) } }`

In the walk:

<a id="error_class"></a>`error_class`(CD) if all of:
  - [`extends`](#extends)(CD, S);
  - a node S [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`error_name`](#error_name)(Name).

<a id="kept"></a>A class keeps "message" and M if all of:
  - [`error_class`](#error_class)(it);
  - it [has its own constructor](js-dataflow.rofl.md#own_ctor) F;
  - [`super_call`](#super_call)(F, S);
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) M at 0.

<a id="super_call"></a>`super_call`(F, S) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
  - [`super`](#super)(N);
  - F [is nearest to](#nearest_v) a node S.

`has`(E, "message", M) if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
  - [`error_class`](#error_class)(CD);
  - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node M at 0;
  - unless [`has_ctor`](js-walk-literals.rofl.md#has_ctor)(CD).

> `this` SAID BY HAND, beside js-named-calls.rofl: a call of `f.bind(o)` hands o, as `f.call(o)` does; `xs.map(f, o)` runs f with it; and
> `Reflect.apply(f, o, xs)` is `f.apply(o, xs)`

`hangs`(C, O, W) if all of:
  - [`via`](js-walk-sources.rofl.md#via)(F, -1, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - a node B [is asked](js-bundles.rofl.md#does) run(C);
  - [`binds_fn`](js-named-calls.rofl.md#binds_fn)(B, X, something);
  - B [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - unless [`bound_before`](#bound_before)(X).

<a id="bound_before"></a>`bound_before`(F) either:

1. if [`binds_fn`](js-named-calls.rofl.md#binds_fn)(F, something, something);
2. if F [is the value of](js-bundles.rofl.md#takes) a node X and [`bound_before`](#bound_before)(X).

`put_at`(F, O) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, 0, F);
  - [`given_this`](js-named-calls.rofl.md#given_this)(F);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
  - [`hands_this`](#hands_this)(K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 1.

`hands_this` includes "forEach", "map", "filter", "some", "every", "find", "findIndex", "findLast", "findLastIndex", "flatMap".

<a id="reflected"></a>`reflected`(C, F) if a call C [calls the static](js-globals.rofl.md#es_static_call) "apply" of "Reflect" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node F at 0.

An invocation C gets at an index N a node O either:

1. if all of:
   - [`reflected`](#reflected)(C, something);
   - C [passes](js-dataflow.rofl.md#arg_at) O at 1;
   - N is -1;
2. if all of:
   - [`reflected`](#reflected)(C, something);
   - C [is handed](js-dataflow.rofl.md#arg_node) at 2 a node R;
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(R, N, O) in the walk.

Declared as facts:

- <a id="hands_this"></a>`hands_this` — rows in this file

> THE PLACE OF AN ELEMENT, `xs.map((x, i) => ..)`: of a list written in sight, its places; of any other, a number no text says

<a id="worth"></a>`worth`(U, I) if all of:
  - [`place_used`](#place_used)(U, X);
  - [`lists`](#lists)(X, Y);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(Y, I, something) in the walk.

`unsaid`(U), in the walk if [`place_used`](#place_used)(U, X), unless [`in_sight_whole`](#in_sight_whole)(X).

<a id="place_used"></a>`place_used`(U, X) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`host_passes`](#host_passes)(`array`, K, I, `index`);
  - C [is handed](js-dataflow.rofl.md#arg_node) at 0 a node F;
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

<a id="in_sight_whole"></a>`in_sight_whole`(X) if [`lists`](#lists)(X, Y), unless [`grows`](#grows)(Y).

<a id="grows"></a>`grows`(Y) either:

1. if [`spread_elems`](#spread_elems)(Y, something, something);
2. if all of:
   - [`lists`](#lists)(X, Y);
   - some invocation [calls a member](js-callgraph.rofl.md#member_call) of a node X a key P;
   - [`adds`](js-text.rofl.md#adds)(P, something).

<a id="lists"></a>`lists`(X, Y) if a node X [holds the node](js-dataflow.rofl.md#node_of) Y and [`array`](#array)(Y).

> A GENERATOR IS SENT what the next `next` is handed: `const got = yield x`

A node is the value of a node V if all of:
  - G [is sent](js-dataflow.rofl.md#next_send) V;
  - G [is nearest to](#nearest_v) it;
  - [`yield_back`](js-dataflow.rofl.md#yield_back)(it).

> WHAT IS WALKED BY A LOOP, a spread or a pattern: an object with `[Symbol.iterator]` gives what its generator yields, or the `value` of each
> step its `next` gives back. `ei(J)`: J of each thing it gives; `nx(J)`: of the `value` of a step
> (`yield* inner()`: a loop over the outer one gets what the inner one yields)

A node

- is an element of a node E if all of:
  - [`loop_decl`](js-text.rofl.md#loop_decl)(D, something);
  - a node D [takes its value from](js-dataflow.rofl.md#decl_value) E;
  - [`delegates`](js-dataflow.rofl.md#delegates)(something, E) in the value;
  - D [declares without a value](js-dataflow.rofl.md#bare_binder) N in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) N in File at it.
- is asked at(`each`, J) if all of:
  - a node C [is asked](js-bundles.rofl.md#does) at(`each`, J);
  - C [makes a generator of](js-dataflow.rofl.md#gen_of) F;
  - F [yields](js-dataflow.rofl.md#yields) it;
  - [`delegates`](js-dataflow.rofl.md#delegates)(something, it) in the value.
- is an element of a node X if all of:
  - [`pattern_elem`](#pattern_elem)(P, something, it);
  - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is X;
  - X [makes a generator of](js-dataflow.rofl.md#gen_of) some function.

`has`(O, N, M) either:

1. if all of:
   - [`obj_method`](js-dataflow.rofl.md#obj_method)(O, M);
   - [`of_iterator`](#of_iterator)(M);
   - N is `symbol_iterator`;
2. if all of:
   - O [has the property](js-dataflow.rofl.md#obj_prop) P holding M;
   - [`of_iterator`](#of_iterator)(P);
   - N is `symbol_iterator`.

A class holds for its objects `symbol_iterator` and M if it [has the open method](js-dataflow.rofl.md#class_method) M and [`of_iterator`](#of_iterator)(M).

<a id="of_iterator"></a>`of_iterator`(M) if [`key_expr`](#key_expr)(M, E) and a node E [is the well known symbol](js-dataflow.rofl.md#symbol_ref) `symbol_iterator`.

A node is asked back(ei(J)) if [`asked`](js-concurrency.rofl.md#asked)(O, `each`, J) in the walk and [`has`](js-jsx.rofl.md#has)(O, `symbol_iterator`, it).

`need`(O, `symbol_iterator`, back(ei(J))) if [`need`](js-named-calls.rofl.md#need)(O, `each`, J) and [`walks_itself`](#walks_itself)(O).

<a id="walks_itself"></a>`walks_itself`(O) either:

1. if an object O [is made of](js-walk-objects.rofl.md#class_of) a class CD and [`class_k`](js-named-calls.rofl.md#class_k)(CD, `symbol_iterator`);
2. if [`below_k`](js-walk-questions.rofl.md#below_k)(CD, `symbol_iterator`) and O is any(CD).

`class_k`(CD, `each`) if [`class_k`](js-named-calls.rofl.md#class_k)(CD, `symbol_iterator`).

<a id="ei_of"></a>`ei_of`(J) either:

1. if [`asked`](js-concurrency.rofl.md#asked)(O, `each`, J) in the walk and [`has`](js-jsx.rofl.md#has)(O, `symbol_iterator`, something);
2. if [`need`](js-named-calls.rofl.md#need)(O, `each`, J) and [`walks_itself`](#walks_itself)(O).

Ei(J) hands on at(`each`, J) if [`ei_of`](#ei_of)(J).

`plain_t`(ei(J)) if [`ei_of`](#ei_of)(J).

`direct`(ei(J)), in the walk if [`ei_of`](#ei_of)(J).

A node is asked at("next", back(nx(J))) if [`asked`](js-concurrency.rofl.md#asked)(it, `each`, J) in the walk and [`has`](js-jsx.rofl.md#has)(it, "next", something).

Nx(J) hands on at("value", J) if [`asked`](js-concurrency.rofl.md#asked)(L, `each`, J) in the walk and [`has`](js-jsx.rofl.md#has)(L, "next", something).

`plain_t`(nx(J)) if [`asked`](js-concurrency.rofl.md#asked)(L, `each`, J) in the walk and [`has`](js-jsx.rofl.md#has)(L, "next", something).

> `p.then(f)` is worth what f gives back, `p.finally(f)` what p is; `p.catch(h)` what h gives back, or p unless p was refused (`kept_value`, js-walk-throws.rofl)

A node M is the value of a node E either:

1. if all of:
   - M [calls a then](js-controlflow.rofl.md#then_call) on some node a key K;
   - K differs from "finally";
   - [`arg_node`](js-dataflow.rofl.md#arg_node)(M, something, H) in the code;
   - H [gives back](js-text.rofl.md#ret) E;
2. if M [calls a then](js-controlflow.rofl.md#then_call) on E "finally".

> `super.k` read in a method, or `super.m()` given back: the base's own, on the same object

<a id="of"></a>An object is asked of the object ret(M2) and J if it [is asked of the object](#of) ret(M) and J, and [`gives_super`](#gives_super)(M, M2).

<a id="gives_super"></a>`gives_super`(M, M2) either:

1. if all of:
   - ret(M) [is filled from](#src) a node N;
   - [`super_at`](#super_at)(N, M2);
   - M2 [is a getter](js-named-calls.rofl.md#getter);
2. if all of:
   - ret(M) [is filled from](#src) a node C;
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`super_at`](#super_at)(N, M2);
   - unless M2 [is a getter](js-named-calls.rofl.md#getter).

<a id="super_at"></a>`super_at`(N, M2) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, K);
  - [`super_in`](js-walk-objects.rofl.md#super_in)(N, CD);
  - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
  - [`look`](js-walk-objects.rofl.md#look)(S, K, M2);
  - M2 [is a function](js-text.rofl.md#is_fn).

<a id="returns_own"></a>`returns_own`(M) if [`gives_super`](#gives_super)(M, M2) and [`returns_own`](#returns_own)(M2).

`bound`(M) if [`gives_super`](#gives_super)(M, M2) and [`bound`](js-named-calls.rofl.md#bound)(M2).

> A VALUE NO EXPRESSION WRITES

`said`(T, `lit`, V), in the walk if [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, T) and [`worth`](#worth)(E, V).

`value_of`(X, `lit`, V) if a node E [is asked](js-bundles.rofl.md#does) what(X) and [`worth`](#worth)(E, V).

`value_end`(E) if [`worth`](#worth)(E, something).

> a call of a function that gives nothing back is undefined; so is a member after a `delete` of it

<a id="gives_none"></a>`gives_none`(a [function](js-callgraph.rofl.md#fn_node) F) unless F [returns to its call](js-surface.rofl.md#call_returns) some node, unless [`generator`](#generator)(F).

`said`(T, `lit`, `undefined`), in the walk if all of:
  - F [hands out](js-walk-objects.rofl.md#out) a job T;
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T);
  - [`gives_none`](#gives_none)(F).

> one that gives something back may also end without it: a bare `return`, or an end its last statement lets it reach

`said`(T, `lit`, `undefined`), in the walk if all of:
  - F [hands out](js-walk-objects.rofl.md#out) a job T;
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T);
  - [`leaves_bare`](#leaves_bare)(F).

<a id="leaves_bare"></a>`leaves_bare`(F) either:

1. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) some node;
   - F [is nearest to](#nearest_v) a node R;
   - [`exits`](#exits)(R, `return`);
   - unless [`returns`](js-dataflow.rofl.md#returns)(R, something) in the value;
2. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) some node;
   - F [is nearest to](#nearest_v) a node R;
   - [`exits`](#exits)(R, `return`);
   - [`body`](#body)(F, B);
   - [`strict`](#strict)(B) in the tree;
   - unless [`shut_end`](#shut_end)(B).

<a id="shut_end"></a>`shut_end`(S) if a node S [completes abruptly](js-controlflow.rofl.md#completes_abruptly).

`shut_end`(B) if all of:
  - [`shut_end`](#shut_end)(S);
  - [`nth`](#nth)(B, something, S);
  - [`strict`](#strict)(B) in the tree;
  - unless [`executes_if`](#executes_if)(S, something, something).

`shut_end`(S) if all of:
  - [`both_arms`](js-dataflow.rofl.md#both_arms)(S, C, D);
  - [`shut_end`](#shut_end)(C);
  - [`shut_end`](#shut_end)(D).

`shut_end`(T) if all of:
  - [`tries`](#tries)(T, B);
  - [`shut_end`](#shut_end)(B);
  - [`executes_if`](#executes_if)(H, B, `thrown`);
  - [`shut_end`](#shut_end)(H).

`shut_end`(S) if all of:
  - [`sw_case`](js-dataflow.rofl.md#sw_case)(S, C);
  - [`executes_if`](#executes_if)(C, something, `unmatched`);
  - [`parent`](#parent)(C, X);
  - [`shut_end`](#shut_end)(X);
  - unless [`holds_break`](js-dataflow.rofl.md#holds_break)(S).

`worth`(N, `undefined`) if [`deleted_at`](#deleted_at)(N).

<a id="deleted_at"></a>`deleted_at`(N) if all of:
  - [`unary`](#unary)(something, "delete", M);
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, O, K);
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node O2 [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`member_key`](js-dataflow.rofl.md#member_key)(N, O2, K);
  - N differs from M.

> `f.name`

`worth`(N, Name) if all of:
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X "name";
  - X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`named_fn`](#named_fn)(F, Name);
  - F is a [function](js-callgraph.rofl.md#fn_node).

<a id="named_fn"></a>`named_fn`(F, Name) either:

1. if all of:
   - [`binds`](js-walk.rofl.md#binds)(F, Name) in the value;
   - Name differs from "this";
   - Name differs from "arguments";
2. if all of:
   - [`assign`](#assign)(D, something, F);
   - [`decl`](#decl)(D, something);
   - [`binds`](js-walk.rofl.md#binds)(D, Name) in the value;
   - unless [`own_name`](js-dataflow.rofl.md#own_name)(F) in the walk.

`own_name`(F), in the walk if all of:
  - [`binds`](js-walk.rofl.md#binds)(F, Name) in the value;
  - Name differs from "this";
  - Name differs from "arguments".

`named_fn`(F, Name) if a node F [spells](js-structure.rofl.md#key_name) Name.

> MAPS AND SETS TAKEN WHOLE: `m.values()`, `m.keys()`, `m.entries()` are lists of what was put in; `m.set(k, v)` is m again

In the flow:

<a id="map_view"></a>`map_view`(C, X, K) if [`keyed_on`](js-dataflow.rofl.md#keyed_on)(C, X, `map`, K) and [`views`](#views)(K).

`views` includes "values", "keys", "entries".

A node may be as `node` it if [`map_view`](#map_view)(it, something, something).

`elem_somewhere`(C, V) either:

1. if [`map_view`](#map_view)(C, X, "values") and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, something, V);
2. if all of:
   - [`map_view`](#map_view)(C, X, "keys");
   - [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, K, something);
   - V is lv(K).

Lv(K) may be as `lit` K if [`map_view`](#map_view)(something, X, "keys") and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, K, something).

`entry_of`(C, K, V) if [`map_view`](#map_view)(C, X, "entries") and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, K, V).

`from_value`(C, R) if [`keyed_on`](js-dataflow.rofl.md#keyed_on)(C, something, something, "set") and an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R "set".

Declared as facts:

- <a id="views"></a>`views` — rows in this file

> `m.get(k)` under a key nobody put anything under, of a map that is only read and filled in sight: nothing in it is the answer

In the walk:

<a id="other_key"></a>`other_key`(C) if all of:
  - [`keyed_by`](#keyed_by)(C, X, `get`, Y);
  - [`certain_key`](#certain_key)(Y, something);
  - unless [`shares_key`](#shares_key)(C);
  - unless [`vague_map`](#vague_map)(X).

<a id="stops"></a>`stops`(C) if all of:
  - [`asked_what`](#asked_what)(C);
  - [`keyed_by`](#keyed_by)(C, something, `get`, something);
  - unless [`shares_key`](#shares_key)(C);
  - unless [`other_key`](#other_key)(C);
  - unless a node C [is the value of](js-bundles.rofl.md#takes) some node;
  - unless [`leads_on`](js-guards.rofl.md#leads_on)(C) in the walk.

<a id="keyed_by"></a>`keyed_by`(C, X, N, Y) either:

1. if all of:
   - [`keyed_on`](js-dataflow.rofl.md#keyed_on)(C, X, P, Get);
   - [`keyed_store`](js-dataflow.rofl.md#keyed_store)(P, something, Get);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
   - N is `get`;
2. if all of:
   - [`keyed_on`](js-dataflow.rofl.md#keyed_on)(C, X, P, Put);
   - [`keyed_store`](js-dataflow.rofl.md#keyed_store)(P, Put, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
   - N is `put`.

<a id="certain_key"></a>`certain_key`(X, V) either:

1. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - a node X [holds the literal](js-dataflow.rofl.md#lit_of) V;
   - unless [`loose_key`](#loose_key)(X);
2. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) V;
   - unless [`loose_key`](#loose_key)(X).

<a id="sure_key"></a>`sure_key`(X) if [`certain_key`](#certain_key)(X, something).

<a id="shares_key"></a>`shares_key`(C) if all of:
  - [`keyed_by`](#keyed_by)(C, X, `get`, Y);
  - [`certain_key`](#certain_key)(Y, K);
  - [`keyed_by`](#keyed_by)(something, X, `put`, B);
  - [`certain_key`](#certain_key)(B, K).

<a id="vague_map"></a>`vague_map`(X) either:

1. if [`keyed_by`](#keyed_by)(something, X, `put`, Y), unless [`sure_key`](#sure_key)(Y);
2. if [`keyed_on`](js-dataflow.rofl.md#keyed_on)(something, X, something, something) and X [passes](js-dataflow.rofl.md#arg_at) some node at 0;
3. if all of:
   - [`keyed_on`](js-dataflow.rofl.md#keyed_on)(something, X, something, something);
   - a node U [holds the node](js-dataflow.rofl.md#node_of) X;
   - [`ref`](#ref)(U, something);
   - unless some node [reads a key of](js-structure.rofl.md#object_of) U.

<a id="loose_key"></a>`loose_key`(X) either:

1. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - a node X [may be](js-api-effects.rofl.md#may_be) as K some value;
   - [`loose_kind`](#loose_kind)(K);
2. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) N;
   - [`composed`](js-concat.rofl.md#composed)(N).

`loose_kind` includes `open`, `input`, `global`.

Declared as facts:

- <a id="loose_kind"></a>`loose_kind` — rows in this file

> what a loop, `forEach` or a callback of a list is handed is asked for where its value is asked

<a id="used_here"></a>`used_here`(U) if [`value_asked`](js-api-effects.rofl.md#value_asked)(U), unless an invocation U [calls a member](js-callgraph.rofl.md#member_call) of some node "get".

A node is asked at(`each`, J) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(B, `each`, J) in the walk;
  - an invocation B [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
  - B [passes](js-dataflow.rofl.md#arg_at) it at 0.

> A PARAMETER WRITTEN AS A PATTERN: each name is a place of what the call hands. `([head, ...tail])`, `({ a: [, b] })`, `({ a, ...rest })`

<a id="par_pat"></a>`par_pat`(R) if [`param`](js-named-calls.rofl.md#param)(something, something, R) in the value, and a node R [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and some target.

A node T reads the key of a node P a key N either:

1. if all of:
   - [`par_pat`](#par_pat)(R);
   - a node R [holds in its pattern](js-dataflow.rofl.md#pat_in) P and T;
   - [`pattern_elem`](#pattern_elem)(P, I, T);
   - N is nth(I);
2. if all of:
   - [`par_pat`](#par_pat)(R);
   - a node R [holds in its pattern](js-dataflow.rofl.md#pat_in) P and T;
   - [`pat_computed`](js-dataflow.rofl.md#pat_computed)(P, T, E);
   - a node E [holds the literal](js-dataflow.rofl.md#lit_of) N.

<a id="par_rest"></a>`par_rest`(P, R) if all of:
  - [`par_pat`](#par_pat)(Q);
  - a node Q [holds in its pattern](js-dataflow.rofl.md#pat_in) P and R;
  - [`rest_at`](js-dataflow.rofl.md#rest_at)(P, R).

`born`(R) if [`par_rest`](#par_rest)(something, R).

<a id="rest_asks"></a>`rest_asks`(R, K, J) either:

1. if [`par_rest`](#par_rest)(something, R) and [`does_few`](js-walk-questions.rofl.md#does_few)(R, at(K, J));
2. if all of:
   - [`par_rest`](#par_rest)(something, R);
   - R [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [leads to the key](js-walk-questions.rofl.md#leads) K;
   - J is rd(T, K).

A node P is asked a job E either:

1. if all of:
   - [`rest_asks`](#rest_asks)(R, K, J);
   - [`rest_props`](#rest_props)(P, R);
   - E is at(K, J);
   - unless P [takes the key](js-dataflow.rofl.md#pattern_takes) K;
2. if all of:
   - [`rest_asks`](#rest_asks)(R, nth(K), J);
   - [`rest_elems`](#rest_elems)(P, I, R);
   - N is I + K;
   - E is at(nth(N), J);
3. if all of:
   - [`rest_asks`](#rest_asks)(R, `each`, J);
   - [`rest_elems`](#rest_elems)(P, something, R);
   - E is at(`each`, J).

> the pair a list of entries holds

`elem`(entry(C, K), E) if [`entry_of`](js-dataflow.rofl.md#entry_of)(C, K, something) and entry(C, K) [has the element](js-dataflow.rofl.md#array_elem) at some index a node E.

`elem_at`(entry(C, K), I, E), in the walk if [`entry_of`](js-dataflow.rofl.md#entry_of)(C, K, something) and entry(C, K) [has the element](js-dataflow.rofl.md#array_elem) at an index I a node E.

> WHAT IS WORKED OUT of literals in sight: `60 * 1000`. Only where the value is asked, and only from what the text gives the
> operands: the arguments of a call are many, and their sums would be of one call and another

<a id="calc"></a>`calc`(E) if [`asked_what`](#asked_what)(E) and [`calc_kind`](#calc_kind)(E).

`calc`(X) if [`calc`](#calc)(E) and [`operand`](#operand)(E, X).

`calc`(Y) if [`calc`](#calc)(X) and [`calc_as`](#calc_as)(X, Y).

<a id="calc_kind"></a>`calc_kind`(E) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, something, something, something);
2. if [`un_op`](js-dataflow.rofl.md#un_op)(E, something, something).

<a id="calc_as"></a>`calc_as`(X, Y) either:

1. if [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
2. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(X, Y), unless [`inside`](#inside)(Y, X).

<a id="operand"></a>`operand`(E, X) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, something, X, something);
2. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, something, something, X);
3. if [`un_op`](js-dataflow.rofl.md#un_op)(E, something, X).

<a id="of_parts"></a>`of_parts`(X) either:

1. if [`calc_as`](#calc_as)(X, something);
2. if [`calc_kind`](#calc_kind)(X).

> num(E, V, D): E is the number V, worked out in D steps

<a id="num"></a>`num`(X, V, 0) if all of:
  - [`calc`](#calc)(X);
  - a node X [holds the literal](js-dataflow.rofl.md#lit_of) V;
  - `int` is type_of(V);
  - unless [`of_parts`](#of_parts)(X).

`num`(X, V, D) if [`calc`](#calc)(X), [`calc_as`](#calc_as)(X, Y), and [`num`](#num)(Y, V, D).

`num`(E, V, D) if all of:
  - [`calc`](#calc)(E);
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "+", L, R);
  - [`num`](#num)(L, Z, D1);
  - [`num`](#num)(R, B, D2);
  - D is D1 + D2 + 1;
  - D < 20;
  - V is Z + B.

`num`(E, V, D) if all of:
  - [`calc`](#calc)(E);
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "-", L, R);
  - [`num`](#num)(L, Z, D1);
  - [`num`](#num)(R, B, D2);
  - D is D1 + D2 + 1;
  - D < 20;
  - V is Z - B.

`num`(E, V, D) if all of:
  - [`calc`](#calc)(E);
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "*", L, R);
  - [`num`](#num)(L, Z, D1);
  - [`num`](#num)(R, B, D2);
  - D is D1 + D2 + 1;
  - D < 20;
  - V is Z * B.

`num`(E, V, D) if all of:
  - [`calc`](#calc)(E);
  - [`un_op`](js-dataflow.rofl.md#un_op)(E, "-", X);
  - [`num`](#num)(X, Z, D);
  - V is 0 - Z.

`num`(E, V, D) if [`calc`](#calc)(E), [`un_op`](js-dataflow.rofl.md#un_op)(E, "+", X), and [`num`](#num)(X, V, D).

`worth`(E, V) if [`calc_kind`](#calc_kind)(E) and [`num`](#num)(E, V, something).

> WHERE THE ANSWER STOPS SHORT, `value_unknown[flow](A)`: beside the values found for A there is a place no rule says the value of: a sum, a
> parameter nobody hands anything, a call of what the host keeps to itself. With no such row the values named are all there are

In the flow:

<a id="value_unknown"></a>`value_unknown`(X) if all of:
  - [`stops`](#stops)(E);
  - a node E [is asked](js-bundles.rofl.md#does) what(X);
  - [`value_asked`](js-api-effects.rofl.md#value_asked)(X);
  - unless [`yes_no`](#yes_no)(E).

> a comparison of what nobody knows is still `true` or `false`: `two_ways[flow](A)`, beside the values named

<a id="two_ways"></a>`two_ways`(X) either:

1. if all of:
   - [`stops`](#stops)(E);
   - [`yes_no`](#yes_no)(E);
   - a node E [is asked](js-bundles.rofl.md#does) what(A);
   - [`value_asked`](js-api-effects.rofl.md#value_asked)(A);
2. if [`either`](js-guards.rofl.md#either)(T) in the walk and [`j_what`](js-walk-values.rofl.md#j_what)(T, X);
3. if [`either`](js-guards.rofl.md#either)(R) in the walk and a job R [hands on under its key](js-named-calls.rofl.md#rd_in) what(A).

In the walk:

`either`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`yes_no`](#yes_no)(E);
  - [`does_lit`](js-walk-questions.rofl.md#does_lit)(E, T).

`either`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`yes_no`](#yes_no)(E);
  - a node E [is asked](js-bundles.rofl.md#does) at(something, T);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`either`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`yes_no`](#yes_no)(E);
  - [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, T).

`either`(U), in the walk if all of:
  - [`either`](js-guards.rofl.md#either)(T) in the walk;
  - [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

`either`(U), in the walk if all of:
  - [`either`](js-guards.rofl.md#either)(R) in the walk;
  - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) U;
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

<a id="answer_comes"></a>`answer_comes`(T) either:

1. if [`yes_no`](#yes_no)(E) and [`does_lit`](js-walk-questions.rofl.md#does_lit)(E, T);
2. if [`yes_no`](#yes_no)(E) and [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, T).

<a id="yes_no"></a>`yes_no`(E) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, something, something) and [`compares`](js-guards.rofl.md#compares)(Op, something) in the main;
2. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "in", something, something);
3. if [`un_op`](js-dataflow.rofl.md#un_op)(E, "!", something);
4. if E [calls the static](js-globals.rofl.md#es_static_call) "isArray" of "Array" from some release;
5. if E [calls the static](js-globals.rofl.md#es_static_call) "hasOwn" of "Object" from some release;
6. if E [calls a member](js-callgraph.rofl.md#member_call) of some node "hasOwnProperty";
7. if E [calls a member](js-callgraph.rofl.md#member_call) of some node a key K and [`says_whether`](#says_whether)(K).

`says_whether` includes "includes", "startsWith", "endsWith".

`yes_no`(E) if all of:
  - an invocation E [calls a member](js-callgraph.rofl.md#member_call) of a node X "test";
  - X [holds the node](js-dataflow.rofl.md#node_of) R;
  - [`regexp`](#regexp)(R).

`stops`(E) either:

1. if all of:
   - [`work_on`](#work_on)(E, Op);
   - [`operates`](#operates)(E, Op, something, X);
   - [`two_ways`](#two_ways)(X);
2. if all of:
   - [`asked_what`](#asked_what)(E);
   - [`concat_wanted`](js-concat.rofl.md#concat_wanted)(E);
   - [`parts`](js-concat.rofl.md#parts)(E, something, P);
   - [`two_ways`](#two_ways)(P).

In the flow:

`value_unknown`(X) either:

1. if [`unsure`](js-answers.rofl.md#unsure)(T) in the walk and [`j_what`](js-walk-values.rofl.md#j_what)(T, X);
2. if [`value_asked`](js-api-effects.rofl.md#value_asked)(X), unless [`valued_at`](#valued_at)(X).

`valued_at` of A is read through its rules and never stored.

In the walk:

<a id="valued_at"></a>`valued_at`(X) if [`value_of`](js-named-calls.rofl.md#value_of)(X, something, something).

`unsure`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`does_lit`](js-walk-questions.rofl.md#does_lit)(E, T);
  - unless [`yes_no`](#yes_no)(E).

`unsure`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - a node E [is asked](js-bundles.rofl.md#does) at(something, T);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T);
  - unless [`yes_no`](#yes_no)(E).

`unsure`(U), in the walk if all of:
  - [`unsure`](js-answers.rofl.md#unsure)(T) in the walk;
  - [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

`unsure`(U), in the walk if all of:
  - [`unsure`](js-answers.rofl.md#unsure)(R) in the walk;
  - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) U;
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

In the flow:

`value_unknown`(X) if [`unsure`](js-answers.rofl.md#unsure)(R) in the walk and a job R [hands on under its key](js-named-calls.rofl.md#rd_in) what(X).

In the walk:

<a id="asked_what"></a>`asked_what`(E) either:

1. if a node E [is asked](js-bundles.rofl.md#does) what(something);
2. if [`does_lit`](js-walk-questions.rofl.md#does_lit)(E, T).

<a id="asked_far"></a>`asked_far`(E) either:

1. if [`asked_what`](#asked_what)(E);
2. if E [is asked](js-bundles.rofl.md#does) at(something, T) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`stops`(E) either:

1. if all of:
   - [`asked_far`](#asked_far)(E);
   - unless [`value_end`](js-named-calls.rofl.md#value_end)(E);
   - unless a node E [is the value of](js-bundles.rofl.md#takes) some node;
   - unless [`leads_on`](js-guards.rofl.md#leads_on)(E) in the walk;
   - unless [`answered`](#answered)(E);
2. if all of:
   - [`asked_what`](#asked_what)(E);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E);
   - a node E [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - unless [`worth`](#worth)(E, something);
   - unless E [is the value of](js-bundles.rofl.md#takes) some node;
   - unless [`leads_on`](js-guards.rofl.md#leads_on)(E) in the walk;
   - unless [`answered`](#answered)(E);
3. if [`asked_what`](#asked_what)(E) and [`unsaid`](js-guards.rofl.md#unsaid)(E) in the walk.

`leads_on`(E), in the walk either:

1. if [`same`](js-libraries.rofl.md#same)(E, something);
2. if [`fulfils`](#fulfils)(E, something);
3. if [`brings`](js-walk.rofl.md#brings)(E, something).

`answer_comes`(T) if [`said`](js-races.rofl.md#said)(T, something, something) in the walk.

`answer_comes`(U) if all of:
  - [`answer_comes`](#answer_comes)(T);
  - [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

`answer_comes`(U) if all of:
  - [`answer_comes`](#answer_comes)(R);
  - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) U;
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

<a id="answered"></a>`answered`(E) either:

1. if [`answer_comes`](#answer_comes)(to(E)) and [`asker`](js-named-calls.rofl.md#asker)(E);
2. if [`answer_comes`](#answer_comes)(rs(E)) and [`returns`](js-dataflow.rofl.md#returns)(E) in the walk;
3. if [`param`](js-named-calls.rofl.md#param)(E, F, I) and [`answer_comes`](#answer_comes)(as(F, I));
4. if [`runs`](js-callgraph.rofl.md#runs)(E, F) in the walk and [`answer_comes`](#answer_comes)(rt(F)).

Declared as facts:

- <a id="says_whether"></a>`says_whether` — rows in this file

> A FUNCTION MADE BY A CALL, `const g = once(f); g()`: what g gives back of f is asked of the f of the call that made g

<a id="framed"></a>B is asked in its frame C and J if [`made_fn`](#made_fn)(X, C, B) and an invocation X [is asked of its result](js-jsx.rofl.md#result) J.

<a id="made_fn"></a>`made_fn`(X, C, B) if all of:
  - [`born_fn`](#born_fn)(F, B);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - a node C [is asked](js-bundles.rofl.md#does) run(X);
  - [`runs`](js-callgraph.rofl.md#runs)(X, B) in the walk.

<a id="born_fn"></a>`born_fn`(F, B) if ret(F) [is filled from](#src) a node B and [`captures`](js-walk-closures.rofl.md#captures)(B, F, something, something, something).

`leads_on`(E), in the walk either:

1. if all of:
   - an invocation E [calls what is at](js-jsx.rofl.md#callee) some node;
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - ret(G) [is filled from](#src) some node;
2. if all of:
   - an invocation E [calls what is at](js-jsx.rofl.md#callee) some node;
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`gives_none`](#gives_none)(G).

> a name also changed by a sum, `n++`, `s += x`: what it held at first is not all it may hold

`stops`(E) if [`asked_what`](#asked_what)(E) and [`summed`](#summed)(E), unless [`worth`](#worth)(E, something).

In the code:

<a id="summed"></a>`summed`(E) either:

1. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(X, L);
   - [`ref`](#ref)(L, Name);
   - a node L [sees](js-dataflow.rofl.md#sees_binder) a node D;
   - D [introduces](js-dataflow.rofl.md#binds_name) Name in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at a node E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(X, E);
2. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(X, L);
   - [`ref`](#ref)(L, Name);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node L;
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(X, E).

In the walk:

`stops`(S) if [`asked_what`](#asked_what)(S) and [`begins_sum`](#begins_sum)(S).

In the flow:

<a id="begins_sum"></a>`begins_sum`(S) if all of:
  - [`summed`](#summed)(E);
  - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node S;
  - unless [`written_there`](#written_there)(E);
  - unless [`counts_up`](#counts_up)(D).

In the code:

<a id="written_there"></a>`written_there`(L) if [`open_write`](js-structure.rofl.md#open_write)(something, L).

> WORKED OUT FROM KNOWN VALUES. An operation whose answers are finitely many (a comparison, `typeof`, a piece of a string, a place in it) is
> worked out from the values of its operands, wherever they come from: operand E's I-th is X, and `lit_operand(E, Op, I, V)` a value of it. A sum
> of numbers has no such end (`n + 1` in a loop) and is worked out by the text alone, above; a string built from parts is js-concat.rofl's

In the walk:

<a id="operates"></a>`operates`(E, Op, N, L) either:

1. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, L, something);
   - [`compares`](js-guards.rofl.md#compares)(Op, something) in the main;
   - N is 0;
2. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, something, L);
   - [`compares`](js-guards.rofl.md#compares)(Op, something) in the main;
   - N is 1;
3. if [`un_op`](js-dataflow.rofl.md#un_op)(E, Op, L), [`one_sided`](#one_sided)(Op), and N is 0;
4. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(E, G) in the value;
   - a node G [refers to the free](js-dataflow.rofl.md#free_global) Op in some file;
   - [`to_type`](#to_type)(Op);
   - E [passes](js-dataflow.rofl.md#arg_at) L at 0;
   - N is 0;
5. if E [calls a member](js-callgraph.rofl.md#member_call) of L Op, [`cuts`](#cuts)(Op), and N is 0;
6. if all of:
   - E [calls a member](js-callgraph.rofl.md#member_call) of some node Op;
   - [`cuts`](#cuts)(Op);
   - E [passes](js-dataflow.rofl.md#arg_at) L at an index I;
   - N is I + 1;
7. if E [reads the key](js-bundles.rofl.md#mem) of L "length", Op is "length", and N is 0;
8. if all of:
   - E [has the computed key](js-dataflow.rofl.md#computed_key) Q;
   - E [reads a key of](js-structure.rofl.md#object_of) L;
   - Q [holds the literal](js-dataflow.rofl.md#lit_of) I;
   - `int` is type_of(I);
   - Op is "charAt";
   - N is 0;
9. if all of:
   - E [has the computed key](js-dataflow.rofl.md#computed_key) L;
   - L [holds the literal](js-dataflow.rofl.md#lit_of) I;
   - `int` is type_of(I);
   - Op is "charAt";
   - N is 1;
10. if all of:
   - E [calls the static](js-globals.rofl.md#es_static_call) Op of "Math" from some release;
   - [`of_ints`](#of_ints)(Op);
   - E [passes](js-dataflow.rofl.md#arg_at) L at N.

`compares` lists:

| arg 1 | arg 2 |
|---|---|
| "===" | `true` |
| "==" | `true` |
| "!==" | `false` |
| "!=" | `false` |
| "<" | `order` |
| ">" | `order` |
| "<=" | `order` |
| ">=" | `order` |
| "instanceof" | `kind` |

`one_sided` includes "!", "typeof".

`to_type` includes "Boolean".

`cuts` includes "slice", "substring", "charAt", "indexOf", "includes", "startsWith", "endsWith", "trim", "split".

`of_ints` includes "max", "min", "abs", "floor", "ceil", "round", "trunc".

<a id="work_on"></a>`work_on`(E, Op) if [`asked_what`](#asked_what)(E) and [`operates`](#operates)(E, Op, 0, something).

In the flow:

`value_asked`(X) if [`work_on`](#work_on)(E, Op) and [`operates`](#operates)(E, Op, something, X).

In the walk:

<a id="lit_operand"></a>`lit_operand`(E, Op, I, V) if all of:
  - [`work_on`](#work_on)(E, Op);
  - [`operates`](#operates)(E, Op, I, X);
  - a node X [is found to be](js-walk-values.rofl.md#lit_at) V.

<a id="node_operand"></a>`node_operand`(E, Op, I, N) if all of:
  - [`work_on`](#work_on)(E, Op);
  - [`operates`](#operates)(E, Op, I, X);
  - a node X [is found to point to](js-walk-values.rofl.md#node_at) a node N.

`stops`(E) if all of:
  - [`work_on`](#work_on)(E, Op);
  - [`operates`](#operates)(E, Op, something, X);
  - [`value_unknown`](#value_unknown)(X).

`leads_on`(E), in the walk if [`work_on`](#work_on)(E, something) and [`worth`](#worth)(E, something).

<a id="opposite"></a>`opposite` lists:

| arg 1 | arg 2 |
|---|---|
| `true` | `false` |
| `false` | `true` |

`worth`(E, B) if all of:
  - [`lit_operand`](#lit_operand)(E, Op, 0, V);
  - [`lit_operand`](#lit_operand)(E, Op, 1, V);
  - [`compares`](js-guards.rofl.md#compares)(Op, B) in the main;
  - [`opposite`](#opposite)(B, something).

Declared as facts:

- `compares` — rows in this file
- <a id="one_sided"></a>`one_sided` — rows in this file
- <a id="to_type"></a>`to_type` — rows in this file
- <a id="cuts"></a>`cuts` — rows in this file
- <a id="of_ints"></a>`of_ints` — rows in this file
- `opposite` — rows in this file

> (unequal once the two sides hold two values between them; asked pair by pair, a function that compares two of its parameters and is called
> from thousands of tests costs the product of them)

`worth`(E, NB) if all of:
  - [`known_on`](#known_on)(E, Op, 0, T);
  - [`known_on`](#known_on)(E, Op, 1, T);
  - [`compares`](js-guards.rofl.md#compares)(Op, B) in the main;
  - [`opposite`](#opposite)(B, NB);
  - at least 2 of V such that ([`side`](#side)(E, Op, something, T, V)).

<a id="known_on"></a>`known_on`(E, Op, I, T) if [`side`](#side)(E, Op, I, T, something).

<a id="side"></a>`side`(E, Op, I, N, V) either:

1. if [`strict`](#strict)(Op), [`lit_operand`](#lit_operand)(E, Op, I, V), and N is `any`;
2. if all of:
   - [`compares`](js-guards.rofl.md#compares)(Op, something) in the main;
   - [`lit_operand`](#lit_operand)(E, Op, I, V);
   - N is type_of(V);
   - N differs from `atom`;
   - unless [`strict`](#strict)(Op);
   - unless [`goes`](#goes)(Op, something).

`strict` includes "===", "!==".

`worth`(E, B) if [`two_ints`](#two_ints)(E, Op, X, C) and [`ordered`](#ordered)(Op, X, C, B).

<a id="ordered"></a>`ordered`(Op, X, C, N) either:

1. if [`two_ints`](#two_ints)(something, Op, X, C), X < C, [`goes`](#goes)(Op, `less`), and N is `true`;
2. if [`two_ints`](#two_ints)(something, Op, X, C), X > C, [`goes`](#goes)(Op, `more`), and N is `true`;
3. if all of:
   - [`two_ints`](#two_ints)(something, Op, X, X);
   - [`goes`](#goes)(Op, `even`);
   - C is X;
   - N is `true`;
4. if all of:
   - [`two_ints`](#two_ints)(something, Op, X, C);
   - X < C;
   - [`goes`](#goes)(Op, `more`);
   - N is `false`;
5. if all of:
   - [`two_ints`](#two_ints)(something, Op, X, C);
   - X > C;
   - [`goes`](#goes)(Op, `less`);
   - N is `false`;
6. if all of:
   - [`two_ints`](#two_ints)(something, Op, X, X);
   - [`goes`](#goes)(Op, something);
   - C is X;
   - N is `false`;
   - unless [`goes`](#goes)(Op, `even`).

<a id="two_ints"></a>`two_ints`(E, Op, X, B) if all of:
  - [`goes`](#goes)(Op, something);
  - [`int_operand`](#int_operand)(E, Op, 0, X);
  - [`int_operand`](#int_operand)(E, Op, 1, B).

<a id="int_operand"></a>`int_operand`(E, Op, I, V) if all of:
  - [`of_two_ints`](#of_two_ints)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, I, V);
  - `int` is type_of(V).

In the main:

<a id="of_two_ints"></a>`of_two_ints`(Op) either:

1. if [`goes`](#goes)(Op, something);
2. if [`reckons`](#reckons)(Op).

`goes` lists:

| arg 1 | arg 2 |
|---|---|
| "<" | `less` |
| ">" | `more` |
| "<=" | `less` |
| "<=" | `even` |
| ">=" | `more` |
| ">=" | `even` |

`falsy` includes `false`, 0, "", `null`, `undefined`.

In the walk:

`worth`(E, X) either:

1. if [`lit_operand`](#lit_operand)(E, "!", 0, V), [`falsy`](#falsy)(V), and X is `true`;
2. if [`lit_operand`](#lit_operand)(E, "!", 0, V) and X is `false`, unless [`falsy`](#falsy)(V);
3. if [`node_operand`](#node_operand)(E, "!", 0, something) and X is `false`;
4. if [`lit_operand`](#lit_operand)(E, "Boolean", 0, V), [`falsy`](#falsy)(V), and X is `false`;
5. if [`lit_operand`](#lit_operand)(E, "Boolean", 0, V) and X is `true`, unless [`falsy`](#falsy)(V);
6. if [`node_operand`](#node_operand)(E, "Boolean", 0, something) and X is `true`;
7. if all of:
   - [`lit_operand`](#lit_operand)(E, "typeof", 0, V);
   - K is type_of(V);
   - K differs from `atom`;
   - [`type_word`](js-callgraph.rofl.md#type_word)(K, X) in the main;
8. if [`lit_operand`](#lit_operand)(E, "typeof", 0, V) and [`type_word`](js-callgraph.rofl.md#type_word)(V, X) in the main;
9. if all of:
   - [`node_operand`](#node_operand)(E, "typeof", 0, N);
   - N [is a function](js-text.rofl.md#is_fn);
   - X is "function";
10. if all of:
   - [`node_operand`](#node_operand)(E, "typeof", 0, N);
   - a class N [stands as a class](js-prototypes.rofl.md#cls);
   - X is "function";
11. if all of:
   - [`node_operand`](#node_operand)(E, "typeof", 0, N);
   - [`thing`](js-named-calls.rofl.md#thing)(N);
   - X is "object";
   - unless a class N [is a function](js-text.rofl.md#is_fn);
   - unless N [stands as a class](js-prototypes.rofl.md#cls);
   - unless [`glued`](#glued)(N);
12. if [`node_operand`](#node_operand)(E, "typeof", 0, N), [`glued`](#glued)(N), and X is "string".

<a id="glued"></a>`glued`(N) either:

1. if N [is interpolated](js-dataflow.rofl.md#interpolated);
2. if all of:
   - [`plus_operand`](js-concat.rofl.md#plus_operand)(N, X);
   - a node X [holds the literal](js-dataflow.rofl.md#lit_of) V;
   - `string` is type_of(V).

`type_word` lists:

| arg 1 | arg 2 |
|---|---|
| `string` | "string" |
| `int` | "number" |
| `true` | "boolean" |
| `false` | "boolean" |
| `undefined` | "undefined" |
| `null` | "object" |

Declared as facts:

- <a id="strict"></a>`strict` — rows in this file
- <a id="goes"></a>`goes` — rows in this file
- <a id="falsy"></a>`falsy` — rows in this file
- `type_word` — rows in this file

> of a string

<a id="text_in"></a>`text_in`(E, Op, S) if [`lit_operand`](#lit_operand)(E, Op, 0, S) and `string` is type_of(S).

`worth`(E, N) if [`text_in`](#text_in)(E, "length", S) and N is the length of S.

`worth`(E, T) if all of:
  - [`text_in`](#text_in)(E, "charAt", S);
  - [`lit_operand`](#lit_operand)(E, "charAt", 1, I);
  - `int` is type_of(I);
  - I >= 0;
  - N is the length of S;
  - I < N;
  - T is the character I of S.

> a piece is cut from a text the program writes, and is not cut again: over the paths of files, the pieces of pieces did not end

<a id="cut_text"></a>`cut_text`(E, Op, S) if [`text_in`](#text_in)(E, Op, S) and [`written_text`](#written_text)(S).

`stops`(E) if all of:
  - [`text_in`](#text_in)(E, Op, S);
  - [`gives_piece`](#gives_piece)(Op);
  - unless [`written_text`](#written_text)(S).

<a id="written_text"></a>`written_text`(S) if some node [holds the literal](js-dataflow.rofl.md#lit_of) S and `string` is type_of(S).

`gives_piece` includes "slice", "substring", "trim", "piece".

Declared as facts:

- <a id="gives_piece"></a>`gives_piece` — rows in this file

> a text and a place in it, or a text to look for, neither written where they are asked together: each is any of what the callers hand, and
> which goes with which only the call knows. Asked pair by pair, the thousands of patterns a test hands times each other; so the answer stops

<a id="any_with_any"></a>`any_with_any`(C) if all of:
  - [`operates`](#operates)(C, K, 0, X);
  - [`cuts`](#cuts)(K);
  - [`operates`](#operates)(C, K, I, Y);
  - I > 0;
  - unless [`one_text`](#one_text)(X);
  - unless [`one_text`](#one_text)(Y).

<a id="one_text"></a>`one_text`(X) either:

1. if [`literal`](#literal)(X, something);
2. if all of:
   - X [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [binds](js-dataflow.rofl.md#binder) some name to a node I in some file;
   - [`literal`](#literal)(I, something);
   - unless [`written_anew`](#written_anew)(D).

<a id="written_anew"></a>`written_anew`(D) if all of:
  - a node D [binds](js-dataflow.rofl.md#binder) some name to a node I in some file;
  - D [is written at](js-dataflow.rofl.md#write_of) a node W;
  - W differs from I;
  - W differs from D.

`stops`(C) if [`work_on`](#work_on)(C, something) and [`any_with_any`](#any_with_any)(C).

<a id="piece_from"></a>`piece_from`(E, S, I) if all of:
  - [`cut_text`](#cut_text)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, 1, I);
  - `int` is type_of(I);
  - I >= 0;
  - N is the length of S;
  - I <= N;
  - unless [`any_with_any`](#any_with_any)(E).

`piece_from`(E, S, J) if all of:
  - [`cut_text`](#cut_text)(E, "slice", S);
  - [`lit_operand`](#lit_operand)(E, "slice", 1, I);
  - `int` is type_of(I);
  - I < 0;
  - N is the length of S;
  - J is N + I;
  - J >= 0;
  - unless [`any_with_any`](#any_with_any)(E).

<a id="piece_to"></a>`piece_to`(E, S, N) if all of:
  - [`cut_text`](#cut_text)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - N is the length of S;
  - unless [`operates`](#operates)(E, Op, 2, something);
  - unless [`any_with_any`](#any_with_any)(E).

`piece_to`(E, S, I) if all of:
  - [`cut_text`](#cut_text)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, 2, I);
  - `int` is type_of(I);
  - I >= 0;
  - N is the length of S;
  - I <= N;
  - unless [`any_with_any`](#any_with_any)(E).

`piece_to`(E, S, N) if all of:
  - [`cut_text`](#cut_text)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, 2, I);
  - `int` is type_of(I);
  - N is the length of S;
  - I > N;
  - unless [`any_with_any`](#any_with_any)(E).

`piece_to`(E, S, J) if all of:
  - [`cut_text`](#cut_text)(E, "slice", S);
  - [`lit_operand`](#lit_operand)(E, "slice", 2, I);
  - `int` is type_of(I);
  - I < 0;
  - N is the length of S;
  - J is N + I;
  - J >= 0;
  - unless [`any_with_any`](#any_with_any)(E).

`worth`(E, T) if all of:
  - [`piece_from`](#piece_from)(E, S, I);
  - [`piece_to`](#piece_to)(E, S, J);
  - I <= J;
  - L is J - I;
  - T is the substring of S from I of length L.

`cut_op` includes "slice", "substring".

<a id="pair_in"></a>`pair_in`(E, Op, S, P) if all of:
  - [`sought`](#sought)(Op);
  - [`text_in`](#text_in)(E, Op, S);
  - [`lit_operand`](#lit_operand)(E, Op, 1, P);
  - `string` is type_of(P);
  - P differs from "";
  - unless [`operates`](#operates)(E, Op, 2, something);
  - unless [`any_with_any`](#any_with_any)(E).

`sought` includes "includes", "indexOf", "startsWith", "endsWith".

`worth`(E, X) either:

1. if all of:
   - [`pair_in`](#pair_in)(E, "includes", S, P);
   - N is the number of segments of S split by P;
   - N > 1;
   - X is `true`;
2. if all of:
   - [`pair_in`](#pair_in)(E, "includes", S, P);
   - 1 is the number of segments of S split by P;
   - X is `false`;
3. if all of:
   - [`pair_in`](#pair_in)(E, "indexOf", S, P);
   - K is the number of segments of S split by P;
   - K > 1;
   - T is the prefix of S before P;
   - X is the length of T;
4. if all of:
   - [`pair_in`](#pair_in)(E, "indexOf", S, P);
   - 1 is the number of segments of S split by P;
   - X is -1;
5. if all of:
   - [`pair_in`](#pair_in)(E, "startsWith", S, P);
   - N is the length of P;
   - M is the length of S;
   - N <= M;
   - P is the substring of S from 0 of length N;
   - X is `true`;
6. if all of:
   - [`pair_in`](#pair_in)(E, "startsWith", S, P);
   - N is the length of P;
   - M is the length of S;
   - N <= M;
   - T is the substring of S from 0 of length N;
   - T differs from P;
   - X is `false`;
7. if all of:
   - [`pair_in`](#pair_in)(E, "endsWith", S, P);
   - N is the length of P;
   - M is the length of S;
   - N <= M;
   - I is M - N;
   - P is the substring of S from I of length N;
   - X is `true`;
8. if all of:
   - [`pair_in`](#pair_in)(E, "endsWith", S, P);
   - N is the length of P;
   - M is the length of S;
   - N <= M;
   - I is M - N;
   - T is the substring of S from I of length N;
   - T differs from P;
   - X is `false`;
9. if all of:
   - [`pair_in`](#pair_in)(E, Op, S, P);
   - [`at_an_end`](#at_an_end)(Op);
   - N is the length of P;
   - M is the length of S;
   - N > M;
   - X is `false`.

`at_an_end` includes "startsWith", "endsWith".

<a id="trims"></a>`trims`(E, S) if [`cut_text`](#cut_text)(E, "trim", S).

`trims`(E, T) if all of:
  - [`trims`](#trims)(E, S);
  - N is the length of S;
  - N > 0;
  - " " is the character 0 of S;
  - M is N - 1;
  - T is the substring of S from 1 of length M.

`trims`(E, T) if all of:
  - [`trims`](#trims)(E, S);
  - N is the length of S;
  - N > 1;
  - M is N - 1;
  - " " is the character M of S;
  - T is the substring of S from 0 of length M.

`worth`(E, S) either:

1. if all of:
   - [`trims`](#trims)(E, S);
   - N is the length of S;
   - N > 0;
   - X is the character 0 of S;
   - X differs from " ";
   - M is N - 1;
   - Z is the character M of S;
   - Z differs from " ";
2. if [`trims`](#trims)(E, "") and S is "".

Declared as facts:

- <a id="cut_op"></a>`cut_op` — rows in this file
- <a id="sought"></a>`sought` — rows in this file
- <a id="at_an_end"></a>`at_an_end` — rows in this file

> of whole numbers

`worth`(E, V) if [`lit_operand`](#lit_operand)(E, K, 0, V), [`int_kept`](#int_kept)(K), and `int` is type_of(V).

`int_kept` includes "floor", "ceil", "round", "trunc".

`worth`(E, V) if [`lit_operand`](#lit_operand)(E, "abs", 0, V), `int` is type_of(V), and V >= 0.

`worth`(E, W) if [`lit_operand`](#lit_operand)(E, "abs", 0, V), `int` is type_of(V), V < 0, and W is 0 - V.

Declared as facts:

- <a id="int_kept"></a>`int_kept` — rows in this file

> a text written in sight is no list: `'hello'.slice(1)`

<a id="spelled"></a>`spelled`(X) either:

1. if [`literal`](#literal)(X, S) and `string` is type_of(S);
2. if [`template`](#template)(X);
3. if all of:
   - [`fixed_read`](js-dataflow.rofl.md#fixed_read)(X, Y);
   - [`literal`](#literal)(Y, S);
   - `string` is type_of(S).

> MORE PLACES WHERE THE ANSWER STOPS SHORT: what a function gives back out of a map or a list, whose elements it was not asked for;
> a key that something was put under by a name nobody knows; a `var` read above the line that gives it a value

`unsure`(T), in the walk either:

1. if [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, T) and [`far_el`](js-walk-forms.rofl.md#far_el)(E, something);
2. if [`key_hidden`](#key_hidden)(T) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`stops`(N) if [`asked_what`](#asked_what)(N) and [`key_hidden`](#key_hidden)(to(N)).

<a id="key_hidden"></a>`key_hidden`(J) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk;
  - [`written`](js-guards.rofl.md#written)(O, `each`, something) in the walk;
  - `string` is type_of(K).

`stops`(E) if [`asked_what`](#asked_what)(E) and [`read_early`](#read_early)(E).

In the code:

<a id="read_early"></a>`read_early`(E) if all of:
  - a node E [sees](js-dataflow.rofl.md#sees_binder) a node D;
  - D [takes its value from](js-dataflow.rofl.md#decl_value) some node but is not a [function](js-callgraph.rofl.md#fn_node);
  - [`at`](#at)(E, F, L);
  - [`at`](#at)(D, F, M);
  - L < M.

> what a generator is sent is nothing where it is walked by a loop, or by a `next()`

In the walk:

`worth`(Y, `undefined`) if [`yield_back`](js-dataflow.rofl.md#yield_back)(Y).

> A LIST MADE BY A MEMBER: `Array.of(a, b)`, `xs.fill(v)`, `xs.entries()`, `xs.keys()` hold what the call says; `xs.with(i, v)` and
> `xs.splice(i, n)` hold what xs holds too; `xs.flat()` what its lists hold; `Object.groupBy(xs, f)` lists of xs under every key

<a id="makes_list"></a>`makes_list`(C) either:

1. if a call C [calls the static](js-globals.rofl.md#es_static_call) "of" of "Array" from some release;
2. if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "fill";
3. if [`walked_list`](#walked_list)(C, something, something).

<a id="walked_list"></a>`walked_list`(C, Y, K) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`views`](#views)(K);
  - K differs from "values";
  - [`lists`](#lists)(X, Y).

In the flow:

A node may be as `node` it if [`makes_list`](#makes_list)(it).

In the walk:

`elem_at`(C, I, E), in the walk if a call C [calls the static](js-globals.rofl.md#es_static_call) "of" of "Array" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node E at an index I.

`elem`(C, E) either:

1. if a call C [calls the static](js-globals.rofl.md#es_static_call) "of" of "Array" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node E at some index;
2. if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "fill" and C [passes](js-dataflow.rofl.md#arg_at) a node E at 0.

`lands`(V, J), in the walk either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "with";
   - C [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
   - C [is asked](js-bundles.rofl.md#does) at(nth(something), J);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(C, nth(something), J) in the walk;
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "fill";
   - [`elem`](js-jsx.rofl.md#elem)(C, V).

`gives_list` includes "splice", "with".

`elem`(C, lv(I)) if [`walked_list`](#walked_list)(C, X, "keys") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(C, I, lv(I)), in the walk if [`walked_list`](#walked_list)(C, X, "keys") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

In the flow:

Lv(an index I) may be as `lit` I if [`walked_list`](#walked_list)(something, X, something) and a node X [has the element](js-dataflow.rofl.md#array_elem) at I some node.

In the walk:

`elem`(C, pair(C, I)) if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(C, I, pair(C, I)), in the walk if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(pair(C, I), 0, lv(I)), in the walk if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(pair(C, I), 1, V), in the walk if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, V) in the walk.

`elem`(pair(C, I), V) if [`elem_at`](js-dataflow.rofl.md#elem_at)(pair(C, I), something, V) in the walk.

In the flow:

Pair(C, an index I) may be as `node` pair(C, I) if [`walked_list`](#walked_list)(C, X, "entries") and a node X [has the element](js-dataflow.rofl.md#array_elem) at I some node.

> `ee(J)`: J of each thing a list of lists holds

In the walk:

A node is asked a job N if all of:
  - [`of_lists`](#of_lists)(C, it);
  - a node C [is asked](js-bundles.rofl.md#does) at(`each`, J) or at(nth(something), J);
  - N is at(`each`, ee(J)).

<a id="of_lists"></a>`of_lists`(C, X) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "flat".

A node is asked a job N if all of:
  - [`mapped_flat`](#mapped_flat)(C, it);
  - a node C [is asked](js-bundles.rofl.md#does) at(`each`, J) or at(nth(something), J);
  - N is ee(J).

<a id="mapped_flat"></a>`mapped_flat`(C, E) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "flatMap";
  - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - F [gives back](js-text.rofl.md#ret) a node E.

<a id="ee_of"></a>`ee_of`(J) either:

1. if a node C [is asked](js-bundles.rofl.md#does) at(`each`, J) and [`of_lists`](#of_lists)(C, something);
2. if a node C [is asked](js-bundles.rofl.md#does) at(nth(something), J) and [`of_lists`](#of_lists)(C, something);
3. if a node C [is asked](js-bundles.rofl.md#does) at(`each`, J) and [`mapped_flat`](#mapped_flat)(C, something);
4. if a node C [is asked](js-bundles.rofl.md#does) at(nth(something), J) and [`mapped_flat`](#mapped_flat)(C, something).

Ee(J) hands on at(`each`, J) if [`ee_of`](#ee_of)(J).

`plain_t`(ee(J)) if [`ee_of`](#ee_of)(J).

`direct`(ee(J)), in the walk if [`ee_of`](#ee_of)(J).

A node

- is asked a job J if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "groupBy" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) it at 0;
  - C [is asked](js-bundles.rofl.md#does) at(K, J);
  - `string` is type_of(K).
- is an element of a node X if all of:
  - [`pair_loop`](#pair_loop)(D, X);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at it.

`worth`(U, I) if all of:
  - [`pair_loop`](#pair_loop)(D, X);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node U;
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

<a id="pair_loop"></a>`pair_loop`(D, X) if [`loop_decl`](js-text.rofl.md#loop_decl)(D, C) and [`walked_list`](#walked_list)(C, X, "entries").

> a list that was cut, sorted or filtered holds its things at other places: `xs.slice(1)[0]` is any of xs

<a id="moves_list"></a>`moves_list`(C, X) if all of:
  - [`same`](js-libraries.rofl.md#same)(C, X);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
  - [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main.

`born`(C) if [`moves_list`](#moves_list)(C, something).

A node X is asked a job N either:

1. if all of:
   - [`moves_list`](#moves_list)(C, X);
   - a node C [is asked](js-bundles.rofl.md#does) at(nth(something), J);
   - N is at(`each`, J);
2. if all of:
   - [`moves_list`](#moves_list)(C, X);
   - a node C [opens](js-walk-questions.rofl.md#open) a job T;
   - T [asks the key](js-walk-questions.rofl.md#j_at) nth(something) and J;
   - N is at(`each`, J).

> the place of a thing in a list written in sight, whether it is there, and how many there are

`operates`(C, "placeOf", 0, V) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`finds_place`](#finds_place)(K, something);
  - [`lists`](#lists)(X, something);
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

`finds_place` lists:

| arg 1 | arg 2 |
|---|---|
| "indexOf" | `place` |
| "includes" | `there` |

<a id="listed_text"></a>`listed_text`(X, I, V) if [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, E) in the walk and a node E [holds the literal](js-dataflow.rofl.md#lit_of) V.

<a id="held_text"></a>`held_text`(X, V) if [`listed_text`](#listed_text)(X, something, V).

`worth`(C, I) either:

1. if [`in_list`](#in_list)(C, X, `place`, V) and [`listed_text`](#listed_text)(X, I, V);
2. if [`in_list`](#in_list)(C, X, `there`, V), [`held_text`](#held_text)(X, V), and I is `true`;
3. if all of:
   - [`in_list`](#in_list)(C, X, `place`, V);
   - [`all_text`](#all_text)(X);
   - I is -1;
   - unless [`held_text`](#held_text)(X, V);
4. if all of:
   - [`in_list`](#in_list)(C, X, `there`, V);
   - [`all_text`](#all_text)(X);
   - I is `false`;
   - unless [`held_text`](#held_text)(X, V).

<a id="in_list"></a>`in_list`(C, Y, W, V) if all of:
  - [`lit_operand`](#lit_operand)(C, "placeOf", 0, V);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`finds_place`](#finds_place)(K, W);
  - [`lists`](#lists)(X, Y).

<a id="all_text"></a>`all_text`(X) if [`array`](#array)(X), unless [`grows`](#grows)(X), unless [`has_other`](#has_other)(X).

<a id="has_other"></a>`has_other`(X) if [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk, unless [`listed_text`](#listed_text)(X, I, something).

`worth`(E, N) if all of:
  - a node E [reads the key](js-bundles.rofl.md#mem) of a node X "length";
  - [`lists`](#lists)(X, Y);
  - N is the number of I such that ([`elem_at`](js-dataflow.rofl.md#elem_at)(Y, I, something) in the walk);
  - unless [`grows`](#grows)(Y).

`static_operand` lists:

| arg 1 | arg 2 | arg 3 | arg 4 | arg 5 |
|---|---|---|---|---|
| "isArray" | 0 | "Array" | "isArray" | 0 |
| "holds" | 0 | "Object" | "hasOwn" | 1 |
| "holds" | 1 | "Object" | "hasOwn" | 0 |

`operates`(C, Name, Part, X) if all of:
  - [`static_operand`](#static_operand)(Name, Part, Obj, Method, Place);
  - a call C [calls the static](js-globals.rofl.md#es_static_call) Method of Obj from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at Place.

`worth`(C, E) either:

1. if [`node_operand`](#node_operand)(C, "isArray", 0, N), [`array`](#array)(N), and E is `true`;
2. if [`lit_operand`](#lit_operand)(C, "isArray", 0, something) and E is `false`;
3. if all of:
   - [`node_operand`](#node_operand)(C, "isArray", 0, N);
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(N);
   - E is `false`.

Declared as facts:

- <a id="finds_place"></a>`finds_place` — rows in this file
- <a id="static_operand"></a>`static_operand` — rows in this file

> `Array.from({ length: 3 }, (_, i) => ..)`

`worth`(U, I) if all of:
  - [`from_length`](#from_length)(C, N);
  - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at 1 a node F;
  - F [takes](js-dataflow.rofl.md#param_of) Name at 1;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
  - [`small_place`](#small_place)(I);
  - I < N.

<a id="from_length"></a>`from_length`(C, N) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "from" of "Array" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - [`has`](js-jsx.rofl.md#has)(O, "length", L);
  - a node L [holds the literal](js-dataflow.rofl.md#lit_of) N;
  - `int` is type_of(N).

`small_place` includes 0, 1, 2, 3, 4, 5, 6, 7.

Declared as facts:

- <a id="small_place"></a>`small_place` — rows in this file

> AN OBJECT THAT STANDS ON ANOTHER, `Object.create(p)`, `Object.setPrototypeOf(o, p)`, `{ __proto__: p }`: what it does not hold is p's, and
> `this` in a method of p is the object the method is run on

<a id="heir_of"></a>`heir_of`(H, P) either:

1. if all of:
   - a call H [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - H [is handed](js-dataflow.rofl.md#arg_node) at 0 a node P;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(P);
2. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [holds the node](js-dataflow.rofl.md#node_of) H;
   - C [is handed](js-dataflow.rofl.md#arg_node) at 1 a node P;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(P);
   - H differs from P;
3. if all of:
   - [`has`](js-jsx.rofl.md#has)(H, "__proto__", X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) P;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(P).

<a id="holds_own"></a>`holds_own`(H, K) either:

1. if [`has`](js-jsx.rofl.md#has)(H, K, something);
2. if all of:
   - [`puts`](js-bundles.rofl.md#puts)(X, K, something);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) H;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(H).

A node is asked at(K, J) if all of:
  - [`heir_of`](#heir_of)(H, it);
  - [`asked`](js-concurrency.rofl.md#asked)(H, K, J) in the walk;
  - unless [`holds_own`](#holds_own)(H, K).

An invocation gets at -1 a node X if all of:
  - it [calls a member](js-callgraph.rofl.md#member_call) of X some key;
  - X [holds the node](js-dataflow.rofl.md#node_of) H;
  - [`heir_of`](#heir_of)(H, something).

`is_param`(T, M, -1), in the walk if all of:
  - a node T [is the this of](js-text.rofl.md#this_of) M;
  - [`has`](js-jsx.rofl.md#has)(P, something, M);
  - [`heir_of`](#heir_of)(something, P).

`has`(H, K, V) if all of:
  - a call H [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - H [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`has`](js-jsx.rofl.md#has)(L, K, D);
  - [`has`](js-jsx.rofl.md#has)(D, "value", V).

A node is the value of a node M if all of:
  - [`super_of_literal`](#super_of_literal)(it, H, K);
  - [`heir_of`](#heir_of)(H, P);
  - [`has`](js-jsx.rofl.md#has)(P, K, M).

<a id="super_of_literal"></a>`super_of_literal`(N, H, K) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, K);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node S;
  - [`inside`](#inside)(M, S);
  - [`obj_method`](js-dataflow.rofl.md#obj_method)(H, M).

> A CONVERSION RUNS THE OBJECT'S OWN METHOD: `${o}` its toString, `+o` and `'' + o` its valueOf or, with none, its toString, `x instanceof o`
> its Symbol.hasInstance; a template of nothing else is what that gives back. An object is asked one thing, `as_text` or `as_number`

<a id="converts_by"></a>`converts_by`(N, X, E) either:

1. if all of:
   - a node N [coerces](js-effects.rofl.md#coerces) a node X;
   - [`template`](#template)(N);
   - [`not_text`](#not_text)(X);
   - E is `as_text`;
2. if all of:
   - a node N [coerces](js-effects.rofl.md#coerces) a node X;
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(N, "+", something, something);
   - [`not_text`](#not_text)(X);
   - E is `as_number`;
3. if all of:
   - a node N [coerces](js-effects.rofl.md#coerces) a node X;
   - [`un_op`](js-dataflow.rofl.md#un_op)(N, Op, X);
   - [`signs`](#signs)(Op);
   - [`not_text`](#not_text)(X);
   - E is `as_number`;
4. if [`bin_op`](js-dataflow.rofl.md#bin_op)(N, "instanceof", something, X) and E is `symbol_has_instance`.

`signs` includes "+", "-", "~".

<a id="not_text"></a>`not_text`(X) if some node [coerces](js-effects.rofl.md#coerces) a node X, unless [`plain_text`](#plain_text)(X).

<a id="plain_text"></a>`plain_text`(X) either:

1. if [`literal`](#literal)(X, something);
2. if X [is no object](js-walk.rofl.md#no_object);
3. if [`template`](#template)(X);
4. if [`bin_op`](js-dataflow.rofl.md#bin_op)(X, something, something, something);
5. if [`un_op`](js-dataflow.rofl.md#un_op)(X, something, something);
6. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(X, Y) and [`plain_text`](#plain_text)(Y);
7. if X [reads the key](js-bundles.rofl.md#mem) of some node "length".

`has`(O, Q, V) either:

1. if all of:
   - a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding a node V;
   - P [spells](js-structure.rofl.md#key_name) K;
   - [`for_text`](#for_text)(K, Q);
2. if all of:
   - [`obj_method`](js-dataflow.rofl.md#obj_method)(O, V);
   - a node V [spells](js-structure.rofl.md#key_name) K;
   - [`for_text`](#for_text)(K, Q);
3. if all of:
   - a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding a node V;
   - P [spells](js-structure.rofl.md#key_name) "toString";
   - Q is `as_number`;
   - unless [`own_value`](#own_value)(O);
4. if all of:
   - [`obj_method`](js-dataflow.rofl.md#obj_method)(O, V);
   - a node V [spells](js-structure.rofl.md#key_name) "toString";
   - Q is `as_number`;
   - unless [`own_value`](#own_value)(O).

<a id="own_value"></a>`own_value`(O) either:

1. if a node P [spells](js-structure.rofl.md#key_name) "valueOf" and a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding some node;
2. if a node M [spells](js-structure.rofl.md#key_name) "valueOf" and [`obj_method`](js-dataflow.rofl.md#obj_method)(O, M).

Declared as facts:

- <a id="signs"></a>`signs` — rows in this file

> `class R extends Readable { _read() {..} }`: node's own `read` runs the method the heir writes, so for the walk that is what
> the class says under `read`. stream_runs(K, P): the host's K runs the heir's P at once

<a id="stream_runs"></a>`stream_runs` lists:

| arg 1 | arg 2 |
|---|---|
| "write" | "_write" |
| "write" | "_transform" |
| "end" | "_final" |
| "end" | "_flush" |
| "read" | "_read" |
| "destroy" | "_destroy" |

A class holds for its objects K and M if all of:
  - it [has the open method](js-dataflow.rofl.md#class_method) M;
  - M [spells](js-structure.rofl.md#key_name) P;
  - [`stream_runs`](#stream_runs)(K, P);
  - [`on_a_host`](#on_a_host)(it);
  - unless [`names_method`](#names_method)(it, K).

> ...and so where no class is written: `const d = new Duplex(); d._final = f`, `new Writable({ final(cb) {..} })`

<a id="stream_opt"></a>`stream_opt` lists:

| arg 1 | arg 2 |
|---|---|
| "write" | "write" |
| "write" | "transform" |
| "end" | "final" |
| "end" | "flush" |
| "read" | "read" |
| "destroy" | "destroy" |

<a id="stream_new"></a>`stream_new`(E) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, N) in the value;
  - a node N [holds the node](js-dataflow.rofl.md#node_of) X;
  - X [is a member of the builtin](js-host.rofl.md#builtin_member) of "node:stream" some key.

<a id="stream_does"></a>`stream_does`(E, K, F) either:

1. if all of:
   - [`stream_new`](#stream_new)(E);
   - an invocation E [is handed](js-dataflow.rofl.md#arg_node) at 0 a node O;
   - [`stream_opt`](#stream_opt)(K, P);
   - [`has`](js-jsx.rofl.md#has)(O, P, F);
2. if all of:
   - [`stream_new`](#stream_new)(E);
   - a node E [is asked](js-bundles.rofl.md#does) put(P, F);
   - [`stream_runs`](#stream_runs)(K, P).

`born`(E) if [`stream_does`](#stream_does)(E, something, something).

`lands`(F, J), in the walk either:

1. if [`stream_does`](#stream_does)(E, K, F) and a node E [is asked](js-bundles.rofl.md#does) at(K, J);
2. if all of:
   - [`stream_does`](#stream_does)(E, K, F);
   - [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, O);
   - [`need`](js-named-calls.rofl.md#need)(O, K, J).

<a id="on_a_host"></a>`on_a_host`(CD) if [`extends`](#extends)(CD, something), unless [the super](js-dataflow.rofl.md#super_of) of a class CD is some class.

<a id="names_method"></a>`names_method`(CD, K) if all of:
  - a class CD [has the open method](js-dataflow.rofl.md#class_method) M;
  - M [spells](js-structure.rofl.md#key_name) K;
  - [`stream_runs`](#stream_runs)(K, something).

A class CD holds for its objects Q and M either:

1. if all of:
   - CD [has the open method](js-dataflow.rofl.md#class_method) M;
   - M [spells](js-structure.rofl.md#key_name) K;
   - [`for_text`](#for_text)(K, Q);
2. if all of:
   - CD [has the open method](js-dataflow.rofl.md#class_method) M;
   - M [spells](js-structure.rofl.md#key_name) "toString";
   - Q is `as_number`.

`for_text` lists:

| arg 1 | arg 2 |
|---|---|
| "toString" | `as_text` |
| "valueOf" | `as_number` |
| `symbol_to_primitive` | `as_text` |
| `symbol_to_primitive` | `as_number` |

A node X is asked a job E either:

1. if all of:
   - [`converts_by`](#converts_by)(N, X, K);
   - a key K [is asked for](js-jsx.rofl.md#known);
   - E is at(K, cv(N));
2. if all of:
   - [`converts_by`](#converts_by)(N, X, K);
   - a key K [is asked for](js-jsx.rofl.md#known);
   - [`all_of_it`](#all_of_it)(N);
   - a node N [is asked something](js-walk-effects.rofl.md#busy);
   - E is at(K, back(to(N))).

`asker`(N) if [`all_of_it`](#all_of_it)(N).

<a id="all_of_it"></a>`all_of_it`(T) if all of:
  - [`template`](#template)(T);
  - a node T [coerces](js-effects.rofl.md#coerces) a node X;
  - unless [`literal`](#literal)(X, something);
  - unless [`has_words`](#has_words)(T).

<a id="has_words"></a>`has_words`(T) if all of:
  - [`template_part`](#template_part)(T, something, E);
  - [`literal`](#literal)(E, V);
  - V differs from "".

`all_of_it`(N) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(N, "+", L, something) and [`literal`](#literal)(L, "");
2. if [`bin_op`](js-dataflow.rofl.md#bin_op)(N, "+", something, L) and [`literal`](#literal)(L, "").

Declared as facts:

- <a id="for_text"></a>`for_text` — rows in this file

> `new C()` of a class a parameter brought

A node is asked run(E) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, it) in the value;
  - [`param`](js-named-calls.rofl.md#param)(it, something, something).

`runs`(E, M), in the walk if all of:
  - [`construct`](#construct)(E);
  - a node CD [is asked](js-bundles.rofl.md#does) run(E);
  - CD [stands as a class](js-prototypes.rofl.md#cls);
  - [`builds`](js-walk-literals.rofl.md#builds)(CD, M).

> a bound function handed to the host is the function

A node is asked hrun(M, I) if [`binds_fn`](js-named-calls.rofl.md#binds_fn)(B, it, something) and a node B [is asked](js-bundles.rofl.md#does) hrun(M, I).

> `pipe = (...fs) => (v) => fs.reduce((a, f) => f(a), v)`: of a list the call was handed, or one written in sight. What a function run so
> gives back is handed to the next, and over a list filled from everywhere (the middleware of yargs) each meets each: 72 055 calls that
> no test makes, against 1 027 without it

<a id="few_in"></a>`few_in`(X) either:

1. if [`given_list`](js-walk-lists.rofl.md#given_list)(X);
2. if [`array`](#array)(X);
3. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`few_in`](#few_in)(Y).

Cv(N) hands on run(N) if [`converts_by`](#converts_by)(N, something, something).

`plain_t`(cv(N)) if [`converts_by`](#converts_by)(N, something, something).

> A STRING BUILT FROM PARTS is known where its text is asked (`concat_wanted`, js-concat.rofl) and every part of it is

`leads_on`(E), in the walk if [`concat_wanted`](js-concat.rofl.md#concat_wanted)(E) and [`may_be_text`](js-concat.rofl.md#may_be_text)(E, something).

`stops`(E) either:

1. if all of:
   - [`asked_what`](#asked_what)(E);
   - [`concat_wanted`](js-concat.rofl.md#concat_wanted)(E);
   - [`may_be_form`](js-concat.rofl.md#may_be_form)(E, something);
2. if all of:
   - [`asked_what`](#asked_what)(E);
   - [`concat_wanted`](js-concat.rofl.md#concat_wanted)(E);
   - [`parts`](js-concat.rofl.md#parts)(E, something, P);
   - [`value_unknown`](#value_unknown)(P).

> what `p.then((v) => ..)` hands on is what p is worth; `Promise.allSettled(xs)` hands a record of each
> (asked what it is and nothing else: with every question it is one more way round the ring for every promise, and the whole vscode did not end)

A node is asked what(A) if [`then_hands`](#then_hands)(U, it) and a node U [is asked](js-bundles.rofl.md#does) what(A).

`leads_on`(U), in the walk if [`then_hands`](#then_hands)(U, something).

<a id="then_hands"></a>`then_hands`(U, X) if all of:
  - an invocation M [calls a then](js-controlflow.rofl.md#then_call) on a node X "then";
  - [`arg_node`](js-dataflow.rofl.md#arg_node)(M, 0, H) in the code;
  - H [takes](js-dataflow.rofl.md#param_of) Name at 0;
  - H [uses](js-dataflow.rofl.md#param_use) Name at a node U.

> `const [a, b] = xs` BY PLACE, where the list is written in sight, at the end of a function called there, or waited for by `Promise.all`:
> a list out of a field or a parameter is filled by strangers, and its places by place did not end on vscode

A node is an element of a node X if all of:
  - [`pattern_elem`](#pattern_elem)(P, something, it);
  - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is X;
  - [`near_list`](#near_list)(X).

`elof_at`(T, I) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node X;
  - [`near_list`](#near_list)(X).

<a id="near_list"></a>`near_list`(X) if [`array`](#array)(X), unless [`pushed_pair`](#pushed_pair)(X).

<a id="pushed_pair"></a>`pushed_pair`(X) if all of:
  - [`array`](#array)(X);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - C [calls a member](js-callgraph.rofl.md#member_call) of some node a key P;
  - [`adds`](js-text.rofl.md#adds)(P, something).

`near_list`(X) either:

1. if [`rest_elems`](#rest_elems)(something, something, X);
2. if all of:
   - [`from_pattern`](#from_pattern)(X);
   - X [is the value of](js-bundles.rofl.md#takes) a node Y;
   - [`near_list`](#near_list)(Y);
3. if all of:
   - [`from_pattern`](#from_pattern)(X);
   - [`near_copy`](#near_copy)(X, Y);
   - [`near_list`](#near_list)(Y);
4. if all of:
   - [`from_pattern`](#from_pattern)(X);
   - X [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`array`](#array)(E).

<a id="from_pattern"></a>`from_pattern`(X) if [`pattern_elem`](#pattern_elem)(P, something, something) and [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node X.

`from_pattern`(Y) if [`from_pattern`](#from_pattern)(X) and a node X [is the value of](js-bundles.rofl.md#takes) a node Y.

`from_pattern`(Y) if [`from_pattern`](#from_pattern)(X) and [`near_copy`](#near_copy)(X, Y).

<a id="near_copy"></a>`near_copy`(X, Y) either:

1. if [`host_src`](js-dataflow.rofl.md#host_src)(X, `same`, Y);
2. if [`x_comb`](js-text.rofl.md#x_comb)(X, "all") and X [passes](js-dataflow.rofl.md#arg_at) Y at 0;
3. if X [calls a member](js-callgraph.rofl.md#member_call) of Y a key G and [`gives_list`](js-concurrency.rofl.md#gives_list)(G) in the main.

> an arrow kept in a field and called by itself, `const { go } = new Task(); go()`: its `this` is the object that made it (asked what it is, as above)

B is asked in its frame `top` and what(A) if all of:
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) what(A);
  - [`runs`](js-callgraph.rofl.md#runs)(C, B) in the walk;
  - [`captures_this`](js-walk-closures.rofl.md#captures_this)(B, something, something);
  - C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - unless N [reads the key](js-bundles.rofl.md#mem) of some node some key.

> `Old.call(this, v)` in a class written as a function is its `super(v)`

`sup`(C) if all of:
  - an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by "call";
  - C [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
  - T [is the this of](js-text.rofl.md#this_of) F;
  - [`fn_class`](js-prototypes.rofl.md#fn_class)(F).

> `x instanceof C`, by the text of what C stands on

<a id="stands_by_text"></a>`stands_by_text`(CD, N) either:

1. if a node CD [is a class](js-dataflow.rofl.md#class_like) and N is CD;
2. if all of:
   - [`stands_by_text`](#stands_by_text)(CD, X);
   - [`extends`](#extends)(X, S);
   - a node S [holds the node](js-dataflow.rofl.md#node_of) N;
   - N [is a class](js-dataflow.rofl.md#class_like).

<a id="new_made"></a>`new_made`(E, CD) if [`node_operand`](#node_operand)(E, "instanceof", 0, N) and [`new_of`](js-callgraph.rofl.md#new_of)(N, CD) in the flow.

`worth`(E, N) either:

1. if all of:
   - [`new_made`](#new_made)(E, CD);
   - [`node_operand`](#node_operand)(E, "instanceof", 1, B);
   - [`stands_by_text`](#stands_by_text)(CD, B);
   - N is `true`;
2. if all of:
   - [`new_made`](#new_made)(E, CD);
   - [`node_operand`](#node_operand)(E, "instanceof", 1, B);
   - a node B [is a class](js-dataflow.rofl.md#class_like);
   - N is `false`;
   - unless [`stands_by_text`](#stands_by_text)(CD, B);
3. if [`lit_operand`](#lit_operand)(E, "instanceof", 0, something) and N is `false`.

> numbers read from digits, wherever the digits come from: `parseInt(raw, 10)`, `+raw`

`operates`(C, N, Y, Z) either:

1. if all of:
   - [`converts`](js-dataflow.rofl.md#converts)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
   - N is "toNumber";
   - Y is 0;
   - unless C [is given](js-structure.rofl.md#argument_at) at 1 some node;
2. if all of:
   - [`converts`](js-dataflow.rofl.md#converts)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
   - C [is given](js-structure.rofl.md#argument_at) at 1 a node R;
   - [`literal`](#literal)(R, 10);
   - N is "toNumber";
   - Y is 0;
3. if [`un_op`](js-dataflow.rofl.md#un_op)(C, "+", Z), N is "toNumber", and Y is 0.

`worth`(E, V) either:

1. if [`lit_operand`](#lit_operand)(E, "toNumber", 0, V) and `int` is type_of(V);
2. if all of:
   - [`lit_operand`](#lit_operand)(E, "toNumber", 0, S);
   - `string` is type_of(S);
   - [`key_index`](js-structure.rofl.md#key_index)(S, V).

`stops`(E) if all of:
  - [`lit_operand`](#lit_operand)(E, "toNumber", 0, S);
  - `string` is type_of(S);
  - unless [`key_number`](#key_number)(S).

In the code:

<a id="key_number"></a>`key_number`(S) if [`key_index`](js-structure.rofl.md#key_index)(S, something).

In the walk:

`num`(E, V, D) either:

1. if all of:
   - [`calc`](#calc)(E);
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "/", L, R);
   - [`num`](#num)(L, X, D1);
   - [`num`](#num)(R, B, D2);
   - D is D1 + D2 + 1;
   - D < 20;
   - B > 0;
   - V is X / B;
   - X is V * B;
2. if all of:
   - [`calc`](#calc)(E);
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "%", L, R);
   - [`num`](#num)(L, X, D1);
   - [`num`](#num)(R, B, D2);
   - D is D1 + D2 + 1;
   - D < 20;
   - B > 0;
   - X >= 0;
   - Q is X / B;
   - P is Q * B;
   - V is X - P.

> a class or a function written as an expression knows itself by its own name

A node is the value of a node F if all of:
  - [`names_itself`](#names_itself)(F, Name);
  - it [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - [`at`](#at)(F, File, something);
  - [`inside`](#inside)(F, it).

<a id="names_itself"></a>`names_itself`(F, Name) if all of:
  - a node F [is a class](js-dataflow.rofl.md#class_like);
  - [`binds`](js-walk.rofl.md#binds)(F, Name) in the value;
  - Name differs from "this";
  - Name differs from "arguments";
  - unless [`decl`](#decl)(F, something).

> a constructor that gives back an object of its own

A node is the value of a node X if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(it, CD) in the flow;
  - a class CD [has its own constructor](js-dataflow.rofl.md#own_ctor) M;
  - M [returns to its call](js-surface.rofl.md#call_returns) X;
  - X [is an object literal](js-dataflow.rofl.md#obj_lit).

> A LIST PUT IN ANOTHER ORDER, `xs.sort()`, or cut in place, `xs.splice(1, 2, v)`: what is read at a place of it is any of its things

<a id="stirred"></a>`stirred`(Y) if all of:
  - [`lists`](#lists)(X, Y);
  - some invocation [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`reorders`](js-dataflow.rofl.md#reorders)(K).

A node is asked a job J if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(X, nth(something), J) in the walk;
  - [`stirred`](#stirred)(X);
  - [`elem`](js-jsx.rofl.md#elem)(X, it).

`elem`(Y, E) if all of:
  - [`lists`](#lists)(X, Y);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "splice";
  - C [passes](js-dataflow.rofl.md#arg_at) a node E at an index I;
  - I > 1.

`grows`(Y) if all of:
  - [`lists`](#lists)(X, Y);
  - some invocation [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`cuts_off`](#cuts_off)(K).

`cuts_off` includes "splice", "shift", "pop".

Declared as facts:

- <a id="cuts_off"></a>`cuts_off` — rows in this file

> `await o` of an object with a `then` of its own is what that hands its first parameter

A node is the value of a node V if all of:
  - [`awaits`](#awaits)(it, X);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`has`](js-jsx.rofl.md#has)(O, "then", M);
  - M [takes](js-dataflow.rofl.md#param_of) Name at 0;
  - M [uses](js-dataflow.rofl.md#param_use) Name at a node N;
  - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) V at 0.

> `return f()` of a parameter with a default, at a call that hands nothing there

`hangs`(C, D, W) if all of:
  - [`via`](js-walk-sources.rofl.md#via)(F, I, W);
  - [`x_pdef`](js-text.rofl.md#x_pdef)(F, I, D);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - unless an invocation C [passes](js-dataflow.rofl.md#arg_at) some node at an index I.

> `a?.b` of nothing is undefined, and so is `a?.()`

`operates`(E, N, Y, X) either:

1. if all of:
   - [`optional`](#optional)(E);
   - a node E [reads a key of](js-structure.rofl.md#object_of) a node X;
   - N is "opt";
   - Y is 0;
2. if all of:
   - [`optional`](#optional)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
   - N is "opt";
   - Y is 0.

`worth`(E, `undefined`) if [`lit_operand`](#lit_operand)(E, "opt", 0, V) and [`nothing`](#nothing)(V).

`nothing` includes `undefined`, `null`.

Declared as facts:

- <a id="nothing"></a>`nothing` — rows in this file

> two things made at two places are two, and a thing is no text

`worth`(E, NB) either:

1. if all of:
   - [`node_operand`](#node_operand)(E, Op, 0, N);
   - [`node_operand`](#node_operand)(E, Op, 1, M);
   - N differs from M;
   - [`compares`](js-guards.rofl.md#compares)(Op, B) in the main;
   - [`opposite`](#opposite)(B, NB);
2. if all of:
   - [`node_operand`](#node_operand)(E, Op, 0, N);
   - [`node_operand`](#node_operand)(E, Op, 1, N);
   - [`compares`](js-guards.rofl.md#compares)(Op, NB) in the main;
   - [`opposite`](#opposite)(NB, something);
3. if all of:
   - [`a_node`](#a_node)(E, Op, I);
   - [`a_lit`](#a_lit)(E, Op, J);
   - I differs from J;
   - [`strict`](#strict)(Op);
   - [`compares`](js-guards.rofl.md#compares)(Op, B) in the main;
   - [`opposite`](#opposite)(B, NB).

<a id="a_node"></a>`a_node`(E, Op, I) if [`node_operand`](#node_operand)(E, Op, I, something) and [`strict`](#strict)(Op).

<a id="a_lit"></a>`a_lit`(E, Op, I) if [`lit_operand`](#lit_operand)(E, Op, I, something) and [`strict`](#strict)(Op).

> an error is one of its own name, of the class it stands on, and of `Error`

`worth`(E, `true`) if all of:
  - [`node_operand`](#node_operand)(E, "instanceof", 0, N);
  - [`error_kind`](#error_kind)(N, Name);
  - [`instance_of_global`](#instance_of_global)(E, Name).

<a id="instance_of_global"></a>`instance_of_global`(E, Name) if all of:
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "instanceof", something, R);
  - a node R [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`error_name`](#error_name)(Name).

<a id="error_kind"></a>`error_kind`(N, Name) either:

1. if [`error_made`](#error_made)(N, Name);
2. if [`error_made`](#error_made)(N, something) and Name is "Error";
3. if all of:
   - [`new_of`](js-callgraph.rofl.md#new_of)(N, CD) in the flow;
   - [`stands_by_text`](#stands_by_text)(CD, X);
   - [`extends`](#extends)(X, S);
   - a node S [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
   - [`error_name`](#error_name)(Name);
4. if all of:
   - [`new_of`](js-callgraph.rofl.md#new_of)(N, CD) in the flow;
   - [`stands_by_text`](#stands_by_text)(CD, X);
   - [`error_class`](#error_class)(X);
   - Name is "Error".

> `'a/b'.split('/')[0]`, `const [h, t] = s.split(':')`

`operates`(E, N, Y, X) either:

1. if all of:
   - [`piece_of`](#piece_of)(E, C, something);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X some key;
   - N is "piece";
   - Y is 0;
2. if all of:
   - [`piece_of`](#piece_of)(E, C, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - N is "piece";
   - Y is 1.

<a id="piece_of"></a>`piece_of`(E, C, I) either:

1. if all of:
   - a node E [has the computed key](js-dataflow.rofl.md#computed_key) Q;
   - E [reads a key of](js-structure.rofl.md#object_of) a node C;
   - C [calls a member](js-callgraph.rofl.md#member_call) of some node "split";
   - Q [holds the literal](js-dataflow.rofl.md#lit_of) I;
   - `int` is type_of(I);
2. if all of:
   - [`pattern_elem`](#pattern_elem)(P, I, T);
   - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node C;
   - C [calls a member](js-callgraph.rofl.md#member_call) of some node "split";
   - [`names_a_use`](#names_a_use)(T, E).

`worth`(E, T) either:

1. if all of:
   - [`piece_of`](#piece_of)(E, something, I);
   - [`cut_text`](#cut_text)(E, "piece", S);
   - [`lit_operand`](#lit_operand)(E, "piece", 1, P);
   - `string` is type_of(P);
   - P differs from "";
   - N is the number of segments of S split by P;
   - I < N;
   - T is the segment I of S split by P;
2. if all of:
   - [`piece_of`](#piece_of)(E, something, I);
   - [`cut_text`](#cut_text)(E, "piece", S);
   - [`lit_operand`](#lit_operand)(E, "piece", 1, P);
   - `string` is type_of(P);
   - P differs from "";
   - N is the number of segments of S split by P;
   - I >= N;
   - T is `undefined`.

> `k in o`, `Object.hasOwn(o, k)`, `o.hasOwnProperty(k)` of a literal that holds it

`operates`(E, N, X, K) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "in", K, something), N is "holds", and X is 0;
2. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "in", something, K), N is "holds", and X is 1;
3. if all of:
   - E [calls a member](js-callgraph.rofl.md#member_call) of some node "hasOwnProperty";
   - E [passes](js-dataflow.rofl.md#arg_at) K at 0;
   - N is "holds";
   - X is 0;
4. if all of:
   - E [calls a member](js-callgraph.rofl.md#member_call) of K "hasOwnProperty";
   - N is "holds";
   - X is 1.

`worth`(E, `true`) if all of:
  - [`lit_operand`](#lit_operand)(E, "holds", 0, K);
  - [`node_operand`](#node_operand)(E, "holds", 1, O);
  - [`has`](js-jsx.rofl.md#has)(O, K, something).

`stops`(E) if all of:
  - [`lit_operand`](#lit_operand)(E, "holds", 0, K);
  - [`node_operand`](#node_operand)(E, "holds", 1, O);
  - unless [`holds_own`](#holds_own)(O, K).

> `Reflect.get(o, k)` is `o[k]`, and `Reflect.set(o, k, v)` puts it there

A node reads the key of a node O a key K if all of:
  - it [calls the static](js-globals.rofl.md#es_static_call) "get" of "Reflect" from some release;
  - it [passes](js-dataflow.rofl.md#arg_at) O at 0;
  - [`arg_lit`](js-dataflow.rofl.md#arg_lit)(it, 1, K).

`has`(O, K, V) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "set" of "Reflect" from some release;
  - C [is handed](js-dataflow.rofl.md#arg_node) at 0 a node O;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - [`arg_lit`](js-dataflow.rofl.md#arg_lit)(C, 1, K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at 2.

> WHERE AN ANSWER LOOKED WHOLE AND WAS NOT, found by `npm run js:v8` over code nobody wrote for it.
> what a function makes and gives back, beside the literals it may give back

`said`(T, `node`, E), in the walk if o(something, something, E) [asks of the object](js-named-calls.rofl.md#inst) T and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`value_of`(X, `node`, E) if o(something, something, E) [asks of the object](js-named-calls.rofl.md#inst) what(X).

> `o.k += v`: what is put there no text says

`puts`(O, K, X) if [`mwrite_sum`](js-dataflow.rofl.md#mwrite_sum)(O, K, X).

> a parameter written as a pattern takes its default where the call hands nothing

`hands_q`(R, D) if [`pat_default`](js-dataflow.rofl.md#pat_default)(R, D) in the walk.

`pat_default`(R, D), in the walk if all of:
  - [`par_pat`](#par_pat)(R);
  - [`param_wrap`](js-dataflow.rofl.md#param_wrap)(something, something, W, R);
  - [`assign`](#assign)(W, R, D).

> a function that ends in a call of the host's, `return Object.freeze(o)`, is worth what that call is

A node is asked a job J if all of:
  - it [is asked within](js-walk-sources.rofl.md#inner) some frame and J;
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
  - [`host_src`](js-dataflow.rofl.md#host_src)(it, something, something).

`unsure`(J), in the walk either:

1. if all of:
   - a node E [is asked within](js-walk-sources.rofl.md#inner) some frame and J;
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - [`call_open`](js-callgraph.rofl.md#call_open)(E);
2. if all of:
   - a node E [is asked within](js-walk-sources.rofl.md#inner) some frame and J;
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - [`of_host`](#of_host)(E).

<a id="of_host"></a>`of_host`(E) either:

1. if an invocation E [is an external call of](js-dataflow.rofl.md#ext_call) some module;
2. if all of:
   - an invocation E [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
   - [`lib_instance_member`](#lib_instance_member)(something, K);
   - unless [`host_made`](#host_made)(E).

<a id="host_made"></a>`host_made`(E) if [`host_src`](js-dataflow.rofl.md#host_src)(E, something, something).

A node is asked what(A) if it [is asked within](js-walk-sources.rofl.md#inner) some frame and what(A).

> `this.#n += v`: every write of a private name stands in its class

`stops`(N) if all of:
  - [`asked_what`](#asked_what)(N);
  - N [binds privately to](js-dataflow.rofl.md#private_binds) a node M;
  - L [binds privately to](js-dataflow.rofl.md#private_binds) M;
  - [`open_write`](js-structure.rofl.md#open_write)(something, L).

> `xs.reduce((a, x) => { .. })` whose function gives nothing back

`worth`(C, `undefined`) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
  - [`host_returns`](#host_returns)(`array`, K, `result`);
  - C [is handed](js-dataflow.rofl.md#arg_node) at 0 a node F;
  - [`gives_none`](#gives_none)(F).

`asked_what`(E) if [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, something).

`unsure`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, T);
  - unless [`yes_no`](#yes_no)(E).

> what the outside gives back may be anything, nothing too: `/a/.exec(s)`, `const { join } = require('path')`

In the flow:

`value_unknown`(X) if a node X [is found to point to](js-walk-values.rofl.md#node_at) a node N and [`from_outside`](#from_outside)(N).

In the walk:

`unsure`(T), in the walk if [`said`](js-races.rofl.md#said)(T, `node`, N) in the walk and [`from_outside`](#from_outside)(N).

> a getter is no value itself: `const { K } = C` where C says `static get K()`

In the flow:

`value_unknown`(X) if all of:
  - [`value_of`](js-named-calls.rofl.md#value_of)(X, `node`, N);
  - [`getter`](js-named-calls.rofl.md#getter)(N, N) in the value;
  - [`value_asked`](js-api-effects.rofl.md#value_asked)(X).

In the walk:

<a id="from_outside"></a>`from_outside`(C) either:

1. if a node C [comes out of](js-dataflow.rofl.md#external_value) some module;
2. if a call C [calls the host global](js-host.rofl.md#host_global_call) some name of some host.

> A PARAMETER NOBODY HANDED: undefined, for a call written with fewer arguments; unknown where no call is seen to hand it

`said`(as(F, I), `lit`, `undefined`), in the walk if all of:
  - [`text_place`](#text_place)(F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`hands_few`](#hands_few)(C, N);
  - I >= N.

<a id="text_place"></a>`text_place`(F, I) if all of:
  - as(F, I) [is a job of its own](js-walk-questions.rofl.md#tok);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(as(F, I));
  - [`place_no`](js-named-calls.rofl.md#place_no)(I);
  - unless [`defaulted`](js-guards.rofl.md#defaulted)(F, I) in the walk.

<a id="hands_few"></a>`hands_few`(C, N) if all of:
  - an invocation C [has the number of arguments](js-surface.rofl.md#arg_count) N;
  - unless [`spread_args`](#spread_args)(C, something, something);
  - unless [`hands_oddly`](#hands_oddly)(C).

`calls_oddly` includes "call", "apply", "bind".

<a id="hands_oddly"></a>`hands_oddly`(C) if [`calls_oddly`](#calls_oddly)(Method) and an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node Method.

`defaulted`(F, I), in the walk if [`x_pdef`](js-text.rofl.md#x_pdef)(F, I, something).

`stops`(E) if all of:
  - [`asked_what`](#asked_what)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless [`answer_comes`](#answer_comes)(as(F, I));
  - unless [`defaulted`](js-guards.rofl.md#defaulted)(F, I) in the walk.

Declared as facts:

- <a id="calls_oddly"></a>`calls_oddly` — rows in this file

> WHAT IS NOT THERE is undefined: a place past the end of a list written in sight, a name an object literal does not hold.
> It is one value for the whole program: asked what it is and nothing else, or what one place writes into it another would read out of it

Lv(`undefined`) is asked what(X) if [`not_there`](#not_there)(J) and [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X).

`said`(J, N, E), in the walk either:

1. if all of:
   - [`not_there`](#not_there)(J);
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - N is `lit`;
   - E is `undefined`;
2. if all of:
   - [`not_there`](#not_there)(T);
   - [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J);
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - N is `lit`;
   - E is `undefined`.

<a id="not_there"></a>`not_there`(J) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(X, nth(I), J) in the walk;
  - [`written_len`](#written_len)(X, N);
  - `int` is type_of(I);
  - I >= N.

<a id="written_len"></a>`written_len`(X, N) either:

1. if all of:
   - [`array`](#array)(X);
   - N is the number of I such that ([`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk);
   - unless [`grows`](#grows)(X);
2. if all of:
   - [`array`](#array)(X);
   - N is 0;
   - unless [`grows`](#grows)(X);
   - unless [`elem_at`](js-dataflow.rofl.md#elem_at)(X, something, something) in the walk.

<a id="lacks"></a>`lacks`(O, J) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk;
  - [`plain_lit`](#plain_lit)(O);
  - `string` is type_of(K);
  - unless [`holds_own`](#holds_own)(O, K);
  - unless [`of_every`](#of_every)(K);
  - unless [`with_else`](#with_else)(J).

<a id="text_at_key"></a>`text_at_key`(T, K, J) if all of:
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and J;
  - `string` is type_of(K).

`lacks`(O, J) either:

1. if all of:
   - [`does_full`](js-walk-questions.rofl.md#does_full)(O, T);
   - [`text_at_key`](#text_at_key)(T, K, J);
   - [`plain_lit`](#plain_lit)(O);
   - unless [`holds_own`](#holds_own)(O, K);
   - unless [`of_every`](#of_every)(K);
   - unless [`else_given`](#else_given)(T, K);
2. if all of:
   - O [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`plain_lit`](#plain_lit)(O);
   - [`lit_k`](js-walk-values.rofl.md#lit_k)(T, K);
   - `string` is type_of(K);
   - J is rd(T, K);
   - unless [`holds_own`](#holds_own)(O, K);
   - unless [`of_every`](#of_every)(K);
   - unless [`else_given`](#else_given)(T, K).

`not_there`(J) if [`lacks`](#lacks)(O, J), unless [`spread_in`](#spread_in)(O).

> (`{ ...base, k: v }` asks base for k and has its own: whether base is asked for itself the job does not say)

`unsure`(J), in the walk if all of:
  - [`lacks`](#lacks)(O, J);
  - [`spread_in`](#spread_in)(O);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J).

<a id="spread_in"></a>`spread_in`(O) if [`spread`](js-jsx.rofl.md#spread)(something, X) and a node X [holds the node](js-dataflow.rofl.md#node_of) O.

> (`{ port = 80 }`: a name with a default never holds it)

<a id="else_given"></a>`else_given`(as(F, I), K) if all of:
  - [`param`](js-named-calls.rofl.md#param)(F, I, R) in the value;
  - [`pattern_prop`](#pattern_prop)(R, K, N);
  - [`with_else`](#with_else)(to(N)).

<a id="with_else"></a>`with_else`(E) either:

1. if all of:
   - some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and N;
   - [`assign`](#assign)(something, N, something);
   - E is to(N);
2. if [`pat_default`](js-dataflow.rofl.md#pat_default)(W) and E is to(W).

<a id="plain_lit"></a>`plain_lit`(O) if all of:
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - unless [`spread_props`](#spread_props)(O, something, something);
  - unless [`heir_of`](#heir_of)(O, something);
  - unless [`open_keyed`](#open_keyed)(O).

<a id="open_keyed"></a>`open_keyed`(O) either:

1. if all of:
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
   - a node L [reads a key of](js-structure.rofl.md#object_of) X;
   - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
   - [`assign`](#assign)(something, L, something);
2. if a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding some node and [`key_expr`](#key_expr)(P, something).

<a id="of_every"></a>`of_every`(K) if [`lib_instance_member`](#lib_instance_member)("Object", K).

`of_every` includes "constructor", "__proto__".

`may_be` lists:

| node | kind | value |
|---|---|---|
| lv(`undefined`) | `lit` | `undefined` |

> a call is worth what its function gives back, and which function that is may itself be unknown: `re.exec(s)` where one test put an
> `exec` of its own on some object

`stops`(C) either:

1. if [`asked_what`](#asked_what)(C) and [`call_open`](js-callgraph.rofl.md#call_open)(C);
2. if all of:
   - [`asked_what`](#asked_what)(C);
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`param`](js-named-calls.rofl.md#param)(N, something, something).

> a function handed to the outside, `t.throws(merge.bind(null, 1))`, is called there with what nobody sees

`stops`(E) if all of:
  - [`asked_what`](#asked_what)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, something);
  - [`handed_out`](js-surface.rofl.md#handed_out)(F) in the walk.

`handed_out`(F), in the walk either:

1. if all of:
   - [`goes_out`](#goes_out)(Y);
   - a node Y [holds the node](js-dataflow.rofl.md#node_of) F;
   - F is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`goes_out`](#goes_out)(Y);
   - an invocation Y [calls a member](js-callgraph.rofl.md#member_call) of a node X "bind";
   - X [holds the node](js-dataflow.rofl.md#node_of) F;
   - F is a [function](js-callgraph.rofl.md#fn_node);
3. if all of:
   - [`goes_out`](#goes_out)(Y);
   - an invocation Y [calls a member](js-callgraph.rofl.md#member_call) of a node X "bind";
   - X [reads the key](js-bundles.rofl.md#mem) of some node a key K;
   - [`puts`](js-bundles.rofl.md#puts)(something, K, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - F is a [function](js-callgraph.rofl.md#fn_node).

<a id="goes_out"></a>`goes_out`(X) either:

1. if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and [`call_open`](js-callgraph.rofl.md#call_open)(C);
2. if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and C [is an external call of](js-dataflow.rofl.md#ext_call) some module.

> a list written in sight may grow where its name is put to a place, `xs[xs.length] = v`, or handed on

`grows`(Y) either:

1. if all of:
   - [`lists`](#lists)(X, Y);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
   - L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
   - [`assign`](#assign)(something, L, something);
2. if all of:
   - [`lists`](#lists)(X, Y);
   - [`ref`](#ref)(X, something);
   - unless some node [reads a key of](js-structure.rofl.md#object_of) a node X;
   - unless [`only_walked`](#only_walked)(X).

<a id="only_walked"></a>`only_walked`(X) either:

1. if [`loop_decl`](js-text.rofl.md#loop_decl)(something, X);
2. if [`iterates`](#iterates)(something, something, X);
3. if [the pattern source](js-dataflow.rofl.md#pattern_source) of some node is X.

> ANSWERS THAT ARE FEW, by what the model fell silent at most often (`npm run js:v8` over random programs and foreign code).
> a counter of a loop, `for (let i = 0; i < 3; i++)`, changed nowhere else: every number it goes through

<a id="count_loop"></a>`count_loop`(L, D, Y, M) if all of:
  - [`repeats`](#repeats)(L, B);
  - [`nth`](#nth)(L, 0, Ds);
  - [`nth`](#nth)(Ds, something, D);
  - D [binds](js-dataflow.rofl.md#binder) some name to a node Init in some file;
  - [`literal`](#literal)(Init, Y);
  - `int` is type_of(Y);
  - [`nth`](#nth)(L, 1, G);
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(G, Op, T, R);
  - a node T [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`literal`](#literal)(R, N);
  - `int` is type_of(N);
  - [`past`](#past)(Op, P);
  - M is N + P;
  - [`executes_if`](#executes_if)(B, G, `truthy`);
  - [`executes_if`](#executes_if)(U, G, `truthy`);
  - [`unary`](#unary)(U, "++", X);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
  - unless [`also_written`](#also_written)(D, U).

`past` lists:

| arg 1 | arg 2 |
|---|---|
| "<" | 0 |
| "<=" | 1 |

<a id="also_written"></a>`also_written`(D, U) if all of:
  - [`unary`](#unary)(U, "++", X);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) a node D;
  - D [is written at](js-dataflow.rofl.md#write_of) a node W;
  - W differs from U;
  - W differs from D.

<a id="counts_up"></a>`counts_up`(D) if [`count_loop`](#count_loop)(something, D, X, M), S is M - X, and S <= 50.

<a id="goes_by"></a>`goes_by`(D, X) either:

1. if [`count_loop`](#count_loop)(something, D, X, something) and [`counts_up`](#counts_up)(D);
2. if all of:
   - [`goes_by`](#goes_by)(D, U);
   - [`count_loop`](#count_loop)(something, D, something, M);
   - U < M;
   - X is U + 1.

`worth`(E, V) either:

1. if all of:
   - [`asked_what`](#asked_what)(E);
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`counts_up`](#counts_up)(D);
   - [`count_loop`](#count_loop)(L, D, something, M);
   - [`goes_by`](#goes_by)(D, V);
   - V < M;
   - [`repeats`](#repeats)(L, B);
   - [`inside`](#inside)(B, E);
2. if all of:
   - [`asked_what`](#asked_what)(E);
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`counts_up`](#counts_up)(D);
   - [`goes_by`](#goes_by)(D, V);
   - unless [`one_after`](#one_after)(E).

<a id="one_after"></a>`one_after`(E) if all of:
  - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`counts_up`](#counts_up)(D);
  - [`count_loop`](#count_loop)(L, D, something, something);
  - [`repeats`](#repeats)(L, B);
  - [`inside`](#inside)(B, E).

Declared as facts:

- <a id="past"></a>`past` — rows in this file

> sums and products of values from anywhere, while they stay small: a loop that adds goes on for ever, and there the answer stops

`operates`(E, Op, N, L) either:

1. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, L, something);
   - [`reckons`](#reckons)(Op);
   - N is 0;
2. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, something, L);
   - [`reckons`](#reckons)(Op);
   - N is 1.

`reckons` includes "+", "-", "*", "/", "%".

Declared as facts:

- <a id="reckons"></a>`reckons` — rows in this file

> (two numbers that both come from elsewhere are reckoned while they are small: at a hundred places of vscode every number met every other)

<a id="small_two"></a>`small_two`(E, Op, X, B) either:

1. if all of:
   - [`written_side`](#written_side)(E);
   - [`int_operand`](#int_operand)(E, Op, 0, X);
   - [`int_operand`](#int_operand)(E, Op, 1, B);
   - [`reckons`](#reckons)(Op);
2. if [`small_int`](#small_int)(E, Op, 0, X) and [`small_int`](#small_int)(E, Op, 1, B).

<a id="small_int"></a>`small_int`(E, Op, I, V) if [`reckons`](#reckons)(Op), [`int_operand`](#int_operand)(E, Op, I, V), V < 50, and V > -50.

<a id="big_int"></a>`big_int`(E) either:

1. if [`reckons`](#reckons)(Op), [`int_operand`](#int_operand)(E, Op, something, V), and V >= 50;
2. if [`reckons`](#reckons)(Op), [`int_operand`](#int_operand)(E, Op, something, V), and V <= -50.

<a id="written_side"></a>`written_side`(E) if all of:
  - [`operates`](#operates)(E, Op, something, X);
  - [`reckons`](#reckons)(Op);
  - [`one_text`](#one_text)(X).

<a id="sum_is"></a>`sum_is`(E, Op, X, B, V) either:

1. if [`small_two`](#small_two)(E, Op, A, B), Op is "+", V is A + B, V < 200, and V > -200;
2. if [`small_two`](#small_two)(E, Op, A, B), Op is "-", V is A - B, V < 200, and V > -200;
3. if [`small_two`](#small_two)(E, Op, A, B), Op is "*", V is A * B, V < 200, and V > -200;
4. if all of:
   - [`small_two`](#small_two)(E, Op, A, B);
   - Op is "/";
   - B differs from 0;
   - V is A / B;
   - A is V * B;
   - V < 200;
   - V > -200;
5. if all of:
   - [`small_two`](#small_two)(E, Op, A, B);
   - Op is "%";
   - B > 0;
   - A >= 0;
   - Q is A / B;
   - P is Q * B;
   - V is A - P.

`worth`(E, V) if [`sum_is`](#sum_is)(E, something, something, something, V).

<a id="came_out"></a>`came_out`(E, X, B) if [`sum_is`](#sum_is)(E, something, X, B, something).

> (a text joined to a text is js-concat.rofl's: a rule that joins may not read what it made)

`stops`(E) either:

1. if all of:
   - [`small_two`](#small_two)(E, something, X, B);
   - unless [`came_out`](#came_out)(E, X, B);
   - unless [`num`](#num)(E, something, something);
   - unless [`composed`](js-concat.rofl.md#composed)(E);
2. if all of:
   - [`big_int`](#big_int)(E);
   - [`int_operand`](#int_operand)(E, something, 0, something);
   - [`int_operand`](#int_operand)(E, something, 1, something);
   - unless [`written_side`](#written_side)(E);
   - unless [`num`](#num)(E, something, something);
   - unless [`composed`](js-concat.rofl.md#composed)(E);
3. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, something, V);
   - [`reckons`](#reckons)(Op);
   - T is type_of(V);
   - T differs from `int`;
   - unless [`num`](#num)(E, something, something);
   - unless [`composed`](js-concat.rofl.md#composed)(E);
4. if all of:
   - [`node_operand`](#node_operand)(E, Op, something, N);
   - [`reckons`](#reckons)(Op);
   - unless [`glued`](#glued)(N).

> `String(s)` of a text is that text

`operates`(C, "String", 0, X) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, G) in the value;
  - a node G [refers to the free](js-dataflow.rofl.md#free_global) "String" in some file;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`worth`(C, S) if [`lit_operand`](#lit_operand)(C, "String", 0, S) and `string` is type_of(S).

`stops`(C) either:

1. if [`lit_operand`](#lit_operand)(C, "String", 0, S), T is type_of(S), and T differs from `string`;
2. if [`node_operand`](#node_operand)(C, "String", 0, N), unless [`glued`](#glued)(N).

> a text put together is no other thing beside a text: what is read of it stops where its letters are not known

`stops`(E) if all of:
  - [`node_operand`](#node_operand)(E, Op, something, N);
  - [`glued`](#glued)(N);
  - [`by_letters`](#by_letters)(Op).

<a id="by_letters"></a>`by_letters`(Op) either:

1. if [`compares`](js-guards.rofl.md#compares)(Op, something) in the main;
2. if [`cuts`](#cuts)(Op).

`by_letters` includes "length", "piece", "toNumber".

> `k in o` where the text also deletes it

`stops`(E) if all of:
  - [`lit_operand`](#lit_operand)(E, "holds", 0, K);
  - [`node_operand`](#node_operand)(E, "holds", 1, O);
  - [`taken_out`](#taken_out)(O, K).

<a id="taken_out"></a>`taken_out`(O, K) if all of:
  - [`unary`](#unary)(something, "delete", M);
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, X, K);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) O.

> what a function gives back by a name that stands for another thing is asked of that thing too, for the values asked for alone

<a id="goes_from"></a>`goes_from`(E) if all of:
  - [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, something);
  - [`value_end`](js-named-calls.rofl.md#value_end)(E);
  - a node E [is the value of](js-bundles.rofl.md#takes) some node.

> `this` in a method or a constructor is each object made of the class, or of one that stands on it

<a id="self_is"></a>`self_is`(E, N) if all of:
  - [`asked_what`](#asked_what)(E);
  - a node E [is the this of the class](js-prototypes.rofl.md#in_class) X;
  - a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) X;
  - [`new_of`](js-callgraph.rofl.md#new_of)(N, CD) in the flow.

`value_of`(X, `node`, N) if [`self_is`](#self_is)(E, N) and a node E [is asked](js-bundles.rofl.md#does) what(X).

`said`(T, X, N), in the walk either:

1. if all of:
   - [`self_is`](#self_is)(E, N);
   - [`does_lit`](js-walk-questions.rofl.md#does_lit)(E, T);
   - X is `node`;
2. if all of:
   - [`self_is`](#self_is)(E, N);
   - [`asked_lit`](js-walk-objects.rofl.md#asked_lit)(E, T);
   - X is `node`.

`leads_on`(E), in the walk if [`self_is`](#self_is)(E, something).

