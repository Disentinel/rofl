---
world: js-walk-throws
books: main, value, walk
default: walk
---

# js-walk-throws

> WHERE A THROW ENDS. A promise is a value: the place that waits for it (`await p`) walks back to where the promise is
> born, over the same steps as any use, through fields, arguments and results. `wait(A)`: A waits for it; `hrun(M, I)`: the
> host runs it as argument I of the call M.
> A handler of the promise itself, `p.catch(h)` or `p.then(f, h)`, waits for it as `await` does and is where the rejection
> ends: `ends_at(A, N)` says where what A waits for goes, A itself being such a handler or a promise nobody took.

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-dataflow, in the flow: [is_param](js-dataflow.rofl.md#is_param), [tried](js-dataflow.rofl.md#tried)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [pkg_draws](js-jsx.rofl.md#pkg_draws)
- from js-libraries: [born_of](js-libraries.rofl.md#born_of), [jobs](js-libraries.rofl.md#jobs), [rd_t](js-libraries.rofl.md#rd_t), [same](js-libraries.rofl.md#same), [x_cb](js-libraries.rofl.md#x_cb)
- from js-named-calls: [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class)
- from js-taint, in the taint: [comes](js-taint.rofl.md#comes)
- from js-taint-checks, in the taint: [says](js-taint-checks.rofl.md#says), [settles](js-taint-checks.rofl.md#settles)
- from js-text: [dropped](js-text.rofl.md#dropped), [is_fn](js-text.rofl.md#is_fn), [keyed_set](js-text.rofl.md#keyed_set), [ret](js-text.rofl.md#ret), [setter](js-text.rofl.md#setter), [stored_at](js-text.rofl.md#stored_at), [x_async](js-text.rofl.md#x_async), [x_await](js-text.rofl.md#x_await), [x_catch](js-text.rofl.md#x_catch), [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_fn](js-text.rofl.md#x_fn), [x_gen](js-text.rofl.md#x_gen), [x_iter](js-text.rofl.md#x_iter), [x_nargs](js-text.rofl.md#x_nargs), [x_refuse](js-text.rofl.md#x_refuse), [x_ret](js-text.rofl.md#x_ret), [x_then](js-text.rofl.md#x_then), [x_throw](js-text.rofl.md#x_throw), [x_try](js-text.rofl.md#x_try), [x_use](js-text.rofl.md#x_use)
- from js-walk: [enters](js-walk.rofl.md#enters), [hruns](js-walk.rofl.md#hruns)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-objects: [out](js-walk-objects.rofl.md#out)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [does_tok](js-walk-questions.rofl.md#does_tok), [j_at](js-walk-questions.rofl.md#j_at), [j_full](js-walk-questions.rofl.md#j_full), [j_tok](js-walk-questions.rofl.md#j_tok), [jobs_few](js-walk-questions.rofl.md#jobs_few), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner), [of_own](js-walk-sources.rofl.md#of_own)
- from outside these files, in the value:
  - <a id="array"></a>`array`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- Val(T) is a job of its own if [`val`](#val)(T).

A node X is asked a job N either:

1. if [`x_await`](js-text.rofl.md#x_await)(Y, X) and N is wait(Y);
2. if [`k_catch`](#k_catch)(M), [`x_then`](js-text.rofl.md#x_then)(M, X, something), and N is wait(M).

> WHERE AN ERROR GOES NEXT, one step: `up(N, F)`: what leaves F comes to N, the function around the place that ran it, or
> the try around that place. The whole way is `ends` (js-answers.rofl).

`tried`(X), in the walk if [`x_try`](js-text.rofl.md#x_try)(X, something).

<a id="sync"></a>`sync`(F) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - unless [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
2. if F [stands as a class](js-prototypes.rofl.md#cls).

> `this[key] = v`, the key not known: any setter of the class may be the one run

<a id="sets"></a>`sets`(N, S) if all of:
  - [`keyed_set`](js-text.rofl.md#keyed_set)(N, T);
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - X [holds for its objects](js-prototypes.rofl.md#field) some key and S;
  - [`setter`](js-text.rofl.md#setter)(S).

An invocation gets at 0 a node V if [`keyed_set`](js-text.rofl.md#keyed_set)(it, something) and [`stored_at`](js-text.rofl.md#stored_at)(it, V).

> a generator does nothing where it is called: its body runs where its elements are asked for

A node is asked iter(L) if [`x_iter`](js-text.rofl.md#x_iter)(L, it).

`free`(iter(L)) if [`x_iter`](js-text.rofl.md#x_iter)(L, something).

<a id="iters"></a>`iters`(T) either:

1. if a job T [is a job of its own](js-walk-questions.rofl.md#tok) and T [hands on](js-libraries.rofl.md#jobs) iter(something);
2. if all of:
   - a job T [is a job of its own](js-walk-questions.rofl.md#tok);
   - T [hands on](js-libraries.rofl.md#jobs) a job U;
   - [`iters`](#iters)(U).

<a id="drawn"></a>`drawn`(F, T) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) a job T;
  - [`x_gen`](js-text.rofl.md#x_gen)(F);
  - [`iters`](#iters)(T).

`drawn`(F, U) if all of:
  - [`drawn`](#drawn)(F, T);
  - a job T [hands on](js-libraries.rofl.md#jobs) a job U;
  - [`iters`](#iters)(U).

`born_of`(F, L) either:

1. if [`drawn`](#drawn)(F, T) and a job T [hands on](js-libraries.rofl.md#jobs) iter(L);
2. if F [hands out](js-walk-objects.rofl.md#out) iter(L) and [`x_gen`](js-text.rofl.md#x_gen)(F).

<a id="lands_at"></a>`lands_at`(L, T) either:

1. if [`x_iter`](js-text.rofl.md#x_iter)(L, something) and [`x_try`](js-text.rofl.md#x_try)(L, T);
2. if all of:
   - [`x_iter`](js-text.rofl.md#x_iter)(L, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(L, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(L) in the walk.

`comes`(X, F), in the walk either:

1. if all of:
   - [`enters`](js-walk.rofl.md#enters)(X, F);
   - [`sync`](#sync)(F);
   - unless [`pkg_draws`](js-jsx.rofl.md#pkg_draws)(X, something);
2. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(X, I, F);
   - [`sync`](#sync)(F);
   - [`x_cb`](js-libraries.rofl.md#x_cb)(X, I, `at_once`).

<a id="rejects"></a>`rejects`(X, F) either:

1. if [`born_of`](js-libraries.rofl.md#born_of)(F, X), unless [`lost_in`](#lost_in)(something, F);
2. if [`passed`](#passed)(F, X);
3. if [`waited`](#waited)(F, X) and [`refuses`](#refuses)(F).

`up`(N, F), in the walk if [`rejects`](#rejects)(X, F) and [`lands_at`](#lands_at)(X, N).

`lands_at`(M, N) either:

1. if [`k_catch`](#k_catch)(M) and N is M;
2. if [`x_await`](js-text.rofl.md#x_await)(M, something) and [`x_try`](js-text.rofl.md#x_try)(M, N);
3. if all of:
   - [`x_await`](js-text.rofl.md#x_await)(M, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(M, N);
   - unless [`tried`](js-dataflow.rofl.md#tried)(M) in the walk.

`up`(T, F), in the walk either:

1. if [`comes`](js-taint.rofl.md#comes)(X, F) in the walk and [`x_try`](js-text.rofl.md#x_try)(X, T);
2. if all of:
   - [`comes`](js-taint.rofl.md#comes)(X, F) in the walk;
   - [`x_fn`](js-text.rofl.md#x_fn)(X, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk.

<a id="starts"></a>`starts`(S, T) either:

1. if [`x_throw`](js-text.rofl.md#x_throw)(S, something) and [`x_try`](js-text.rofl.md#x_try)(S, T);
2. if all of:
   - [`x_throw`](js-text.rofl.md#x_throw)(S, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(S, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(S) in the walk.

> `reject(e)` in the executor of the promise born at C, and `Promise.reject(e)`, start at the promise

`starts`(R, C) either:

1. if [`settles`](js-taint-checks.rofl.md#settles)(R, C, 1) in the walk;
2. if [`x_refuse`](js-text.rofl.md#x_refuse)(R) and C is R.

<a id="refuses"></a>`refuses`(C) either:

1. if [`settles`](js-taint-checks.rofl.md#settles)(something, C, 1) in the walk;
2. if [`x_refuse`](js-text.rofl.md#x_refuse)(C).

> a promise nobody takes: the call stands alone as a statement

`rejects`(drop(X), F) if all of:
  - [`dropped`](js-text.rofl.md#dropped)(X);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - [`x_async`](js-text.rofl.md#x_async)(F).

A node X is asked a job N either:

1. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - [`sync`](#sync)(F);
   - F [gives back](js-text.rofl.md#ret) some node;
   - N is wait(drop(X));
2. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`x_then`](js-text.rofl.md#x_then)(X, something, something);
   - N is wait(drop(X));
3. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`x_exec`](js-text.rofl.md#x_exec)(X, something);
   - N is wait(drop(X));
4. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`x_refuse`](js-text.rofl.md#x_refuse)(X);
   - N is wait(drop(X)).

`lands_at`(drop(X), drop(X)) if [`dropped`](js-text.rofl.md#dropped)(X).

> an async executor: `new Promise` takes no heed of the promise it returns

<a id="lost_in"></a>`lost_in`(C, F) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
  - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
  - [`x_async`](js-text.rofl.md#x_async)(F).

`rejects`(drop(C), F) if [`lost_in`](#lost_in)(C, F).

`lands_at`(drop(C), drop(C)) if [`lost_in`](#lost_in)(C, something).

<a id="is_try"></a>`is_try`(T) either:

1. if [`x_try`](js-text.rofl.md#x_try)(something, T);
2. if [`k_catch`](#k_catch)(T).

> the promise born at a call: of an async function, of `new Promise`, of `then` and of the host's `Promise.all`

<a id="waited"></a>`waited`(C, X) either:

1. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and wait(A);
3. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and [`x_exec`](js-text.rofl.md#x_exec)(C, something);
4. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and [`x_then`](js-text.rofl.md#x_then)(C, something, something);
5. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

`born_of`(F, X) if F [hands out](js-walk-objects.rofl.md#out) wait(X) and [`x_async`](js-text.rofl.md#x_async)(F).

> `return this.read(..)`: which function it is the call says, whatever the object

A node is asked wait(A) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) wait(A);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) it;
  - it [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`of_own`](js-walk-sources.rofl.md#of_own)(N).

`born_of`(F, X) either:

1. if all of:
   - [`waited`](#waited)(C, X);
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
   - [`x_then`](js-text.rofl.md#x_then)(C, something, something);
2. if all of:
   - [`waited`](#waited)(C, X);
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
   - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
3. if all of:
   - [`each_waited`](#each_waited)(C, X);
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
   - [`x_async`](js-text.rofl.md#x_async)(F).

A node X is asked a job N either:

1. if all of:
   - [`waited`](#waited)(M, Y);
   - [`x_then`](js-text.rofl.md#x_then)(M, X, something);
   - N is wait(Y);
   - unless [`k_catch`](#k_catch)(M);
2. if all of:
   - [`waited`](#waited)(M, Y);
   - [`hruns`](js-walk.rofl.md#hruns)(M, something, H);
   - [`x_then`](js-text.rofl.md#x_then)(M, something, something);
   - [`x_ret`](js-text.rofl.md#x_ret)(H, X);
   - N is wait(Y).

<a id="k_catch"></a>`k_catch`(M) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, something, K) and K is "catch";
2. if all of:
   - [`x_nargs`](js-text.rofl.md#x_nargs)(M, 2);
   - [`x_then`](js-text.rofl.md#x_then)(M, something, K);
   - K is "then".

> `p.catch(h)` gives what p gives, and no rejection of p: whoever waits for it waits for h, not for p. `val(T)`: T without its waits

<a id="kept_value"></a>`kept_value`(M, R) if [`k_catch`](#k_catch)(M) and [`same`](js-libraries.rofl.md#same)(M, R).

A node R is asked a job N either:

1. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, run(C));
   - N is run(C);
2. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, at(K, J));
   - N is at(K, J);
3. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, back(J));
   - N is back(J);
4. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, put(K, V));
   - N is put(K, V);
5. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, what(A));
   - N is what(A);
6. if [`kept_value`](#kept_value)(M, R), [`kept_tok`](#kept_tok)(M, T), and N is val(T).

<a id="kept_tok"></a>`kept_tok`(M, T) if [`kept_value`](#kept_value)(M, something) and [`does_tok`](js-walk-questions.rofl.md#does_tok)(M, T).

<a id="val"></a>`val`(T) if [`kept_tok`](#kept_tok)(something, T).

`val`(U) if [`val`](#val)(T) and [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U).

Val(T) hands on val(U) if [`val`](#val)(T) and [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `val` | `run` |
| `val` | `at` |
| `val` | `back` |
| `val` | `put` |
| `val` | `what` |

<a id="val_asks"></a>`val_asks`(T, J) if [`val`](#val)(T) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J).

Val(T) hands on a job J if all of:
  - [`val_asks`](#val_asks)(T, J);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`val`, Kind).

> all of a list

All(X) hands on wait(X) if [`waited`](#waited)(C, X) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

A node X is asked a job N either:

1. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K differs from "resolve";
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 X;
   - N is at(`each`, all(Y));
2. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K is "resolve";
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 X;
   - N is wait(Y).

> `fill(xs)`, `await Promise.all(xs)`, where `fill(into) { into.push(work()) }`: what lies in xs a function put there that xs was handed to

<a id="waits_all"></a>`waits_all`(T, X) if a job T [asks the key](js-walk-questions.rofl.md#j_at) `each` and all(X).

<a id="list_waits"></a>`list_waits`(L, X) if all of:
  - [`waits_all`](#waits_all)(T, X);
  - a node L [is asked](js-bundles.rofl.md#does) a job T;
  - [`array`](#array)(L).

<a id="pushed_in"></a>`pushed_in`(F, I, V) if [`put_in`](js-named-calls.rofl.md#put_in)(X, V) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

A node is asked wait(X) if all of:
  - [`list_waits`](#list_waits)(L, X);
  - a node L [is asked](js-bundles.rofl.md#does) as(F, I);
  - [`pushed_in`](#pushed_in)(F, I, it).

<a id="each_waited"></a>`each_waited`(C, X) either:

1. if a node C [is asked](js-bundles.rofl.md#does) at(`each`, all(A)) and C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and at(`each`, all(A)).

A node is asked wait(Y) if all of:
  - [`each_waited`](#each_waited)(C, Y);
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, H);
  - [`x_ret`](js-text.rofl.md#x_ret)(H, it).

> `new Promise((resolve, reject) => ..)`: a use N of its parameter K, wherever it is run

<a id="settler"></a>`settler`(N, C, K) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
  - [`hruns`](js-walk.rofl.md#hruns)(C, 0, E);
  - [`param`](js-named-calls.rofl.md#param)(N, E, K).

`settles`(R, C, K), in the walk if [`settler`](#settler)(N, C, K) and [`does_few`](js-walk-questions.rofl.md#does_few)(N, run(R)).

A node is asked wait(Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`settles`](js-taint-checks.rofl.md#settles)(R, C, 0) in the walk;
  - an invocation R [gets](js-jsx.rofl.md#arg) at 0 it.

> what it is rejected with is what a handler or a catch was given

`says`(R, C, X), in the walk if [`settles`](js-taint-checks.rofl.md#settles)(R, C, 1) in the walk and an invocation R [gets](js-jsx.rofl.md#arg) at 0 a node X.

`says`(R, C, Y), in the walk if [`says`](js-taint-checks.rofl.md#says)(R, C, X) in the walk and a node X [is the value of](js-bundles.rofl.md#takes) a node Y.

<a id="passed"></a>`passed`(T, Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`says`](js-taint-checks.rofl.md#says)(something, C, X) in the walk;
  - [`x_use`](js-text.rofl.md#x_use)(X, P);
  - [`x_catch`](js-text.rofl.md#x_catch)(T, P).

<a id="on_reject"></a>`on_reject`(M, X, N) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "catch", and N is 0;
2. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "then", and N is 1.

A node X is asked a job Y either:

1. if all of:
   - [`waited`](#waited)(C, Z);
   - [`says`](js-taint-checks.rofl.md#says)(something, C, E) in the walk;
   - [`param`](js-named-calls.rofl.md#param)(E, H, 0);
   - [`hruns`](js-walk.rofl.md#hruns)(M, I, H);
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z);
2. if all of:
   - [`waited`](#waited)(C, Z);
   - [`settler`](#settler)(N, C, 1);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(N, hrun(M, I));
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z).

> a wait that goes through a function asked once: `w(T)` stands for all who wait there

<a id="waits"></a>`waits`(T) if [`w_in`](#w_in)(T, something).

<a id="w_in"></a>`w_in`(T, wait(A)) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-libraries.rofl.md#jobs) wait(A).

`w_in`(T, U) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and [`wait_next`](#wait_next)(T, U).

`w_in`(rd(T, K), wait(A)) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X;
  - X [hands on](js-libraries.rofl.md#jobs) wait(A).

`w_in`(rd(T, K), U) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X;
  - [`wait_next`](#wait_next)(X, U).

`w_in`(rd(T, K), rd(U, K)) if [`wait_step`](#wait_step)(T, K, U).

<a id="wait_at"></a>`wait_at`(T, K) either:

1. if rd(T, K) [waits on a key](js-libraries.rofl.md#rd_t) and [`wait_k`](#wait_k)(T, K);
2. if [`wait_step`](#wait_step)(something, K, T).

<a id="wait_step"></a>`wait_step`(T, K, U) if all of:
  - a job T [holds the job](js-walk-questions.rofl.md#j_full) U;
  - [`wait_k`](#wait_k)(U, K);
  - [`wait_at`](#wait_at)(T, K).

`waits`(rd(T, K)) if [`wait_at`](#wait_at)(T, K).

<a id="wait_k"></a>`wait_k`(T, K) if a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X, and [`wait_job`](#wait_job)(X).

<a id="wait_job"></a>`wait_job`(X) either:

1. if a job X [hands on](js-libraries.rofl.md#jobs) wait(something);
2. if [`wait_next`](#wait_next)(X, something).

<a id="wait_next"></a>`wait_next`(X, U) if a job X [hands on](js-libraries.rofl.md#jobs) a job U and [`waits`](#waits)(U).

`wait_k`(T, K) if a job T [holds the job](js-walk-questions.rofl.md#j_full) U and [`wait_k`](#wait_k)(U, K).

`waited`(C, w(T)) if [`does_wait`](#does_wait)(C, T) and an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="does_wait"></a>`does_wait`(C, T) if a node C [is asked](js-bundles.rofl.md#does) a job T and [`waits`](#waits)(T).

`waited`(C, N) either:

1. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and T;
   - [`waits`](#waits)(T);
   - N is w(T);
2. if [`does_wait`](#does_wait)(C, T), [`x_exec`](js-text.rofl.md#x_exec)(C, something), and N is w(T).

`born_of`(F, w(T)) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) a job T;
  - [`waits`](#waits)(T);
  - [`x_async`](js-text.rofl.md#x_async)(F).

> `read() { return this.get() }`: only the wait goes on by the class; the rest of what is done with the result goes by the object

A node is asked wait(w(a job T)) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) T;
  - [`waits`](#waits)(T);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) it;
  - it [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`of_own`](js-walk-sources.rofl.md#of_own)(N).

`up`(N, E), in the walk either:

1. if [`w_in`](#w_in)(T, wait(X)), [`lands_at`](#lands_at)(X, N), and E is w(T);
2. if [`w_in`](#w_in)(T, U), [`waits`](#waits)(U), N is w(U), and E is w(T);
3. if [`w_in`](#w_in)(T, wait(w(U))), N is w(U), and E is w(T);
4. if [`rejects`](#rejects)(w(T), E) and N is w(T).

`born`(N) if [`settler`](#settler)(N, something, something).

