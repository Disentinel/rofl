---
world: js-values
books: code, flow, value
default: flow
---

# js-values

> js-values.rofl — VALUES CARRIED BETWEEN FUNCTIONS: what a call hands to a parameter, what a function gives back, what is
> written on an object it was handed. A world that loads the model without this file holds what the text says, one function
> at a time (models/engine/migrate-flow.rofl says which rules stand here and why).

Reads:

- from js-api-effects: [may_be](js-api-effects.rofl.md#may_be)
- from js-callgraph, in the code: [ctor_method](js-callgraph.rofl.md#ctor_method), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves)
- from js-dataflow, in the code: [param_rest](js-dataflow.rofl.md#param_rest), [super_recv](js-dataflow.rofl.md#super_recv)
- from js-dataflow: [applies](js-dataflow.rofl.md#applies), [arg_at](js-dataflow.rofl.md#arg_at), [class_method_of](js-dataflow.rofl.md#class_method_of), [fcall_fn](js-dataflow.rofl.md#fcall_fn), [fcall_ret](js-dataflow.rofl.md#fcall_ret), [field_lab](js-dataflow.rofl.md#field_lab), [field_node](js-dataflow.rofl.md#field_node), [field_plain](js-dataflow.rofl.md#field_plain), [hop_node](js-dataflow.rofl.md#hop_node), [hop_val](js-dataflow.rofl.md#hop_val), [host_hands](js-dataflow.rofl.md#host_hands), [host_index](js-dataflow.rofl.md#host_index), [input_of](js-dataflow.rofl.md#input_of), [input_param](js-dataflow.rofl.md#input_param), [input_this](js-dataflow.rofl.md#input_this), [isa](js-dataflow.rofl.md#isa), [key_at](js-dataflow.rofl.md#key_at), [lit_of](js-dataflow.rofl.md#lit_of), [lset_at](js-dataflow.rofl.md#lset_at), [node_of](js-dataflow.rofl.md#node_of), [own_node](js-dataflow.rofl.md#own_node), [pfcall_fn](js-dataflow.rofl.md#pfcall_fn), [phop_val](js-dataflow.rofl.md#phop_val), [pnode](js-dataflow.rofl.md#pnode), [proto_lookup](js-dataflow.rofl.md#proto_lookup), [pval](js-dataflow.rofl.md#pval), [recv_key](js-dataflow.rofl.md#recv_key), [recv_lab](js-dataflow.rofl.md#recv_lab), [ret_obj_holds](js-dataflow.rofl.md#ret_obj_holds), [sub_inst](js-dataflow.rofl.md#sub_inst), [this_given](js-dataflow.rofl.md#this_given), [this_val](js-dataflow.rofl.md#this_val), [via_fkey](js-dataflow.rofl.md#via_fkey), [via_fn](js-dataflow.rofl.md#via_fn), [via_fpk](js-dataflow.rofl.md#via_fpk), [wants](js-dataflow.rofl.md#wants), [wcls](js-dataflow.rofl.md#wcls), [wcls_in](js-dataflow.rofl.md#wcls_in), [wk](js-dataflow.rofl.md#wk), [wk_in](js-dataflow.rofl.md#wk_in), [wkp_at](js-dataflow.rofl.md#wkp_at), [wparam](js-dataflow.rofl.md#wparam), [wsum](js-dataflow.rofl.md#wsum), [wsum_in](js-dataflow.rofl.md#wsum_in), [wthis](js-dataflow.rofl.md#wthis)
- from js-surface, in the code: [falls_off](js-surface.rofl.md#falls_off)
- from js-surface: [call_returns](js-surface.rofl.md#call_returns), [pfield_of](js-surface.rofl.md#pfield_of), [ret_param](js-surface.rofl.md#ret_param), [ret_plain](js-surface.rofl.md#ret_plain)
- from outside these files, in the value:
  - <a id="generator"></a>`generator`

<a id="input_node"></a>`input_node`(S, N) if [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I) and [`handed_node`](#handed_node)(F, I, N).

<a id="input_lit"></a>`input_lit`(S, V) if [`handed_lit`](#handed_lit)(F, I, V) and [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I).

`input_node`(S, N) if all of:
  - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
  - [the host hands](js-dataflow.rofl.md#host_hands) F and E at an index I;
  - [`node_of`](js-dataflow.rofl.md#node_of)(E, N).

`input_lit`(S, V) either:

1. if all of:
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
   - [the host hands](js-dataflow.rofl.md#host_hands) F and E at an index I;
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(E, V);
2. if [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I) and [`host_index`](js-dataflow.rofl.md#host_index)(F, I, V).

<a id="wput"></a>`wput`(C, S, K, VK, X) either:

1. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wk`](js-dataflow.rofl.md#wk)(G, S, KV, VK, X);
   - [`key_at`](js-dataflow.rofl.md#key_at)(C, KV, K);
2. if [`wkp_at`](js-dataflow.rofl.md#wkp_at)(C, S, Src, K), VK is `input`, and X is pfield(Src, K);
3. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wk_in`](js-dataflow.rofl.md#wk_in)(G, S, KV, Y);
   - [`key_at`](js-dataflow.rofl.md#key_at)(C, KV, K);
   - [`at_call`](#at_call)(C, Y, VK, X).

<a id="at_call"></a>`at_call`(C, S, VK, X) either:

1. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wparam`](js-dataflow.rofl.md#wparam)(G, S, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Y, VK, X);
2. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wthis`](js-dataflow.rofl.md#wthis)(G, S);
   - [`recv_key`](js-dataflow.rofl.md#recv_key)(C, R, Key);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `node`, X);
   - [`isa`](js-dataflow.rofl.md#isa)(X, CD);
   - [`proto_lookup`](js-dataflow.rofl.md#proto_lookup)(CD, Key, G);
   - VK is `node`;
3. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wthis`](js-dataflow.rofl.md#wthis)(G, S);
   - [`recv_key`](js-dataflow.rofl.md#recv_key)(C, R, Key);
   - [`recv_lab`](js-dataflow.rofl.md#recv_lab)(R, C2, O);
   - [`isa`](js-dataflow.rofl.md#isa)(O, CD);
   - [`proto_lookup`](js-dataflow.rofl.md#proto_lookup)(CD, Key, G);
   - VK is `inst`;
   - X is via(C2, O);
4. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wthis`](js-dataflow.rofl.md#wthis)(G, S);
   - [`new_of`](js-callgraph.rofl.md#new_of)(C, CD) in the flow;
   - VK is `node`;
   - X is made(C, CD);
5. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wthis`](js-dataflow.rofl.md#wthis)(G, S);
   - [`super_recv`](js-dataflow.rofl.md#super_recv)(C);
   - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - [`input_this`](js-dataflow.rofl.md#input_this)(X, H);
   - VK is `input`.

> a summary at the call, in the caller's terms; `wputc` holds only for an instance of class CD

`wput`(C, S, Key, N, X) either:

1. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wsum`](js-dataflow.rofl.md#wsum)(G, S, Key, `input`, X);
   - N is `input`;
2. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wsum_in`](js-dataflow.rofl.md#wsum_in)(G, S, Key, Y);
   - [`at_call`](#at_call)(C, Y, N, X).

<a id="wputc"></a>`wputc`(C, S, CD, Key, `input`, X) if [`applies`](js-dataflow.rofl.md#applies)(C, G) and [`wcls`](js-dataflow.rofl.md#wcls)(G, S, CD, Key, `input`, X).

<a id="wputm"></a>`wputm`(C, S, CD, Key, VK, X) if all of:
  - [`applies`](js-dataflow.rofl.md#applies)(C, G);
  - [`wcls_in`](js-dataflow.rofl.md#wcls_in)(G, S, CD, Key, Y);
  - [`at_call`](#at_call)(C, Y, VK, X).

`wputc`(C, S, CD, Key, VK, X) if [`wputm`](#wputm)(C, S, CD, Key, VK, X).

<a id="lset"></a>`lset`(C2, O, Key, VK, V) either:

1. if all of:
   - [`lset_at`](js-dataflow.rofl.md#lset_at)(C3, I, C2, O, Key);
   - an invocation C3 [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Y, VK, V);
   - VK differs from `input`;
2. if all of:
   - [`wput`](#wput)(C, S, Key, VK, V);
   - VK differs from `input`;
   - [`at_call`](#at_call)(C, S, `inst`, via(C2, O)).

<a id="via_holds"></a>`via_holds`(C, O, Key, VK, X) if [`lset`](#lset)(C, O, Key, VK, X).

`lset`(C2, O, Key, VK, X) if all of:
  - [`wputc`](#wputc)(C, S, CD, Key, VK, X);
  - VK differs from `input`;
  - [`at_call`](#at_call)(C, S, `inst`, via(C2, O));
  - [`isa`](js-dataflow.rofl.md#isa)(O, CD).

`input_lit`(N, V) either:

1. if [`pval`](js-dataflow.rofl.md#pval)(S, Key, `lit`, V) and N is pfield(S, Key);
2. if all of:
   - [`pval`](js-dataflow.rofl.md#pval)(S, Key, `input`, T);
   - [`input_lit`](#input_lit)(T, V);
   - N is pfield(S, Key).

`input_node`(T, X) if [`pnode`](js-dataflow.rofl.md#pnode)(T, X).

`input_lit`(field(M, Key), V) if [`this_val`](js-dataflow.rofl.md#this_val)(M, Key, `lit`, V).

`input_node`(T, X) if [`field_node`](js-dataflow.rofl.md#field_node)(T, X).

`at_call`(C, S, N, I) either:

1. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wthis`](js-dataflow.rofl.md#wthis)(G, S);
   - [`recv_key`](js-dataflow.rofl.md#recv_key)(C, R, Key);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`field_plain`](js-dataflow.rofl.md#field_plain)(T, I);
   - [`isa`](js-dataflow.rofl.md#isa)(I, CD);
   - [`proto_lookup`](js-dataflow.rofl.md#proto_lookup)(CD, Key, G);
   - N is `node`;
2. if all of:
   - [`applies`](js-dataflow.rofl.md#applies)(C, G);
   - [`wthis`](js-dataflow.rofl.md#wthis)(G, S);
   - [`recv_key`](js-dataflow.rofl.md#recv_key)(C, R, Key);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`field_lab`](js-dataflow.rofl.md#field_lab)(T, C2, O);
   - [`isa`](js-dataflow.rofl.md#isa)(O, CD);
   - [`proto_lookup`](js-dataflow.rofl.md#proto_lookup)(CD, Key, G);
   - N is `inst`;
   - I is via(C2, O).

`input_lit`(N, V) either:

1. if all of:
   - [`this_val`](js-dataflow.rofl.md#this_val)(M, Key, `input`, T);
   - [`input_lit`](#input_lit)(T, V);
   - N is field(M, Key);
2. if [`phop_val`](js-dataflow.rofl.md#phop_val)(S, M, `lit`, V) and N is phop(S, M);
3. if all of:
   - [`phop_val`](js-dataflow.rofl.md#phop_val)(S, M, `input`, T);
   - [`input_lit`](#input_lit)(T, V);
   - N is phop(S, M).

`input_node`(N, X) either:

1. if [`phop_val`](js-dataflow.rofl.md#phop_val)(S, M, `node`, X) and N is phop(S, M);
2. if [`phop_val`](js-dataflow.rofl.md#phop_val)(S, M, `inst`, via(something, X)) and N is phop(S, M);
3. if all of:
   - [`phop_val`](js-dataflow.rofl.md#phop_val)(S, M, `input`, T);
   - [`input_node`](#input_node)(T, X);
   - N is phop(S, M).

<a id="ret_phop"></a>`ret_phop`(F, I, M) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, phop(S, M));
  - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I).

`input_lit`(N, V) either:

1. if [`hop_val`](js-dataflow.rofl.md#hop_val)(M, K, M2, `lit`, V) and N is hop(M, K, M2);
2. if all of:
   - [`hop_val`](js-dataflow.rofl.md#hop_val)(M, K, M2, `input`, T);
   - [`input_lit`](#input_lit)(T, V);
   - N is hop(M, K, M2).

`input_node`(T, X) if [`hop_node`](js-dataflow.rofl.md#hop_node)(T, X).

`input_lit`(fcall(M, K), V) if [`fcall_fn`](js-dataflow.rofl.md#fcall_fn)(M, K, G) and [`fcall_ret`](js-dataflow.rofl.md#fcall_ret)(G, `lit`, V).

`input_node`(fcall(M, K), X) if [`fcall_fn`](js-dataflow.rofl.md#fcall_fn)(M, K, G) and [`fcall_ret`](js-dataflow.rofl.md#fcall_ret)(G, `node`, X).

<a id="ret_fcall"></a>`ret_fcall`(F, K) if F [returns to its call](js-surface.rofl.md#call_returns) E and [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, fcall(F, K)).

`input_lit`(pfcall(S, K), V) if [`pfcall_fn`](js-dataflow.rofl.md#pfcall_fn)(S, K, G) and [`fcall_ret`](js-dataflow.rofl.md#fcall_ret)(G, `lit`, V).

`input_node`(pfcall(S, K), X) if [`pfcall_fn`](js-dataflow.rofl.md#pfcall_fn)(S, K, G) and [`fcall_ret`](js-dataflow.rofl.md#fcall_ret)(G, `node`, X).

<a id="ret_pfcall"></a>`ret_pfcall`(F, I, K) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, pfcall(S, K));
  - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I).

`via_holds`(C, O, Key, N, E) either:

1. if all of:
   - [`via_fpk`](js-dataflow.rofl.md#via_fpk)(C, O, K);
   - [`via_fkey`](js-dataflow.rofl.md#via_fkey)(C, O, K, Key, M);
   - N is `input`;
   - E is fcall(M, K);
2. if all of:
   - [`via_fn`](js-dataflow.rofl.md#via_fn)(C, O, K, G);
   - [`via_fkey`](js-dataflow.rofl.md#via_fkey)(C, O, K, Key, something);
   - [`fcall_ret`](js-dataflow.rofl.md#fcall_ret)(G, N, E).

> via_holds(C, O, Key, VK, X): the summary seen through the call C. An input that is not this call's to give (the
> callee's `this`, an enclosing function's parameter) stays an input, and reads as whatever any caller hands it.

<a id="via_sum"></a>`via_sum`(C, O, Key, VK, X) if all of:
  - [`wants`](js-dataflow.rofl.md#wants)(C, O, Key);
  - [`ret_obj_holds`](js-dataflow.rofl.md#ret_obj_holds)(F, O, Key, VK, X);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F.

`via_holds`(C, O, Key, N, X) either:

1. if [`via_sum`](#via_sum)(C, O, Key, `lit`, X) and N is `lit`;
2. if [`via_sum`](#via_sum)(C, O, Key, `node`, X) and N is `node`;
3. if [`via_sum`](#via_sum)(C, O, Key, `inst`, X) and N is `inst`;
4. if all of:
   - [`via_sum`](#via_sum)(C, O, Key, `input`, param(F, I));
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Y, N, X);
5. if all of:
   - [`via_sum`](#via_sum)(C, O, Key, `input`, X);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`input_this`](js-dataflow.rofl.md#input_this)(X, F);
   - N is `input`;
6. if [`via_sum`](#via_sum)(C, O, Key, `input`, pfield(P, K)), N is `input`, and X is pfield(P, K);
7. if all of:
   - [`via_sum`](#via_sum)(C, O, Key, `input`, X);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`input_of`](js-dataflow.rofl.md#input_of)(X, H);
   - H differs from F;
   - N is `input`.

`input_node`(this(F), N) if [`this_given`](js-dataflow.rofl.md#this_given)(F, X) and [`node_of`](js-dataflow.rofl.md#node_of)(X, N).

> `this` in the body is any instance of the class, `inst(CD)`, which holds what any of them holds; a call on
> a receiver names the instance itself (section 7)

`input_node`(S, N) either:

1. if all of:
   - [`input_this`](js-dataflow.rofl.md#input_this)(S, M);
   - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M;
   - N is inst(CD);
2. if all of:
   - [`input_this`](js-dataflow.rofl.md#input_this)(S, M);
   - a class SD [has the method](js-dataflow.rofl.md#class_method_of) M;
   - [`sub_inst`](js-dataflow.rofl.md#sub_inst)(SD, N).

<a id="handed_lit"></a>`handed_lit`(F, I, V) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V).

<a id="handed_node"></a>`handed_node`(F, I, N) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, N).

<a id="rest_elem"></a>`rest_elem`(R, K, X) if all of:
  - F [has the rest parameter](js-dataflow.rofl.md#param_rest) at an index J a node R and some name;
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - I >= J;
  - K is I - J.

`input_lit`(rest_in(R, K), V) if [`rest_elem`](#rest_elem)(R, K, X) and [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V).

`input_node`(rest_in(R, K), N) if [`rest_elem`](#rest_elem)(R, K, X) and [`node_of`](js-dataflow.rofl.md#node_of)(X, N).

<a id="ret_plain_node"></a>`ret_plain_node`(F, N) if [`ret_plain`](js-surface.rofl.md#ret_plain)(F, E) and [`node_of`](js-dataflow.rofl.md#node_of)(E, N).

<a id="ret_plain_lit"></a>`ret_plain_lit`(F, V) if [`ret_plain`](js-surface.rofl.md#ret_plain)(F, E) and [`lit_of`](js-dataflow.rofl.md#lit_of)(E, V).

<a id="ret_param_node"></a>`ret_param_node`(F, N) if [`ret_param`](js-surface.rofl.md#ret_param)(F, something, E) and [`node_of`](js-dataflow.rofl.md#node_of)(E, N).

<a id="ret_param_lit"></a>`ret_param_lit`(F, V) if [`ret_param`](js-surface.rofl.md#ret_param)(F, something, E) and [`lit_of`](js-dataflow.rofl.md#lit_of)(E, V).

<a id="ret_param_at"></a>`ret_param_at`(F, I) if [`ret_param`](js-surface.rofl.md#ret_param)(F, I, something).

<a id="ret_own"></a>`ret_own`(F, X, N) either:

1. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`own_node`](js-dataflow.rofl.md#own_node)(E, N);
   - X is `node`;
2. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `lit`, N);
   - X is `lit`;
3. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_of`](js-dataflow.rofl.md#input_of)(S, G);
   - G differs from F;
   - [`input_node`](#input_node)(S, N);
   - X is `node`;
4. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_of`](js-dataflow.rofl.md#input_of)(S, G);
   - G differs from F;
   - [`input_lit`](#input_lit)(S, N);
   - X is `lit`.

<a id="ret_input"></a>`ret_input`(F, I) either:

1. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
2. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, rest_in(R, K));
   - F [has the rest parameter](js-dataflow.rofl.md#param_rest) at an index J a node R and some name;
   - I is J + K.

<a id="ret_field"></a>`ret_field`(F, Key) if F [returns to its call](js-surface.rofl.md#call_returns) E and [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, field(F, Key)).

<a id="ret_pfield"></a>`ret_pfield`(F, I, Key) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, pfield(S, Key));
  - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I).

`ret_own`(F, X, N) either:

1. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, T);
   - [`pfield_of`](js-surface.rofl.md#pfield_of)(T, G);
   - G differs from F;
   - [`input_node`](#input_node)(T, N);
   - X is `node`;
2. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, T);
   - [`pfield_of`](js-surface.rofl.md#pfield_of)(T, G);
   - G differs from F;
   - [`input_lit`](#input_lit)(T, N);
   - X is `lit`.

<a id="ret_hop"></a>`ret_hop`(F, K, M2) if F [returns to its call](js-surface.rofl.md#call_returns) E and [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, hop(F, K, M2)).

<a id="ret_inst"></a>`ret_inst`(F) either:

1. if [`ret_field`](#ret_field)(F, something);
2. if [`ret_hop`](#ret_hop)(F, something, something).

<a id="ret_self"></a>`ret_self`(F) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
  - [`input_this`](js-dataflow.rofl.md#input_this)(S, F).

<a id="ret_this"></a>`ret_this`(F, I) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
  - [`input_this`](js-dataflow.rofl.md#input_this)(S, F);
  - [`input_node`](#input_node)(S, I).

<a id="ret_undef"></a>`ret_undef`(F) if all of:
  - [`falls_off`](js-surface.rofl.md#falls_off)(F);
  - unless [`generator`](#generator)(F);
  - unless F [is a constructor](js-callgraph.rofl.md#ctor_method).

