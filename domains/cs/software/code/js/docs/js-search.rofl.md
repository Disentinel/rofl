---
world: js-search
books: code, fixpointplan, flow, main, search, tree, type, value
default: search
---

# js-search

> js-search.rofl — A FUNCTION FOUND BY WHAT ITS BODY DOES. Words, not embeddings: each function has a bag of the
> words the model already holds of it, and a question's words are matched against every bag, each word weighed by
> how few functions hold it.
> 
>   seek[search](Q)                    a question, a fact the asker writes: `seek[search]("hash string").`
>   does[search](Q, Rank, F)           F is among the ten functions whose bags best match Q's words, Rank 1 the best;
>                                      F is said at File:Line with its text (whole up to 30 lines, else its signature)
>   word_in[search](Q, Word, F, From)  which of Q's words F holds, and as what: name, local, use, type, text, op
> 
> A function's bag: its name, the names it binds (its parameters and locals), the names it reads and the members it
> reaches (`charCodeAt`, `digest`), the types it writes, its strings, and its operators (`<<`, `>>>`, `%`). A name is
> cut into words at a change to upper case, at `_`, `-` and any other sign: `hashFontFamily` is hash, font, family;
> `CSS_FONT` is css, font; `toBase64` is to, base64. A question is cut the same way, so `hashString` asks hash and
> string. Words are equal regardless of case, and a word of 3 letters or more also meets itself with an ending (s, es,
> ed, d, r, er, ers, ing, ion): `hashed` meets `hash`, `encode` meets `encoder`. What a function's nested functions
> hold is theirs, not its own. Comments are not in the bag: the scanner keeps none.
> 
> The weight of a word is about log2 of how many functions there are over how many hold it, times 3 where it is in
> the function's name and 2 where it is a name the function binds. Of two functions that score alike the shorter
> ranks first. A tie at the tenth place wider than the answer can hold (a word held by hundreds of functions alike)
> is left out: ask with more words.

Reads:

- from js-answers, in the code: [defined](js-answers.rofl.md#defined), [nn_name](js-answers.rofl.md#nn_name)
- from js-bundles, in the walk: [does](js-bundles.rofl.md#does)
- from js-callgraph, in the code: [fn_name](js-callgraph.rofl.md#fn_name), [fn_node](js-callgraph.rofl.md#fn_node), [type_decl](js-callgraph.rofl.md#type_decl)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files:
  - <a id="seek"></a>`seek`
- from outside these files, in the tree:
  - <a id="span"></a>`span`
- from outside these files, in the value:
  - <a id="binary"></a>`binary`
  - <a id="literal"></a>`literal`
  - <a id="member"></a>`member`
  - <a id="ref"></a>`ref`
  - <a id="unary"></a>`unary`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

`imports` lists:

| book | book |
|---|---|
| `search` | `value` |
| `search` | `type` |
| `search` | `code` |
| `search` | `flow` |
| `search` | `tree` |
| `search` | `main` |
| `main` | `search` |

> THE TEXTS OF A FUNCTION, each with where it comes from

<a id="sr_text"></a>`sr_text`(F, S, E) either:

1. if F [answers to](js-callgraph.rofl.md#fn_name) a name S and E is `name`;
2. if all of:
   - [`binds`](js-walk.rofl.md#binds)(N, S) in the value;
   - F [is nearest to](#nearest_v) a node N;
   - E is `local`;
3. if [`ref`](#ref)(N, S), F [is nearest to](#nearest_v) a node N, and E is `use`;
4. if [`member`](#member)(N, something, S), F [is nearest to](#nearest_v) a node N, and E is `use`;
5. if [`ref`](#ref)(N, S) in the type, F [is nearest to](#nearest_v) a node N, and E is `type`;
6. if all of:
   - [`literal`](#literal)(N, S);
   - `string` is type_of(S);
   - L is the length of S;
   - L > 1;
   - L < 41;
   - F [is nearest to](#nearest_v) a node N;
   - E is `text`.

<a id="sr_op"></a>`sr_op`(F, Op) either:

1. if [`binary`](#binary)(N, Op, something, something) and F [is nearest to](#nearest_v) a node N;
2. if [`unary`](#unary)(N, Op, something) and F [is nearest to](#nearest_v) a node N.

> THE WORDS OF A TEXT: a word starts at a letter or digit after a sign, at an upper case letter after a lower case
> one or a digit, and at the last upper case letter of a run followed by a lower case one (`URLParser`: URL, Parser)
> A text is cut in one step, each place of it by its length, not one place a round: a text longer than 99 signs (a
> type written out whole, a generated name) is no word of a bag, and a question is asked in fewer
> (the texts are cut in the world of the code, once: `asked_over` below)

<a id="sr_src"></a>`sr_src`(S) if all of:
  - [`sr_code`](#sr_code)(`yes`);
  - [`sr_text`](#sr_text)(something, S, something);
  - `string` is type_of(S);
  - L is the length of S;
  - L < 100.

<a id="sr_code"></a>`sr_code`(`yes`) if some node [is a function](js-callgraph.rofl.md#fn_node).

`sr_src`(S) if [`seek`](#seek)(S), L is the length of S, and L < 100.

<a id="sr_ix"></a>`sr_ix`(S, I) if [`sr_src`](#sr_src)(S), L is the length of S, and [`sr_below`](#sr_below)(L, I).

<a id="sr_ch"></a>`sr_ch`(S, I, K) if [`sr_ix`](#sr_ix)(S, I), C is the character I of S, and [`sr_class`](#sr_class)(C, K).

<a id="sr_start"></a>`sr_start`(S, N) either:

1. if [`sr_ch`](#sr_ch)(S, 0, something) and N is 0;
2. if all of:
   - [`sr_ch`](#sr_ch)(S, N, something);
   - N > 0;
   - P is N - 1;
   - unless [`sr_ch`](#sr_ch)(S, P, something);
3. if [`sr_ch`](#sr_ch)(S, N, `upper`), P is N - 1, and [`sr_ch`](#sr_ch)(S, P, `lower` or `digit`);
4. if all of:
   - [`sr_ch`](#sr_ch)(S, N, `upper`);
   - P is N - 1;
   - [`sr_ch`](#sr_ch)(S, P, `upper`);
   - J is N + 1;
   - [`sr_ch`](#sr_ch)(S, J, `lower`).

> where a word stops: the next start, a sign, the end

<a id="sr_cut"></a>`sr_cut`(S, I) either:

1. if [`sr_start`](#sr_start)(S, I) and I > 0;
2. if [`sr_ix`](#sr_ix)(S, I), unless [`sr_ch`](#sr_ch)(S, I, something);
3. if [`sr_src`](#sr_src)(S) and I is the length of S.

<a id="sr_word"></a>`sr_word`(S, I, N) if all of:
  - [`sr_start`](#sr_start)(S, I);
  - E is the least J such that ([`sr_cut`](#sr_cut)(S, J) and J > I);
  - N is E - I.

> a word by its length and first letter in lower case, which is how a question's word finds its like

<a id="sr_key"></a>`sr_key`(S, I, N, C) if all of:
  - [`sr_word`](#sr_word)(S, I, N);
  - N > 1;
  - X is the character I of S;
  - [`sr_lower`](#sr_lower)(X, C).

> A QUESTION'S WORDS, and the words of the texts they are equal to (regardless of case), or equal to with an ending

<a id="sr_q"></a>`sr_q`(Q, I, N) if [`seek`](#seek)(Q), [`sr_word`](#sr_word)(Q, I, N), and N > 1.

<a id="sr_pair"></a>`sr_pair`(Q, I, S, J, M) if all of:
  - [`sr_q`](#sr_q)(Q, I, N);
  - X is the character I of Q;
  - [`sr_lower`](#sr_lower)(X, C);
  - [`sr_key`](#sr_key)(S, J, M, C);
  - S differs from Q;
  - [`sr_close`](#sr_close)(N, M).

<a id="sr_short"></a>`sr_short`(N, M, E) either:

1. if [`sr_close`](#sr_close)(N, M), N <= M, and E is N;
2. if [`sr_close`](#sr_close)(N, M), M < N, and E is M.

<a id="sr_differ"></a>`sr_differ`(Q, I, S, J) if all of:
  - [`sr_pair`](#sr_pair)(Q, I, S, J, M);
  - [`sr_q`](#sr_q)(Q, I, N);
  - [`sr_short`](#sr_short)(N, M, K);
  - [`sr_upto`](#sr_upto)(K, P);
  - Z is I + P;
  - B is J + P;
  - X is the character Z of Q;
  - Y is the character B of S;
  - [`sr_lower`](#sr_lower)(X, CX);
  - [`sr_lower`](#sr_lower)(Y, CY);
  - CX differs from CY.

<a id="sr_ends_well"></a>`sr_ends_well`(Q, I, S, J) either:

1. if [`sr_pair`](#sr_pair)(Q, I, S, J, M) and [`sr_q`](#sr_q)(Q, I, M);
2. if all of:
   - [`sr_pair`](#sr_pair)(Q, I, S, J, M);
   - [`sr_q`](#sr_q)(Q, I, N);
   - M > N;
   - N > 2;
   - X is J + N;
   - D is M - N;
   - T is the substring of S from X of length D;
   - [`sr_ending`](#sr_ending)(T);
3. if all of:
   - [`sr_pair`](#sr_pair)(Q, I, S, J, M);
   - [`sr_q`](#sr_q)(Q, I, N);
   - N > M;
   - M > 2;
   - X is I + M;
   - D is N - M;
   - T is the substring of Q from X of length D;
   - [`sr_ending`](#sr_ending)(T).

<a id="sr_meets"></a>`sr_meets`(Q, I, S) if [`sr_ends_well`](#sr_ends_well)(Q, I, S, J), unless [`sr_differ`](#sr_differ)(Q, I, S, J).

> an operator is its own word, written as in the code

<a id="sr_meets_op"></a>`sr_meets_op`(Q, I, Op) if [`sr_q_op`](#sr_q_op)(Q, I, Op).

> (numbered past any word, by where it stands and how long it is: `>>` and `>>>` stand at one place)

<a id="sr_q_op"></a>`sr_q_op`(Q, I, Op) if all of:
  - [`seek`](#seek)(Q);
  - [`sr_op_word`](#sr_op_word)(Op);
  - N is the number of segments of Q split by Op;
  - N > 1;
  - B is the prefix of Q before Op;
  - P is the length of B;
  - L is the length of Op;
  - I is 100000 + P * 10 + L.

> WHO HOLDS EACH WORD, and its weight there

<a id="sr_holds"></a>`sr_holds`(Q, I, F, K) either:

1. if [`sr_meets`](#sr_meets)(Q, I, S) and [`sr_text`](#sr_text)(F, S, K);
2. if [`sr_meets_op`](#sr_meets_op)(Q, I, Op), [`sr_op`](#sr_op)(F, Op), and K is `op`.

<a id="sr_df"></a>`sr_df`(Q, I, N) if [`sr_holds`](#sr_holds)(Q, I, something, something) and N is the number of F such that ([`sr_holds`](#sr_holds)(Q, I, F, something)).

<a id="sr_fns"></a>`sr_fns`(N) if N is the number of F such that ([`sr_span`](#sr_span)(F, something, something, something, something)).

<a id="sr_log"></a>`sr_log`(N, B) either:

1. if [`sr_df`](#sr_df)(something, something, N), and B is the number of P such that ([`sr_pow`](#sr_pow)(P) and P <= N);
2. if [`sr_fns`](#sr_fns)(N), and B is the number of P such that ([`sr_pow`](#sr_pow)(P) and P <= N).

<a id="sr_idf"></a>`sr_idf`(Q, I, D) if all of:
  - [`sr_df`](#sr_df)(Q, I, N);
  - [`sr_log`](#sr_log)(N, X);
  - [`sr_fns`](#sr_fns)(T);
  - [`sr_log`](#sr_log)(T, B);
  - D is B - X + 1.

<a id="sr_best"></a>`sr_best`(Q, I, F, W) if [`sr_holds`](#sr_holds)(Q, I, F, something), and W is the greatest X such that ([`sr_holds`](#sr_holds)(Q, I, F, K) and [`sr_from`](#sr_from)(K, X)).

<a id="sr_part"></a>`sr_part`(Q, I, F, P) if [`sr_best`](#sr_best)(Q, I, F, W), [`sr_idf`](#sr_idf)(Q, I, D), and P is W * D.

<a id="sr_score"></a>`sr_score`(Q, F, S) if [`sr_part`](#sr_part)(Q, something, F, something) and S is the sum of P over I such that ([`sr_part`](#sr_part)(Q, I, F, P)).

> of two functions that hold the words alike, the shorter is first: its body is more about them

<a id="sr_lines"></a>`sr_lines`(F, N) if [`sr_span`](#sr_span)(F, something, L, something, E), N is E - L + 1, and N < 1000.

`sr_lines`(F, 999) if [`sr_span`](#sr_span)(F, something, L, something, E), N is E - L + 1, and N >= 1000.

<a id="sr_span"></a>`sr_span`(a [function](js-callgraph.rofl.md#fn_node) F, File, L, B, E) if [`span`](#span)(F, File, L, B, E).

<a id="sr_neg"></a>`sr_neg`(Q, F, V) either:

1. if [`sr_score`](#sr_score)(Q, F, S), [`sr_lines`](#sr_lines)(F, N), and V is N - S * 1000;
2. if all of:
   - [`sr_score`](#sr_score)(Q, F, S);
   - V is 999 - S * 1000;
   - unless [`sr_lines`](#sr_lines)(F, something).

> the ten best, and those tied with the tenth unless the tie is wide (a word held by hundreds of functions alike)

<a id="sr_tie"></a>`sr_tie`(Q, V, N) if [`sr_neg`](#sr_neg)(Q, something, V) and N is the number of F such that ([`sr_neg`](#sr_neg)(Q, F, V)).

<a id="sr_above"></a>`sr_above`(Q, V, B) if [`sr_tie`](#sr_tie)(Q, V, something), and B is the number of F such that ([`sr_neg`](#sr_neg)(Q, F, X) and X < V).

`does`(Q, R, F), in the search if all of:
  - [`sr_neg`](#sr_neg)(Q, F, V);
  - [`sr_above`](#sr_above)(Q, V, B);
  - B < 10;
  - [`sr_tie`](#sr_tie)(Q, V, N);
  - T is B + N;
  - T <= 25;
  - R is B + 1.

<a id="word_in"></a>`word_in`(Q, W, F, K) either:

1. if all of:
   - [`does`](js-bundles.rofl.md#does)(Q, something, F) in the search;
   - [`sr_holds`](#sr_holds)(Q, I, F, K);
   - [`sr_q`](#sr_q)(Q, I, N);
   - W is the substring of Q from I of length N;
2. if all of:
   - [`does`](js-bundles.rofl.md#does)(Q, something, F) in the search;
   - [`sr_holds`](#sr_holds)(Q, I, F, `op`);
   - [`sr_q_op`](#sr_q_op)(Q, I, W);
   - K is `op`.

> A NAME MISSPELT: `near_name[code]("handelRequest", Name, D)` is the name of a function, class, interface or type that
> shares most pairs of letters with Q's, by Dice (2 * shared / both), case aside; all that tie. No bar to pass: the
> best is the answer, and nothing where Q is itself a name. `rofl ask` says Q itself as the fact `near[search](Q)`.
> (a name that is a symbol, `[Symbol.iterator]`, is no text to cut)

In the code:

`nn_name`(N) either:

1. if some function [answers to](js-callgraph.rofl.md#fn_name) a name N and `string` is type_of(N);
2. if some node [declares the type](js-callgraph.rofl.md#type_decl) N in some file and `string` is type_of(N).

> (nothing is cut while no name is asked: a world evaluated whole pays nothing for this)

In the search:

<a id="nn_src"></a>`nn_src`(S) either:

1. if all of:
   - [`nn_asked`](#nn_asked)(something);
   - [`nn_name`](js-answers.rofl.md#nn_name)(S);
   - L is the length of S;
   - L < 100;
2. if [`nn_asked`](#nn_asked)(S).

<a id="nn_asked"></a>`nn_asked`(Q) if [`near`](#near)(Q), L is the length of Q, and L < 100.

<a id="nn_ch"></a>`nn_ch`(S, I, C) either:

1. if all of:
   - [`nn_src`](#nn_src)(S);
   - L is the length of S;
   - [`sr_below`](#sr_below)(L, I);
   - X is the character I of S;
   - [`sr_lower`](#sr_lower)(X, C);
2. if all of:
   - [`nn_src`](#nn_src)(S);
   - L is the length of S;
   - [`sr_below`](#sr_below)(L, I);
   - C is the character I of S;
   - unless [`sr_lower`](#sr_lower)(C, something);
3. if [`nn_src`](#nn_src)(S), I is -1, and C is "^";
4. if [`nn_src`](#nn_src)(S), I is the length of S, and C is "$".

<a id="nn_gram"></a>`nn_gram`(S, G) if [`nn_ch`](#nn_ch)(S, I, X), J is I + 1, [`nn_ch`](#nn_ch)(S, J, B), and G is concat(X, B).

<a id="nn_size"></a>`nn_size`(S, N) if [`nn_gram`](#nn_gram)(S, something) and N is the number of G such that ([`nn_gram`](#nn_gram)(S, G)).

<a id="nn_share"></a>`nn_share`(Q, S, G) if all of:
  - [`nn_asked`](#nn_asked)(Q);
  - [`nn_gram`](#nn_gram)(Q, G);
  - [`nn_gram`](#nn_gram)(S, G);
  - [`nn_name`](js-answers.rofl.md#nn_name)(S).

<a id="nn_both"></a>`nn_both`(Q, S, N) if [`nn_share`](#nn_share)(Q, S, something) and N is the number of G such that ([`nn_share`](#nn_share)(Q, S, G)).

<a id="nn_score"></a>`nn_score`(Q, S, V) if all of:
  - [`nn_both`](#nn_both)(Q, S, K);
  - [`nn_size`](#nn_size)(Q, X);
  - [`nn_size`](#nn_size)(S, B);
  - V is K * 2000 / X + B.

<a id="nn_best"></a>`nn_best`(Q, V) if [`nn_score`](#nn_score)(Q, something, something) and V is the greatest X such that ([`nn_score`](#nn_score)(Q, something, X)).

In the code:

<a id="near_name"></a>`near_name`(Q, Name, D) if all of:
  - [`nn_best`](#nn_best)(Q, V);
  - [`nn_score`](#nn_score)(Q, Name, V);
  - Name differs from Q;
  - [`defined`](js-answers.rofl.md#defined)(Name, D).

In the search:

<a id="nn_at"></a>`nn_at`(D, File, L, B, E) if [`defined`](js-answers.rofl.md#defined)(something, D) and [`span`](#span)(D, File, L, B, E).

> an answer says each function whole (bin/rofl/place.rs)

`whole` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `does` | `search` | `sr_span` | `search` |
| `near_name` | `code` | `nn_at` | `search` |

> WHAT EACH IS ANSWERED OVER, so that a new question evaluates nothing of the code: `rofl ask` writes these rows out of
> the kept world and evaluates this file alone over them and the question's fact (bin/rofl/unsaid.rs, `over`). What is
> asked for here is what the rules above read of the code and what they cut of it before any question is known.

<a id="asked_over"></a>`asked_over` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `does` | `search` | "sr_text[search](F, S, K)" |
| `does` | `search` | "sr_op[search](F, Op)" |
| `does` | `search` | "sr_key[search](S, I, N, C)" |
| `does` | `search` | "sr_span[search](F, File, L, B, E)" |
| `word_in` | `search` | "sr_text[search](F, S, K)" |
| `word_in` | `search` | "sr_op[search](F, Op)" |
| `word_in` | `search` | "sr_key[search](S, I, N, C)" |
| `word_in` | `search` | "sr_span[search](F, File, L, B, E)" |
| `near_name` | `code` | "nn_name[code](N)" |
| `near_name` | `code` | "defined[code](N, D)" |
| `near_name` | `code` | "nn_at[search](D, File, L, B, E)" |

> TABLES

`sr_from` lists:

| arg 1 | arg 2 |
|---|---|
| `name` | 3 |
| `local` | 2 |
| `use` | 1 |
| `type` | 1 |
| `text` | 1 |
| `op` | 1 |

`sr_ending` includes "s", "es", "ed", "d", "r", "er", "ers", "ing", "ion".

`sr_op_word` includes "<<", ">>", ">>>", "%", "^", "&", "|", "**", "~".

`sr_pow` includes 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536, 131072, 262144, 524288, 1048576.

`sr_d` includes 0, 1, 2, 3, 4, 5, 6, 7, 8, 9.

In the main:

<a id="sr_at"></a>`sr_at`(I) if [`sr_d`](#sr_d)(X), [`sr_d`](#sr_d)(B), and I is X * 10 + B.

<a id="sr_below"></a>`sr_below`(L, I) if [`sr_at`](#sr_at)(L), [`sr_at`](#sr_at)(I), and I < L.

<a id="sr_upto"></a>`sr_upto`(N, P) if [`sr_len`](#sr_len)(N), [`sr_len`](#sr_len)(P1), P1 <= N, and P is P1 - 1.

<a id="sr_close"></a>`sr_close`(N, M) if [`sr_len`](#sr_len)(N), [`sr_len`](#sr_len)(M), D is N - M, D < 4, and D > -4.

`sr_len` includes 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20.

`sr_digit` includes "0", "1", "2", "3", "4", "5", "6", "7", "8", "9".

<a id="sr_class"></a>`sr_class`(C, N) either:

1. if [`sr_digit`](#sr_digit)(C) and N is `digit`;
2. if [`sr_lower`](#sr_lower)(C, C) and N is `lower`, unless [`sr_digit`](#sr_digit)(C);
3. if [`sr_lower`](#sr_lower)(C, L), C differs from L, and N is `upper`.

`sr_lower` lists:

| arg 1 | arg 2 |
|---|---|
| "a" | "a" |
| "b" | "b" |
| "c" | "c" |
| "d" | "d" |
| "e" | "e" |
| "f" | "f" |
| "g" | "g" |
| "h" | "h" |
| "i" | "i" |
| "j" | "j" |
| "k" | "k" |
| "l" | "l" |
| "m" | "m" |
| "n" | "n" |
| "o" | "o" |
| "p" | "p" |
| "q" | "q" |
| "r" | "r" |
| "s" | "s" |
| "t" | "t" |
| "u" | "u" |
| "v" | "v" |
| "w" | "w" |
| "x" | "x" |
| "y" | "y" |
| "z" | "z" |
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
| "0" | "0" |
| "1" | "1" |
| "2" | "2" |
| "3" | "3" |
| "4" | "4" |
| "5" | "5" |
| "6" | "6" |
| "7" | "7" |
| "8" | "8" |
| "9" | "9" |

Declared as facts:

- <a id="near"></a>`near` — no rows: declared so a rule may read it
- <a id="sr_digit"></a>`sr_digit` — rows in this file
- <a id="sr_lower"></a>`sr_lower` — rows in this file
- <a id="sr_ending"></a>`sr_ending` — rows in this file
- <a id="sr_from"></a>`sr_from` — rows in this file
- <a id="sr_pow"></a>`sr_pow` — rows in this file
- <a id="sr_len"></a>`sr_len` — rows in this file
- <a id="sr_op_word"></a>`sr_op_word` — rows in this file
- <a id="sr_d"></a>`sr_d` — rows in this file

