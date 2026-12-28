---
world: js-concurrency
books: code, effect, error, flow, main, race, task, tree, value
default: task
---

# js-concurrency

> js-concurrency.rofl — WHAT RUNS APART, AND WHAT TWO OF THEM SHARE. JavaScript runs one turn at a time, so two tasks
> meet only where one waits: an `await` hands the turn to whatever else is ready, and a callback of a timer, an
> emitter or a promise runs in a turn of its own. Each call of an async function is a task: it runs until its first
> await, and the rest runs later, between other tasks. A worker runs beside them in a thread of its own. What the
> model answers:
> 
>   task[task](F, How)        F runs as a task of its own: async (each call), microtask (a promise's callback,
>                             queueMicrotask, nextTick), macrotask (a timer), io (a callback of an outside call)
>   thread[task](C)           C starts code that runs beside this one (`new Worker`)
>   floating[task](X)         the promise X is dropped: nobody waits for it, what follows runs before it is done
>   race_at[race](W, A)       W writes a value another task may write, and the task read it before the await A
>                             (`x += await f()`, `if (!c) c = await f()`), with the other roles of
>                             ../../concurrency/races.rofl, which says race, race_kind, acts_twice and harms from them:
>                             feeds (the read is in the value, or in the value of a binding the value reads), anew
>                             (`x += ...`, or the value reads the binding again), guard (the condition the write executes
>                             on, or one that returns before the await, reads the binding: `<`, `>`, `<=`, `>=` ask a
>                             value, `==`/`!=` too unless the other side is null or undefined, anything else asks done),
>                             work (the awaited call's effect, a library call's own or the function's it resolves to)
>   loop_wait[task](A, L)     the await A waits on every turn of the loop L, and no turn needs what the last gave:
>                             the turns could run together
>   serial[task](A, B)        the await B comes right after the await A and uses nothing A's step gave: the two
>                             could be one `Promise.all`
>   detached[task](F, C)      the async F is run by C, which does not wait for its promise (`forEach`, `filter`,
>                             a timer): F's work and its failure belong to nobody
>   shared[task](D, F)        the binding D is touched by the task F and written by another task, or written by F and
>                             touched by another
> 
> A value is shared when it lives outside the function that touches it (a module's `let`, a closure's): the
> function's own bindings are new on every call. The order of a read, an await and a write is their lines, and a
> write whose value holds the await (`x = x + await f()`, `x += await f()`) reads before it waits. Not followed: the
> fields of `this` and of objects, callbacks of emitters (no row says when `on` calls back), a sync helper that
> touches shared state for the task that calls it.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-answers, in the effect: [effect_of](js-answers.rofl.md#effect_of)
- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-bundles, in the walk: [gives_name](js-bundles.rofl.md#gives_name)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body)
- from js-controlflow, in the execution: [suspends](js-controlflow.rofl.md#suspends)
- from js-dataflow, in the code: [cw_binder](js-dataflow.rofl.md#cw_binder), [var_decl](js-dataflow.rofl.md#var_decl)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [bhome](js-dataflow.rofl.md#bhome), [home_of](js-dataflow.rofl.md#home_of), [node_of](js-dataflow.rofl.md#node_of), [read_of](js-dataflow.rofl.md#read_of), [selects](js-dataflow.rofl.md#selects), [write_of](js-dataflow.rofl.md#write_of)
- from js-errors, in the error: [io_promise](js-errors.rofl.md#io_promise), [promise_call](js-errors.rofl.md#promise_call)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="discards"></a>`discards`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="literal"></a>`literal`
  - <a id="ref"></a>`ref`
  - <a id="repeats"></a>`repeats`

`imports` lists:

| book | book |
|---|---|
| `task` | `value` |
| `task` | `code` |
| `task` | `flow` |
| `task` | `tree` |
| `task` | `effect` |
| `task` | `error` |
| `main` | `task` |
| `race` | `task` |
| `race` | `flow` |
| `race` | `value` |
| `race` | `tree` |
| `race` | `code` |
| `race` | `effect` |
| `race` | `main` |
| `main` | `race` |

> WHEN A CALLBACK RUNS: the host's callers that run it later, by the turn they run it in

`task_turn` lists:

| arg 1 | arg 2 |
|---|---|
| `promise` | `microtask` |
| "queueMicrotask" | `microtask` |
| "process" | `microtask` |
| "setTimeout" | `macrotask` |
| "setInterval" | `macrotask` |
| "setImmediate" | `macrotask` |

Declared as facts:

- <a id="task_turn"></a>`task_turn` — rows in this file
- <a id="task_drops"></a>`task_drops` — rows in this file

> the callers that run a callback at once and throw away what it gives: an async callback's promise is lost there

`task_drops` includes "forEach", "filter", "some", "every", "find", "findIndex", "findLast", "findLastIndex", "sort", "toSorted".

> THE TASKS

<a id="task"></a>`task`(F, N) either:

1. if F [is async](js-controlflow.rofl.md#async_body) and N is `async`;
2. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F `later`;
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at some key;
   - [`task_turn`](#task_turn)(O, N);
3. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F `later`;
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at some key;
   - N is `io`;
   - unless [`task_turn`](#task_turn)(O, something).

<a id="thread"></a>`thread`(C) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `thread_start`.

> A PROMISE: a call of an async function, a chain of `.then`/`.catch`/`.finally`, `new Promise` and its statics, an
> outside call that waits on the world and takes no callback (`fs.promises.writeFile`, `fetch`)

<a id="promise"></a>`promise`(C) either:

1. if an invocation C [may run](js-answers.rofl.md#may_run) G and G [is async](js-controlflow.rofl.md#async_body);
2. if [`promise_call`](js-errors.rofl.md#promise_call)(C, something, something);
3. if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at some key;
4. if [`io_promise`](js-errors.rofl.md#io_promise)(C).

> a chain that ends in a handler (`.catch(f)`, `.then(f, g)`) is waited for by the handler

<a id="handled"></a>`handled`(X) either:

1. if [`promise_call`](js-errors.rofl.md#promise_call)(X, something, "catch");
2. if [`promise_call`](js-errors.rofl.md#promise_call)(X, something, "then") and X [has the number of arguments](js-surface.rofl.md#arg_count) 2.

<a id="floating"></a>`floating`(X) if all of:
  - [`promise`](#promise)(X);
  - [`discards`](#discards)(something, X);
  - unless [`handled`](#handled)(X).

> A RACE: in the task F, a binding that lives outside F is read, F waits, and then writes it

<a id="outside"></a>`outside`(D, F) if all of:
  - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
  - W [stands in the function](js-dataflow.rofl.md#home_of) F;
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(D, F).

<a id="waits_in"></a>`waits_in`(X, F, L) if [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value and [`at`](#at)(X, something, L).

> a read is a name read for its value: the target of `x = v` names the place and reads nothing

<a id="read_before"></a>`read_before`(D, F, X) if all of:
  - [`outside`](#outside)(D, F);
  - a node D [is read at](js-dataflow.rofl.md#read_of) a node R;
  - R [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`at`](#at)(R, something, LR);
  - [`waits_in`](#waits_in)(X, F, LA);
  - LR < LA;
  - unless [`assign`](#assign)(something, R, something).

In the race:

<a id="race_at"></a>`race_at`(W, X) either:

1. if all of:
   - [`read_before`](#read_before)(D, F, X);
   - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
   - W [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`at`](#at)(W, something, LW);
   - [`waits_in`](#waits_in)(X, F, LA);
   - LA < LW;
2. if all of:
   - [`read_before`](#read_before)(D, F, X);
   - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
   - [`inside`](#inside)(W, X).

> `x = x + await f()`: the left operand is read before the right one waits

In the task:

<a id="inline_wait"></a>`inline_wait`(D, L, X, W) either:

1. if all of:
   - [`outside`](#outside)(D, F);
   - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
   - W [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
   - [`inside`](#inside)(W, X);
   - [`binary`](#binary)(N, something, L, X);
   - [`inside`](#inside)(W, N);
2. if all of:
   - [`outside`](#outside)(D, F);
   - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
   - W [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
   - [`inside`](#inside)(W, X);
   - [`binary`](#binary)(N, something, L, Rt);
   - [`inside`](#inside)(Rt, X);
   - [`inside`](#inside)(W, N).

In the race:

`race_at`(W, X) either:

1. if [`inline_wait`](#inline_wait)(D, L, X, W) and a node D [is read at](js-dataflow.rofl.md#read_of) a node L;
2. if all of:
   - [`inline_wait`](#inline_wait)(D, L, X, W);
   - a node D [is read at](js-dataflow.rofl.md#read_of) a node R;
   - [`inside`](#inside)(L, R);
3. if all of:
   - [`cw_binder`](js-dataflow.rofl.md#cw_binder)(W, D);
   - [`outside`](#outside)(D, F);
   - W [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
   - [`inside`](#inside)(W, X).

> WHAT A RACE COSTS: the roles of ../../concurrency/races.rofl

In the task:

<a id="race_on"></a>`race_on`(W, D, F) if all of:
  - [`race_at`](#race_at)(W, something);
  - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
  - W [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`outside`](#outside)(D, F).

<a id="in_value"></a>`in_value`(W, V) if all of:
  - [`race_on`](#race_on)(W, something, something);
  - [`assign`](#assign)(W, something, V);
  - V differs from W.

`in_value`(W, N) if [`in_value`](#in_value)(W, V) and [`inside`](#inside)(V, N).

In the race:

<a id="feeds"></a>`feeds`(W) either:

1. if [`race_at`](#race_at)(W, X), [`assign`](#assign)(W, something, W), and [`inside`](#inside)(W, X);
2. if [`self_read`](#self_read)(W).

<a id="self_read"></a>`self_read`(W) if all of:
  - [`race_on`](#race_on)(W, D, something);
  - a node D [is read at](js-dataflow.rofl.md#read_of) a node R;
  - [`in_value`](#in_value)(W, R).

`feeds`(W) if all of:
  - [`race_on`](#race_on)(W, D, F);
  - a node D [is read at](js-dataflow.rofl.md#read_of) a node R;
  - R [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`assign`](#assign)(X, T, V);
  - [`local_init`](#local_init)(V, R);
  - [`binds`](js-walk.rofl.md#binds)(T, Name) in the value;
  - a node X [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`in_value`](#in_value)(W, R2);
  - [`ref`](#ref)(R2, Name).

In the task:

<a id="local_init"></a>`local_init`(V, N) either:

1. if all of:
   - [`race_on`](#race_on)(something, D, something);
   - a node D [is read at](js-dataflow.rofl.md#read_of) a node V;
   - N is V;
2. if all of:
   - [`race_on`](#race_on)(something, D, something);
   - a node D [is read at](js-dataflow.rofl.md#read_of) N;
   - [`inside`](#inside)(V, N).

In the race:

<a id="anew"></a>`anew`(W) either:

1. if [`race_on`](#race_on)(W, something, something) and [`assign`](#assign)(W, something, W);
2. if [`self_read`](#self_read)(W).

> a condition that reads the binding: the write executes on it, or a return executes on it before the await

In the task:

<a id="cond_reads"></a>`cond_reads`(G, W) either:

1. if all of:
   - [`race_on`](#race_on)(W, D, F);
   - a node D [is read at](js-dataflow.rofl.md#read_of) a node R;
   - R [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`executes_if`](#executes_if)(something, G, something);
   - [`inside`](#inside)(G, R);
2. if all of:
   - [`race_on`](#race_on)(W, D, F);
   - a node D [is read at](js-dataflow.rofl.md#read_of) G;
   - G [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`executes_if`](#executes_if)(something, G, something).

<a id="guards"></a>`guards`(W, X, G) either:

1. if all of:
   - [`race_at`](#race_at)(W, X);
   - [`cond_reads`](#cond_reads)(G, W);
   - [`executes_if`](#executes_if)(N, G, something);
   - [`inside`](#inside)(N, W);
2. if all of:
   - [`race_at`](#race_at)(W, X);
   - [`cond_reads`](#cond_reads)(G, W);
   - [`executes_if`](#executes_if)(N, G, something);
   - [`exits`](#exits)(J, `return`);
   - [`inside`](#inside)(N, J);
   - [`at`](#at)(G, something, LG);
   - [`at`](#at)(X, something, LA);
   - LG < LA;
3. if all of:
   - [`race_at`](#race_at)(W, X);
   - [`cond_reads`](#cond_reads)(G, W);
   - [`executes_if`](#executes_if)(J, G, something);
   - [`exits`](#exits)(J, `return`);
   - [`at`](#at)(G, something, LG);
   - [`at`](#at)(X, something, LA);
   - LG < LA.

`value_cmp` includes "<", ">", "<=", ">=".

`eq_cmp` includes "==", "!=", "===", "!==".

<a id="value_test"></a>`value_test`(G) either:

1. if all of:
   - [`guards`](#guards)(something, something, G);
   - [`binary`](#binary)(G, Op, something, something);
   - [`value_cmp`](#value_cmp)(Op);
2. if all of:
   - [`guards`](#guards)(something, something, G);
   - [`binary`](#binary)(G, Op, L, R);
   - [`eq_cmp`](#eq_cmp)(Op);
   - unless [`literal`](#literal)(L, `null`);
   - unless [`ref`](#ref)(L, "undefined");
   - unless [`literal`](#literal)(R, `null`);
   - unless [`ref`](#ref)(R, "undefined").

In the race:

<a id="guard"></a>`guard`(W, X, N) either:

1. if [`guards`](#guards)(W, X, G), [`value_test`](#value_test)(G), and N is `value`;
2. if [`guards`](#guards)(W, X, G) and N is `done`, unless [`value_test`](#value_test)(G).

<a id="work"></a>`work`(Y, E) either:

1. if all of:
   - [`race_at`](#race_at)(something, Y);
   - [`awaits`](#awaits)(Y, X);
   - an invocation X [has the effect of its api](js-api-effects.rofl.md#call_effect) E;
2. if all of:
   - [`race_at`](#race_at)(something, Y);
   - [`awaits`](#awaits)(Y, X);
   - an invocation X [may run](js-answers.rofl.md#may_run) G;
   - [the effect](js-answers.rofl.md#effect_of) of G is an effect E.

Declared as facts:

- <a id="value_cmp"></a>`value_cmp` — rows in this file
- <a id="eq_cmp"></a>`eq_cmp` — rows in this file

> A LOOP THAT WAITS: an await in the body of a loop of the same function, unless what it gives goes to a binding the
> next turn reads (it is declared outside the loop)

In the task:

<a id="loop_wait"></a>`loop_wait`(X, L) if all of:
  - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
  - [`repeats`](#repeats)(L, B);
  - [`inside`](#inside)(B, X);
  - a node L [stands in the function](js-dataflow.rofl.md#home_of) F;
  - unless [`carried`](#carried)(X, L).

<a id="carried"></a>`carried`(X, L) if all of:
  - [`repeats`](#repeats)(L, B);
  - [`inside`](#inside)(B, X);
  - [`suspends`](js-controlflow.rofl.md#suspends)(X, something, `later`) in the value;
  - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
  - [`inside`](#inside)(W, X);
  - unless [`inside`](#inside)(L, D).

> TWO AWAITS IN A ROW: a step declares what an await gives (`const x = await f()`), the next step awaits too and
> reads none of the names the first declared

<a id="kept_await"></a>`kept_await`(S, X) if all of:
  - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
  - D [is a variable](js-dataflow.rofl.md#var_decl);
  - [`assign`](#assign)(D, something, X);
  - [`inside`](#inside)(S, D);
  - [`nth`](#nth)(something, something, S);
  - a node S [stands in the function](js-dataflow.rofl.md#home_of) F.

`gives_name`(S, Name), in the task if all of:
  - [`kept_await`](#kept_await)(S, something);
  - [`inside`](#inside)(S, B);
  - [`binds`](js-walk.rofl.md#binds)(B, Name) in the value.

<a id="next_await"></a>`next_await`(S, T, B) if all of:
  - [`kept_await`](#kept_await)(S, something);
  - [`nth`](#nth)(Q, I, S);
  - [`nth`](#nth)(Q, J, T);
  - J is I + 1;
  - [`suspends`](js-controlflow.rofl.md#suspends)(B, F, `later`) in the value;
  - [`inside`](#inside)(T, B);
  - a node T [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="reads_given"></a>`reads_given`(S, T) if all of:
  - [`next_await`](#next_await)(S, T, something);
  - [`gives_name`](js-bundles.rofl.md#gives_name)(S, Name) in the task;
  - [`inside`](#inside)(T, E);
  - [`ref`](#ref)(E, Name).

<a id="serial"></a>`serial`(X, B) if all of:
  - [`kept_await`](#kept_await)(S, X);
  - [`next_await`](#next_await)(S, T, B);
  - unless [`reads_given`](#reads_given)(S, T).

> AN ASYNC CALLBACK NOBODY WAITS FOR: run later by a timer or an outside call, or at once by a caller that drops
> what it gives; a promise's own callbacks are the chain's. The dropping callers go by the method's name alone: the
> receiver of `items.forEach(async ...)` is a parameter more often than a value the model knows as an array

<a id="detached"></a>`detached`(F, C) either:

1. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F `later`;
   - F [is async](js-controlflow.rofl.md#async_body);
   - unless [`promise_call`](js-errors.rofl.md#promise_call)(C, something, something);
2. if all of:
   - [the callee](js-callgraph.rofl.md#callee_of) of a call C [selects](js-dataflow.rofl.md#selects) Key;
   - [`task_drops`](#task_drops)(Key);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - X [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is async](js-controlflow.rofl.md#async_body).

> SHARED: what a task reads or writes of a binding outside it

<a id="touches"></a>`touches`(F, D, N) either:

1. if [`task`](#task)(F, something), [`outside`](#outside)(D, F), and N is `write`;
2. if all of:
   - [`task`](#task)(F, something);
   - D [is read at](js-dataflow.rofl.md#read_of) a node R;
   - R [stands in the function](js-dataflow.rofl.md#home_of) F;
   - N is `read`;
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(D, F).

<a id="shared"></a>`shared`(D, F) either:

1. if all of:
   - [`touches`](#touches)(F, D, something);
   - [`touches`](#touches)(G, D, `write`);
   - G differs from F;
2. if all of:
   - [`touches`](#touches)(F, D, `write`);
   - [`touches`](#touches)(G, D, something);
   - G differs from F.

