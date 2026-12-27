---
world: js-walk-keys
books: code, value, walk
default: walk
---

# js-walk-keys

> js-walk-keys.rofl — A MEMBER UNDER A NAME THAT IS PUT TOGETHER (a part of the walk, js-walk.rofl).
> `this['compile' + node.kind](node)` runs a member of `this` whose name begins with what is written; `` o[`on${ev}`]() ``,
> `this[kind + 'Task']()`, `const f = this['on' + ev]; f.call(this)` the same.
>   glues[walk](KN, C)       the key KN is the text C puts together      shape[walk](C, S, E)  C begins with S and ends with E
>   could_be[walk](C, K)     K, a name some member has, is of that shape

Reads:

- from js-callgraph, in the code: [shape](js-callgraph.rofl.md#shape)
- from js-concat, in the code: [plus_site](js-concat.rofl.md#plus_site)
- from js-concat, in the flow: [piece](js-concat.rofl.md#piece)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [fixed_read](js-dataflow.rofl.md#fixed_read), [interpolated](js-dataflow.rofl.md#interpolated)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx: [known](js-jsx.rofl.md#known)
- from js-named-calls: [key_open](js-named-calls.rofl.md#key_open)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives)
- from outside these files, in the value:
  - <a id="literal"></a>`literal`
  - <a id="template_part"></a>`template_part`

<a id="glues"></a>`glues`(KN, N) either:

1. if all of:
   - some node [has the computed key](js-dataflow.rofl.md#computed_key) KN;
   - [`text_made`](#text_made)(KN);
   - N is KN;
2. if all of:
   - some node [has the computed key](js-dataflow.rofl.md#computed_key) KN;
   - [`fixed_read`](js-dataflow.rofl.md#fixed_read)(KN, N);
   - [`text_made`](#text_made)(N).

<a id="text_made"></a>`text_made`(C) either:

1. if [`joins`](#joins)(C, something, something);
2. if C [is interpolated](js-dataflow.rofl.md#interpolated).

`key_came`(N, K) if all of:
  - [`key_open`](js-named-calls.rofl.md#key_open)(N, KN);
  - [`glues`](#glues)(KN, C);
  - [`could_be`](#could_be)(C, K).

`joins` of C, L and R is read through its rules and never stored.

<a id="joins"></a>`joins`(C, L, R) if [`plus_site`](js-concat.rofl.md#plus_site)(C, L, R).

> ITS PIECES, counted from the end, `bit(C, 0, X)` the last; a piece may be known too, `not ? 'Not' : ''`

<a id="bit"></a>`bit`(C, 0, R) if [`glues`](#glues)(something, C) and [`joins`](#joins)(C, something, R).

<a id="left_of"></a>`left_of`(C, 0, L) if [`glues`](#glues)(something, C) and [`joins`](#joins)(C, L, something).

`bit`(C, J, R) if [`left_of`](#left_of)(C, I, X), [`joins`](#joins)(X, something, R), and J is I + 1.

`left_of`(C, J, L) if [`left_of`](#left_of)(C, I, X), [`joins`](#joins)(X, L, something), and J is I + 1.

`bit`(C, J, X) either:

1. if [`left_of`](#left_of)(C, I, X) and J is I + 1, unless [`joins`](#joins)(X, something, something);
2. if all of:
   - [`glues`](#glues)(something, C);
   - C [is interpolated](js-dataflow.rofl.md#interpolated);
   - [`last_part`](#last_part)(C, M);
   - [`template_part`](#template_part)(C, I, X);
   - J is M - I.

<a id="last_part"></a>`last_part`(C, M) if C [is interpolated](js-dataflow.rofl.md#interpolated) and M is the greatest I such that ([`template_part`](#template_part)(C, I, something)).

<a id="bits"></a>`bits`(C, M) if [`bit`](#bit)(C, 0, something) and M is the greatest I such that ([`bit`](#bit)(C, I, something)).

> the piece itself, a constant of that value, an arm of a choice

`piece`(X, N), in the walk either:

1. if [`bit`](#bit)(something, something, X) and N is X;
2. if [`piece`](js-concat.rofl.md#piece)(X, Z) in the walk and [`bit_from`](#bit_from)(Z, N).

<a id="bit_from"></a>`bit_from`(Z, Y) either:

1. if [`piece`](js-concat.rofl.md#piece)(something, Z) in the walk and [`fixed_read`](js-dataflow.rofl.md#fixed_read)(Z, Y);
2. if [`piece`](js-concat.rofl.md#piece)(something, Z) in the walk and [`gives`](js-walk-effects.rofl.md#gives)(Z, Y) in the value;
3. if [`piece`](js-concat.rofl.md#piece)(something, Z) in the walk and [`passes`](js-fields.rofl.md#passes)(Z, Y) in the value.

<a id="bit_open"></a>`bit_open`(X) if all of:
  - [`piece`](js-concat.rofl.md#piece)(X, Y) in the walk;
  - unless [`bit_from`](#bit_from)(Y, something);
  - unless [`a_word`](#a_word)(Y, something).

<a id="a_word"></a>`a_word`(Y, T) if all of:
  - [`piece`](js-concat.rofl.md#piece)(something, Y) in the walk;
  - [`literal`](#literal)(Y, T);
  - `string` is type_of(T).

<a id="piece_text"></a>`piece_text`(X, T) if all of:
  - [`piece`](js-concat.rofl.md#piece)(X, Y) in the walk;
  - [`a_word`](#a_word)(Y, T);
  - unless [`bit_open`](#bit_open)(X).

<a id="bit_text"></a>`bit_text`(C, I, T) if [`bit`](#bit)(C, I, X) and [`piece_text`](#piece_text)(X, T).

<a id="silent"></a>`silent`(C, I) if [`bit`](#bit)(C, I, something), unless [`bit_text`](#bit_text)(C, I, something).

> what is known from the end back, and from the start on, up to the first piece that is not: three pieces at most

<a id="end1"></a>`end1`(C, T) if [`bit_text`](#bit_text)(C, 0, T).

<a id="end2"></a>`end2`(C, T) if [`end1`](#end1)(C, B), [`bit_text`](#bit_text)(C, 1, X), and T is concat(X, B).

<a id="end3"></a>`end3`(C, T) if [`end2`](#end2)(C, B), [`bit_text`](#bit_text)(C, 2, X), and T is concat(X, B).

<a id="start1"></a>`start1`(C, T) if [`bits`](#bits)(C, M) and [`bit_text`](#bit_text)(C, M, T).

<a id="start2"></a>`start2`(C, T) if all of:
  - [`start1`](#start1)(C, X);
  - [`bits`](#bits)(C, M);
  - I is M - 1;
  - [`bit_text`](#bit_text)(C, I, B);
  - T is concat(X, B).

<a id="start3"></a>`start3`(C, T) if all of:
  - [`start2`](#start2)(C, X);
  - [`bits`](#bits)(C, M);
  - I is M - 2;
  - [`bit_text`](#bit_text)(C, I, B);
  - T is concat(X, B).

<a id="end_of"></a>`end_of`(C, N) either:

1. if [`silent`](#silent)(C, 0) and N is "";
2. if [`end1`](#end1)(C, N), unless [`end2`](#end2)(C, something);
3. if [`end2`](#end2)(C, N), unless [`end3`](#end3)(C, something);
4. if [`end3`](#end3)(C, N).

<a id="start_of"></a>`start_of`(C, N) either:

1. if [`bits`](#bits)(C, M), [`silent`](#silent)(C, M), and N is "";
2. if [`start1`](#start1)(C, N), unless [`start2`](#start2)(C, something);
3. if [`start2`](#start2)(C, N), unless [`start3`](#start3)(C, something);
4. if [`start3`](#start3)(C, N).

`shape`(C, S, E), in the walk if [`start_of`](#start_of)(C, S) and [`end_of`](#end_of)(C, E), unless [`all_said`](#all_said)(C).

<a id="all_said"></a>`all_said`(C) if [`bit`](#bit)(C, 0, something), unless [`silent`](#silent)(C, something).

> every piece known: the names are known whole

<a id="could_be"></a>`could_be`(C, T) either:

1. if [`bits`](#bits)(C, 1) and [`end2`](#end2)(C, T);
2. if [`bits`](#bits)(C, 2) and [`end3`](#end3)(C, T).

> a member's name by its first letter, or by its last where only the end is known

<a id="first_of"></a>`first_of`(S, X) if all of:
  - [`shape`](js-callgraph.rofl.md#shape)(something, S, something) in the walk;
  - S differs from "";
  - X is the character 0 of S.

<a id="last_of"></a>`last_of`(E, X) if all of:
  - [`shape`](js-callgraph.rofl.md#shape)(something, "", E) in the walk;
  - E differs from "";
  - N is the length of E;
  - I is N - 1;
  - X is the character I of E.

<a id="opens_with"></a>`opens_with`(X, K) if all of:
  - a key K [is asked for](js-jsx.rofl.md#known);
  - `string` is type_of(K);
  - K differs from "";
  - X is the character 0 of K;
  - [`first_of`](#first_of)(something, X).

<a id="shuts_with"></a>`shuts_with`(X, K) if all of:
  - a key K [is asked for](js-jsx.rofl.md#known);
  - `string` is type_of(K);
  - K differs from "";
  - N is the length of K;
  - I is N - 1;
  - X is the character I of K;
  - [`last_of`](#last_of)(something, X).

`could_be`(C, K) either:

1. if all of:
   - [`shape`](js-callgraph.rofl.md#shape)(C, S, E) in the walk;
   - [`first_of`](#first_of)(S, X);
   - [`opens_with`](#opens_with)(X, K);
   - N is the length of K;
   - L is the length of S;
   - M is the length of E;
   - N >= L + M;
   - S is the substring of K from 0 of length L;
   - I is N - M;
   - E is the substring of K from I of length M;
2. if all of:
   - [`shape`](js-callgraph.rofl.md#shape)(C, "", E) in the walk;
   - [`last_of`](#last_of)(E, X);
   - [`shuts_with`](#shuts_with)(X, K);
   - N is the length of K;
   - M is the length of E;
   - N >= M;
   - I is N - M;
   - E is the substring of K from I of length M.

