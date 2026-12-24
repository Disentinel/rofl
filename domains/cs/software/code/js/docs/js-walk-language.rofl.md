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
- from js-callgraph, in the code: [await_arg](js-callgraph.rofl.md#await_arg), [callback_site](js-callgraph.rofl.md#callback_site), [fn_node](js-callgraph.rofl.md#fn_node), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs), [type_word](js-callgraph.rofl.md#type_word)
- from js-callgraph, in the flow: [call_open](js-callgraph.rofl.md#call_open), [member_call](js-callgraph.rofl.md#member_call)
- from js-concat, in the code: [plus_operand](js-concat.rofl.md#plus_operand)
- from js-concat, in the flow: [composed](js-concat.rofl.md#composed), [concat_wanted](js-concat.rofl.md#concat_wanted), [may_be_form](js-concat.rofl.md#may_be_form), [may_be_text](js-concat.rofl.md#may_be_text), [parts](js-concat.rofl.md#parts)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [sync_body](js-controlflow.rofl.md#sync_body), [try_walk](js-controlflow.rofl.md#try_walk)
- from js-controlflow, in the flow: [rejected_need](js-controlflow.rofl.md#rejected_need), [takes_rejection](js-controlflow.rofl.md#takes_rejection), [then_call](js-controlflow.rofl.md#then_call), [thrown_need](js-controlflow.rofl.md#thrown_need)
- from js-dataflow, in the code: [bare_binder](js-dataflow.rofl.md#bare_binder), [bin_op](js-dataflow.rofl.md#bin_op), [binder_read](js-dataflow.rofl.md#binder_read), [binds_name](js-dataflow.rofl.md#binds_name), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [fixed_read](js-dataflow.rofl.md#fixed_read), [free_global](js-dataflow.rofl.md#free_global), [holds_break](js-dataflow.rofl.md#holds_break), [ident_in](js-dataflow.rofl.md#ident_in), [interpolated](js-dataflow.rofl.md#interpolated), [obj_lit](js-dataflow.rofl.md#obj_lit), [obj_method](js-dataflow.rofl.md#obj_method), [obj_prop](js-dataflow.rofl.md#obj_prop), [own_name](js-dataflow.rofl.md#own_name), [param_wrap](js-dataflow.rofl.md#param_wrap), [pat_computed](js-dataflow.rofl.md#pat_computed), [pat_default](js-dataflow.rofl.md#pat_default), [pat_in](js-dataflow.rofl.md#pat_in), [pat_local](js-dataflow.rofl.md#pat_local), [pattern_source](js-dataflow.rofl.md#pattern_source), [pattern_takes](js-dataflow.rofl.md#pattern_takes), [private_binds](js-dataflow.rofl.md#private_binds), [rest_at](js-dataflow.rofl.md#rest_at), [sees_binder](js-dataflow.rofl.md#sees_binder), [sw_case](js-dataflow.rofl.md#sw_case), [symbol_ref](js-dataflow.rofl.md#symbol_ref), [un_op](js-dataflow.rofl.md#un_op), [yield_back](js-dataflow.rofl.md#yield_back)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [both_arms](js-dataflow.rofl.md#both_arms), [catch_of](js-dataflow.rofl.md#catch_of), [catch_param](js-dataflow.rofl.md#catch_param), [class_like](js-dataflow.rofl.md#class_like), [converts](js-dataflow.rofl.md#converts), [decl_value](js-dataflow.rofl.md#decl_value), [delegates](js-dataflow.rofl.md#delegates), [elem_at](js-dataflow.rofl.md#elem_at), [entry_of](js-dataflow.rofl.md#entry_of), [ext_call](js-dataflow.rofl.md#ext_call), [external_value](js-dataflow.rofl.md#external_value), [gen_of](js-dataflow.rofl.md#gen_of), [host_src](js-dataflow.rofl.md#host_src), [keyed_on](js-dataflow.rofl.md#keyed_on), [keyed_put](js-dataflow.rofl.md#keyed_put), [lit_of](js-dataflow.rofl.md#lit_of), [made_of](js-dataflow.rofl.md#made_of), [mwrite_sum](js-dataflow.rofl.md#mwrite_sum), [next_send](js-dataflow.rofl.md#next_send), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [own_ctor](js-dataflow.rofl.md#own_ctor), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [thrown_in](js-dataflow.rofl.md#thrown_in), [write_misses](js-dataflow.rofl.md#write_misses), [yields](js-dataflow.rofl.md#yields)
- from js-dataflow, in the main: [keyed_store](js-dataflow.rofl.md#keyed_store), [reorders](js-dataflow.rofl.md#reorders)
- from js-effects, in the execution: [coerces](js-effects.rofl.md#coerces)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-host, in the code: [host_global_call](js-host.rofl.md#host_global_call)
- from js-named-calls, in the main: [place_no](js-named-calls.rofl.md#place_no)
- from js-named-calls: [asker](js-named-calls.rofl.md#asker), [at_obj](js-named-calls.rofl.md#at_obj), [binds_fn](js-named-calls.rofl.md#binds_fn), [bound](js-named-calls.rofl.md#bound), [callee](js-named-calls.rofl.md#callee), [does](js-named-calls.rofl.md#does), [getter](js-named-calls.rofl.md#getter), [given_this](js-named-calls.rofl.md#given_this), [invokes](js-named-calls.rofl.md#invokes), [known](js-named-calls.rofl.md#known), [mem](js-named-calls.rofl.md#mem), [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param), [puts](js-named-calls.rofl.md#puts), [result](js-named-calls.rofl.md#result), [takes](js-named-calls.rofl.md#takes), [thing](js-named-calls.rofl.md#thing), [value_end](js-named-calls.rofl.md#value_end), [value_of](js-named-calls.rofl.md#value_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [fn_class](js-prototypes.rofl.md#fn_class), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [arg_node](js-structure.rofl.md#arg_node), [argument_at](js-structure.rofl.md#argument_at), [key_index](js-structure.rofl.md#key_index), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [open_write](js-structure.rofl.md#open_write), [prop_name](js-structure.rofl.md#prop_name), [value_write](js-structure.rofl.md#value_write)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [call_returns](js-surface.rofl.md#call_returns), [handed_out](js-surface.rofl.md#handed_out)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [elem](js-text.rofl.md#elem), [has](js-text.rofl.md#has), [is_fn](js-text.rofl.md#is_fn), [literal_obj](js-text.rofl.md#literal_obj), [loop_decl](js-text.rofl.md#loop_decl), [ret](js-text.rofl.md#ret), [same](js-text.rofl.md#same), [spread](js-text.rofl.md#spread), [supm](js-text.rofl.md#supm), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written), [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_pdef](js-text.rofl.md#x_pdef)
- from js-walk: [asked](js-walk.rofl.md#asked), [binds](js-walk.rofl.md#binds), [brings](js-walk.rofl.md#brings), [builds](js-walk.rofl.md#builds), [captures](js-walk.rofl.md#captures), [captures_this](js-walk.rofl.md#captures_this), [given_list](js-walk.rofl.md#given_list), [has_ctor](js-walk.rofl.md#has_ctor), [hruns](js-walk.rofl.md#hruns), [inner](js-walk.rofl.md#inner), [inst](js-walk.rofl.md#inst), [j_at](js-walk.rofl.md#j_at), [j_tok](js-walk.rofl.md#j_tok), [leads](js-walk.rofl.md#leads), [list_op](js-walk.rofl.md#list_op), [look](js-walk.rofl.md#look), [obj_k](js-walk.rofl.md#obj_k), [open](js-walk.rofl.md#open), [out](js-walk.rofl.md#out), [rd_in](js-walk.rofl.md#rd_in), [ret_lit](js-walk.rofl.md#ret_lit), [super_in](js-walk.rofl.md#super_in), [tok](js-walk.rofl.md#tok), [via](js-walk.rofl.md#via)
- from js-walk-throws: [on_reject](js-walk-throws.rofl.md#on_reject)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at), [node_at](js-walk-values.rofl.md#node_at)
- from js-walk-values: [asked_lit](js-walk-values.rofl.md#asked_lit), [busy](js-walk-values.rofl.md#busy), [j_what](js-walk-values.rofl.md#j_what), [lit_k](js-walk-values.rofl.md#lit_k), [lit_tok](js-walk-values.rofl.md#lit_tok)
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
  - <a id="logical"></a>`logical`
  - <a id="optional"></a>`optional`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="ref"></a>`ref`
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

<a id="fulfils"></a>`fulfils`(C, X) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, E);
  - E [takes](js-dataflow.rofl.md#param_of) Name at 0;
  - E [uses](js-dataflow.rofl.md#param_use) Name at a node N;
  - [`callee`](js-named-calls.rofl.md#callee)(S, N) in the value;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

> `const { promise, resolve } = Promise.withResolvers()`, `const d = Promise.withResolvers()`

`fulfils`(T, X) either:

1. if all of:
   - [`pair_of`](#pair_of)(P, something);
   - [`pattern_prop`](#pattern_prop)(P, "promise", T);
   - [`pattern_prop`](#pattern_prop)(P, "resolve", R);
   - [`names_a_use`](#names_a_use)(R, N);
   - [`callee`](js-named-calls.rofl.md#callee)(S, N) in the value;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
2. if all of:
   - [`pair_held`](#pair_held)(D, T, "promise");
   - [`pair_held`](#pair_held)(D, M, "resolve");
   - [`callee`](js-named-calls.rofl.md#callee)(S, M) in the value;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

<a id="pair_of"></a>`pair_of`(P, C) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "withResolvers" and [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is C.

<a id="pair_held"></a>`pair_held`(D, N, K) if all of:
  - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "withResolvers";
  - D [takes its value from](js-dataflow.rofl.md#decl_value) C;
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`prop_name`](js-structure.rofl.md#prop_name)(N, O, K).

<a id="names_a_use"></a>`names_a_use`(T, N) if [`pat_local`](js-dataflow.rofl.md#pat_local)(D, L, T, File) and [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, N).

`does`(X, J) if all of:
  - [`fulfils`](#fulfils)(C, X);
  - [`does`](js-named-calls.rofl.md#does)(C, J);
  - unless [`given_back_by`](#given_back_by)(C, something).

<a id="given_back_by"></a>`given_back_by`(C, F) if [`fulfils`](#fulfils)(C, something) and [`ret_lit`](js-walk.rofl.md#ret_lit)(F, C).

<a id="src"></a>`src`(P, X) if [`src`](#src)(P, C) and [`fulfils`](#fulfils)(C, X).

> `await Promise.all(xs)` is xs with every element waited for; `race` and `any` are one of them

`same`(C, X) if [`x_comb`](js-text.rofl.md#x_comb)(C, "all") and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`does`(X, at(`each`, to(C))) if [`one_settles`](#one_settles)(C, X) and [`busy`](js-walk-values.rofl.md#busy)(C).

`asker`(C) if [`one_settles`](#one_settles)(C, something).

<a id="one_settles"></a>`one_settles`(C, X) if [`x_comb`](js-text.rofl.md#x_comb)(C, "race" or "any") and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

> WHAT A HANDLER IS GIVEN, `p.catch((e) => ..)`, `p.then(f, (e) => ..)`, and what a `catch (e)` around a call catches: the value rejected or
> thrown. Where that value is a parameter of the function called, it is the argument of this call

In the flow:

`need_rejected`(X) if [`handler_use`](#handler_use)(something, X).

In the walk:

<a id="handler_use"></a>`handler_use`(U, X) either:

1. if all of:
   - [`takes_rejection`](js-controlflow.rofl.md#takes_rejection)(M, X);
   - [`on_reject`](js-walk-throws.rofl.md#on_reject)(M, X, I);
   - [`arg_node`](js-structure.rofl.md#arg_node)(M, I, H);
   - H [takes](js-dataflow.rofl.md#param_of) Name at 0;
   - H [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - [`takes_rejection`](js-controlflow.rofl.md#takes_rejection)(M, X);
   - [`on_reject`](js-walk-throws.rofl.md#on_reject)(M, X, I);
   - [`arg_node`](js-structure.rofl.md#arg_node)(M, I, H);
   - [`param`](js-named-calls.rofl.md#param)(H, 0, U) in the value;
   - [`pat_in`](js-dataflow.rofl.md#pat_in)(U, something, something).

<a id="rejects_at"></a>`rejects_at`(U, X, V) if [`handler_use`](#handler_use)(U, X) and [`rejected_need`](js-controlflow.rofl.md#rejected_need)(X, V).

`rejects_at`(U, V, V) if all of:
  - [`handler_use`](#handler_use)(U, X);
  - a call X [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "reject";
  - X [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

`rejects_at`(P, X, V) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - [`try_walk`](js-controlflow.rofl.md#try_walk)(T, Y);
  - Y [awaits](js-callgraph.rofl.md#await_arg) a node X;
  - [`rejected_need`](js-controlflow.rofl.md#rejected_need)(X, V).

`rejects_at`(P, C, V) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - [`try_walk`](js-controlflow.rofl.md#try_walk)(T, C);
  - an invocation C [runs the function](js-callgraph.rofl.md#runs) G;
  - G [runs its body at once](js-controlflow.rofl.md#sync_body);
  - [`thrown_need`](js-controlflow.rofl.md#thrown_need)(G, V).

`rejects_at`(P, V, V) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - T [throws](js-dataflow.rofl.md#thrown_in) a node V.

`takes`(U, P) if all of:
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - [`at`](#at)(P, F, something);
  - U [reads](js-dataflow.rofl.md#ident_in) Name in a file F;
  - U differs from P;
  - [`inside`](#inside)(H, U);
  - [`rejects_at`](#rejects_at)(P, something, something).

<a id="handed_there"></a>`handed_there`(X, V, Y) if all of:
  - [`rejects_at`](#rejects_at)(something, X, V);
  - a call X [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node V;
  - X [passes](js-dataflow.rofl.md#arg_at) a node Y at I.

<a id="by_this_call"></a>`by_this_call`(X, V) if [`handed_there`](#handed_there)(X, V, something).

`takes`(U, V) if [`rejects_at`](#rejects_at)(U, X, V), unless [`by_this_call`](#by_this_call)(X, V).

`takes`(U, Y) if [`rejects_at`](#rejects_at)(U, X, V) and [`handed_there`](#handed_there)(X, V, Y).

> AN ERROR OF THE LANGUAGE holds its message, its cause and its name

`error_name` includes "Error", "TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError".

<a id="error_made"></a>`error_made`(E, Name) either:

1. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
   - [`error_name`](#error_name)(Name);
2. if all of:
   - [`call`](#call)(E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, N) in the value;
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
   - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node O at 1;
   - [`node_of`](js-dataflow.rofl.md#node_of)(O, L);
   - [`has`](js-text.rofl.md#has)(L, "cause", M);
   - N is "cause".

In the flow:

`may_be`(lv(Name), `lit`, Name) if [`error_name`](#error_name)(Name).

Declared as facts:

- <a id="error_name"></a>`error_name` — rows in this file

> of a class that stands on one, `class Lost extends Error { constructor(m) { super(m) } }`

In the walk:

<a id="error_class"></a>`error_class`(CD) if all of:
  - [`extends`](#extends)(CD, S);
  - a node S [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`error_name`](#error_name)(Name).

<a id="kept"></a>`kept`(CD, "message", M) if all of:
  - [`error_class`](#error_class)(CD);
  - a class CD [has its own constructor](js-dataflow.rofl.md#own_ctor) F;
  - [`super_call`](#super_call)(F, S);
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node M at 0.

<a id="super_call"></a>`super_call`(F, S) if all of:
  - [`callee`](js-named-calls.rofl.md#callee)(S, N) in the value;
  - [`super`](#super)(N);
  - F [is nearest to](#nearest_v) a node S.

`has`(E, "message", M) if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
  - [`error_class`](#error_class)(CD);
  - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node M at 0;
  - unless [`has_ctor`](js-walk.rofl.md#has_ctor)(CD).

> `this` SAID BY HAND, beside js-named-calls.rofl: a call of `f.bind(o)` hands o, as `f.call(o)` does; `xs.map(f, o)` runs f with it; and
> `Reflect.apply(f, o, xs)` is `f.apply(o, xs)`

<a id="hangs"></a>`hangs`(C, O, W) if all of:
  - [`via`](js-walk.rofl.md#via)(F, -1, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`does`](js-named-calls.rofl.md#does)(B, run(C));
  - [`binds_fn`](js-named-calls.rofl.md#binds_fn)(B, X, something);
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - unless [`bound_before`](#bound_before)(X).

<a id="bound_before"></a>`bound_before`(F) either:

1. if [`binds_fn`](js-named-calls.rofl.md#binds_fn)(F, something, something);
2. if [`takes`](js-named-calls.rofl.md#takes)(F, X) and [`bound_before`](#bound_before)(X).

`put_at`(F, O) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, 0, F);
  - [`given_this`](js-named-calls.rofl.md#given_this)(F);
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, K);
  - [`hands_this`](#hands_this)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at 1.

`hands_this` includes "forEach", "map", "filter", "some", "every", "find", "findIndex", "findLast", "findLastIndex", "flatMap".

`callee`(C, F) if [`reflected`](#reflected)(C, F).

<a id="reflected"></a>`reflected`(C, F) if a call C [calls the static](js-globals.rofl.md#es_static_call) "apply" of "Reflect" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node F at 0.

`arg`(C, N, O) either:

1. if all of:
   - [`reflected`](#reflected)(C, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at 1;
   - N is -1;
2. if all of:
   - [`reflected`](#reflected)(C, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node L at 2;
   - [`node_of`](js-dataflow.rofl.md#node_of)(L, R);
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(R, N, O) in the walk.

Declared as facts:

- <a id="hands_this"></a>`hands_this` — rows in this file

> THE PLACE OF AN ELEMENT, `xs.map((x, i) => ..)`: of a list written in sight, its places; of any other, a number no text says

<a id="worth"></a>`worth`(U, I) if all of:
  - [`place_used`](#place_used)(U, X);
  - [`lists`](#lists)(X, Y);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(Y, I, something) in the walk.

<a id="unsaid"></a>`unsaid`(U) if [`place_used`](#place_used)(U, X), unless [`in_sight_whole`](#in_sight_whole)(X).

<a id="place_used"></a>`place_used`(U, X) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, K);
  - [`host_passes`](#host_passes)(`array`, K, I, `index`);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node H at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(H, F);
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

<a id="in_sight_whole"></a>`in_sight_whole`(X) if [`lists`](#lists)(X, Y), unless [`grows`](#grows)(Y).

<a id="grows"></a>`grows`(Y) either:

1. if [`spread_elems`](#spread_elems)(Y, something, something);
2. if all of:
   - [`lists`](#lists)(X, Y);
   - [`member_call`](js-callgraph.rofl.md#member_call)(something, X, P);
   - [`adds`](js-text.rofl.md#adds)(P, something).

<a id="lists"></a>`lists`(X, Y) if [`node_of`](js-dataflow.rofl.md#node_of)(X, Y) and [`array`](#array)(Y).

> A GENERATOR IS SENT what the next `next` is handed: `const got = yield x`

`takes`(Y, V) if all of:
  - G [is sent](js-dataflow.rofl.md#next_send) a node V;
  - G [is nearest to](#nearest_v) a node Y;
  - [`yield_back`](js-dataflow.rofl.md#yield_back)(Y).

> WHAT IS WALKED BY A LOOP, a spread or a pattern: an object with `[Symbol.iterator]` gives what its generator yields, or the `value` of each
> step its `next` gives back. `ei(J)`: J of each thing it gives; `nx(J)`: of the `value` of a step
> (`yield* inner()`: a loop over the outer one gets what the inner one yields)

`elof`(U, E) if all of:
  - [`loop_decl`](js-text.rofl.md#loop_decl)(D, something);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
  - [`delegates`](js-dataflow.rofl.md#delegates)(something, E) in the value;
  - D [declares without a value](js-dataflow.rofl.md#bare_binder) N in File;
  - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, N, File, U).

`lands`(V, J), in the walk if all of:
  - [`does`](js-named-calls.rofl.md#does)(C, at(`each`, J));
  - a call C [makes a generator of](js-dataflow.rofl.md#gen_of) F;
  - F [yields](js-dataflow.rofl.md#yields) a node V;
  - unless [`delegates`](js-dataflow.rofl.md#delegates)(something, V) in the value.

`does`(X, at(`each`, J)) if all of:
  - [`does`](js-named-calls.rofl.md#does)(C, at(`each`, J));
  - a call C [makes a generator of](js-dataflow.rofl.md#gen_of) F;
  - F [yields](js-dataflow.rofl.md#yields) a node X;
  - [`delegates`](js-dataflow.rofl.md#delegates)(something, X) in the value.

`elof`(T, X) if all of:
  - [`pattern_elem`](#pattern_elem)(P, something, T);
  - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node X;
  - X [makes a generator of](js-dataflow.rofl.md#gen_of) some function.

`has`(O, N, M) either:

1. if all of:
   - [`obj_method`](js-dataflow.rofl.md#obj_method)(O, M);
   - [`of_iterator`](#of_iterator)(M);
   - N is `symbol_iterator`;
2. if all of:
   - [`obj_prop`](js-dataflow.rofl.md#obj_prop)(O, P, M);
   - [`of_iterator`](#of_iterator)(P);
   - N is `symbol_iterator`.

`field`(CD, `symbol_iterator`, M) if [`class_method`](js-dataflow.rofl.md#class_method)(CD, M) and [`of_iterator`](#of_iterator)(M).

<a id="of_iterator"></a>`of_iterator`(M) if [`key_expr`](#key_expr)(M, E) and a node E [is the well known symbol](js-dataflow.rofl.md#symbol_ref) `symbol_iterator`.

`does`(M, back(ei(J))) if [`asked`](js-walk.rofl.md#asked)(O, `each`, J) and [`has`](js-text.rofl.md#has)(O, `symbol_iterator`, M).

`need`(O, `symbol_iterator`, back(ei(J))) if [`need`](js-named-calls.rofl.md#need)(O, `each`, J) and [`walks_itself`](#walks_itself)(O).

<a id="walks_itself"></a>`walks_itself`(O) if [`obj_k`](js-walk.rofl.md#obj_k)(O, `symbol_iterator`).

<a id="class_k"></a>`class_k`(CD, `each`) if [`class_k`](#class_k)(CD, `symbol_iterator`).

<a id="ei_of"></a>`ei_of`(J) either:

1. if [`asked`](js-walk.rofl.md#asked)(O, `each`, J) and [`has`](js-text.rofl.md#has)(O, `symbol_iterator`, something);
2. if [`need`](js-named-calls.rofl.md#need)(O, `each`, J) and [`walks_itself`](#walks_itself)(O).

`jobs`(ei(J), at(`each`, J)) if [`ei_of`](#ei_of)(J).

<a id="plain_t"></a>`plain_t`(ei(J)) if [`ei_of`](#ei_of)(J).

<a id="direct"></a>`direct`(ei(J)) if [`ei_of`](#ei_of)(J).

`does`(L, at("next", back(nx(J)))) if [`asked`](js-walk.rofl.md#asked)(L, `each`, J) and [`has`](js-text.rofl.md#has)(L, "next", something).

`jobs`(nx(J), at("value", J)) if [`asked`](js-walk.rofl.md#asked)(L, `each`, J) and [`has`](js-text.rofl.md#has)(L, "next", something).

`plain_t`(nx(J)) if [`asked`](js-walk.rofl.md#asked)(L, `each`, J) and [`has`](js-text.rofl.md#has)(L, "next", something).

> `p.then(f)` is worth what f gives back; `p.catch(h)` that, or p

`takes`(M, E) either:

1. if all of:
   - [`then_call`](js-controlflow.rofl.md#then_call)(M, something, K);
   - K differs from "finally";
   - [`arg_node`](js-structure.rofl.md#arg_node)(M, something, H);
   - [`ret`](js-text.rofl.md#ret)(H, E);
2. if [`then_call`](js-controlflow.rofl.md#then_call)(M, E, K) and K differs from "then".

> `super.k` read in a method, or `super.m()` given back: the base's own, on the same object

<a id="of"></a>`of`(O, ret(M2), J) if [`of`](#of)(O, ret(M), J) and [`gives_super`](#gives_super)(M, M2).

<a id="gives_super"></a>`gives_super`(M, M2) either:

1. if all of:
   - [`src`](#src)(ret(M), N);
   - [`super_at`](#super_at)(N, M2);
   - [`getter`](js-named-calls.rofl.md#getter)(M2);
2. if all of:
   - [`src`](#src)(ret(M), C);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`super_at`](#super_at)(N, M2);
   - unless [`getter`](js-named-calls.rofl.md#getter)(M2).

<a id="super_at"></a>`super_at`(N, M2) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, K);
  - [`super_in`](js-walk.rofl.md#super_in)(N, CD);
  - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
  - [`look`](js-walk.rofl.md#look)(S, K, M2);
  - [`is_fn`](js-text.rofl.md#is_fn)(M2).

<a id="returns_own"></a>`returns_own`(M) if [`gives_super`](#gives_super)(M, M2) and [`returns_own`](#returns_own)(M2).

`bound`(M) if [`gives_super`](#gives_super)(M, M2) and [`bound`](js-named-calls.rofl.md#bound)(M2).

> A VALUE NO EXPRESSION WRITES

<a id="said"></a>`said`(T, `lit`, V) if [`asked_lit`](js-walk-values.rofl.md#asked_lit)(E, T) and [`worth`](#worth)(E, V).

`value_of`(X, `lit`, V) if [`does`](js-named-calls.rofl.md#does)(E, what(X)) and [`worth`](#worth)(E, V).

`value_end`(E) if [`worth`](#worth)(E, something).

> a call of a function that gives nothing back is undefined; so is a member after a `delete` of it

<a id="gives_none"></a>`gives_none`(a [function](js-callgraph.rofl.md#fn_node) F) unless F [returns to its call](js-surface.rofl.md#call_returns) some node, unless [`generator`](#generator)(F).

`said`(T, `lit`, `undefined`) if all of:
  - [`out`](js-walk.rofl.md#out)(F, T);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T);
  - [`gives_none`](#gives_none)(F).

> one that gives something back may also end without it: a bare `return`, or an end its last statement lets it reach

`said`(T, `lit`, `undefined`) if all of:
  - [`out`](js-walk.rofl.md#out)(F, T);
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
  - [`object_of`](js-structure.rofl.md#object_of)(M, O);
  - M [selects](js-dataflow.rofl.md#selects) K;
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node O2 [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`object_of`](js-structure.rofl.md#object_of)(N, O2);
  - N [selects](js-dataflow.rofl.md#selects) K;
  - N differs from M.

> `f.name`

`worth`(N, Name) if all of:
  - [`mem`](js-named-calls.rofl.md#mem)(N, X, "name");
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, a [function](js-callgraph.rofl.md#fn_node) F);
  - [`named_fn`](#named_fn)(F, Name).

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

`may_be`(C, `node`, C) if [`map_view`](#map_view)(C, something, something).

`elem_somewhere`(C, V) either:

1. if [`map_view`](#map_view)(C, X, "values") and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, something, V);
2. if all of:
   - [`map_view`](#map_view)(C, X, "keys");
   - [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, K, something);
   - V is lv(K).

`may_be`(lv(K), `lit`, K) if [`map_view`](#map_view)(something, X, "keys") and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, K, something).

`entry_of`(C, K, V) if [`map_view`](#map_view)(C, X, "entries") and [`keyed_put`](js-dataflow.rofl.md#keyed_put)(X, K, V).

`from_value`(C, R) if [`keyed_on`](js-dataflow.rofl.md#keyed_on)(C, something, something, "set") and [`member_call`](js-callgraph.rofl.md#member_call)(C, R, "set").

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
  - unless [`leads_on`](#leads_on)(C).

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
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V);
   - unless [`loose_key`](#loose_key)(X);
2. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, V);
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
   - [`node_of`](js-dataflow.rofl.md#node_of)(U, X);
   - [`ref`](#ref)(U, something);
   - unless [`received`](#received)(U).

<a id="received"></a>`received`(U) if [`object_of`](js-structure.rofl.md#object_of)(something, U).

<a id="loose_key"></a>`loose_key`(X) either:

1. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, K, something);
   - [`loose_kind`](#loose_kind)(K);
2. if all of:
   - [`keyed_by`](#keyed_by)(something, something, something, X);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, N);
   - [`composed`](js-concat.rofl.md#composed)(N).

`loose_kind` includes `open`, `input`, `global`.

Declared as facts:

- <a id="loose_kind"></a>`loose_kind` — rows in this file

> what a loop, `forEach` or a callback of a list is handed is asked for where its value is asked

<a id="used_here"></a>`used_here`(U) if [`value_asked`](js-api-effects.rofl.md#value_asked)(U), unless [`member_call`](js-callgraph.rofl.md#member_call)(U, something, "get").

`does`(L, at(`each`, J)) if all of:
  - [`asked`](js-walk.rofl.md#asked)(B, `each`, J);
  - an invocation B [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
  - B [passes](js-dataflow.rofl.md#arg_at) a node L at 0.

> A PARAMETER WRITTEN AS A PATTERN: each name is a place of what the call hands. `([head, ...tail])`, `({ a: [, b] })`, `({ a, ...rest })`

<a id="par_pat"></a>`par_pat`(R) if [`param`](js-named-calls.rofl.md#param)(something, something, R) in the value and [`pat_in`](js-dataflow.rofl.md#pat_in)(R, something, something).

`mem`(T, P, N) either:

1. if all of:
   - [`par_pat`](#par_pat)(R);
   - [`pat_in`](js-dataflow.rofl.md#pat_in)(R, P, T);
   - [`pattern_elem`](#pattern_elem)(P, I, T);
   - N is nth(I);
2. if all of:
   - [`par_pat`](#par_pat)(R);
   - [`pat_in`](js-dataflow.rofl.md#pat_in)(R, P, T);
   - [`pat_computed`](js-dataflow.rofl.md#pat_computed)(P, T, E);
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(E, N).

`known`(nth(I)) if all of:
  - [`par_pat`](#par_pat)(R);
  - [`pat_in`](js-dataflow.rofl.md#pat_in)(R, P, T);
  - [`pattern_elem`](#pattern_elem)(P, I, T).

<a id="par_rest"></a>`par_rest`(P, R) if all of:
  - [`par_pat`](#par_pat)(Q);
  - [`pat_in`](js-dataflow.rofl.md#pat_in)(Q, P, R);
  - [`rest_at`](js-dataflow.rofl.md#rest_at)(P, R).

`born`(R) if [`par_rest`](#par_rest)(something, R).

<a id="rest_asks"></a>`rest_asks`(R, K, J) either:

1. if [`par_rest`](#par_rest)(something, R) and [`does`](js-named-calls.rofl.md#does)(R, at(K, J));
2. if all of:
   - [`par_rest`](#par_rest)(something, R);
   - [`at_obj`](js-named-calls.rofl.md#at_obj)(R, T);
   - [`leads`](js-walk.rofl.md#leads)(T, K);
   - J is rd(T, K).

`does`(P, E) either:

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

`elem`(entry(C, K), E) if [`entry_of`](js-dataflow.rofl.md#entry_of)(C, K, something) and [`array_elem`](js-dataflow.rofl.md#array_elem)(entry(C, K), something, E).

`elem_at`(entry(C, K), I, E), in the walk if [`entry_of`](js-dataflow.rofl.md#entry_of)(C, K, something) and [`array_elem`](js-dataflow.rofl.md#array_elem)(entry(C, K), I, E).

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
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V);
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

<a id="value_unknown"></a>`value_unknown`(X) either:

1. if all of:
   - [`stops`](#stops)(E);
   - [`does`](js-named-calls.rofl.md#does)(E, what(A));
   - [`value_asked`](js-api-effects.rofl.md#value_asked)(A);
2. if [`unsure`](js-answers.rofl.md#unsure)(T) in the walk and [`j_what`](js-walk-values.rofl.md#j_what)(T, X);
3. if [`value_asked`](js-api-effects.rofl.md#value_asked)(X), unless [`valued_at`](#valued_at)(X).

In the walk:

<a id="valued_at"></a>`valued_at`(X) if [`value_of`](js-named-calls.rofl.md#value_of)(X, something, something).

`unsure`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`does`](js-named-calls.rofl.md#does)(E, T);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`unsure`(T), in the walk if all of:
  - [`stops`](#stops)(E);
  - [`does`](js-named-calls.rofl.md#does)(E, at(something, T));
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`unsure`(U), in the walk if all of:
  - [`unsure`](js-answers.rofl.md#unsure)(T) in the walk;
  - [`j_tok`](js-walk.rofl.md#j_tok)(T, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

`unsure`(U), in the walk if all of:
  - [`unsure`](js-answers.rofl.md#unsure)(R) in the walk;
  - [`rd_in`](js-walk.rofl.md#rd_in)(R, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

In the flow:

`value_unknown`(X) if [`unsure`](js-answers.rofl.md#unsure)(R) in the walk and [`rd_in`](js-walk.rofl.md#rd_in)(R, what(X)).

In the walk:

<a id="asked_what"></a>`asked_what`(E) either:

1. if [`does`](js-named-calls.rofl.md#does)(E, what(something));
2. if [`does`](js-named-calls.rofl.md#does)(E, T) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

<a id="asked_far"></a>`asked_far`(E) either:

1. if [`asked_what`](#asked_what)(E);
2. if [`does`](js-named-calls.rofl.md#does)(E, at(something, T)) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`stops`(E) either:

1. if all of:
   - [`asked_far`](#asked_far)(E);
   - unless [`value_end`](js-named-calls.rofl.md#value_end)(E);
   - unless [`leads_on`](#leads_on)(E);
   - unless [`answered`](#answered)(E);
2. if all of:
   - [`asked_what`](#asked_what)(E);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E);
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `open`, something);
   - unless [`worth`](#worth)(E, something);
   - unless [`leads_on`](#leads_on)(E);
   - unless [`answered`](#answered)(E);
3. if [`asked_what`](#asked_what)(E) and [`unsaid`](#unsaid)(E).

<a id="leads_on"></a>`leads_on`(E) either:

1. if [`takes`](js-named-calls.rofl.md#takes)(E, something);
2. if [`same`](js-text.rofl.md#same)(E, something);
3. if [`fulfils`](#fulfils)(E, something);
4. if [`brings`](js-walk.rofl.md#brings)(E, something).

<a id="says_some"></a>`says_some`(T) if [`said`](#said)(T, something, something).

`says_some`(U) if all of:
  - [`says_some`](#says_some)(T);
  - [`j_tok`](js-walk.rofl.md#j_tok)(T, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

`says_some`(U) if all of:
  - [`says_some`](#says_some)(R);
  - [`rd_in`](js-walk.rofl.md#rd_in)(R, U);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(U).

<a id="answered"></a>`answered`(E) either:

1. if [`says_some`](#says_some)(to(E)) and [`asker`](js-named-calls.rofl.md#asker)(E);
2. if [`says_some`](#says_some)(rs(E)) and [`returns`](js-dataflow.rofl.md#returns)(E) in the walk;
3. if [`param`](js-named-calls.rofl.md#param)(E, F, I) and [`says_some`](#says_some)(as(F, I));
4. if [`runs`](js-callgraph.rofl.md#runs)(E, F) in the walk and [`says_some`](#says_some)(rt(F)).

> A FUNCTION MADE BY A CALL, `const g = once(f); g()`: what g gives back of f is asked of the f of the call that made g

<a id="framed"></a>`framed`(B, C, J) if [`made_fn`](#made_fn)(X, C, B) and [`result`](js-named-calls.rofl.md#result)(X, J).

<a id="made_fn"></a>`made_fn`(X, C, B) if all of:
  - [`does`](js-named-calls.rofl.md#does)(C, run(X));
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`born_fn`](#born_fn)(F, B);
  - [`runs`](js-callgraph.rofl.md#runs)(X, B) in the walk.

<a id="born_fn"></a>`born_fn`(F, B) if [`src`](#src)(ret(F), B) and [`captures`](js-walk.rofl.md#captures)(B, F, something, something, something).

`leads_on`(E) either:

1. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(E, something);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`src`](#src)(ret(G), something);
2. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(E, something);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`gives_none`](#gives_none)(G).

> a name also changed by a sum, `n++`, `s += x`: what it held at first is not all it may hold

`stops`(E) if [`asked_what`](#asked_what)(E) and [`summed`](#summed)(E), unless [`worth`](#worth)(E, something).

In the code:

<a id="summed"></a>`summed`(E) either:

1. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(X, L);
   - [`ref`](#ref)(L, Name);
   - a node L [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [introduces](js-dataflow.rofl.md#binds_name) Name in File;
   - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, Name, File, E);
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(X, E);
2. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(X, L);
   - [`ref`](#ref)(L, Name);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node L;
   - F [uses](js-dataflow.rofl.md#param_use) Name at E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(X, E).

In the walk:

`stops`(S) if [`asked_what`](#asked_what)(S) and [`begins_sum`](#begins_sum)(S).

In the flow:

<a id="begins_sum"></a>`begins_sum`(S) if all of:
  - [`summed`](#summed)(E);
  - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node S;
  - unless [`written_there`](#written_there)(E).

In the code:

<a id="written_there"></a>`written_there`(L) if [`open_write`](js-structure.rofl.md#open_write)(something, L).

> WORKED OUT FROM KNOWN VALUES. An operation whose answers are finitely many (a comparison, `typeof`, a piece of a string, a place in it) is
> worked out from the values of its operands, wherever they come from: operand E's I-th is X, and `lit_operand(E, Op, I, V)` a value of it. A sum
> of numbers has no such end (`n + 1` in a loop) and is worked out by the text alone, above; a string built from parts is js-concat.rofl's

In the walk:

<a id="operates"></a>`operates`(E, Op, N, L) either:

1. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, L, something);
   - [`compares`](#compares)(Op, something);
   - N is 0;
2. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, Op, something, L);
   - [`compares`](#compares)(Op, something);
   - N is 1;
3. if [`un_op`](js-dataflow.rofl.md#un_op)(E, Op, L), [`one_sided`](#one_sided)(Op), and N is 0;
4. if all of:
   - [`callee`](js-named-calls.rofl.md#callee)(E, G) in the value;
   - a node G [refers to the free](js-dataflow.rofl.md#free_global) Op in some file;
   - [`to_type`](#to_type)(Op);
   - E [passes](js-dataflow.rofl.md#arg_at) L at 0;
   - N is 0;
5. if [`member_call`](js-callgraph.rofl.md#member_call)(E, L, Op), [`cuts`](#cuts)(Op), and N is 0;
6. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(E, something, Op);
   - [`cuts`](#cuts)(Op);
   - E [passes](js-dataflow.rofl.md#arg_at) L at an index I;
   - N is I + 1;
7. if [`mem`](js-named-calls.rofl.md#mem)(E, L, "length"), Op is "length", and N is 0;
8. if all of:
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(E, Q);
   - [`object_of`](js-structure.rofl.md#object_of)(E, L);
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(Q, I);
   - `int` is type_of(I);
   - Op is "charAt";
   - N is 0;
9. if all of:
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(E, L);
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(L, I);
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

`leads_on`(E) if [`work_on`](#work_on)(E, something) and [`worth`](#worth)(E, something).

<a id="opposite"></a>`opposite` lists:

| arg 1 | arg 2 |
|---|---|
| `true` | `false` |
| `false` | `true` |

`worth`(E, B) if all of:
  - [`lit_operand`](#lit_operand)(E, Op, 0, V);
  - [`lit_operand`](#lit_operand)(E, Op, 1, V);
  - [`compares`](#compares)(Op, B);
  - [`opposite`](#opposite)(B, something).

`worth`(E, NB) if all of:
  - [`lit_operand`](#lit_operand)(E, Op, 0, V);
  - [`lit_operand`](#lit_operand)(E, Op, 1, W);
  - V differs from W;
  - [`compares`](#compares)(Op, B);
  - [`opposite`](#opposite)(B, NB);
  - [`same_kind`](#same_kind)(E, Op, V, W).

<a id="same_kind"></a>`same_kind`(E, Op, V, W) either:

1. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, V);
   - [`lit_operand`](#lit_operand)(E, Op, 1, W);
   - [`strict`](#strict)(Op);
2. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, V);
   - [`lit_operand`](#lit_operand)(E, Op, 1, W);
   - T is type_of(V);
   - T is type_of(W);
   - T differs from `atom`.

`strict` includes "===", "!==".

`worth`(E, B) if all of:
  - [`lit_operand`](#lit_operand)(E, Op, 0, X);
  - [`lit_operand`](#lit_operand)(E, Op, 1, C);
  - `int` is type_of(X);
  - `int` is type_of(C);
  - [`ordered`](#ordered)(Op, X, C, B).

<a id="ordered"></a>`ordered`(Op, X, C, N) either:

1. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, X);
   - [`lit_operand`](#lit_operand)(E, Op, 1, C);
   - X < C;
   - [`goes`](#goes)(Op, `less`);
   - N is `true`;
2. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, X);
   - [`lit_operand`](#lit_operand)(E, Op, 1, C);
   - X > C;
   - [`goes`](#goes)(Op, `more`);
   - N is `true`;
3. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, X);
   - [`lit_operand`](#lit_operand)(E, Op, 1, X);
   - [`goes`](#goes)(Op, `even`);
   - C is X;
   - N is `true`;
4. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, X);
   - [`lit_operand`](#lit_operand)(E, Op, 1, C);
   - X < C;
   - [`goes`](#goes)(Op, `more`);
   - N is `false`;
5. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, X);
   - [`lit_operand`](#lit_operand)(E, Op, 1, C);
   - X > C;
   - [`goes`](#goes)(Op, `less`);
   - N is `false`;
6. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, X);
   - [`lit_operand`](#lit_operand)(E, Op, 1, X);
   - [`goes`](#goes)(Op, something);
   - C is X;
   - N is `false`;
   - unless [`goes`](#goes)(Op, `even`).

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
   - [`is_fn`](js-text.rofl.md#is_fn)(N);
   - X is "function";
10. if all of:
   - [`node_operand`](#node_operand)(E, "typeof", 0, N);
   - [`cls`](js-prototypes.rofl.md#cls)(N);
   - X is "function";
11. if all of:
   - [`node_operand`](#node_operand)(E, "typeof", 0, N);
   - [`thing`](js-named-calls.rofl.md#thing)(N);
   - X is "object";
   - unless [`is_fn`](js-text.rofl.md#is_fn)(N);
   - unless [`cls`](js-prototypes.rofl.md#cls)(N);
   - unless [`glued`](#glued)(N);
12. if [`node_operand`](#node_operand)(E, "typeof", 0, N), [`glued`](#glued)(N), and X is "string".

<a id="glued"></a>`glued`(N) either:

1. if N [is interpolated](js-dataflow.rofl.md#interpolated);
2. if all of:
   - [`plus_operand`](js-concat.rofl.md#plus_operand)(N, X);
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V);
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

- <a id="compares"></a>`compares` — rows in this file
- <a id="one_sided"></a>`one_sided` — rows in this file
- <a id="to_type"></a>`to_type` — rows in this file
- <a id="cuts"></a>`cuts` — rows in this file
- <a id="of_ints"></a>`of_ints` — rows in this file
- `opposite` — rows in this file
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

<a id="piece_from"></a>`piece_from`(E, S, I) if all of:
  - [`text_in`](#text_in)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, 1, I);
  - `int` is type_of(I);
  - I >= 0;
  - N is the length of S;
  - I <= N.

`piece_from`(E, S, J) if all of:
  - [`text_in`](#text_in)(E, "slice", S);
  - [`lit_operand`](#lit_operand)(E, "slice", 1, I);
  - `int` is type_of(I);
  - I < 0;
  - N is the length of S;
  - J is N + I;
  - J >= 0.

<a id="piece_to"></a>`piece_to`(E, S, N) if all of:
  - [`text_in`](#text_in)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - N is the length of S;
  - unless [`operates`](#operates)(E, Op, 2, something).

`piece_to`(E, S, I) if all of:
  - [`text_in`](#text_in)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, 2, I);
  - `int` is type_of(I);
  - I >= 0;
  - N is the length of S;
  - I <= N.

`piece_to`(E, S, N) if all of:
  - [`text_in`](#text_in)(E, Op, S);
  - [`cut_op`](#cut_op)(Op);
  - [`lit_operand`](#lit_operand)(E, Op, 2, I);
  - `int` is type_of(I);
  - N is the length of S;
  - I > N.

`piece_to`(E, S, J) if all of:
  - [`text_in`](#text_in)(E, "slice", S);
  - [`lit_operand`](#lit_operand)(E, "slice", 2, I);
  - `int` is type_of(I);
  - I < 0;
  - N is the length of S;
  - J is N + I;
  - J >= 0.

`worth`(E, T) if all of:
  - [`piece_from`](#piece_from)(E, S, I);
  - [`piece_to`](#piece_to)(E, S, J);
  - I <= J;
  - L is J - I;
  - T is the substring of S from I of length L.

`cut_op` includes "slice", "substring".

<a id="pair_in"></a>`pair_in`(E, Op, S, P) if all of:
  - [`text_in`](#text_in)(E, Op, S);
  - [`lit_operand`](#lit_operand)(E, Op, 1, P);
  - `string` is type_of(P);
  - P differs from "";
  - unless [`operates`](#operates)(E, Op, 2, something).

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

<a id="trims"></a>`trims`(E, S) if [`text_in`](#text_in)(E, "trim", S).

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

1. if [`asked_lit`](js-walk-values.rofl.md#asked_lit)(E, T) and [`far_el`](#far_el)(E, something);
2. if [`key_hidden`](#key_hidden)(T) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`stops`(N) if [`asked_what`](#asked_what)(N) and [`key_hidden`](#key_hidden)(to(N)).

<a id="key_hidden"></a>`key_hidden`(J) if all of:
  - [`asked`](js-walk.rofl.md#asked)(O, K, J);
  - [`written`](js-text.rofl.md#written)(O, `each`, something);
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
2. if [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "fill");
3. if [`walked_list`](#walked_list)(C, something, something).

<a id="walked_list"></a>`walked_list`(C, Y, K) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, K);
  - [`views`](#views)(K);
  - K differs from "values";
  - [`lists`](#lists)(X, Y).

In the flow:

`may_be`(C, `node`, C) if [`makes_list`](#makes_list)(C).

In the walk:

`elem_at`(C, I, E), in the walk if a call C [calls the static](js-globals.rofl.md#es_static_call) "of" of "Array" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node E at an index I.

`elem`(C, E) either:

1. if a call C [calls the static](js-globals.rofl.md#es_static_call) "of" of "Array" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node E at some index;
2. if [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "fill") and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node E at 0.

`lands`(V, J), in the walk either:

1. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "with");
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
   - [`does`](js-named-calls.rofl.md#does)(C, at(nth(something), J));
2. if all of:
   - [`asked`](js-walk.rofl.md#asked)(C, nth(something), J);
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "fill");
   - [`elem`](js-text.rofl.md#elem)(C, V).

<a id="gives_list"></a>`gives_list` includes "splice", "with".

`elem`(C, lv(I)) if [`walked_list`](#walked_list)(C, X, "keys") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(C, I, lv(I)), in the walk if [`walked_list`](#walked_list)(C, X, "keys") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

In the flow:

`may_be`(lv(I), `lit`, I) if [`walked_list`](#walked_list)(something, X, something) and [`array_elem`](js-dataflow.rofl.md#array_elem)(X, I, something).

In the walk:

`elem`(C, pair(C, I)) if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(C, I, pair(C, I)), in the walk if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(pair(C, I), 0, lv(I)), in the walk if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

`elem_at`(pair(C, I), 1, V), in the walk if [`walked_list`](#walked_list)(C, X, "entries") and [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, V) in the walk.

`elem`(pair(C, I), V) if [`elem_at`](js-dataflow.rofl.md#elem_at)(pair(C, I), something, V) in the walk.

In the flow:

`may_be`(pair(C, I), `node`, pair(C, I)) if [`walked_list`](#walked_list)(C, X, "entries") and [`array_elem`](js-dataflow.rofl.md#array_elem)(X, I, something).

> `ee(J)`: J of each thing a list of lists holds

In the walk:

`does`(X, N) if all of:
  - [`of_lists`](#of_lists)(C, X);
  - [`does`](js-named-calls.rofl.md#does)(C, at(`each`, J) or at(nth(something), J));
  - N is at(`each`, ee(J)).

<a id="of_lists"></a>`of_lists`(C, X) if [`member_call`](js-callgraph.rofl.md#member_call)(C, X, "flat").

`does`(E, N) if all of:
  - [`mapped_flat`](#mapped_flat)(C, E);
  - [`does`](js-named-calls.rofl.md#does)(C, at(`each`, J) or at(nth(something), J));
  - N is ee(J).

<a id="mapped_flat"></a>`mapped_flat`(C, E) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "flatMap");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - [`ret`](js-text.rofl.md#ret)(F, E).

<a id="ee_of"></a>`ee_of`(J) either:

1. if [`does`](js-named-calls.rofl.md#does)(C, at(`each`, J)) and [`of_lists`](#of_lists)(C, something);
2. if [`does`](js-named-calls.rofl.md#does)(C, at(nth(something), J)) and [`of_lists`](#of_lists)(C, something);
3. if [`does`](js-named-calls.rofl.md#does)(C, at(`each`, J)) and [`mapped_flat`](#mapped_flat)(C, something);
4. if [`does`](js-named-calls.rofl.md#does)(C, at(nth(something), J)) and [`mapped_flat`](#mapped_flat)(C, something).

`jobs`(ee(J), at(`each`, J)) if [`ee_of`](#ee_of)(J).

`plain_t`(ee(J)) if [`ee_of`](#ee_of)(J).

`direct`(ee(J)) if [`ee_of`](#ee_of)(J).

`does`(X, J) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "groupBy" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`does`](js-named-calls.rofl.md#does)(C, at(K, J));
  - `string` is type_of(K).

`elof`(U, X) if all of:
  - [`pair_loop`](#pair_loop)(D, X);
  - D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
  - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, U).

`worth`(U, I) if all of:
  - [`pair_loop`](#pair_loop)(D, X);
  - D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
  - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, U);
  - [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk.

<a id="pair_loop"></a>`pair_loop`(D, X) if [`loop_decl`](js-text.rofl.md#loop_decl)(D, C) and [`walked_list`](#walked_list)(C, X, "entries").

> a list that was cut, sorted or filtered holds its things at other places: `xs.slice(1)[0]` is any of xs

<a id="moves_list"></a>`moves_list`(C, X) if all of:
  - [`same`](js-text.rofl.md#same)(C, X);
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, G);
  - [`gives_list`](#gives_list)(G).

`born`(C) if [`moves_list`](#moves_list)(C, something).

`does`(X, N) either:

1. if all of:
   - [`moves_list`](#moves_list)(C, X);
   - [`does`](js-named-calls.rofl.md#does)(C, at(nth(something), J));
   - N is at(`each`, J);
2. if all of:
   - [`moves_list`](#moves_list)(C, X);
   - [`open`](js-walk.rofl.md#open)(C, T);
   - [`j_at`](js-walk.rofl.md#j_at)(T, nth(something), J);
   - N is at(`each`, J).

> the place of a thing in a list written in sight, whether it is there, and how many there are

`operates`(C, "placeOf", 0, V) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, K);
  - [`finds_place`](#finds_place)(K, something);
  - [`lists`](#lists)(X, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

`finds_place` lists:

| arg 1 | arg 2 |
|---|---|
| "indexOf" | `place` |
| "includes" | `there` |

<a id="listed_text"></a>`listed_text`(X, I, V) if [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, E) in the walk and [`lit_of`](js-dataflow.rofl.md#lit_of)(E, V).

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
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, K);
  - [`finds_place`](#finds_place)(K, W);
  - [`lists`](#lists)(X, Y).

<a id="all_text"></a>`all_text`(X) if [`array`](#array)(X), unless [`grows`](#grows)(X), unless [`has_other`](#has_other)(X).

<a id="has_other"></a>`has_other`(X) if [`elem_at`](js-dataflow.rofl.md#elem_at)(X, I, something) in the walk, unless [`listed_text`](#listed_text)(X, I, something).

`worth`(E, N) if all of:
  - [`mem`](js-named-calls.rofl.md#mem)(E, X, "length");
  - [`lists`](#lists)(X, Y);
  - N is the number of I such that ([`elem_at`](js-dataflow.rofl.md#elem_at)(Y, I, something) in the walk);
  - unless [`grows`](#grows)(Y).

`operates`(C, "isArray", 0, X) if a call C [calls the static](js-globals.rofl.md#es_static_call) "isArray" of "Array" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`worth`(C, E) either:

1. if [`node_operand`](#node_operand)(C, "isArray", 0, N), [`array`](#array)(N), and E is `true`;
2. if [`lit_operand`](#lit_operand)(C, "isArray", 0, something) and E is `false`;
3. if all of:
   - [`node_operand`](#node_operand)(C, "isArray", 0, N);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(N);
   - E is `false`.

Declared as facts:

- <a id="finds_place"></a>`finds_place` — rows in this file

> `Array.from({ length: 3 }, (_, i) => ..)`

`worth`(U, I) if all of:
  - [`from_length`](#from_length)(C, N);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
  - [`node_of`](js-dataflow.rofl.md#node_of)(H, F);
  - F [takes](js-dataflow.rofl.md#param_of) Name at 1;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
  - [`small_place`](#small_place)(I);
  - I < N.

<a id="from_length"></a>`from_length`(C, N) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "from" of "Array" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - [`has`](js-text.rofl.md#has)(O, "length", L);
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(L, N);
  - `int` is type_of(N).

`small_place` includes 0, 1, 2, 3, 4, 5, 6, 7.

Declared as facts:

- <a id="small_place"></a>`small_place` — rows in this file

> AN OBJECT THAT STANDS ON ANOTHER, `Object.create(p)`, `Object.setPrototypeOf(o, p)`, `{ __proto__: p }`: what it does not hold is p's, and
> `this` in a method of p is the object the method is run on

<a id="heir_of"></a>`heir_of`(H, P) either:

1. if all of:
   - a call H [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - H [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, P);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(P);
2. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, H);
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 1;
   - [`node_of`](js-dataflow.rofl.md#node_of)(Y, P);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(P);
   - H differs from P;
3. if all of:
   - [`has`](js-text.rofl.md#has)(H, "__proto__", X);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, P);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(P).

<a id="holds_own"></a>`holds_own`(H, K) either:

1. if [`has`](js-text.rofl.md#has)(H, K, something);
2. if all of:
   - [`puts`](js-named-calls.rofl.md#puts)(X, K, something);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, H);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(H).

`does`(P, at(K, J)) if all of:
  - [`heir_of`](#heir_of)(H, P);
  - [`asked`](js-walk.rofl.md#asked)(H, K, J);
  - unless [`holds_own`](#holds_own)(H, K).

`arg`(C, -1, X) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, something);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, H);
  - [`heir_of`](#heir_of)(H, something).

`is_param`(T, M, -1), in the walk if all of:
  - [`this_of`](js-text.rofl.md#this_of)(T, M);
  - [`has`](js-text.rofl.md#has)(P, something, M);
  - [`heir_of`](#heir_of)(something, P).

`has`(H, K, V) if all of:
  - a call H [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - H [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`has`](js-text.rofl.md#has)(L, K, D);
  - [`has`](js-text.rofl.md#has)(D, "value", V).

`takes`(N, M) if all of:
  - [`super_of_literal`](#super_of_literal)(N, H, K);
  - [`heir_of`](#heir_of)(H, P);
  - [`has`](js-text.rofl.md#has)(P, K, M).

<a id="super_of_literal"></a>`super_of_literal`(N, H, K) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, K);
  - [`object_of`](js-structure.rofl.md#object_of)(N, S);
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
2. if [`template`](#template)(X);
3. if [`bin_op`](js-dataflow.rofl.md#bin_op)(X, something, something, something);
4. if [`un_op`](js-dataflow.rofl.md#un_op)(X, something, something);
5. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(X, Y) and [`plain_text`](#plain_text)(Y);
6. if [`mem`](js-named-calls.rofl.md#mem)(X, something, "length").

`has`(O, Q, V) either:

1. if all of:
   - [`obj_prop`](js-dataflow.rofl.md#obj_prop)(O, P, V);
   - a node P [spells](js-structure.rofl.md#key_name) K;
   - [`for_text`](#for_text)(K, Q);
2. if all of:
   - [`obj_method`](js-dataflow.rofl.md#obj_method)(O, V);
   - V [spells](js-structure.rofl.md#key_name) K;
   - [`for_text`](#for_text)(K, Q);
3. if all of:
   - [`obj_prop`](js-dataflow.rofl.md#obj_prop)(O, P, V);
   - a node P [spells](js-structure.rofl.md#key_name) "toString";
   - Q is `as_number`;
   - unless [`own_value`](#own_value)(O);
4. if all of:
   - [`obj_method`](js-dataflow.rofl.md#obj_method)(O, V);
   - V [spells](js-structure.rofl.md#key_name) "toString";
   - Q is `as_number`;
   - unless [`own_value`](#own_value)(O).

<a id="own_value"></a>`own_value`(O) either:

1. if a node P [spells](js-structure.rofl.md#key_name) "valueOf" and [`obj_prop`](js-dataflow.rofl.md#obj_prop)(O, P, something);
2. if a node M [spells](js-structure.rofl.md#key_name) "valueOf" and [`obj_method`](js-dataflow.rofl.md#obj_method)(O, M).

`field`(CD, Q, M) either:

1. if all of:
   - [`class_method`](js-dataflow.rofl.md#class_method)(CD, M);
   - a node M [spells](js-structure.rofl.md#key_name) K;
   - [`for_text`](#for_text)(K, Q);
2. if all of:
   - [`class_method`](js-dataflow.rofl.md#class_method)(CD, M);
   - a node M [spells](js-structure.rofl.md#key_name) "toString";
   - Q is `as_number`.

`for_text` lists:

| arg 1 | arg 2 |
|---|---|
| "toString" | `as_text` |
| "valueOf" | `as_number` |
| `symbol_to_primitive` | `as_text` |
| `symbol_to_primitive` | `as_number` |

`does`(X, E) either:

1. if all of:
   - [`converts_by`](#converts_by)(N, X, K);
   - [`known`](js-named-calls.rofl.md#known)(K);
   - E is at(K, cv(N));
2. if all of:
   - [`converts_by`](#converts_by)(N, X, K);
   - [`known`](js-named-calls.rofl.md#known)(K);
   - [`all_of_it`](#all_of_it)(N);
   - [`busy`](js-walk-values.rofl.md#busy)(N);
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

- <a id="signs"></a>`signs` — rows in this file
- <a id="for_text"></a>`for_text` — rows in this file

> `new C()` of a class a parameter brought

`does`(X, run(E)) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, X) in the value;
  - [`param`](js-named-calls.rofl.md#param)(X, something, something).

`runs`(E, M), in the walk if all of:
  - [`construct`](#construct)(E);
  - [`does`](js-named-calls.rofl.md#does)(CD, run(E));
  - [`cls`](js-prototypes.rofl.md#cls)(CD);
  - [`builds`](js-walk.rofl.md#builds)(CD, M).

> a bound function handed to the host is the function

`does`(X, hrun(M, I)) if [`binds_fn`](js-named-calls.rofl.md#binds_fn)(B, X, something) and [`does`](js-named-calls.rofl.md#does)(B, hrun(M, I)).

> `pipe = (...fs) => (v) => fs.reduce((a, f) => f(a), v)`: of a list the call was handed, or one written in sight. What a function run so
> gives back is handed to the next, and over a list filled from everywhere (the middleware of yargs) each meets each: 72 055 calls that
> no test makes, against 1 027 without it

<a id="far_el"></a>`far_el`(U, X) if all of:
  - [`list_op`](js-walk.rofl.md#list_op)(C, X, "reduce");
  - [`few_in`](#few_in)(X);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - [`param`](js-named-calls.rofl.md#param)(U, F, 1).

<a id="few_in"></a>`few_in`(X) either:

1. if [`given_list`](js-walk.rofl.md#given_list)(X);
2. if [`array`](#array)(X);
3. if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`few_in`](#few_in)(Y).

> WHAT STANDS BEFORE AN OBJECT, `new Proxy(target, handler)`: the target's own, and the handler's traps run where it is read

<a id="proxied"></a>`proxied`(P, T, H) if all of:
  - [`construct`](#construct)(P);
  - [`callee`](js-named-calls.rofl.md#callee)(P, N) in the value;
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) "Proxy" in some file;
  - an invocation P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
  - P [passes](js-dataflow.rofl.md#arg_at) a node H at 1.

`does`(T, J) either:

1. if [`proxied`](#proxied)(P, T, something) and [`does`](js-named-calls.rofl.md#does)(P, J);
2. if [`proxied`](#proxied)(P, something, T), [`asked_by`](#asked_by)(P, N), and J is at("get", cv(N)).

`jobs`(E, X) either:

1. if [`converts_by`](#converts_by)(N, something, something), E is cv(N), and X is run(N);
2. if all of:
   - [`proxied`](#proxied)(P, something, something);
   - [`asked_by`](#asked_by)(P, N);
   - E is cv(N);
   - X is run(N).

`plain_t`(cv(N)) if [`converts_by`](#converts_by)(N, something, something).

<a id="asked_by"></a>`asked_by`(P, N) either:

1. if [`does`](js-named-calls.rofl.md#does)(P, at(something, to(N)));
2. if all of:
   - [`mem`](js-named-calls.rofl.md#mem)(N, X, something);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, P);
   - [`proxied`](#proxied)(P, something, something).

> A STRING BUILT FROM PARTS is known where its text is asked (`concat_wanted`, js-concat.rofl) and every part of it is

`leads_on`(E) if [`concat_wanted`](js-concat.rofl.md#concat_wanted)(E) and [`may_be_text`](js-concat.rofl.md#may_be_text)(E, something).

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

`takes`(U, X) if all of:
  - [`then_call`](js-controlflow.rofl.md#then_call)(M, X, "then");
  - [`arg_node`](js-structure.rofl.md#arg_node)(M, 0, H);
  - H [takes](js-dataflow.rofl.md#param_of) Name at 0;
  - H [uses](js-dataflow.rofl.md#param_use) Name at a node U.

> `const [a, b] = xs` BY PLACE, where the list is written in sight, at the end of a function called there, or waited for by `Promise.all`:
> a list out of a field or a parameter is filled by strangers, and its places by place did not end on vscode

`elof`(T, X) if all of:
  - [`pattern_elem`](#pattern_elem)(P, something, T);
  - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node X;
  - [`near_list`](#near_list)(X).

`elof_at`(T, I) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node X;
  - [`near_list`](#near_list)(X).

<a id="near_list"></a>`near_list`(X) either:

1. if [`array`](#array)(X);
2. if [`rest_elems`](#rest_elems)(something, something, X);
3. if all of:
   - [`from_pattern`](#from_pattern)(X);
   - [`takes`](js-named-calls.rofl.md#takes)(X, Y);
   - [`near_list`](#near_list)(Y);
4. if all of:
   - [`from_pattern`](#from_pattern)(X);
   - [`near_copy`](#near_copy)(X, Y);
   - [`near_list`](#near_list)(Y);
5. if all of:
   - [`from_pattern`](#from_pattern)(X);
   - X [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`array`](#array)(E).

<a id="from_pattern"></a>`from_pattern`(X) if [`pattern_elem`](#pattern_elem)(P, something, something) and [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is a node X.

`from_pattern`(Y) if [`from_pattern`](#from_pattern)(X) and [`takes`/`near_copy`](js-named-calls.rofl.md#takes)(X, Y).

<a id="near_copy"></a>`near_copy`(X, Y) either:

1. if [`host_src`](js-dataflow.rofl.md#host_src)(X, `same`, Y);
2. if [`x_comb`](js-text.rofl.md#x_comb)(X, "all") and X [passes](js-dataflow.rofl.md#arg_at) Y at 0;
3. if [`member_call`](js-callgraph.rofl.md#member_call)(X, Y, G) and [`gives_list`](#gives_list)(G).

> an arrow kept in a field and called by itself, `const { go } = new Task(); go()`: its `this` is the object that made it

`framed`(B, `top`, J) if all of:
  - [`result`](js-named-calls.rofl.md#result)(C, J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, B) in the walk;
  - [`captures_this`](js-walk.rofl.md#captures_this)(B, something, something);
  - [`callee`](js-named-calls.rofl.md#callee)(C, N);
  - unless [`mem`](js-named-calls.rofl.md#mem)(N, something, something).

> `Old.call(this, v)` in a class written as a function is its `super(v)`

`sup`(C) if all of:
  - [`invokes`](js-named-calls.rofl.md#invokes)(C, something, "call");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
  - [`this_of`](js-text.rofl.md#this_of)(T, F);
  - [`fn_class`](js-prototypes.rofl.md#fn_class)(F).

> `x instanceof C`, by the text of what C stands on

<a id="stands_by_text"></a>`stands_by_text`(CD, N) either:

1. if a node CD [is a class](js-dataflow.rofl.md#class_like) and N is CD;
2. if all of:
   - [`stands_by_text`](#stands_by_text)(CD, X);
   - [`extends`](#extends)(X, S);
   - [`node_of`](js-dataflow.rofl.md#node_of)(S, N);
   - N [is a class](js-dataflow.rofl.md#class_like).

`made_of`(E, CD), in the walk if [`node_operand`](#node_operand)(E, "instanceof", 0, N) and [`new_of`](js-callgraph.rofl.md#new_of)(N, CD) in the flow.

`worth`(E, N) either:

1. if all of:
   - [`made_of`](js-dataflow.rofl.md#made_of)(E, CD) in the walk;
   - [`node_operand`](#node_operand)(E, "instanceof", 1, B);
   - [`stands_by_text`](#stands_by_text)(CD, B);
   - N is `true`;
2. if all of:
   - [`made_of`](js-dataflow.rofl.md#made_of)(E, CD) in the walk;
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
   - unless [`argument_at`](js-structure.rofl.md#argument_at)(C, 1, something);
2. if all of:
   - [`converts`](js-dataflow.rofl.md#converts)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
   - [`argument_at`](js-structure.rofl.md#argument_at)(C, 1, R);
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

`takes`(U, F) if all of:
  - [`names_itself`](#names_itself)(F, Name);
  - U [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - [`at`](#at)(F, File, something);
  - [`inside`](#inside)(F, U).

<a id="names_itself"></a>`names_itself`(F, Name) if all of:
  - a node F [is a class](js-dataflow.rofl.md#class_like);
  - [`binds`](js-walk.rofl.md#binds)(F, Name) in the value;
  - Name differs from "this";
  - Name differs from "arguments";
  - unless [`decl`](#decl)(F, something).

> a constructor that gives back an object of its own

`takes`(E, X) if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
  - a class CD [has its own constructor](js-dataflow.rofl.md#own_ctor) M;
  - M [returns to its call](js-surface.rofl.md#call_returns) X;
  - [`obj_lit`](js-dataflow.rofl.md#obj_lit)(X).

> A LIST PUT IN ANOTHER ORDER, `xs.sort()`, or cut in place, `xs.splice(1, 2, v)`: what is read at a place of it is any of its things

<a id="stirred"></a>`stirred`(Y) if all of:
  - [`lists`](#lists)(X, Y);
  - [`member_call`](js-callgraph.rofl.md#member_call)(something, X, K);
  - [`reorders`](js-dataflow.rofl.md#reorders)(K).

`does`(E, J) if all of:
  - [`asked`](js-walk.rofl.md#asked)(X, nth(something), J);
  - [`stirred`](#stirred)(X);
  - [`elem`](js-text.rofl.md#elem)(X, E).

`elem`(Y, E) if all of:
  - [`lists`](#lists)(X, Y);
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, "splice");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node E at an index I;
  - I > 1.

`grows`(Y) if all of:
  - [`lists`](#lists)(X, Y);
  - [`member_call`](js-callgraph.rofl.md#member_call)(something, X, K);
  - [`cuts_off`](#cuts_off)(K).

`cuts_off` includes "splice", "shift", "pop".

Declared as facts:

- <a id="cuts_off"></a>`cuts_off` — rows in this file

> `await o` of an object with a `then` of its own is what that hands its first parameter

`takes`(E, V) if all of:
  - [`awaits`](#awaits)(E, X);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, O);
  - [`has`](js-text.rofl.md#has)(O, "then", M);
  - M [takes](js-dataflow.rofl.md#param_of) Name at 0;
  - M [uses](js-dataflow.rofl.md#param_use) Name at a node N;
  - [`callee`](js-named-calls.rofl.md#callee)(S, N) in the value;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

> `return f()` of a parameter with a default, at a call that hands nothing there

`hangs`(C, D, W) if all of:
  - [`via`](js-walk.rofl.md#via)(F, I, W);
  - [`x_pdef`](js-text.rofl.md#x_pdef)(F, I, D);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - unless an invocation C [passes](js-dataflow.rofl.md#arg_at) some node at an index I.

> `a?.b` of nothing is undefined, and so is `a?.()`

`operates`(E, N, Y, X) either:

1. if all of:
   - [`optional`](#optional)(E);
   - [`object_of`](js-structure.rofl.md#object_of)(E, X);
   - N is "opt";
   - Y is 0;
2. if all of:
   - [`optional`](#optional)(E);
   - [`callee`](js-named-calls.rofl.md#callee)(E, X) in the value;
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
   - [`compares`](#compares)(Op, B);
   - [`opposite`](#opposite)(B, NB);
2. if all of:
   - [`node_operand`](#node_operand)(E, Op, 0, N);
   - [`node_operand`](#node_operand)(E, Op, 1, N);
   - [`compares`](#compares)(Op, NB);
   - [`opposite`](#opposite)(NB, something);
3. if all of:
   - [`node_operand`](#node_operand)(E, Op, 0, something);
   - [`lit_operand`](#lit_operand)(E, Op, 1, something);
   - [`strict`](#strict)(Op);
   - [`compares`](#compares)(Op, B);
   - [`opposite`](#opposite)(B, NB);
4. if all of:
   - [`lit_operand`](#lit_operand)(E, Op, 0, something);
   - [`node_operand`](#node_operand)(E, Op, 1, something);
   - [`strict`](#strict)(Op);
   - [`compares`](#compares)(Op, B);
   - [`opposite`](#opposite)(B, NB).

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
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, something);
   - N is "piece";
   - Y is 0;
2. if all of:
   - [`piece_of`](#piece_of)(E, C, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) X at 0;
   - N is "piece";
   - Y is 1.

<a id="piece_of"></a>`piece_of`(E, C, I) either:

1. if all of:
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(E, Q);
   - [`object_of`](js-structure.rofl.md#object_of)(E, C);
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "split");
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(Q, I);
   - `int` is type_of(I);
2. if all of:
   - [`pattern_elem`](#pattern_elem)(P, I, T);
   - [the pattern source](js-dataflow.rofl.md#pattern_source) of a node P is C;
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "split");
   - [`names_a_use`](#names_a_use)(T, E).

`worth`(E, T) either:

1. if all of:
   - [`piece_of`](#piece_of)(E, something, I);
   - [`text_in`](#text_in)(E, "piece", S);
   - [`lit_operand`](#lit_operand)(E, "piece", 1, P);
   - `string` is type_of(P);
   - P differs from "";
   - N is the number of segments of S split by P;
   - I < N;
   - T is the segment I of S split by P;
2. if all of:
   - [`piece_of`](#piece_of)(E, something, I);
   - [`text_in`](#text_in)(E, "piece", S);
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
   - E [calls the static](js-globals.rofl.md#es_static_call) "hasOwn" of "Object" from some release;
   - E [passes](js-dataflow.rofl.md#arg_at) K at 1;
   - N is "holds";
   - X is 0;
4. if all of:
   - E [calls the static](js-globals.rofl.md#es_static_call) "hasOwn" of "Object" from some release;
   - E [passes](js-dataflow.rofl.md#arg_at) K at 0;
   - N is "holds";
   - X is 1;
5. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(E, something, "hasOwnProperty");
   - E [passes](js-dataflow.rofl.md#arg_at) K at 0;
   - N is "holds";
   - X is 0;
6. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(E, K, "hasOwnProperty");
   - N is "holds";
   - X is 1.

`worth`(E, `true`) if all of:
  - [`lit_operand`](#lit_operand)(E, "holds", 0, K);
  - [`node_operand`](#node_operand)(E, "holds", 1, O);
  - [`has`](js-text.rofl.md#has)(O, K, something).

`stops`(E) if all of:
  - [`lit_operand`](#lit_operand)(E, "holds", 0, K);
  - [`node_operand`](#node_operand)(E, "holds", 1, O);
  - unless [`holds_own`](#holds_own)(O, K).

> `Reflect.get(o, k)` is `o[k]`, and `Reflect.set(o, k, v)` puts it there

`mem`(C, O, K) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "get" of "Reflect" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node Q at 1;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(Q, K).

`has`(O, K, V) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "set" of "Reflect" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, O);
  - [`literal_obj`](js-text.rofl.md#literal_obj)(O);
  - C [passes](js-dataflow.rofl.md#arg_at) a node Q at 1;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(Q, K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at 2.

> a text joined from a part nobody asked for before

In the flow:

`value_asked`(P) if all of:
  - [`asked_what`](#asked_what)(E);
  - [`concat_wanted`](js-concat.rofl.md#concat_wanted)(E);
  - [`parts`](js-concat.rofl.md#parts)(E, something, P).

> WHERE AN ANSWER LOOKED WHOLE AND WAS NOT, found by `npm run js:v8` over code nobody wrote for it.
> what a function makes and gives back, beside the literals it may give back

In the walk:

`said`(T, `node`, E) if [`inst`](js-walk.rofl.md#inst)(o(something, something, E), T) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

`value_of`(X, `node`, E) if [`inst`](js-walk.rofl.md#inst)(o(something, something, E), what(X)).

> a sum is worked out by the text: with an operand that is also changed, handed in or no number, it may be more

<a id="frail"></a>`frail`(X) if [`calc`](#calc)(X) and [`summed`](#summed)(X).

`frail`(X) if [`calc`](#calc)(X), unless [`of_parts`](#of_parts)(X), unless [`lit_known`](#lit_known)(X).

`frail`(X) if [`calc`](#calc)(X) and [`may_be`](js-api-effects.rofl.md#may_be)(X, `open`, something).

`frail`(X) if all of:
  - [`calc`](#calc)(X);
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V);
  - T is type_of(V);
  - T differs from `int`.

`frail`(X) if [`calc`](#calc)(X), [`calc_as`](#calc_as)(X, Y), and [`frail`](#frail)(Y).

`frail`(E) if [`calc`](#calc)(E), [`operand`](#operand)(E, X), and [`frail`](#frail)(X).

<a id="lit_known"></a>`lit_known`(X) if [`calc`](#calc)(X) and [`lit_of`](js-dataflow.rofl.md#lit_of)(X, something).

`stops`(E) if [`asked_what`](#asked_what)(E), [`calc_kind`](#calc_kind)(E), and [`frail`](#frail)(E).

> `o.k += v`: what is put there no text says

`puts`(O, K, X) if [`mwrite_sum`](js-dataflow.rofl.md#mwrite_sum)(O, K, X).

> a parameter written as a pattern takes its default where the call hands nothing

`does`(D, J) if [`does`](js-named-calls.rofl.md#does)(R, J) and [`pat_default`](js-dataflow.rofl.md#pat_default)(R, D) in the walk.

`pat_default`(R, D), in the walk if all of:
  - [`par_pat`](#par_pat)(R);
  - [`param_wrap`](js-dataflow.rofl.md#param_wrap)(something, something, W, R);
  - [`assign`](#assign)(W, R, D).

> a function that ends in a call of the host's, `return Object.freeze(o)`, is worth what that call is

`does`(E, J) if all of:
  - [`inner`](js-walk.rofl.md#inner)(E, something, J);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
  - [`host_src`](js-dataflow.rofl.md#host_src)(E, something, something).

`unsure`(J), in the walk either:

1. if all of:
   - [`inner`](js-walk.rofl.md#inner)(E, something, J);
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - [`call_open`](js-callgraph.rofl.md#call_open)(E);
2. if all of:
   - [`inner`](js-walk.rofl.md#inner)(E, something, J);
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - [`of_host`](#of_host)(E).

<a id="of_host"></a>`of_host`(E) either:

1. if an invocation E [is an external call of](js-dataflow.rofl.md#ext_call) some module;
2. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(E, something, K);
   - [`lib_instance_member`](#lib_instance_member)(something, K);
   - unless [`host_made`](#host_made)(E).

<a id="host_made"></a>`host_made`(E) if [`host_src`](js-dataflow.rofl.md#host_src)(E, something, something).

`does`(E, what(A)) if [`inner`](js-walk.rofl.md#inner)(E, something, what(A)).

> `this.#n += v`: every write of a private name stands in its class

`stops`(N) if all of:
  - [`asked_what`](#asked_what)(N);
  - N [binds privately to](js-dataflow.rofl.md#private_binds) a node M;
  - L [binds privately to](js-dataflow.rofl.md#private_binds) M;
  - [`open_write`](js-structure.rofl.md#open_write)(something, L).

In the flow:

`from_value`(N, R) if all of:
  - N [binds privately to](js-dataflow.rofl.md#private_binds) a node M;
  - L [binds privately to](js-dataflow.rofl.md#private_binds) M;
  - [`value_write`](js-structure.rofl.md#value_write)(X, L, R);
  - [`logical`](#logical)(X, something, something, something).

> `xs.reduce((a, x) => { .. })` whose function gives nothing back

In the walk:

`worth`(C, `undefined`) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, K);
  - [`host_returns`](#host_returns)(`array`, K, `result`);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node H at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(H, F);
  - [`gives_none`](#gives_none)(F).

`asked_what`(E) if [`asked_lit`](js-walk-values.rofl.md#asked_lit)(E, something).

`unsure`(T), in the walk if [`stops`](#stops)(E) and [`asked_lit`](js-walk-values.rofl.md#asked_lit)(E, T).

> what the outside gives back may be anything, nothing too: `/a/.exec(s)`, `const { join } = require('path')`

In the flow:

`value_unknown`(X) if a node X [is found to point to](js-walk-values.rofl.md#node_at) a node N and [`from_outside`](#from_outside)(N).

In the walk:

`unsure`(T), in the walk if [`said`](#said)(T, `node`, N) and [`from_outside`](#from_outside)(N).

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

`said`(as(F, I), `lit`, `undefined`) if all of:
  - [`tok`](js-walk.rofl.md#tok)(as(F, I));
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(as(F, I));
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`too_short`](#too_short)(C, I);
  - unless [`defaulted`](#defaulted)(F, I).

<a id="too_short"></a>`too_short`(C, I) if all of:
  - [`arg_count`](js-surface.rofl.md#arg_count)(C, N);
  - [`place_no`](js-named-calls.rofl.md#place_no)(I);
  - I >= N;
  - unless [`spread_args`](#spread_args)(C, something, something);
  - unless [`hands_oddly`](#hands_oddly)(C).

<a id="hands_oddly"></a>`hands_oddly`(C) if [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "call" or "apply" or "bind").

<a id="defaulted"></a>`defaulted`(F, I) if [`x_pdef`](js-text.rofl.md#x_pdef)(F, I, something).

`stops`(E) if all of:
  - [`asked_what`](#asked_what)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless [`says_some`](#says_some)(as(F, I));
  - unless [`defaulted`](#defaulted)(F, I).

> WHAT IS NOT THERE is undefined: a place past the end of a list written in sight, a name an object literal does not hold

`lands`(lv(`undefined`), J), in the walk if all of:
  - [`asked`](js-walk.rofl.md#asked)(X, nth(I), J);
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

<a id="lacks"></a>`lacks`(O, J) either:

1. if all of:
   - [`asked`](js-walk.rofl.md#asked)(O, K, J);
   - [`plain_lit`](#plain_lit)(O);
   - `string` is type_of(K);
   - unless [`holds_own`](#holds_own)(O, K);
   - unless [`of_every`](#of_every)(K);
   - unless [`with_else`](#with_else)(J);
2. if all of:
   - [`does`](js-named-calls.rofl.md#does)(O, T);
   - [`plain_lit`](#plain_lit)(O);
   - [`j_at`](js-walk.rofl.md#j_at)(T, K, J);
   - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J);
   - `string` is type_of(K);
   - unless [`holds_own`](#holds_own)(O, K);
   - unless [`of_every`](#of_every)(K);
   - unless [`else_given`](#else_given)(T, K);
3. if all of:
   - [`at_obj`](js-named-calls.rofl.md#at_obj)(O, T);
   - [`plain_lit`](#plain_lit)(O);
   - [`lit_k`](js-walk-values.rofl.md#lit_k)(T, K);
   - `string` is type_of(K);
   - J is rd(T, K);
   - unless [`holds_own`](#holds_own)(O, K);
   - unless [`of_every`](#of_every)(K);
   - unless [`else_given`](#else_given)(T, K).

`lands`(lv(`undefined`), J), in the walk if [`lacks`](#lacks)(O, J), unless [`spread_in`](#spread_in)(O).

> (`{ ...base, k: v }` asks base for k and has its own: whether base is asked for itself the job does not say)

`unsure`(J), in the walk if all of:
  - [`lacks`](#lacks)(O, J);
  - [`spread_in`](#spread_in)(O);
  - [`lit_tok`](js-walk-values.rofl.md#lit_tok)(J).

<a id="spread_in"></a>`spread_in`(O) if [`spread`](js-text.rofl.md#spread)(something, X) and [`node_of`](js-dataflow.rofl.md#node_of)(X, O).

> (`{ port = 80 }`: a name with a default never holds it)

<a id="else_given"></a>`else_given`(as(F, I), K) if all of:
  - [`param`](js-named-calls.rofl.md#param)(F, I, R) in the value;
  - [`pattern_prop`](#pattern_prop)(R, K, N);
  - [`with_else`](#with_else)(to(N)).

<a id="with_else"></a>`with_else`(E) either:

1. if all of:
   - [`pat_in`](js-dataflow.rofl.md#pat_in)(something, something, N);
   - [`assign`](#assign)(something, N, something);
   - E is to(N);
2. if [`pat_default`](js-dataflow.rofl.md#pat_default)(W) and E is to(W).

<a id="plain_lit"></a>`plain_lit`(O) if all of:
  - [`literal_obj`](js-text.rofl.md#literal_obj)(O);
  - unless [`spread_props`](#spread_props)(O, something, something);
  - unless [`heir_of`](#heir_of)(O, something);
  - unless [`open_keyed`](#open_keyed)(O).

<a id="open_keyed"></a>`open_keyed`(O) either:

1. if all of:
   - [`literal_obj`](js-text.rofl.md#literal_obj)(O);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, O);
   - [`object_of`](js-structure.rofl.md#object_of)(L, X);
   - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
   - [`assign`](#assign)(something, L, something);
2. if [`obj_prop`](js-dataflow.rofl.md#obj_prop)(O, P, something) and [`key_expr`](#key_expr)(P, something).

<a id="of_every"></a>`of_every`(K) if [`lib_instance_member`](#lib_instance_member)("Object", K).

`of_every` includes "constructor", "__proto__".

`may_be` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| lv(`undefined`) | `lit` | `undefined` |

> a call is worth what its function gives back, and which function that is may itself be unknown: `re.exec(s)` where one test put an
> `exec` of its own on some object

`stops`(C) either:

1. if [`asked_what`](#asked_what)(C) and [`call_open`](js-callgraph.rofl.md#call_open)(C);
2. if all of:
   - [`asked_what`](#asked_what)(C);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N);
   - [`param`](js-named-calls.rofl.md#param)(N, something, something).

> a function handed to the outside, `t.throws(merge.bind(null, 1))`, is called there with what nobody sees

`stops`(E) if all of:
  - [`asked_what`](#asked_what)(E);
  - [`param`](js-named-calls.rofl.md#param)(E, F, something);
  - [`handed_out`](js-surface.rofl.md#handed_out)(F) in the walk.

`handed_out`(F), in the walk either:

1. if all of:
   - [`goes_out`](#goes_out)(Y);
   - [`node_of`](js-dataflow.rofl.md#node_of)(Y, F);
   - F is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`goes_out`](#goes_out)(Y);
   - [`member_call`](js-callgraph.rofl.md#member_call)(Y, X, "bind");
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
   - F is a [function](js-callgraph.rofl.md#fn_node);
3. if all of:
   - [`goes_out`](#goes_out)(Y);
   - [`member_call`](js-callgraph.rofl.md#member_call)(Y, X, "bind");
   - [`mem`](js-named-calls.rofl.md#mem)(X, something, K);
   - [`puts`](js-named-calls.rofl.md#puts)(something, K, V);
   - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
   - F is a [function](js-callgraph.rofl.md#fn_node).

<a id="goes_out"></a>`goes_out`(X) either:

1. if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and [`call_open`](js-callgraph.rofl.md#call_open)(C);
2. if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and C [is an external call of](js-dataflow.rofl.md#ext_call) some module.

> a list written in sight may grow where its name is put to a place, `xs[xs.length] = v`, or handed on

`grows`(Y) either:

1. if all of:
   - [`lists`](#lists)(X, Y);
   - [`object_of`](js-structure.rofl.md#object_of)(L, X);
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, something);
   - [`assign`](#assign)(something, L, something);
2. if all of:
   - [`lists`](#lists)(X, Y);
   - [`ref`](#ref)(X, something);
   - unless [`received`](#received)(X);
   - unless [`only_walked`](#only_walked)(X).

<a id="only_walked"></a>`only_walked`(X) either:

1. if [`loop_decl`](js-text.rofl.md#loop_decl)(something, X);
2. if [`iterates`](#iterates)(something, something, X);
3. if [the pattern source](js-dataflow.rofl.md#pattern_source) of some node is X.

