---
world: js-walk-throws
books: walk
default: walk
---

# js-walk-throws

> WHERE A THROW ENDS. A promise is a value: the place that waits for it (`await p`) walks back to where the promise is
> born, over the same steps as any use, through fields, arguments and results. `wait(A)`: A waits for it; `hrun(M, I)`: the
> host runs it as argument I of the call M.
> A handler of the promise itself, `p.catch(h)` or `p.then(f, h)`, waits for it as `await` does and is where the rejection
> ends: `ends_at(A, N)` says where what A waits for goes, A itself being such a handler or a promise nobody took.

Reads:

- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-dataflow, in the flow: [tried](js-dataflow.rofl.md#tried)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [pkg_draws](js-jsx.rofl.md#pkg_draws)
- from js-libraries: [born_of](js-libraries.rofl.md#born_of), [does](js-libraries.rofl.md#does), [rd_t](js-libraries.rofl.md#rd_t), [same](js-libraries.rofl.md#same), [x_cb](js-libraries.rofl.md#x_cb)
- from js-named-calls: [enters](js-named-calls.rofl.md#enters), [jobs](js-named-calls.rofl.md#jobs), [param](js-named-calls.rofl.md#param), [takes](js-named-calls.rofl.md#takes)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class)
- from js-text: [dropped](js-text.rofl.md#dropped), [is_fn](js-text.rofl.md#is_fn), [keyed_set](js-text.rofl.md#keyed_set), [ret](js-text.rofl.md#ret), [setter](js-text.rofl.md#setter), [stored_at](js-text.rofl.md#stored_at), [x_async](js-text.rofl.md#x_async), [x_await](js-text.rofl.md#x_await), [x_catch](js-text.rofl.md#x_catch), [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_fn](js-text.rofl.md#x_fn), [x_gen](js-text.rofl.md#x_gen), [x_iter](js-text.rofl.md#x_iter), [x_nargs](js-text.rofl.md#x_nargs), [x_refuse](js-text.rofl.md#x_refuse), [x_ret](js-text.rofl.md#x_ret), [x_then](js-text.rofl.md#x_then), [x_throw](js-text.rofl.md#x_throw), [x_try](js-text.rofl.md#x_try), [x_use](js-text.rofl.md#x_use)
- from js-walk: [above_said](js-walk.rofl.md#above_said), [hruns](js-walk.rofl.md#hruns), [inner](js-walk.rofl.md#inner), [j_at](js-walk.rofl.md#j_at), [j_full](js-walk.rofl.md#j_full), [j_tok](js-walk.rofl.md#j_tok), [of_own](js-walk.rofl.md#of_own), [out](js-walk.rofl.md#out), [src](js-walk.rofl.md#src), [tok_b](js-walk.rofl.md#tok_b)

`does`(X, N) either:

1. if [`x_await`](js-text.rofl.md#x_await)(Y, X) and N is wait(Y);
2. if [`k_catch`](#k_catch)(M), [`x_then`](js-text.rofl.md#x_then)(M, X, something), and N is wait(M).

> WHERE AN ERROR GOES NEXT, one step: `up(N, F)`: what leaves F comes to N, the function around the place that ran it, or
> the try around that place. The whole way is `ends` (js-answers.rofl).

`tried`(X), in the walk if [`x_try`](js-text.rofl.md#x_try)(X, something).

<a id="sync"></a>`sync`(F) either:

1. if all of:
   - [`is_fn`](js-text.rofl.md#is_fn)(F);
   - unless [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
2. if [`cls`](js-prototypes.rofl.md#cls)(F).

> `this[key] = v`, the key not known: any setter of the class may be the one run

<a id="sets"></a>`sets`(N, S) if all of:
  - [`keyed_set`](js-text.rofl.md#keyed_set)(N, T);
  - [`in_class`](js-prototypes.rofl.md#in_class)(T, CD);
  - [`above_said`](js-walk.rofl.md#above_said)(CD, X);
  - [`field`](js-prototypes.rofl.md#field)(X, something, S);
  - [`setter`](js-text.rofl.md#setter)(S).

`arg`(N, 0, V) if [`keyed_set`](js-text.rofl.md#keyed_set)(N, something) and [`stored_at`](js-text.rofl.md#stored_at)(N, V).

> a generator does nothing where it is called: its body runs where its elements are asked for

`does`(X, iter(L)) if [`x_iter`](js-text.rofl.md#x_iter)(L, X).

`free`(iter(L)) if [`x_iter`](js-text.rofl.md#x_iter)(L, something).

<a id="iters"></a>`iters`(T) either:

1. if [`tok`](#tok)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, iter(something));
2. if [`tok`](#tok)(T), [`jobs`](js-named-calls.rofl.md#jobs)(T, U), and [`iters`](#iters)(U).

<a id="drawn"></a>`drawn`(F, T) if [`out`](js-walk.rofl.md#out)(F, T), [`x_gen`](js-text.rofl.md#x_gen)(F), and [`iters`](#iters)(T).

`drawn`(F, U) if [`drawn`](#drawn)(F, T), [`jobs`](js-named-calls.rofl.md#jobs)(T, U), and [`iters`](#iters)(U).

`born_of`(F, L) either:

1. if [`drawn`](#drawn)(F, T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, iter(L));
2. if [`out`](js-walk.rofl.md#out)(F, iter(L)) and [`x_gen`](js-text.rofl.md#x_gen)(F).

<a id="lands_at"></a>`lands_at`(L, T) either:

1. if [`x_iter`](js-text.rofl.md#x_iter)(L, something) and [`x_try`](js-text.rofl.md#x_try)(L, T);
2. if all of:
   - [`x_iter`](js-text.rofl.md#x_iter)(L, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(L, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(L) in the walk.

<a id="comes"></a>`comes`(X, F) either:

1. if all of:
   - [`enters`](js-named-calls.rofl.md#enters)(X, F);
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

> `reject(e)` in the executor of the promise born at C, and `Promise.reject(e)`, start at the promise

`starts`(R, C) either:

1. if [`settles`](#settles)(R, C, 1);
2. if [`x_refuse`](js-text.rofl.md#x_refuse)(R) and C is R.

<a id="refuses"></a>`refuses`(C) either:

1. if [`settles`](#settles)(something, C, 1);
2. if [`x_refuse`](js-text.rofl.md#x_refuse)(C).

> a promise nobody takes: the call stands alone as a statement

`rejects`(drop(X), F) if all of:
  - [`dropped`](js-text.rofl.md#dropped)(X);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - [`x_async`](js-text.rofl.md#x_async)(F).

`does`(X, N) either:

1. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - [`sync`](#sync)(F);
   - [`ret`](js-text.rofl.md#ret)(F, something);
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

1. if [`does`](js-libraries.rofl.md#does)(C, wait(A)) and [`callee`](js-jsx.rofl.md#callee)(C, something);
2. if [`inner`](js-walk.rofl.md#inner)(C, something, wait(A));
3. if [`does`](js-libraries.rofl.md#does)(C, wait(A)) and [`x_exec`](js-text.rofl.md#x_exec)(C, something);
4. if [`does`](js-libraries.rofl.md#does)(C, wait(A)) and [`x_then`](js-text.rofl.md#x_then)(C, something, something);
5. if [`does`](js-libraries.rofl.md#does)(C, wait(A)) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

`born_of`(F, X) if [`out`](js-walk.rofl.md#out)(F, wait(X)) and [`x_async`](js-text.rofl.md#x_async)(F).

> `return this.read(..)`: which function it is the call says, whatever the object

`does`(E, wait(A)) if all of:
  - [`out`](js-walk.rofl.md#out)(F, wait(A));
  - [`src`](js-walk.rofl.md#src)(ret(F), E);
  - [`callee`](js-jsx.rofl.md#callee)(E, N);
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

`does`(X, N) either:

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

`does`(R, N) either:

1. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does`](js-libraries.rofl.md#does)(M, run(C));
   - N is run(C);
2. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does`](js-libraries.rofl.md#does)(M, at(K, J));
   - N is at(K, J);
3. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does`](js-libraries.rofl.md#does)(M, back(J));
   - N is back(J);
4. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does`](js-libraries.rofl.md#does)(M, put(K, V));
   - N is put(K, V);
5. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does`](js-libraries.rofl.md#does)(M, what(A));
   - N is what(A);
6. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does`](js-libraries.rofl.md#does)(M, T);
   - [`tok`](#tok)(T);
   - N is val(T).

<a id="val"></a>`val`(T) if all of:
  - [`kept_value`](#kept_value)(M, something);
  - [`does`](js-libraries.rofl.md#does)(M, T);
  - [`tok`](#tok)(T).

`val`(U) if [`val`](#val)(T) and [`j_tok`](js-walk.rofl.md#j_tok)(T, U).

<a id="tok"></a>`tok`(val(T)) if [`val`](#val)(T).

`jobs`(N, E) either:

1. if [`val`](#val)(T), [`j_tok`](js-walk.rofl.md#j_tok)(T, U), N is val(T), and E is val(U);
2. if [`val`](#val)(T), [`jobs`](js-named-calls.rofl.md#jobs)(T, run(C)), N is val(T), and E is run(C);
3. if all of:
   - [`val`](#val)(T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, at(K, J));
   - N is val(T);
   - E is at(K, J);
4. if all of:
   - [`val`](#val)(T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, back(J));
   - N is val(T);
   - E is back(J);
5. if all of:
   - [`val`](#val)(T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, put(K, V));
   - N is val(T);
   - E is put(K, V);
6. if all of:
   - [`val`](#val)(T);
   - [`jobs`](js-named-calls.rofl.md#jobs)(T, what(A));
   - N is val(T);
   - E is what(A).

> all of a list

`jobs`(all(X), wait(X)) if [`waited`](#waited)(C, X) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

`does`(X, N) either:

1. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K differs from "resolve";
   - [`arg`](js-jsx.rofl.md#arg)(C, 0, X);
   - N is at(`each`, all(Y));
2. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K is "resolve";
   - [`arg`](js-jsx.rofl.md#arg)(C, 0, X);
   - N is wait(Y).

<a id="each_waited"></a>`each_waited`(C, X) either:

1. if [`does`](js-libraries.rofl.md#does)(C, at(`each`, all(A))) and [`callee`](js-jsx.rofl.md#callee)(C, something);
2. if [`inner`](js-walk.rofl.md#inner)(C, something, at(`each`, all(A))).

`does`(X, wait(Y)) if all of:
  - [`each_waited`](#each_waited)(C, Y);
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, H);
  - [`x_ret`](js-text.rofl.md#x_ret)(H, X).

> `new Promise((resolve, reject) => ..)`: a use N of its parameter K, wherever it is run

<a id="settler"></a>`settler`(N, C, K) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
  - [`hruns`](js-walk.rofl.md#hruns)(C, 0, E);
  - [`param`](js-named-calls.rofl.md#param)(N, E, K).

<a id="settles"></a>`settles`(R, C, K) if [`settler`](#settler)(N, C, K) and [`does`](js-libraries.rofl.md#does)(N, run(R)).

`does`(X, wait(Y)) if all of:
  - [`waited`](#waited)(C, Y);
  - [`settles`](#settles)(R, C, 0);
  - [`arg`](js-jsx.rofl.md#arg)(R, 0, X).

> what it is rejected with is what a handler or a catch was given

<a id="says"></a>`says`(R, C, X) if [`settles`](#settles)(R, C, 1) and [`arg`](js-jsx.rofl.md#arg)(R, 0, X).

`says`(R, C, Y) if [`says`](#says)(R, C, X) and [`takes`](js-named-calls.rofl.md#takes)(X, Y).

<a id="passed"></a>`passed`(T, Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`says`](#says)(something, C, X);
  - [`x_use`](js-text.rofl.md#x_use)(X, P);
  - [`x_catch`](js-text.rofl.md#x_catch)(T, P).

<a id="on_reject"></a>`on_reject`(M, X, N) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "catch", and N is 0;
2. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "then", and N is 1.

`does`(X, Y) either:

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
   - [`does`](js-libraries.rofl.md#does)(N, hrun(M, I));
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z).

> a wait that goes through a function asked once: `w(T)` stands for all who wait there

<a id="waits"></a>`waits`(T) if [`w_in`](#w_in)(T, something).

<a id="w_in"></a>`w_in`(T, wait(A)) if [`tok_b`](js-walk.rofl.md#tok_b)(T) and [`jobs`](js-named-calls.rofl.md#jobs)(T, wait(A)).

`w_in`(T, U) if all of:
  - [`tok_b`](js-walk.rofl.md#tok_b)(T);
  - [`jobs`](js-named-calls.rofl.md#jobs)(T, U);
  - [`waits`](#waits)(U).

`w_in`(rd(T, K), wait(A)) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - [`j_at`](js-walk.rofl.md#j_at)(T, K, X);
  - [`jobs`](js-named-calls.rofl.md#jobs)(X, wait(A)).

`w_in`(rd(T, K), U) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - [`j_at`](js-walk.rofl.md#j_at)(T, K, X);
  - [`jobs`](js-named-calls.rofl.md#jobs)(X, U);
  - [`waits`](#waits)(U).

`w_in`(rd(T, K), rd(U, K)) if [`wait_step`](#wait_step)(T, K, U).

<a id="wait_at"></a>`wait_at`(T, K) either:

1. if [`rd_t`](js-libraries.rofl.md#rd_t)(rd(T, K)) and [`wait_k`](#wait_k)(T, K);
2. if [`wait_step`](#wait_step)(something, K, T).

<a id="wait_step"></a>`wait_step`(T, K, U) if all of:
  - [`j_full`](js-walk.rofl.md#j_full)(T, U);
  - [`wait_k`](#wait_k)(U, K);
  - [`wait_at`](#wait_at)(T, K).

`waits`(rd(T, K)) if [`wait_at`](#wait_at)(T, K).

<a id="wait_k"></a>`wait_k`(T, K) either:

1. if [`j_at`](js-walk.rofl.md#j_at)(T, K, X) and [`jobs`](js-named-calls.rofl.md#jobs)(X, wait(something));
2. if all of:
   - [`j_at`](js-walk.rofl.md#j_at)(T, K, X);
   - [`jobs`](js-named-calls.rofl.md#jobs)(X, U);
   - [`waits`](#waits)(U);
3. if [`j_full`](js-walk.rofl.md#j_full)(T, U) and [`wait_k`](#wait_k)(U, K).

`waited`(C, N) either:

1. if all of:
   - [`does`](js-libraries.rofl.md#does)(C, T);
   - [`waits`](#waits)(T);
   - [`callee`](js-jsx.rofl.md#callee)(C, something);
   - N is w(T);
2. if [`inner`](js-walk.rofl.md#inner)(C, something, T), [`waits`](#waits)(T), and N is w(T);
3. if all of:
   - [`does`](js-libraries.rofl.md#does)(C, T);
   - [`waits`](#waits)(T);
   - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
   - N is w(T).

`born_of`(F, w(T)) if all of:
  - [`out`](js-walk.rofl.md#out)(F, T);
  - [`waits`](#waits)(T);
  - [`x_async`](js-text.rofl.md#x_async)(F).

> `read() { return this.get() }`: only the wait goes on by the class; the rest of what is done with the result goes by the object

`does`(E, wait(w(T))) if all of:
  - [`out`](js-walk.rofl.md#out)(F, T);
  - [`waits`](#waits)(T);
  - [`src`](js-walk.rofl.md#src)(ret(F), E);
  - [`callee`](js-jsx.rofl.md#callee)(E, N);
  - [`of_own`](js-walk.rofl.md#of_own)(N).

`up`(N, E), in the walk either:

1. if [`w_in`](#w_in)(T, wait(X)), [`lands_at`](#lands_at)(X, N), and E is w(T);
2. if [`w_in`](#w_in)(T, U), [`waits`](#waits)(U), N is w(U), and E is w(T);
3. if [`w_in`](#w_in)(T, wait(w(U))), N is w(U), and E is w(T);
4. if [`rejects`](#rejects)(w(T), E) and N is w(T).

`born`(N) if [`settler`](#settler)(N, something, something).

