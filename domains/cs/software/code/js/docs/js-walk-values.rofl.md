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
- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-concat, in the flow: [concat_wanted](js-concat.rofl.md#concat_wanted), [parts](js-concat.rofl.md#parts)
- from js-dataflow, in the code: [this_read](js-dataflow.rofl.md#this_read)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-libraries: [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [at_obj](js-named-calls.rofl.md#at_obj), [by_table](js-named-calls.rofl.md#by_table), [getter](js-named-calls.rofl.md#getter), [holds](js-named-calls.rofl.md#holds), [jobs](js-named-calls.rofl.md#jobs), [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param), [result](js-named-calls.rofl.md#result), [value_end](js-named-calls.rofl.md#value_end), [value_of](js-named-calls.rofl.md#value_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [one_name](js-prototypes.rofl.md#one_name)
- from js-structure, in the code: [prop_name](js-structure.rofl.md#prop_name)
- from js-taint, in the taint: [cfg_has](js-taint.rofl.md#cfg_has), [config_got](js-taint.rofl.md#config_got)
- from js-text: [base_asked](js-text.rofl.md#base_asked), [e_root](js-text.rofl.md#e_root), [keyed](js-text.rofl.md#keyed), [used_as](js-text.rofl.md#used_as)
- from js-types, in the typed: [place](js-types.rofl.md#place)
- from js-walk: [no_object](js-walk.rofl.md#no_object), [prim_at](js-walk.rofl.md#prim_at), [prim_place](js-walk.rofl.md#prim_place)
- from js-walk-closures: [loose](js-walk-closures.rofl.md#loose)
- from js-walk-language: [goes_from](js-walk-language.rofl.md#goes_from), [not_there](js-walk-language.rofl.md#not_there), [of](js-walk-language.rofl.md#of), [said](js-walk-language.rofl.md#said), [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-objects: [may_hold](js-walk-objects.rofl.md#may_hold), [need_any](js-walk-objects.rofl.md#need_any)
- from js-walk-questions: [j_at](js-walk-questions.rofl.md#j_at), [j_full](js-walk-questions.rofl.md#j_full), [j_tok](js-walk-questions.rofl.md#j_tok), [leads](js-walk-questions.rofl.md#leads), [rd_un](js-walk-questions.rofl.md#rd_un), [step_k](js-walk-questions.rofl.md#step_k)
- from js-walk-sources: [gives_text](js-walk-sources.rofl.md#gives_text), [inner](js-walk-sources.rofl.md#inner), [out](js-walk-sources.rofl.md#out), [text_param](js-walk-sources.rofl.md#text_param)
- from outside these files, in the flow:
  - <a id="handed_key"></a>`handed_key`
  - <a id="handed_on"></a>`handed_on`
  - <a id="key_asked"></a>`key_asked`
  - <a id="this_asked"></a>`this_asked`
- from outside these files, in the value:
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="rest_elems"></a>`rest_elems`
  - <a id="rest_props"></a>`rest_props`

A node X is asked a job N either:

1. if [`value_asked`](js-api-effects.rofl.md#value_asked)(X) and N is what(X);
2. if [`key_asked`](#key_asked)(X, K) and N is at(K, kw(k(R, K))).

A key K is asked for if [`key_asked`](#key_asked)(something, K).

A node is asked a job J if all of:
  - [`this_asked`](#this_asked)(W, M, Q);
  - an invocation W [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of it some key;
  - me(M, W, Q) [hands on](js-named-calls.rofl.md#jobs) J.

<a id="me"></a>`me`(M, W, Q) if [`this_asked`](#this_asked)(W, M, Q).

`me`(M2, W, Q) if [`me`](#me)(M, W, Q) and [`handed_on`](#handed_on)(M, Q, something, M2).

A job N hands on a job E either:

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

A key K is asked for either:

1. if [`handed_key`](#handed_key)(something, something, K);
2. if [`handed_on`](#handed_on)(something, something, K, something).

`free`(N) either:

1. if [`me`](#me)(M, W, Q), [`handed_key`](#handed_key)(M, Q, K), and N is at(K, kw(m(W, Q)));
2. if [`me`](#me)(M, W, Q), [`handed_on`](#handed_on)(M, Q, K, M2), and N is at(K, me(M2, W, Q)).

<a id="kw"></a>`kw`(N) either:

1. if [`key_asked`](#key_asked)(R, K) and N is k(R, K);
2. if [`me`](#me)(M, W, Q), [`handed_key`](#handed_key)(M, Q, something), and N is m(W, Q).

Kw(X) hands on what(X) if [`kw`](#kw)(X).

`plain_t`(kw(X)) if [`kw`](#kw)(X).

`value_of`(Y, VK, X) if all of:
  - a node E [is asked](js-bundles.rofl.md#does) what(Y);
  - E [may be](js-api-effects.rofl.md#may_be) as VK X;
  - [`value_kind`](#value_kind)(VK).

<a id="value_kind"></a>`value_kind` includes `lit`, `node`.

In the flow:

A node

- <a id="lit_at"></a>is found to be V if [`value_of`](js-named-calls.rofl.md#value_of)(it, `lit`, V) and [`value_asked`](js-api-effects.rofl.md#value_asked)(it).
- <a id="node_at"></a>is found to point to a node N if all of:
  - [`value_of`](js-named-calls.rofl.md#value_of)(it, `node`, N);
  - [`value_asked`](js-api-effects.rofl.md#value_asked)(it);
  - unless [`getter`](js-named-calls.rofl.md#getter)(N, N) in the value.

<a id="key_at_of"></a>`key_at_of`(R, K, VK, X) if [`value_of`](js-named-calls.rofl.md#value_of)(k(R, K), VK, X).

<a id="this_holds"></a>`this_holds`(W, Q, VK, X) if [`value_of`](js-named-calls.rofl.md#value_of)(m(W, Q), VK, X).

> a value ends where the text gives it: a literal, a string built there, what an outside call made

In the walk:

`value_end`(E) either:

1. if a node E [may be](js-api-effects.rofl.md#may_be) as `lit` some value;
2. if a node E [may be](js-api-effects.rofl.md#may_be) as `node` E.

`free`(N) either:

1. if some node [is asked](js-bundles.rofl.md#does) what(A) and N is what(A);
2. if [`kw`](#kw)(X) and N is what(X).

<a id="j_what"></a>`j_what`(T, X) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) what(X).

<a id="lit_tok"></a>`lit_tok`(T) if [`j_what`](#j_what)(T, something).

`lit_tok`(rd(T, K)) if rd(T, K) [waits on a key](js-libraries.rofl.md#rd_t) and [`lit_k`](#lit_k)(T, K).

<a id="lit_k"></a>`lit_k`(T, K) either:

1. if a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X, and X [hands on](js-named-calls.rofl.md#jobs) what(something);
2. if all of:
   - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X;
   - X [hands on](js-named-calls.rofl.md#jobs) a job U;
   - [`lit_tok`](#lit_tok)(U);
3. if a job T [holds the job](js-walk-questions.rofl.md#j_full) U and [`lit_k`](#lit_k)(U, K).

<a id="lit_end"></a>`lit_end`(E, R) if all of:
  - a node E [is asked](js-bundles.rofl.md#does) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t);
  - [`lit_tok`](#lit_tok)(R);
  - [`goes_from`](js-walk-language.rofl.md#goes_from)(E).

`read_open`(R) if [`lit_end`](#lit_end)(something, R).

A node E is asked a job N either:

1. if all of:
   - [`lit_end`](#lit_end)(E, R);
   - [`rd_un`](js-walk-questions.rofl.md#rd_un)(R, what(A));
   - N is what(A);
2. if all of:
   - [`lit_end`](#lit_end)(E, R);
   - [`rd_un`](js-walk-questions.rofl.md#rd_un)(R, N);
   - [`lit_tok`](#lit_tok)(N).

`lit_tok`(T) if [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U) and [`lit_tok`](#lit_tok)(U).

`value_end`(E) if a node E [is no object](js-walk.rofl.md#no_object).

> the value goes along the searches, once for all the places that write it: `said[walk](T, lit | node, V)`
> what a function gives back is asked which literal it is, and only that: `get() { return this._value }`, where `_value` was once
> given `undefined`, would hand all that is asked of any `get()` to the field of every object

<a id="asked_lit"></a>`asked_lit`(E, T) either:

1. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) a job T;
   - [`lit_tok`](#lit_tok)(T);
   - [`value_end`](js-named-calls.rofl.md#value_end)(E);
2. if all of:
   - F [hands out](js-walk-sources.rofl.md#out) a job T;
   - [`lit_tok`](#lit_tok)(T);
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`value_end`](js-named-calls.rofl.md#value_end)(E).

`said`(T, VK, X) either:

1. if all of:
   - [`asked_lit`](#asked_lit)(E, T);
   - a node E [may be](js-api-effects.rofl.md#may_be) as VK X;
   - [`value_kind`](#value_kind)(VK);
2. if all of:
   - [`asked_lit`](#asked_lit)(E, T);
   - [`one_name`](js-prototypes.rofl.md#one_name)(E, X);
   - VK is `lit`.

`value_of`(Y, VK, X) if [`said`](js-walk-language.rofl.md#said)(T, VK, X) and [`asks_what`](#asks_what)(T, Y).

`read_open`(R) if [`said`](js-walk-language.rofl.md#said)(R, something, something) and a job R [waits on a key](js-libraries.rofl.md#rd_t).

> where the question goes on from the place itself, the place is kept: a name that is no object, `x.toLowerCase()`

`goes_from`(E) either:

1. if a node E [is no object](js-walk.rofl.md#no_object);
2. if [`by_table`](js-named-calls.rofl.md#by_table)(E) and [`value_end`](js-named-calls.rofl.md#value_end)(E).

<a id="open_lit"></a>`open_lit`(E, T) if all of:
  - [`asked_lit`](#asked_lit)(E, T);
  - a job T [is a door](js-walk-lists.rofl.md#tok_b);
  - [`goes_from`](js-walk-language.rofl.md#goes_from)(E);
  - unless [`own_text`](#own_text)(E, T).

> (`return p`: each call is told its own argument, gives_text)

<a id="own_text"></a>`own_text`(E, rt(F)) if [`param`](js-named-calls.rofl.md#param)(E, F, something) and a node E [is no object](js-walk.rofl.md#no_object).

A node is asked what(X) if [`open_lit`](#open_lit)(it, T) and [`asks_what`](#asks_what)(T, X).

> who asks behind a job, however deep, is looked for only where a value came to it or no object lies (`wants_what`)

<a id="asks_what"></a>`asks_what`(T, X) either:

1. if [`wants_what`](#wants_what)(T) and a job T [hands on](js-named-calls.rofl.md#jobs) what(A);
2. if all of:
   - [`wants_what`](#wants_what)(T);
   - [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U);
   - [`asks_what`](#asks_what)(U, X);
3. if [`wants_what`](#wants_what)(T) and [`rd_un`](js-walk-questions.rofl.md#rd_un)(T, what(A));
4. if all of:
   - [`wants_what`](#wants_what)(T);
   - [`rd_un`](js-walk-questions.rofl.md#rd_un)(T, U);
   - [`lit_tok`](#lit_tok)(U);
   - [`asks_what`](#asks_what)(U, X).

<a id="wants_what"></a>`wants_what`(U) either:

1. if all of:
   - [`wants_what`](#wants_what)(T);
   - [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U);
   - [`lit_tok`](#lit_tok)(U);
2. if all of:
   - [`wants_what`](#wants_what)(R);
   - [`rd_un`](js-walk-questions.rofl.md#rd_un)(R, U);
   - [`lit_tok`](#lit_tok)(U);
3. if [`said`](js-walk-language.rofl.md#said)(U, something, something);
4. if [`open_lit`](#open_lit)(something, U);
5. if [`not_there`](js-walk-language.rofl.md#not_there)(U);
6. if all of:
   - [`gives_text`](js-walk-sources.rofl.md#gives_text)(F, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - a node C [is asked](js-bundles.rofl.md#does) U;
7. if all of:
   - a node F [is a plain value](js-walk.rofl.md#prim_at);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [is asked of its result](js-named-calls.rofl.md#result) U;
8. if all of:
   - a node F [is a plain value](js-walk.rofl.md#prim_at);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and U;
9. if a node F [is a plain value](js-walk.rofl.md#prim_at) and F [is asked with no call at hand](js-walk-closures.rofl.md#loose) U;
10. if [`prim_place`](js-walk.rofl.md#prim_place)(P) and [`keyed`](js-text.rofl.md#keyed)(P, U);
11. if all of:
   - [`prim_place`](js-walk.rofl.md#prim_place)(key(X, K));
   - [`place`](js-types.rofl.md#place)(X, K) in the walk;
   - [`need`](js-named-calls.rofl.md#need)(O, K, U);
   - [`may_hold`](js-walk-objects.rofl.md#may_hold)(O, X);
12. if [`prim_place`](js-walk.rofl.md#prim_place)(fk(CD, K)) and [`need_any`](js-walk-objects.rofl.md#need_any)(CD, K, U);
13. if [`text_param`](js-walk-sources.rofl.md#text_param)(P, something, something), and some object [is asked of the object](js-walk-language.rofl.md#of) P and U.

> the class a class stands on, where the text does not say

In the flow:

`value_asked`(S) if [`base_asked`](js-text.rofl.md#base_asked)(something, S).

In the walk:

`stands_on`(CD, B) if all of:
  - [`base_asked`](js-text.rofl.md#base_asked)(CD, S);
  - a node S [is found to point to](#node_at) a node B;
  - B [stands as a class](js-prototypes.rofl.md#cls).

> a string built from parts, where its text is asked (js-concat.rofl): each part is asked

In the flow:

`value_asked`(P) if [`concat_wanted`](js-concat.rofl.md#concat_wanted)(C) and [`parts`](js-concat.rofl.md#parts)(C, something, P).

> a setting (js-taint.rofl): its name is read where it is written, never through a parameter, or every caller of a shared
> getter would read every name. The field it was put in may be read far from there: a read of a key some object holds a
> setting under is asked which object it is on

In the walk:

<a id="cfg_src"></a>`cfg_src`(R) either:

1. if [`config_got`](js-taint.rofl.md#config_got)(R, something);
2. if R [reads the key](js-bundles.rofl.md#mem) of a node O some key and [`e_root`](js-text.rofl.md#e_root)(O, "process.env");
3. if [`cfg_src`](#cfg_src)(X) and R [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="cfg_put"></a>`cfg_put`(K) if [`has`](js-jsx.rofl.md#has)(something, K, V) and [`cfg_src`](#cfg_src)(V).

A node is asked something if all of:
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`cfg_put`](#cfg_put)(K);
  - unless [`is_called`](#is_called)(it).

<a id="is_called"></a>`is_called`(N) if some invocation [calls what is at](js-jsx.rofl.md#callee) a node N.

<a id="cfg_kept"></a>`cfg_kept`(O, K) if [`cfg_src`](#cfg_src)(V) and [`has`](js-jsx.rofl.md#has)(O, K, V).

`read_open`(R) if [`cfg_kept`](#cfg_kept)(O, K) and [`holds`](js-named-calls.rofl.md#holds)(O, at(K, R)).

In the taint:

`cfg_field`(N, S) if all of:
  - [`cfg_asked`](#cfg_asked)(rd(T, K), S);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and to(N);
  - unless [`is_called`](#is_called)(N).

<a id="cfg_asked"></a>`cfg_asked`(R, S) either:

1. if all of:
   - [`cfg_has`](js-taint.rofl.md#cfg_has)(V, S);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`holds`](js-named-calls.rofl.md#holds)(O, at(K, R));
   - a job R [waits on a key](js-libraries.rofl.md#rd_t);
2. if all of:
   - [`cfg_asked`](#cfg_asked)(rd(T, K), S);
   - [`step_k`](js-walk-questions.rofl.md#step_k)(T, K, U);
   - R is rd(U, K).

`cfg_field`(N, S) if all of:
  - [`cfg_has`](js-taint.rofl.md#cfg_has)(V, S);
  - [`has`](js-jsx.rofl.md#has)(O, K, V);
  - [`holds`](js-named-calls.rofl.md#holds)(O, at(K, to(N)));
  - unless [`is_called`](#is_called)(N).

> A is the field Key of `this` in the method M, read there or kept in a name

In the walk:

<a id="own_field"></a>`own_field`(Y, M, K) either:

1. if [`this_read`](js-dataflow.rofl.md#this_read)(Y, M, K);
2. if Y [is the value of](js-bundles.rofl.md#takes) a node X and [`own_field`](#own_field)(X, M, K).

> a name of a list pattern only handed on, `([head]) => use(head)`, is no place of the list to the walk (mem of js-text.rofl);
> which value it is may be asked all the same, and is asked of the list

A node is asked at(nth(I), what(A)) if all of:
  - [`pattern_elem`](#pattern_elem)(it, I, T);
  - a node T [is asked](js-bundles.rofl.md#does) what(A);
  - unless [`used_as`](js-text.rofl.md#used_as)(T).

> WHAT A PATTERN LEAVES: `({ size, ...rest }) => inner(rest)`. The rest is asked for a key: that is the thing taken apart asked
> for it, unless the pattern has named the key itself; `[first, ...others]` has at the place N what the list has N places on

<a id="left_over"></a>`left_over`(R, P) if [`rest_props`](#rest_props)(P, R).

`born`(R) if [`left_over`](#left_over)(R, something).

A node P is asked a job N either:

1. if all of:
   - [`left_over`](#left_over)(R, P);
   - a node R [is asked](js-bundles.rofl.md#does) at(K, J);
   - N is at(K, J);
   - unless [`named_in`](#named_in)(P, K);
2. if all of:
   - [`left_over`](#left_over)(R, P);
   - a node R [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [leads to the key](js-walk-questions.rofl.md#leads) K;
   - N is at(K, rd(T, K));
   - unless [`named_in`](#named_in)(P, K).

<a id="named_in"></a>`named_in`(P, K) if [`left_over`](#left_over)(something, P) and some node [names the key](js-structure.rofl.md#prop_name) of a node P a key K.

<a id="left_from"></a>`left_from`(R, P, I) if [`rest_elems`](#rest_elems)(P, I, R).

A node P is asked a job E either:

1. if all of:
   - [`left_from`](#left_from)(R, P, something);
   - a node R [is asked](js-bundles.rofl.md#does) at(`each`, J);
   - E is at(`each`, J);
2. if all of:
   - [`left_from`](#left_from)(R, P, I);
   - a node R [is asked](js-bundles.rofl.md#does) at(nth(N), J);
   - M is N + I;
   - E is at(nth(M), J).

