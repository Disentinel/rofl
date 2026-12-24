---
world: js-walk-values
books: code, flow, taint, value, walk
default: walk
---

# js-walk-values

> js-walk-values.rofl — WHICH VALUE AN EXPRESSION IS, across functions, for the expression that is asked and for no other.
> The walk goes back from it, and what the text gives each place it comes to (may_be) is what it may be. The answer stays
> out of may_be, which holds what the text says and stands below the walk.
> 
>   value_asked[flow](A)          asked: which value A is; the answers are lit_at[flow](A, V), node_at[flow](A, N)
>   key_asked[flow](R, Key)       asked: what the object R is holds under Key; the answer is key_at_of[flow](R, Key, lit | node, V)
>   this_asked[flow](W, M, Q)     asked: the call W runs the method M on its receiver, and M reads the keys handed_key(M, Q, Key)
>                                 of `this`, or runs M2 on the object `this` holds under Key, handed_on(M, Q, Key, M2);
>                                 the answer is this_holds[flow](W, Q, lit | node, V)

Reads:

- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be), [value_asked](js-api-effects.rofl.md#value_asked)
- from js-concat, in the flow: [concat_wanted](js-concat.rofl.md#concat_wanted), [parts](js-concat.rofl.md#parts)
- from js-dataflow, in the code: [this_read](js-dataflow.rofl.md#this_read)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [mem](js-jsx.rofl.md#mem)
- from js-libraries: [does](js-libraries.rofl.md#does), [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [at_obj](js-named-calls.rofl.md#at_obj), [by_table](js-named-calls.rofl.md#by_table), [jobs](js-named-calls.rofl.md#jobs), [param](js-named-calls.rofl.md#param), [takes](js-named-calls.rofl.md#takes), [value_end](js-named-calls.rofl.md#value_end), [value_of](js-named-calls.rofl.md#value_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [one_name](js-prototypes.rofl.md#one_name)
- from js-structure, in the code: [prop_name](js-structure.rofl.md#prop_name)
- from js-taint, in the taint: [cfg_has](js-taint.rofl.md#cfg_has), [config_got](js-taint.rofl.md#config_got)
- from js-text: [base_asked](js-text.rofl.md#base_asked), [e_root](js-text.rofl.md#e_root), [used_as](js-text.rofl.md#used_as)
- from js-walk: [behind](js-walk.rofl.md#behind), [holds](js-walk.rofl.md#holds), [j_at](js-walk.rofl.md#j_at), [j_full](js-walk.rofl.md#j_full), [j_tok](js-walk.rofl.md#j_tok), [leads](js-walk.rofl.md#leads), [no_object](js-walk.rofl.md#no_object), [out](js-walk.rofl.md#out), [rd_in](js-walk.rofl.md#rd_in), [src](js-walk.rofl.md#src), [tok_b](js-walk.rofl.md#tok_b)
- from outside these files, in the flow:
  - <a id="handed_key"></a>`handed_key`
  - <a id="handed_on"></a>`handed_on`
  - <a id="key_asked"></a>`key_asked`
  - <a id="this_asked"></a>`this_asked`
- from outside these files, in the value:
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="rest_elems"></a>`rest_elems`
  - <a id="rest_props"></a>`rest_props`

`does`(X, N) either:

1. if [`value_asked`](js-api-effects.rofl.md#value_asked)(X) and N is what(X);
2. if [`key_asked`](#key_asked)(X, K) and N is at(K, kw(k(R, K))).

`known`(K) if [`key_asked`](#key_asked)(something, K).

`does`(R, J) if all of:
  - [`this_asked`](#this_asked)(W, M, Q);
  - [`callee`](js-jsx.rofl.md#callee)(W, N);
  - [`mem`](js-jsx.rofl.md#mem)(N, R, something);
  - [`jobs`](js-named-calls.rofl.md#jobs)(me(M, W, Q), J).

<a id="me"></a>`me`(M, W, Q) if [`this_asked`](#this_asked)(W, M, Q).

`me`(M2, W, Q) if [`me`](#me)(M, W, Q) and [`handed_on`](#handed_on)(M, Q, something, M2).

`jobs`(N, E) either:

1. if all of:
   - [`me`](#me)(M, W, Q);
   - [`handed_key`](#handed_key)(M, Q, K);
   - N is me(M, W, Q);
   - E is at(K, kw(m(W, Q)));
2. if all of:
   - [`me`](#me)(M, W, Q);
   - [`handed_on`](#handed_on)(M, Q, K, M2);
   - N is me(M, W, Q);
   - E is at(K, me(M2, W, Q)).

<a id="plain_t"></a>`plain_t`(me(M, W, Q)) if [`me`](#me)(M, W, Q).

`known`(K) either:

1. if [`handed_key`](#handed_key)(something, something, K);
2. if [`handed_on`](#handed_on)(something, something, K, something).

`free`(N) either:

1. if [`me`](#me)(M, W, Q), [`handed_key`](#handed_key)(M, Q, K), and N is at(K, kw(m(W, Q)));
2. if [`me`](#me)(M, W, Q), [`handed_on`](#handed_on)(M, Q, K, M2), and N is at(K, me(M2, W, Q)).

<a id="kw"></a>`kw`(N) either:

1. if [`key_asked`](#key_asked)(R, K) and N is k(R, K);
2. if [`me`](#me)(M, W, Q), [`handed_key`](#handed_key)(M, Q, something), and N is m(W, Q).

`jobs`(kw(X), what(X)) if [`kw`](#kw)(X).

`plain_t`(kw(X)) if [`kw`](#kw)(X).

`value_of`(Y, VK, X) if all of:
  - [`does`](js-libraries.rofl.md#does)(E, what(Y));
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, X);
  - [`value_kind`](#value_kind)(VK).

<a id="value_kind"></a>`value_kind` includes `lit`, `node`.

In the flow:

A node

- <a id="lit_at"></a>is found to be V if [`value_of`](js-named-calls.rofl.md#value_of)(it, `lit`, V) and [`value_asked`](js-api-effects.rofl.md#value_asked)(it).
- <a id="node_at"></a>is found to point to a node N if [`value_of`](js-named-calls.rofl.md#value_of)(it, `node`, N) and [`value_asked`](js-api-effects.rofl.md#value_asked)(it).

<a id="key_at_of"></a>`key_at_of`(R, K, VK, X) if [`value_of`](js-named-calls.rofl.md#value_of)(k(R, K), VK, X).

<a id="this_holds"></a>`this_holds`(W, Q, VK, X) if [`value_of`](js-named-calls.rofl.md#value_of)(m(W, Q), VK, X).

> a value ends where the text gives it: a literal, a string built there, what an outside call made

In the walk:

`value_end`(E) either:

1. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `lit`, something);
2. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `node`, E).

`free`(N) either:

1. if [`does`](js-libraries.rofl.md#does)(something, what(A)) and N is what(A);
2. if [`kw`](#kw)(X) and N is what(X).

<a id="j_what"></a>`j_what`(T, X) if [`tok_b`](js-walk.rofl.md#tok_b)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, what(X)).

<a id="lit_tok"></a>`lit_tok`(T) if [`j_what`](#j_what)(T, something).

`lit_tok`(rd(T, K)) if [`rd_t`](js-libraries.rofl.md#rd_t)(rd(T, K)) and [`lit_k`](#lit_k)(T, K).

<a id="lit_k"></a>`lit_k`(T, K) either:

1. if [`j_at`](js-walk.rofl.md#j_at)(T, K, X) and [`jobs`](js-named-calls.rofl.md#jobs)(X, what(something));
2. if all of:
   - [`j_at`](js-walk.rofl.md#j_at)(T, K, X);
   - [`jobs`](js-named-calls.rofl.md#jobs)(X, U);
   - [`lit_tok`](#lit_tok)(U);
3. if [`j_full`](js-walk.rofl.md#j_full)(T, U) and [`lit_k`](#lit_k)(U, K).

<a id="lit_end"></a>`lit_end`(E, R) if all of:
  - [`does`](js-libraries.rofl.md#does)(E, R);
  - [`rd_t`](js-libraries.rofl.md#rd_t)(R);
  - [`lit_tok`](#lit_tok)(R);
  - [`goes_from`](#goes_from)(E).

<a id="read_open"></a>`read_open`(R) if [`lit_end`](#lit_end)(something, R).

`does`(E, N) either:

1. if [`lit_end`](#lit_end)(E, R), [`rd_in`](js-walk.rofl.md#rd_in)(R, what(A)), and N is what(A);
2. if [`lit_end`](#lit_end)(E, R), [`rd_in`](js-walk.rofl.md#rd_in)(R, N), and [`lit_tok`](#lit_tok)(N).

`lit_tok`(T) if [`j_tok`](js-walk.rofl.md#j_tok)(T, U) and [`lit_tok`](#lit_tok)(U).

`value_end`(E) if [`no_object`](js-walk.rofl.md#no_object)(E).

> the value goes along the searches, once for all the places that write it: `said[walk](T, lit | node, V)`
> what a function gives back is asked which literal it is, and only that: `get() { return this._value }`, where `_value` was once
> given `undefined`, would hand all that is asked of any `get()` to the field of every object

<a id="asked_lit"></a>`asked_lit`(E, T) either:

1. if all of:
   - [`does`](js-libraries.rofl.md#does)(E, T);
   - [`lit_tok`](#lit_tok)(T);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E);
2. if all of:
   - [`out`](js-walk.rofl.md#out)(F, T);
   - [`lit_tok`](#lit_tok)(T);
   - [`src`](js-walk.rofl.md#src)(ret(F), E);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E).

<a id="said"></a>`said`(T, VK, X) either:

1. if all of:
   - [`asked_lit`](#asked_lit)(E, T);
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, X);
   - [`value_kind`](#value_kind)(VK);
2. if all of:
   - [`asked_lit`](#asked_lit)(E, T);
   - [`one_name`](js-prototypes.rofl.md#one_name)(E, X);
   - VK is `lit`.

`value_of`(Y, VK, X) if [`said`](#said)(T, VK, X) and [`what_in`](#what_in)(T, Y).

`read_open`(R) either:

1. if [`said`](#said)(R, something, something) and [`rd_t`](js-libraries.rofl.md#rd_t)(R);
2. if all of:
   - [`read_open`](#read_open)(S);
   - [`rd_in`](js-walk.rofl.md#rd_in)(S, R);
   - [`lit_tok`](#lit_tok)(R);
   - [`rd_t`](js-libraries.rofl.md#rd_t)(R).

> where the question goes on from the place itself, the place is kept: a name that is no object, `x.toLowerCase()`

<a id="goes_from"></a>`goes_from`(E) either:

1. if [`no_object`](js-walk.rofl.md#no_object)(E);
2. if [`by_table`](js-named-calls.rofl.md#by_table)(E) and [`value_end`](js-named-calls.rofl.md#value_end)(E).

<a id="open_lit"></a>`open_lit`(E, T) if all of:
  - [`asked_lit`](#asked_lit)(E, T);
  - [`tok_b`](js-walk.rofl.md#tok_b)(T);
  - [`goes_from`](#goes_from)(E);
  - unless [`own_text`](#own_text)(E, T).

> (`return p`: each call is told its own argument, gives_text)

<a id="own_text"></a>`own_text`(E, rt(F)) if [`param`](js-named-calls.rofl.md#param)(E, F, something) and [`no_object`](js-walk.rofl.md#no_object)(E).

<a id="what_in"></a>`what_in`(T, X) either:

1. if [`j_what`](#j_what)(T, X);
2. if [`j_tok`](js-walk.rofl.md#j_tok)(T, U) and [`what_in`](#what_in)(U, X);
3. if [`rd_in`](js-walk.rofl.md#rd_in)(T, what(A));
4. if [`rd_in`](js-walk.rofl.md#rd_in)(T, U), [`lit_tok`](#lit_tok)(U), and [`what_in`](#what_in)(U, X).

`does`(E, what(X)) if [`open_lit`](#open_lit)(E, T) and [`what_in`](#what_in)(T, X).

> the class a class stands on, where the text does not say

In the flow:

`value_asked`(S) if [`base_asked`](js-text.rofl.md#base_asked)(something, S).

In the walk:

`stands_on`(CD, B) if all of:
  - [`base_asked`](js-text.rofl.md#base_asked)(CD, S);
  - a node S [is found to point to](#node_at) a node B;
  - [`cls`](js-prototypes.rofl.md#cls)(B).

> a string built from parts, where its text is asked (js-concat.rofl): each part is asked

In the flow:

`value_asked`(P) if [`concat_wanted`](js-concat.rofl.md#concat_wanted)(C) and [`parts`](js-concat.rofl.md#parts)(C, something, P).

> a setting (js-taint.rofl): its name is read where it is written, never through a parameter, or every caller of a shared
> getter would read every name. The field it was put in may be read far from there: a read of a key some object holds a
> setting under is asked which object it is on

In the walk:

<a id="cfg_src"></a>`cfg_src`(R) either:

1. if [`config_got`](js-taint.rofl.md#config_got)(R, something);
2. if [`mem`](js-jsx.rofl.md#mem)(R, O, something) and [`e_root`](js-text.rofl.md#e_root)(O, "process.env");
3. if [`cfg_src`](#cfg_src)(X) and [`takes`](js-named-calls.rofl.md#takes)(R, X).

<a id="cfg_put"></a>`cfg_put`(K) if [`has`](js-jsx.rofl.md#has)(something, K, V) and [`cfg_src`](#cfg_src)(V).

`busy`(N) if all of:
  - [`mem`](js-jsx.rofl.md#mem)(N, something, K);
  - [`cfg_put`](#cfg_put)(K);
  - unless [`is_called`](#is_called)(N).

<a id="is_called"></a>`is_called`(N) if [`callee`](js-jsx.rofl.md#callee)(something, N).

<a id="cfg_kept"></a>`cfg_kept`(O, K) if [`cfg_src`](#cfg_src)(V) and [`has`](js-jsx.rofl.md#has)(O, K, V).

`read_open`(R) if [`cfg_kept`](#cfg_kept)(O, K) and [`holds`](js-walk.rofl.md#holds)(O, at(K, R)).

In the taint:

`cfg_field`(N, L) either:

1. if all of:
   - [`cfg_has`](js-taint.rofl.md#cfg_has)(V, L);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`holds`](js-walk.rofl.md#holds)(O, at(K, rd(T, K)));
   - [`behind`](js-walk.rofl.md#behind)(T, K, U);
   - [`j_at`](js-walk.rofl.md#j_at)(U, K, to(N));
   - unless [`is_called`](#is_called)(N);
2. if all of:
   - [`cfg_has`](js-taint.rofl.md#cfg_has)(V, L);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`holds`](js-walk.rofl.md#holds)(O, at(K, to(N)));
   - unless [`is_called`](#is_called)(N).

> A is the field Key of `this` in the method M, read there or kept in a name

In the walk:

<a id="own_field"></a>`own_field`(Y, M, K) either:

1. if [`this_read`](js-dataflow.rofl.md#this_read)(Y, M, K);
2. if [`takes`](js-named-calls.rofl.md#takes)(Y, X) and [`own_field`](#own_field)(X, M, K).

> a name of a list pattern only handed on, `([head]) => use(head)`, is no place of the list to the walk (mem of js-text.rofl);
> which value it is may be asked all the same, and is asked of the list

`does`(P, at(nth(I), what(A))) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - [`does`](js-libraries.rofl.md#does)(T, what(A));
  - unless [`used_as`](js-text.rofl.md#used_as)(T).

> WHAT A PATTERN LEAVES: `({ size, ...rest }) => inner(rest)`. The rest is asked for a key: that is the thing taken apart asked
> for it, unless the pattern has named the key itself; `[first, ...others]` has at the place N what the list has N places on

<a id="left_over"></a>`left_over`(R, P) if [`rest_props`](#rest_props)(P, R).

`born`(R) if [`left_over`](#left_over)(R, something).

`does`(P, N) either:

1. if all of:
   - [`left_over`](#left_over)(R, P);
   - [`does`](js-libraries.rofl.md#does)(R, at(K, J));
   - N is at(K, J);
   - unless [`named_in`](#named_in)(P, K);
2. if all of:
   - [`left_over`](#left_over)(R, P);
   - [`at_obj`](js-named-calls.rofl.md#at_obj)(R, T);
   - [`leads`](js-walk.rofl.md#leads)(T, K);
   - N is at(K, rd(T, K));
   - unless [`named_in`](#named_in)(P, K).

<a id="named_in"></a>`named_in`(P, K) if [`left_over`](#left_over)(something, P) and [`prop_name`](js-structure.rofl.md#prop_name)(something, P, K).

<a id="left_from"></a>`left_from`(R, P, I) if [`rest_elems`](#rest_elems)(P, I, R).

`does`(P, E) either:

1. if all of:
   - [`left_from`](#left_from)(R, P, something);
   - [`does`](js-libraries.rofl.md#does)(R, at(`each`, J));
   - E is at(`each`, J);
2. if all of:
   - [`left_from`](#left_from)(R, P, I);
   - [`does`](js-libraries.rofl.md#does)(R, at(nth(N), J));
   - M is N + I;
   - E is at(nth(M), J).

