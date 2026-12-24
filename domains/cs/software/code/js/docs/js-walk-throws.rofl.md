---
world: js-walk-throws
books: walk
default: walk
---

# js-walk-throws

> WHERE A THROW ENDS. A promise is a value: the place that waits for it (`await p`) walks back to where the promise is
> born, over the same steps as any use, through fields, arguments and results. `wait(A)`: A waits for it; `hrun(M, I)`: the
> host runs it as argument I of the call M.

Reads:

- from js-dataflow, in the flow: [tried](js-dataflow.rofl.md#tried)
- from js-named-calls: [arg](js-named-calls.rofl.md#arg), [callee](js-named-calls.rofl.md#callee), [does](js-named-calls.rofl.md#does), [enters](js-named-calls.rofl.md#enters), [jobs](js-named-calls.rofl.md#jobs), [param](js-named-calls.rofl.md#param), [rd_t](js-named-calls.rofl.md#rd_t), [takes](js-named-calls.rofl.md#takes)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls)
- from js-text: [is_fn](js-text.rofl.md#is_fn), [x_async](js-text.rofl.md#x_async), [x_await](js-text.rofl.md#x_await), [x_catch](js-text.rofl.md#x_catch), [x_cb](js-text.rofl.md#x_cb), [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_fn](js-text.rofl.md#x_fn), [x_gen](js-text.rofl.md#x_gen), [x_nargs](js-text.rofl.md#x_nargs), [x_ret](js-text.rofl.md#x_ret), [x_then](js-text.rofl.md#x_then), [x_throw](js-text.rofl.md#x_throw), [x_try](js-text.rofl.md#x_try), [x_use](js-text.rofl.md#x_use)
- from js-walk: [hruns](js-walk.rofl.md#hruns), [inner](js-walk.rofl.md#inner), [j_at](js-walk.rofl.md#j_at), [j_full](js-walk.rofl.md#j_full), [of_own](js-walk.rofl.md#of_own), [out](js-walk.rofl.md#out), [src](js-walk.rofl.md#src), [tok_b](js-walk.rofl.md#tok_b)

A node is asked wait(Y) if [`x_await`](js-text.rofl.md#x_await)(Y, it).

> WHERE AN ERROR GOES NEXT, one step: `up(N, F)`: what leaves F comes to N, the function around the place that ran it, or
> the try around that place. The whole path is walked when asked (`ends`) and never stored.

`tried`(X), in the walk if [`x_try`](js-text.rofl.md#x_try)(X, something).

<a id="sync"></a>`sync`(F) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - unless [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
2. if F [stands as a class](js-prototypes.rofl.md#cls).

<a id="comes"></a>`comes`(X, F) either:

1. if [`enters`](js-named-calls.rofl.md#enters)(X, F) and [`sync`](#sync)(F);
2. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(X, I, F);
   - [`sync`](#sync)(F);
   - [`x_cb`](js-text.rofl.md#x_cb)(X, I, `at_once`);
3. if [`born_of`](#born_of)(F, X);
4. if [`passed`](#passed)(F, X).

`up`(T, F), in the walk either:

1. if [`comes`](#comes)(X, F) and [`x_try`](js-text.rofl.md#x_try)(X, T);
2. if all of:
   - [`comes`](#comes)(X, F);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk.

<a id="starts"></a>`starts`(S, T) either:

1. if [`x_throw`](js-text.rofl.md#x_throw)(S, something) and [`x_try`](js-text.rofl.md#x_try)(S, T);
2. if all of:
   - [`x_throw`](js-text.rofl.md#x_throw)(S, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(S, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(S) in the walk.

<a id="is_try"></a>`is_try`(T) if [`x_try`](js-text.rofl.md#x_try)(something, T).

> the promise born at a call: of an async function, of `new Promise`, of `then` and of the host's `Promise.all`

<a id="waited"></a>`waited`(C, X) either:

1. if a node C [is asked](js-named-calls.rofl.md#does) wait(A) and C [calls what is at](js-named-calls.rofl.md#callee) some node;
2. if a node C [is asked within](js-walk.rofl.md#inner) some frame and wait(A);
3. if a node C [is asked](js-named-calls.rofl.md#does) wait(A) and [`x_exec`](js-text.rofl.md#x_exec)(C, something);
4. if a node C [is asked](js-named-calls.rofl.md#does) wait(A) and [`x_then`](js-text.rofl.md#x_then)(C, something, something);
5. if a node C [is asked](js-named-calls.rofl.md#does) wait(A) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

<a id="born_of"></a>`born_of`(F, X) if F [hands out](js-walk.rofl.md#out) wait(X) and [`x_async`](js-text.rofl.md#x_async)(F).

> `return this.read(..)`: which function it is the call says, whatever the object

A node is asked wait(A) if all of:
  - F [hands out](js-walk.rofl.md#out) wait(A);
  - ret(F) [is filled from](js-walk.rofl.md#src) it;
  - it [calls what is at](js-named-calls.rofl.md#callee) a node N;
  - [`of_own`](js-walk.rofl.md#of_own)(N).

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

> all of a list

All(X) hands on wait(X) if [`waited`](#waited)(C, X) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

A node X is asked a job N either:

1. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K differs from "resolve";
   - an invocation C [gets](js-named-calls.rofl.md#arg) at 0 X;
   - N is at(`each`, all(Y));
2. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K is "resolve";
   - an invocation C [gets](js-named-calls.rofl.md#arg) at 0 X;
   - N is wait(Y).

<a id="each_waited"></a>`each_waited`(C, X) either:

1. if a node C [is asked](js-named-calls.rofl.md#does) at(`each`, all(A)) and C [calls what is at](js-named-calls.rofl.md#callee) some node;
2. if a node C [is asked within](js-walk.rofl.md#inner) some frame and at(`each`, all(A)).

A node is asked wait(Y) if all of:
  - [`each_waited`](#each_waited)(C, Y);
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, H);
  - [`x_ret`](js-text.rofl.md#x_ret)(H, it).

> `new Promise((resolve, reject) => ..)`: a use N of its parameter K, wherever it is run

<a id="settler"></a>`settler`(N, C, K) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
  - [`hruns`](js-walk.rofl.md#hruns)(C, 0, E);
  - [`param`](js-named-calls.rofl.md#param)(N, E, K).

<a id="settles"></a>`settles`(R, C, K) if [`settler`](#settler)(N, C, K) and a node N [is asked](js-named-calls.rofl.md#does) run(R).

A node is asked wait(Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`settles`](#settles)(R, C, 0);
  - an invocation R [gets](js-named-calls.rofl.md#arg) at 0 it.

> what it is rejected with is what a handler or a catch was given

<a id="says"></a>`says`(R, C, X) if [`settles`](#settles)(R, C, 1) and an invocation R [gets](js-named-calls.rofl.md#arg) at 0 a node X.

`says`(R, C, Y) if [`says`](#says)(R, C, X) and a node X [is the value of](js-named-calls.rofl.md#takes) a node Y.

<a id="passed"></a>`passed`(T, Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`says`](#says)(something, C, X);
  - [`x_use`](js-text.rofl.md#x_use)(X, P);
  - [`x_catch`](js-text.rofl.md#x_catch)(T, P).

<a id="on_reject"></a>`on_reject`(M, X, N) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "catch", and N is 0;
2. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "then", and N is 1.

A node X is asked a job Y either:

1. if all of:
   - [`waited`](#waited)(C, Z);
   - [`says`](#says)(something, C, E);
   - [`param`](js-named-calls.rofl.md#param)(E, H, 0);
   - [`hruns`](js-walk.rofl.md#hruns)(M, I, H);
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z);
2. if all of:
   - [`waited`](#waited)(C, Z);
   - [`settler`](#settler)(N, C, 1);
   - a node N [is asked](js-named-calls.rofl.md#does) hrun(M, I);
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z).

> a wait that goes through a function asked once: `w(T)` stands for all who wait there

<a id="waits"></a>`waits`(T) if [`w_in`](#w_in)(T, something).

<a id="w_in"></a>`w_in`(T, wait(A)) if a job T [is a door](js-walk.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) wait(A).

`w_in`(T, U) if all of:
  - a job T [is a door](js-walk.rofl.md#tok_b);
  - T [hands on](js-named-calls.rofl.md#jobs) a job U;
  - [`waits`](#waits)(U).

`w_in`(rd(T, K), wait(A)) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - a job T [asks the key](js-walk.rofl.md#j_at) K and X;
  - X [hands on](js-named-calls.rofl.md#jobs) wait(A).

`w_in`(rd(T, K), U) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - a job T [asks the key](js-walk.rofl.md#j_at) K and X;
  - X [hands on](js-named-calls.rofl.md#jobs) a job U;
  - [`waits`](#waits)(U).

`w_in`(rd(T, K), rd(U, K)) if [`wait_step`](#wait_step)(T, K, U).

<a id="wait_at"></a>`wait_at`(T, K) either:

1. if rd(T, K) [waits on a key](js-named-calls.rofl.md#rd_t) and [`wait_k`](#wait_k)(T, K);
2. if [`wait_step`](#wait_step)(something, K, T).

<a id="wait_step"></a>`wait_step`(T, K, U) if all of:
  - a job T [holds the job](js-walk.rofl.md#j_full) U;
  - [`wait_k`](#wait_k)(U, K);
  - [`wait_at`](#wait_at)(T, K).

`waits`(rd(T, K)) if [`wait_at`](#wait_at)(T, K).

<a id="wait_k"></a>`wait_k`(T, K) either:

1. if a job T [asks the key](js-walk.rofl.md#j_at) K and X, and X [hands on](js-named-calls.rofl.md#jobs) wait(something);
2. if all of:
   - a job T [asks the key](js-walk.rofl.md#j_at) K and X;
   - X [hands on](js-named-calls.rofl.md#jobs) a job U;
   - [`waits`](#waits)(U);
3. if a job T [holds the job](js-walk.rofl.md#j_full) U and [`wait_k`](#wait_k)(U, K).

`waited`(C, N) either:

1. if all of:
   - a node C [is asked](js-named-calls.rofl.md#does) a job T;
   - [`waits`](#waits)(T);
   - C [calls what is at](js-named-calls.rofl.md#callee) some node;
   - N is w(T);
2. if all of:
   - a node C [is asked within](js-walk.rofl.md#inner) some frame and T;
   - [`waits`](#waits)(T);
   - N is w(T);
3. if all of:
   - a node C [is asked](js-named-calls.rofl.md#does) a job T;
   - [`waits`](#waits)(T);
   - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
   - N is w(T).

`born_of`(F, w(T)) if all of:
  - F [hands out](js-walk.rofl.md#out) a job T;
  - [`waits`](#waits)(T);
  - [`x_async`](js-text.rofl.md#x_async)(F).

> `read() { return this.get() }`: only the wait goes on by the class; the rest of what is done with the result goes by the object

A node is asked wait(w(a job T)) if all of:
  - F [hands out](js-walk.rofl.md#out) T;
  - [`waits`](#waits)(T);
  - ret(F) [is filled from](js-walk.rofl.md#src) it;
  - it [calls what is at](js-named-calls.rofl.md#callee) a node N;
  - [`of_own`](js-walk.rofl.md#of_own)(N).

`up`(N, E), in the walk either:

1. if [`w_in`](#w_in)(T, wait(X)), [`x_try`](js-text.rofl.md#x_try)(X, N), and E is w(T);
2. if all of:
   - [`w_in`](#w_in)(T, wait(X));
   - [`x_fn`](js-text.rofl.md#x_fn)(X, N);
   - E is w(T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk;
3. if [`w_in`](#w_in)(T, U), [`waits`](#waits)(U), N is w(U), and E is w(T);
4. if [`w_in`](#w_in)(T, wait(w(U))), N is w(U), and E is w(T);
5. if [`born_of`](#born_of)(E, w(T)) and N is w(T);
6. if [`passed`](#passed)(E, w(T)) and N is w(T).

`born`(N) if [`settler`](#settler)(N, something, something).

