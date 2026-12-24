---
world: js-walk-values
books: code, flow, taint, walk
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
- from js-named-calls: [by_table](js-named-calls.rofl.md#by_table), [callee](js-named-calls.rofl.md#callee), [does](js-named-calls.rofl.md#does), [holds](js-named-calls.rofl.md#holds), [jobs](js-named-calls.rofl.md#jobs), [mem](js-named-calls.rofl.md#mem), [takes](js-named-calls.rofl.md#takes), [value_end](js-named-calls.rofl.md#value_end), [value_of](js-named-calls.rofl.md#value_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [one_name](js-prototypes.rofl.md#one_name)
- from js-taint, in the taint: [cfg_at](js-taint.rofl.md#cfg_at), [config_got](js-taint.rofl.md#config_got)
- from js-text: [base_asked](js-text.rofl.md#base_asked), [e_root](js-text.rofl.md#e_root), [has](js-text.rofl.md#has)
- from js-walk: [j_tok](js-walk.rofl.md#j_tok), [no_object](js-walk.rofl.md#no_object), [out](js-walk.rofl.md#out), [tok](js-walk.rofl.md#tok)
- from js-walk-language: [said](js-walk-language.rofl.md#said), [src](js-walk-language.rofl.md#src)
- from outside these files, in the flow:
  - <a id="handed_key"></a>`handed_key`
  - <a id="handed_on"></a>`handed_on`
  - <a id="key_asked"></a>`key_asked`
  - <a id="this_asked"></a>`this_asked`

`does`(X, N) either:

1. if [`value_asked`](js-api-effects.rofl.md#value_asked)(X) and N is what(X);
2. if [`key_asked`](#key_asked)(X, K) and N is at(K, kw(k(R, K))).

`known`(K) if [`key_asked`](#key_asked)(something, K).

`does`(R, J) if all of:
  - [`this_asked`](#this_asked)(W, M, Q);
  - [`callee`](js-named-calls.rofl.md#callee)(W, N);
  - [`mem`](js-named-calls.rofl.md#mem)(N, R, something);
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

`plain_t`(me(M, W, Q)) if [`me`](#me)(M, W, Q).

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
  - [`does`](js-named-calls.rofl.md#does)(E, what(Y));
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

1. if [`does`](js-named-calls.rofl.md#does)(something, what(A)) and N is what(A);
2. if [`kw`](#kw)(X) and N is what(X).

<a id="j_what"></a>`j_what`(T, X) if [`tok`](js-walk.rofl.md#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, what(X)).

<a id="lit_tok"></a>`lit_tok`(T) either:

1. if [`j_what`](#j_what)(T, something);
2. if [`j_tok`](js-walk.rofl.md#j_tok)(T, U) and [`lit_tok`](#lit_tok)(U).

`value_end`(E) if [`no_object`](js-walk.rofl.md#no_object)(E).

> the value goes along the searches, once for all the places that write it: `said[walk](T, lit | node, V)`
> what a function gives back is asked which literal it is, and only that: `get() { return this._value }`, where `_value` was once
> given `undefined`, would hand all that is asked of any `get()` to the field of every object

<a id="asked_lit"></a>`asked_lit`(E, T) either:

1. if all of:
   - [`does`](js-named-calls.rofl.md#does)(E, T);
   - [`lit_tok`](#lit_tok)(T);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E);
2. if all of:
   - [`out`](js-walk.rofl.md#out)(F, T);
   - [`lit_tok`](#lit_tok)(T);
   - [`src`](js-walk-language.rofl.md#src)(ret(F), E);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E).

`said`(T, VK, X) if all of:
  - [`asked_lit`](#asked_lit)(E, T);
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, X);
  - [`value_kind`](#value_kind)(VK).

`said`(T, `lit`, K) if [`asked_lit`](#asked_lit)(E, T) and [`one_name`](js-prototypes.rofl.md#one_name)(E, K).

`said`(U, VK, X) if all of:
  - [`said`](js-walk-language.rofl.md#said)(T, VK, X);
  - [`j_tok`](js-walk.rofl.md#j_tok)(T, U);
  - [`lit_tok`](#lit_tok)(U).

`value_of`(Y, VK, X) if [`said`](js-walk-language.rofl.md#said)(T, VK, X) and [`j_what`](#j_what)(T, Y).

> where the question goes on from the place itself, the place is kept: a name that is no object, `x.toLowerCase()`

<a id="open_lit"></a>`open_lit`(E, T) if [`asked_lit`](#asked_lit)(E, T) and [`no_object`/`by_table`](js-walk.rofl.md#no_object)(E).

`open_lit`(E, U) if all of:
  - [`open_lit`](#open_lit)(E, T);
  - [`j_tok`](js-walk.rofl.md#j_tok)(T, U);
  - [`lit_tok`](#lit_tok)(U).

`does`(E, what(X)) if [`open_lit`](#open_lit)(E, T) and [`j_what`](#j_what)(T, X).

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
2. if [`mem`](js-named-calls.rofl.md#mem)(R, O, something) and [`e_root`](js-text.rofl.md#e_root)(O, "process.env");
3. if [`cfg_src`](#cfg_src)(X) and [`takes`](js-named-calls.rofl.md#takes)(R, X).

<a id="cfg_put"></a>`cfg_put`(K) if [`has`](js-text.rofl.md#has)(something, K, V) and [`cfg_src`](#cfg_src)(V).

<a id="busy"></a>`busy`(N) if all of:
  - [`mem`](js-named-calls.rofl.md#mem)(N, something, K);
  - [`cfg_put`](#cfg_put)(K);
  - unless [`is_called`](#is_called)(N).

<a id="is_called"></a>`is_called`(N) if [`callee`](js-named-calls.rofl.md#callee)(something, N).

In the taint:

`cfg_field`(N, S) if all of:
  - [`cfg_at`](js-taint.rofl.md#cfg_at)(V, S);
  - [`has`](js-text.rofl.md#has)(O, K, V);
  - [`holds`](js-named-calls.rofl.md#holds)(O, at(K, to(N)));
  - unless [`is_called`](#is_called)(N).

> A is the field Key of `this` in the method M, read there or kept in a name

In the walk:

<a id="own_field"></a>`own_field`(Y, M, K) either:

1. if [`this_read`](js-dataflow.rofl.md#this_read)(Y, M, K);
2. if [`takes`](js-named-calls.rofl.md#takes)(Y, X) and [`own_field`](#own_field)(X, M, K).

