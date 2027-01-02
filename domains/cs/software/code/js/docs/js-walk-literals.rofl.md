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
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [assign_binder](js-dataflow.rofl.md#assign_binder), [binder_read](js-dataflow.rofl.md#binder_read), [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [decl_value](js-dataflow.rofl.md#decl_value), [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [member_key](js-dataflow.rofl.md#member_key), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-effect-under, in the effect: [has_default](js-effect-under.rofl.md#has_default)
- from js-guards, in the gate: [comes_to](js-guards.rofl.md#comes_to), [plain](js-guards.rofl.md#plain), [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [new](js-jsx.rofl.md#new), [result](js-jsx.rofl.md#result), [runs_plain](js-jsx.rofl.md#runs_plain), [settled](js-jsx.rofl.md#settled), [spread](js-jsx.rofl.md#spread)
- from js-named-calls: [describes](js-named-calls.rofl.md#describes), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [holds](js-named-calls.rofl.md#holds), [invokes](js-named-calls.rofl.md#invokes), [made_bare](js-named-calls.rofl.md#made_bare), [param](js-named-calls.rofl.md#param), [thing](js-named-calls.rofl.md#thing)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [counted](js-prototypes.rofl.md#counted), [ctor](js-prototypes.rofl.md#ctor), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-taint, in the taint: [made_with](js-taint.rofl.md#made_with)
- from js-text, in the main: [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [global_put](js-text.rofl.md#global_put), [is_fn](js-text.rofl.md#is_fn), [modm](js-text.rofl.md#modm), [put_often](js-text.rofl.md#put_often), [ret](js-text.rofl.md#ret), [sup](js-text.rofl.md#sup), [this_of](js-text.rofl.md#this_of)
- from js-walk: [holds_at](js-walk.rofl.md#holds_at), [of_a_kind](js-walk.rofl.md#of_a_kind), [still_named](js-walk.rofl.md#still_named)
- from js-walk-arms: [by_call](js-walk-arms.rofl.md#by_call)
- from js-walk-container: [box_at](js-walk-container.rofl.md#box_at)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [own_part](js-walk-lists.rofl.md#own_part)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [does_full](js-walk-questions.rofl.md#does_full), [doors_in](js-walk-questions.rofl.md#doors_in), [fn_came](js-walk-questions.rofl.md#fn_came), [j_at](js-walk-questions.rofl.md#j_at), [j_lit](js-walk-questions.rofl.md#j_lit), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-rows: [lent_well](js-walk-rows.rofl.md#lent_well)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner)
- from js-walk-tables: [by_list_n](js-walk-tables.rofl.md#by_list_n), [in_off](js-walk-tables.rofl.md#in_off), [run_there](js-walk-tables.rofl.md#run_there), [stays_in](js-walk-tables.rofl.md#stays_in)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="logical"></a>`logical`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- `runs`(C, F), in the walk if [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F).

`holds`(O, J) if [`in_literal`](#in_literal)(T, O) and [`does_few`](js-walk-questions.rofl.md#does_few)(T, J).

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

`written`(O, K, V), in the walk if [`holds`](js-named-calls.rofl.md#holds)(O, put(K, V)).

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
   - [`written`](js-guards.rofl.md#written)(O, K, V) in the walk;
   - unless [`laid_later`](#laid_later)(O, V, J);
   - unless [`lent_well`](js-walk-rows.rofl.md#lent_well)(V).

> (`const q = queue(w); q.push = f; return q` in another maker: f lies on what that one call of `queue` gave, and there it is found, js-prototypes.rofl; who asks
> what `queue` gives back, `rt(queue)`, meets what `queue` wrote. The body of `queue` itself, `q.push(x)`, meets both)

<a id="laid_later"></a>`laid_later`(O, V, rd(rt(G), K)) if [`laid_out`](#laid_out)(O, K, V) and [`hands_lit`](#hands_lit)(G, O).

<a id="laid_out"></a>`laid_out`(O, K, V) if all of:
  - [`gets_lit`](#gets_lit)(C, O);
  - [`puts_method`](#puts_method)(C, K, V);
  - [`fn_in_text`](#fn_in_text)(O, K).

> (a method over a method: a field filled in later is of every such object, as it was)

<a id="gets_lit"></a>`gets_lit`(C, O) if all of:
  - [`puts_method`](#puts_method)(C, K, something);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
  - [`hands_lit`](#hands_lit)(H, O);
  - [`fn_in_text`](#fn_in_text)(O, K).

<a id="puts_method"></a>`puts_method`(C, K, V) if all of:
  - [`filled_with`](#filled_with)(C, K, V);
  - V [is a function](js-text.rofl.md#is_fn);
  - [`call`](#call)(C).

<a id="fn_in_text"></a>`fn_in_text`(O, K) if all of:
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - [`has`](js-jsx.rofl.md#has)(O, K, F);
  - F [is a function](js-text.rofl.md#is_fn).

`born`(C) if [`gets_lit`](#gets_lit)(C, something).

> ...and a call on what that maker gives, `const p = other(w); p.push(x)`, runs f and never the `push` that f was laid over

<a id="laid_under"></a>`laid_under`(X, F) if [`call_of_made`](#call_of_made)(X, K, M) and [`lays_over`](#lays_over)(M, K, F).

<a id="lays_over"></a>`lays_over`(M, K, F) if all of:
  - [`gets_lit`](#gets_lit)(C, O);
  - [`ret_lit`](#ret_lit)(M, C);
  - [`laid_at_once`](#laid_at_once)(M, C, K);
  - [`has`](js-jsx.rofl.md#has)(O, K, F);
  - F [is a function](js-text.rofl.md#is_fn).

<a id="laid_at_once"></a>`laid_at_once`(M, C, K) if all of:
  - [`gets_lit`](#gets_lit)(C, something);
  - [`comes_to`](js-guards.rofl.md#comes_to)(X, C) in the walk;
  - [`member_key`](js-dataflow.rofl.md#member_key)(L, X, K);
  - [`assign`](#assign)(Y, L, something);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`nth`](#nth)(P, something, Y);
  - [`body`](#body)(M, P).

<a id="call_of_made"></a>`call_of_made`(X, K, M) if all of:
  - [`lays_over`](#lays_over)(M, something, something);
  - a call E [resolves to](js-callgraph.rofl.md#resolves) M;
  - a node D [takes its value from](js-dataflow.rofl.md#decl_value) E;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node R;
  - an invocation X [calls a member](js-callgraph.rofl.md#member_call) of R a key K;
  - unless some assignment [is written into](js-dataflow.rofl.md#assign_binder) D.

<a id="hands_lit"></a>`hands_lit`(H, O) either:

1. if [`ret_lit`](#ret_lit)(H, O) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
2. if all of:
   - [`ret_lit`](#ret_lit)(H, C);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`hands_lit`](#hands_lit)(G, O).

A node is asked at(K, J) if [`holds`](js-named-calls.rofl.md#holds)(O, at(K, J)) and [`spread`](js-jsx.rofl.md#spread)(O, it).

> `globalThis` is one object wherever it is named: what is written on it at one place is read at another

<a id="whole_world"></a>`whole_world`(E) if all of:
  - a node E [refers to the free](js-dataflow.rofl.md#free_global) W in some file;
  - [`names_world`](#names_world)(W);
  - unless some invocation [calls what is at](js-jsx.rofl.md#callee) E.

`names_world` includes "globalThis", "window", "self", "global".

`thing`(E) if [`whole_world`](#whole_world)(E).

`born`(E) if [`whole_world`](#whole_world)(E).

<a id="on_world"></a>`on_world`(K, V) if [`whole_world`](#whole_world)(E) and [`written`](js-guards.rofl.md#written)(E, K, V) in the walk.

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

`hands_q`(G, V) if [`also_put`](#also_put)(G, V).

<a id="also_put"></a>`also_put`(G, V) if all of:
  - [`on_world`](#on_world)(K, V);
  - [`put_often`](js-text.rofl.md#put_often)(K);
  - G is glob(K);
  - unless [`global_put`](js-text.rofl.md#global_put)(K, V).

> AN OBJECT A FUNCTION WRITES FOR EACH CALL (`function opts(p) { return { port: p } }`, `const o = {}; o.port = p; return o`):
> it holds under the key what that call hands, not what any call does

<a id="ret_lit"></a>`ret_lit`(F, E) if F [gives back](js-text.rofl.md#ret) a node E.

`ret_lit`(F, X) if [`ret_lit`](#ret_lit)(F, E) and a node E [is the value of](js-bundles.rofl.md#takes) a node X.

> (not past a test of what p is, `if (p[MARK]) return { g: p }`: there p goes through the door of the test)

<a id="keeps_param"></a>`keeps_param`(O, K, F, I) either:

1. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk;
   - unless [`of_a_kind`](js-walk.rofl.md#of_a_kind)(V);
2. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
   - [`filled_with`](#filled_with)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk.

`made_with`(F, I, K), in the walk either:

1. if [`keeps_param`](#keeps_param)(something, K, F, I);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`made_with`](js-taint.rofl.md#made_with)(G, L, K) in the walk;
   - E [gets](js-jsx.rofl.md#arg) at an index L a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="filled_with"></a>`filled_with`(O, K, V) if [`puts`](js-bundles.rofl.md#puts)(X, K, V) and [`comes_to`](js-guards.rofl.md#comes_to)(X, O) in the walk.

`comes_to`(X, O), in the walk either:

1. if [`puts`](js-bundles.rofl.md#puts)(X, something, something) and a node X [is the value of](js-bundles.rofl.md#takes) a node O;
2. if [`comes_to`](js-guards.rofl.md#comes_to)(X, Y) in the walk and a node Y [is the value of](js-bundles.rofl.md#takes) a node O.

`by_call`(C, I, K) if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`made_with`](js-taint.rofl.md#made_with)(F, I, K) in the walk.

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
  - [`does_full`](js-walk-questions.rofl.md#does_full)(O, T);
  - [`not_back`](#not_back)(T).

`in_place`(O, U) if [`in_place`](#in_place)(O, T) and [`j_lit`](js-walk-questions.rofl.md#j_lit)(T, U).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `not_back` | `as` |
| `not_back` | `fd` |
| `not_back` | `cp` |

<a id="not_back"></a>`not_back`(J) if all of:
  - a job J [is a job of its own](js-walk-questions.rofl.md#tok);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`not_back`, Kind).

A node is asked at(a key K, a job J) if all of:
  - [`in_place`](#in_place)(it, T);
  - [`per_call`](#per_call)(it, K);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and J.

`runs_plain`(C, F) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) run(C);
  - F [is a function](js-text.rofl.md#is_fn);
  - unless [`laid_under`](#laid_under)(C, F);
  - unless [`stays_in`](js-walk-tables.rofl.md#stays_in)(F);
  - unless [`in_off`](js-walk-tables.rofl.md#in_off)(F);
  - unless F [is a getter](js-named-calls.rofl.md#getter);
  - unless [`by_length`](#by_length)(C);
  - unless [`by_list_n`](js-walk-tables.rofl.md#by_list_n)(C).

> (a function of a test that keeps to itself: not at a call of another test, js-walk-tables.rofl)

`runs_plain`(C, F) if all of:
  - [`run_there`](js-walk-tables.rofl.md#run_there)(C, F);
  - unless F [is a getter](js-named-calls.rofl.md#getter);
  - unless [`by_length`](#by_length)(C);
  - unless [`by_list_n`](js-walk-tables.rofl.md#by_list_n)(C).

> `if (f.length === 2) f(err, done); else f(err, self, done)`: at each call only a function of so many parameters

`runs_plain`(C, F) either:

1. if all of:
   - a node F [is asked](js-bundles.rofl.md#does) run(C);
   - [`by_length`](#by_length)(C);
   - [`takes_n`](#takes_n)(F, N);
   - [`fits`](#fits)(C, N);
   - unless [`stays_in`](js-walk-tables.rofl.md#stays_in)(F);
   - unless [`in_off`](js-walk-tables.rofl.md#in_off)(F);
   - unless F [is a getter](js-named-calls.rofl.md#getter);
2. if all of:
   - [`run_there`](js-walk-tables.rofl.md#run_there)(C, F);
   - [`by_length`](#by_length)(C);
   - [`takes_n`](#takes_n)(F, N);
   - [`fits`](#fits)(C, N);
   - unless F [is a getter](js-named-calls.rofl.md#getter).

> ...and what is handed on there, `else timeoutCall.call(this, f, cb)`, is only such a function too: a door of its own, as by the kind of one

<a id="called_or_handed"></a>`called_or_handed`(C, U) either:

1. if [`callee`](js-jsx.rofl.md#callee)(C, U) in the value;
2. if all of:
   - some invocation [passes](js-dataflow.rofl.md#arg_at) C at some index;
   - [`names_sized`](#names_sized)(C);
   - U is C.

<a id="names_sized"></a>`names_sized`(U) if all of:
  - [`counts_of`](#counts_of)(F, I);
  - [`called_param`](#called_param)(F, I);
  - [`param_used`](#param_used)(F, I, U).

<a id="counts_of"></a>`counts_of`(F, I) if all of:
  - [`length_test`](#length_test)(G, Name, something, something, something);
  - [`binary`](#binary)(G, something, L, something);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - F [uses](js-dataflow.rofl.md#param_use) Name at X;
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I.

> (a text and a list have a length too: the parameter is one that is called there, or by the function it is handed to)

<a id="called_param"></a>`called_param`(F, I) either:

1. if [`param_used`](#param_used)(F, I, U) and [`callee`](js-jsx.rofl.md#callee)(something, U) in the value;
2. if [`param_used`](#param_used)(F, I, U) and some invocation [runs through](js-named-calls.rofl.md#invokes) a node U by some name;
3. if [`hands_count`](#hands_count)(F, I, H, J) and [`called_param`](#called_param)(H, J).

<a id="hands_count"></a>`hands_count`(F, I, H, J) if all of:
  - [`param_used`](#param_used)(F, I, U);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node U at an index J;
  - C [resolves to](js-callgraph.rofl.md#resolves) H.

<a id="param_used"></a>`param_used`(F, I, U) if all of:
  - [`may_count`](#may_count)(F, I);
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

<a id="may_count"></a>`may_count`(F, I) either:

1. if [`counts_of`](#counts_of)(F, I);
2. if [`hands_count`](#hands_count)(something, something, F, I).

<a id="by_count"></a>`by_count`(U) if [`by_length`](#by_length)(U) and some invocation [passes](js-dataflow.rofl.md#arg_at) a node U at some index.

`guard`(U, `by_count`, `fn`), in the walk if [`by_count`](#by_count)(U).

<a id="by_fn_kind"></a>`by_fn_kind`(U) if [`by_count`](#by_count)(U).

A node is asked gu(a node U) if all of:
  - [`fn_came`](js-walk-questions.rofl.md#fn_came)(it, T);
  - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
  - [`by_count`](#by_count)(U);
  - [`takes_n`](#takes_n)(it, N);
  - [`fits`](#fits)(U, N).

<a id="by_length"></a>`by_length`(C) if [`length_said`](#length_said)(C, something, something, something).

<a id="length_said"></a>`length_said`(C, Op, K, How) if all of:
  - [`length_test`](#length_test)(G, Name, File, Op, K);
  - [`holds_at`](js-walk.rofl.md#holds_at)(N, G, How);
  - [`still_named`](js-walk.rofl.md#still_named)(U, N, Name, File);
  - [`called_or_handed`](#called_or_handed)(C, U).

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
  - [`called_or_handed`](#called_or_handed)(C, U).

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
   - unless [`has_default`](js-effect-under.rofl.md#has_default)(P) in the walk;
2. if all of:
   - [`counted`](js-prototypes.rofl.md#counted)(F, I);
   - E is I + 1;
   - [`param`](js-named-calls.rofl.md#param)(F, E, P) in the value;
   - unless [`has_default`](js-effect-under.rofl.md#has_default)(P) in the walk.

`has_default`(P), in the walk if [`decl`](#decl)(P, `param`) and [`assign`](#assign)(something, P, something).

`runs_plain`(C, F) if [`settled`](js-jsx.rofl.md#settled)(C, F), unless [`plain`](js-guards.rofl.md#plain)(C) in the walk.

`plain`(C), in the walk if an invocation C [calls what is at](js-jsx.rofl.md#callee) some node, unless [`sup`](js-text.rofl.md#sup)(C).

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

