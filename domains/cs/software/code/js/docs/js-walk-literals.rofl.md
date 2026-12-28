---
world: js-walk-literals
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-literals

> js-walk-literals.rofl — AN OBJECT WRITTEN AS A LITERAL, A MODULE, `globalThis`, AN OBJECT A FUNCTION WRITES FOR EACH CALL. A part of the walk (js-walk.rofl says what a job is).

> AN OBJECT WRITTEN AS A LITERAL, OR A MODULE

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in)
- from js-dataflow, in the flow: [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [new](js-jsx.rofl.md#new), [result](js-jsx.rofl.md#result), [runs_plain](js-jsx.rofl.md#runs_plain), [settled](js-jsx.rofl.md#settled), [spread](js-jsx.rofl.md#spread)
- from js-named-calls: [describes](js-named-calls.rofl.md#describes), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [holds](js-named-calls.rofl.md#holds), [made_bare](js-named-calls.rofl.md#made_bare), [param](js-named-calls.rofl.md#param), [thing](js-named-calls.rofl.md#thing)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [counted](js-prototypes.rofl.md#counted), [ctor](js-prototypes.rofl.md#ctor), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [prop_name](js-structure.rofl.md#prop_name)
- from js-text, in the main: [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [global_put](js-text.rofl.md#global_put), [is_fn](js-text.rofl.md#is_fn), [modm](js-text.rofl.md#modm), [put_often](js-text.rofl.md#put_often), [ret](js-text.rofl.md#ret), [sup](js-text.rofl.md#sup), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written)
- from js-walk: [holds_at](js-walk.rofl.md#holds_at), [named_within](js-walk.rofl.md#named_within)
- from js-walk-arms: [by_call](js-walk-arms.rofl.md#by_call)
- from js-walk-container: [box_at](js-walk-container.rofl.md#box_at)
- from js-walk-effects: [made_with](js-walk-effects.rofl.md#made_with)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [comes_to](js-walk-lists.rofl.md#comes_to), [own_part](js-walk-lists.rofl.md#own_part)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param)
- from js-walk-questions: [j_at](js-walk-questions.rofl.md#j_at), [j_lit](js-walk-questions.rofl.md#j_lit), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-rows: [lent_well](js-walk-rows.rofl.md#lent_well)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner)
- from js-walk-tables: [by_list_n](js-walk-tables.rofl.md#by_list_n)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="logical"></a>`logical`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- `runs`(C, F), in the walk if [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F).

`holds`(O, J) if [`in_literal`](#in_literal)(T, O) and a node T [is asked](js-bundles.rofl.md#does) a job J.

<a id="in_literal"></a>`in_literal`(T, O) if all of:
  - a node T [is the this of](js-text.rofl.md#this_of) M;
  - [`has`](js-jsx.rofl.md#has)(O, something, M);
  - unless [`describes`](js-named-calls.rofl.md#describes)(M, something).

`holds`(O, N) either:

1. if all of:
   - a node O [is asked](js-bundles.rofl.md#does) at(KK, TT);
   - [`thing`](js-named-calls.rofl.md#thing)(O);
   - N is at(KK, TT);
2. if all of:
   - a node O [is asked](js-bundles.rofl.md#does) put(KK, TT);
   - [`thing`](js-named-calls.rofl.md#thing)(O);
   - N is put(KK, TT).

`asked`(O, K, J), in the walk if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)).

`written`(O, K, V) if [`holds`](js-named-calls.rofl.md#holds)(O, put(K, V)).

`thing`(O) either:

1. if [`has`](js-jsx.rofl.md#has)(O, something, something);
2. if [`modm`](js-text.rofl.md#modm)(O, something, something);
3. if [`spread`](js-jsx.rofl.md#spread)(O, something);
4. if [`elem`](js-jsx.rofl.md#elem)(O, something);
5. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

`lands`(V, J), in the walk either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(O, `each`, J) in the walk;
   - [`elem`](js-jsx.rofl.md#elem)(O, V);
   - unless [`own_part`](js-walk-lists.rofl.md#own_part)(O, V);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(O, nth(K), J) in the walk;
   - [`elem_at`](js-dataflow.rofl.md#elem_at)(O, K, V) in the walk;
   - unless [`own_part`](js-walk-lists.rofl.md#own_part)(O, V);
3. if [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk and [`has`](js-jsx.rofl.md#has)(O, K, V);
4. if [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk and [`modm`](js-text.rofl.md#modm)(O, K, V);
5. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk;
   - [`written`](js-text.rofl.md#written)(O, K, V);
   - unless [`lent_well`](js-walk-rows.rofl.md#lent_well)(V).

A node is asked at(K, J) if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)) and [`spread`](js-jsx.rofl.md#spread)(O, it).

> `globalThis` is one object wherever it is named: what is written on it at one place is read at another

<a id="whole_world"></a>`whole_world`(E) if all of:
  - a node E [refers to the free](js-dataflow.rofl.md#free_global) W in some file;
  - [`names_world`](#names_world)(W);
  - unless some invocation [calls what is at](js-jsx.rofl.md#callee) E.

`names_world` includes "globalThis", "window", "self", "global".

`thing`(E) if [`whole_world`](#whole_world)(E).

`born`(E) if [`whole_world`](#whole_world)(E).

<a id="on_world"></a>`on_world`(K, V) if [`whole_world`](#whole_world)(E) and [`written`](js-text.rofl.md#written)(E, K, V).

`has_k`(E, K) if [`whole_world`](#whole_world)(E) and [`on_world`](#on_world)(K, something).

`lands`(V, J), in the walk if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(E, K, J) in the walk;
  - [`whole_world`](#whole_world)(E);
  - [`on_world`](#on_world)(K, V);
  - unless [`put_often`](js-text.rofl.md#put_often)(K).

Declared as facts:

- <a id="names_world"></a>`names_world` — rows in this file

> (written at several places it is the place `glob(K)` of js-text.rofl here too: 120 tests keep `globalThis.fetch` to put
> it back, and each of the 389 values put there was asked what each of the 120 is asked)

`lands`(glob(K), J), in the walk if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(E, K, J) in the walk;
  - [`whole_world`](#whole_world)(E);
  - [`put_often`](js-text.rofl.md#put_often)(K).

A node is asked a job T if [`also_put`](#also_put)(G, it) and a node G [is asked](js-bundles.rofl.md#does) T.

<a id="also_put"></a>`also_put`(G, V) if all of:
  - [`on_world`](#on_world)(K, V);
  - [`put_often`](js-text.rofl.md#put_often)(K);
  - G is glob(K);
  - unless [`global_put`](js-text.rofl.md#global_put)(K, V).

> AN OBJECT A FUNCTION WRITES FOR EACH CALL (`function opts(p) { return { port: p } }`, `const o = {}; o.port = p; return o`):
> it holds under the key what that call hands, not what any call does

<a id="ret_lit"></a>`ret_lit`(F, E) if F [gives back](js-text.rofl.md#ret) a node E.

`ret_lit`(F, X) if [`ret_lit`](#ret_lit)(F, E) and a node E [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="keeps_param"></a>`keeps_param`(O, K, F, I) either:

1. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk;
2. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - [`filled_with`](#filled_with)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk.

`made_with`(F, I, K) either:

1. if [`keeps_param`](#keeps_param)(something, K, F, I);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`made_with`](js-walk-effects.rofl.md#made_with)(G, L, K);
   - E [gets](js-jsx.rofl.md#arg) at an index L a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="filled_with"></a>`filled_with`(O, K, V) if [`puts`](js-bundles.rofl.md#puts)(X, K, V) and [`comes_to`](js-walk-lists.rofl.md#comes_to)(X, O).

`comes_to`(X, O) either:

1. if [`puts`](js-bundles.rofl.md#puts)(X, something, something) and a node X [is the value of](js-bundles.rofl.md#takes) a node O;
2. if [`comes_to`](js-walk-lists.rofl.md#comes_to)(X, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node O.

`by_call`(C, I, K) if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`made_with`](js-walk-effects.rofl.md#made_with)(F, I, K).

<a id="from_out"></a>`from_out`(C, T) if all of:
  - [`by_call`](js-walk-arms.rofl.md#by_call)(C, something, something);
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) T;
  - [`not_back`](#not_back)(T);
  - T [holds work](js-named-calls.rofl.md#full).

`from_out`(C, U) if [`from_out`](#from_out)(C, T) and [`j_lit`](js-walk-questions.rofl.md#j_lit)(T, U).

`lands`(X, T), in the walk either:

1. if all of:
   - [`by_call`](js-walk-arms.rofl.md#by_call)(C, I, K);
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) at(K, T);
   - C [gets](js-jsx.rofl.md#arg) at an index I a node X;
2. if all of:
   - [`from_out`](#from_out)(C, U);
   - [`by_call`](js-walk-arms.rofl.md#by_call)(C, I, K);
   - a job U [asks the key](js-walk-questions.rofl.md#j_at) K and T;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

> where C is itself what its function gives back, a parameter of that function is said by `made_with` at the outer call

<a id="from_up"></a>`from_up`(C, N) either:

1. if all of:
   - [`by_call`](js-walk-arms.rofl.md#by_call)(C, something, something);
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) rt(F);
   - rt(F) [holds work](js-named-calls.rofl.md#full);
   - N is rt(F);
2. if all of:
   - [`by_call`](js-walk-arms.rofl.md#by_call)(C, something, something);
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and rt(F);
   - rt(F) [holds work](js-named-calls.rofl.md#full);
   - N is rt(F);
3. if [`from_up`](#from_up)(C, T) and [`j_lit`](js-walk-questions.rofl.md#j_lit)(T, N).

`lands`(X, J), in the walk if all of:
  - [`from_up`](#from_up)(C, U);
  - [`by_call`](js-walk-arms.rofl.md#by_call)(C, I, K);
  - a job U [asks the key](js-walk-questions.rofl.md#j_at) K and J;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`a_param`](js-walk-objects.rofl.md#a_param)(X).

> so at the literal itself only what is asked of it in place is asked of every call

<a id="per_call"></a>`per_call`(O, K) if [`keeps_param`](#keeps_param)(O, K, something, something) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

<a id="in_place"></a>`in_place`(O, T) if all of:
  - [`per_call`](#per_call)(O, something);
  - a node O [is asked](js-bundles.rofl.md#does) a job T;
  - [`not_back`](#not_back)(T);
  - T [holds work](js-named-calls.rofl.md#full).

`in_place`(O, U) if [`in_place`](#in_place)(O, T) and [`j_lit`](js-walk-questions.rofl.md#j_lit)(T, U).

<a id="not_back"></a>`not_back`(N) either:

1. if as(F, I) [is a job of its own](js-walk-questions.rofl.md#tok) and N is as(F, I);
2. if fd(P) [is a job of its own](js-walk-questions.rofl.md#tok) and N is fd(P);
3. if cp(F, I) [is a job of its own](js-walk-questions.rofl.md#tok) and N is cp(F, I).

A node is asked at(a key K, a job J) if all of:
  - [`in_place`](#in_place)(it, T);
  - [`per_call`](#per_call)(it, K);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and J.

`runs_plain`(C, F) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) run(C);
  - F [is a function](js-text.rofl.md#is_fn);
  - unless F [is a getter](js-named-calls.rofl.md#getter);
  - unless [`by_length`](#by_length)(C);
  - unless [`by_list_n`](js-walk-tables.rofl.md#by_list_n)(C).

> `if (f.length === 2) f(err, done); else f(err, self, done)`: at each call only a function of so many parameters

`runs_plain`(C, F) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) run(C);
  - [`by_length`](#by_length)(C);
  - [`takes_n`](#takes_n)(F, N);
  - [`fits`](#fits)(C, N);
  - unless F [is a getter](js-named-calls.rofl.md#getter).

<a id="by_length"></a>`by_length`(C) if [`length_said`](#length_said)(C, something, something, something).

<a id="length_said"></a>`length_said`(C, Op, K, How) if all of:
  - [`length_test`](#length_test)(G, Name, File, Op, K);
  - [`holds_at`](js-walk.rofl.md#holds_at)(N, G, How);
  - [`named_within`](js-walk.rofl.md#named_within)(U, N, Name, File);
  - [`callee`](js-jsx.rofl.md#callee)(C, U) in the value.

<a id="length_test"></a>`length_test`(G, Name, File, Op, K) if all of:
  - [`binary`](#binary)(G, Op, L, R);
  - a node L [names the key](js-structure.rofl.md#prop_name) of a node X "length";
  - X [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - a node R [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - `int` is type_of(K);
  - [`length_op`](#length_op)(Op).

`length_op` includes "===", "==", "!==", "!=", "<", ">", "<=", ">=".

<a id="fits"></a>`fits`(C, N) if [`by_length`](#by_length)(C) and [`a_length`](#a_length)(N), unless [`misfits`](#misfits)(C, N).

<a id="misfits"></a>`misfits`(C, N) either:

1. if all of:
   - [`length_said`](#length_said)(C, Op, K, `truthy`);
   - [`a_length`](#a_length)(N);
   - unless [`length_is`](#length_is)(N, Op, K);
2. if [`length_said`](#length_said)(C, Op, K, `falsy`) and [`length_is`](#length_is)(N, Op, K).

Declared as facts:

- <a id="length_op"></a>`length_op` — rows in this file

> `if (f.length === 0 || f.length === 1) f(x)`: one of the two

`misfits`(C, N) if all of:
  - [`one_said`](#one_said)(C, G);
  - [`a_length`](#a_length)(N);
  - unless [`passes_n`](#passes_n)(G, N).

`by_length`(C) if [`one_said`](#one_said)(C, something).

<a id="one_said"></a>`one_said`(C, G) if all of:
  - [`one_of_n`](#one_of_n)(G, Name, File);
  - [`executes_if`](#executes_if)(S, G, `truthy`);
  - [`inside`](#inside)(S, U);
  - U [reads](js-dataflow.rofl.md#ident_in) Name in File;
  - [`callee`](js-jsx.rofl.md#callee)(C, U) in the value.

<a id="one_of_n"></a>`one_of_n`(G, Name, File) if all of:
  - [`logical`](#logical)(G, "||", X, Y);
  - [`of_n`](#of_n)(X, Name, File);
  - [`of_n`](#of_n)(Y, Name, File).

<a id="of_n"></a>`of_n`(G, Name, File) either:

1. if [`length_test`](#length_test)(G, Name, File, something, something);
2. if [`one_of_n`](#one_of_n)(G, Name, File).

<a id="passes_n"></a>`passes_n`(G, N) either:

1. if [`length_test`](#length_test)(G, something, something, Op, K) and [`length_is`](#length_is)(N, Op, K);
2. if all of:
   - [`one_of_n`](#one_of_n)(G, something, something);
   - [`logical`](#logical)(G, something, X, something);
   - [`passes_n`](#passes_n)(X, N);
3. if all of:
   - [`one_of_n`](#one_of_n)(G, something, something);
   - [`logical`](#logical)(G, something, something, Y);
   - [`passes_n`](#passes_n)(Y, N).

<a id="length_is"></a>`length_is`(N, Op, K) either:

1. if all of:
   - [`length_test`](#length_test)(something, something, something, Op, K);
   - [`a_length`](#a_length)(N);
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - N is K;
2. if all of:
   - [`length_test`](#length_test)(something, something, something, Op, K);
   - [`a_length`](#a_length)(N);
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - N differs from K;
3. if all of:
   - [`length_test`](#length_test)(something, something, something, "<", K);
   - [`a_length`](#a_length)(N);
   - N < K;
   - Op is "<";
4. if all of:
   - [`length_test`](#length_test)(something, something, something, ">", K);
   - [`a_length`](#a_length)(N);
   - N > K;
   - Op is ">";
5. if all of:
   - [`length_test`](#length_test)(something, something, something, "<=", K);
   - [`a_length`](#a_length)(N);
   - N <= K;
   - Op is "<=";
6. if all of:
   - [`length_test`](#length_test)(something, something, something, ">=", K);
   - [`a_length`](#a_length)(N);
   - N >= K;
   - Op is ">=".

<a id="a_length"></a>`a_length`(N) if [`takes_n`](#takes_n)(something, N).

> the length of a function: its parameters up to the first that has a default

<a id="takes_n"></a>`takes_n`(F, E) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - E is 0;
   - unless [`counted`](js-prototypes.rofl.md#counted)(F, 0);
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - unless [`counted`](js-prototypes.rofl.md#counted)(F, E).

`counted`(F, E) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - [`param`](js-named-calls.rofl.md#param)(F, 0, P) in the value;
   - E is 0;
   - unless [`has_default`](#has_default)(P);
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - [`param`](js-named-calls.rofl.md#param)(F, E, P) in the value;
   - unless [`has_default`](#has_default)(P).

<a id="has_default"></a>`has_default`(P) if [`decl`](#decl)(P, `param`) and [`assign`](#assign)(something, P, something).

`runs_plain`(C, F) if [`settled`](js-jsx.rofl.md#settled)(C, F), unless [`plain`](#plain)(C).

<a id="plain"></a>`plain`(C) if an invocation C [calls what is at](js-jsx.rofl.md#callee) some node, unless [`sup`](js-text.rofl.md#sup)(C).

> `new Uri(..)` of a class with no constructor of its own runs the nearest one above it

<a id="no_ctor"></a>`no_ctor`(CD) if a class CD [stands as a class](js-prototypes.rofl.md#cls), unless [`has_ctor`](#has_ctor)(CD).

<a id="has_ctor"></a>`has_ctor`(CD) if a class CD [is built by](js-prototypes.rofl.md#ctor) some function.

<a id="builds"></a>`builds`(CD, M) either:

1. if a class CD [is built by](js-prototypes.rofl.md#ctor) M;
2. if all of:
   - [`no_ctor`](#no_ctor)(CD);
   - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
   - [`builds`](#builds)(S, M).

`runs_plain`(E, M) if all of:
  - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
  - [`builds`](#builds)(CD, M);
  - unless [`made_bare`](js-named-calls.rofl.md#made_bare)(E, something);
  - unless [`box_at`](js-walk-container.rofl.md#box_at)(E).

