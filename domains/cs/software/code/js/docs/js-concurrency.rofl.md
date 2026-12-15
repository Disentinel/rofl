---
world: js-concurrency
books: code, effect, error, flow, main, task, tree, value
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
>   race[task](W, A)          W writes a value another task may write, from what was read of it before the await A:
>                             a task that ran during A wrote in vain (`x += await f()`, `if (!c) c = await f()`)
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

- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back), [resolves](js-callgraph.rofl.md#resolves)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body)
- from js-controlflow, in the execution: [suspends](js-controlflow.rofl.md#suspends)
- from js-dataflow, in the code: [cw_binder](js-dataflow.rofl.md#cw_binder), [var_decl](js-dataflow.rofl.md#var_decl)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [bhome](js-dataflow.rofl.md#bhome), [home_of](js-dataflow.rofl.md#home_of), [node_of](js-dataflow.rofl.md#node_of), [read_of](js-dataflow.rofl.md#read_of), [selects](js-dataflow.rofl.md#selects), [write_of](js-dataflow.rofl.md#write_of)
- from js-errors, in the error: [io_call](js-errors.rofl.md#io_call), [promise_call](js-errors.rofl.md#promise_call), [sync_io](js-errors.rofl.md#sync_io), [takes_fn](js-errors.rofl.md#takes_fn)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
- from outside these files, in the type:
  - <a id="binary"></a>`binary`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="binds"></a>`binds`
  - <a id="discards"></a>`discards`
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

<a id="thread"></a>`thread`(C) if [`call_effect`](js-api-effects.rofl.md#call_effect)(C, `thread_start`).

> A PROMISE: a call of an async function, a chain of `.then`/`.catch`/`.finally`, `new Promise` and its statics, an
> outside call that waits on the world and takes no callback (`fs.promises.writeFile`, `fetch`)

<a id="promise"></a>`promise`(C) either:

1. if a call C [resolves to](js-callgraph.rofl.md#resolves) G and G [is async](js-controlflow.rofl.md#async_body);
2. if [`promise_call`](js-errors.rofl.md#promise_call)(C, something, something);
3. if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at some key;
4. if all of:
   - [`io_call`](js-errors.rofl.md#io_call)(C);
   - unless [`sync_io`](js-errors.rofl.md#sync_io)(C);
   - unless [`takes_fn`](js-errors.rofl.md#takes_fn)(C).

> a chain that ends in a handler (`.catch(f)`, `.then(f, g)`) is waited for by the handler

<a id="handled"></a>`handled`(X) either:

1. if [`promise_call`](js-errors.rofl.md#promise_call)(X, something, "catch");
2. if [`promise_call`](js-errors.rofl.md#promise_call)(X, something, "then") and [`arg_count`](js-surface.rofl.md#arg_count)(X, 2).

<a id="floating"></a>`floating`(X) if all of:
  - [`promise`](#promise)(X);
  - [`discards`](#discards)(something, X);
  - unless [`handled`](#handled)(X).

> A RACE: in the task F, a binding that lives outside F is read, F waits, and then writes it

<a id="outside"></a>`outside`(D, F) if all of:
  - [`write_of`](js-dataflow.rofl.md#write_of)(D, W);
  - [`home_of`](js-dataflow.rofl.md#home_of)(W, F);
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(D, F).

<a id="waits_in"></a>`waits_in`(X, F, L) if [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value and [`at`](#at)(X, something, L).

> a read is a name read for its value: the target of `x = v` names the place and reads nothing

<a id="read_before"></a>`read_before`(D, F, X) if all of:
  - [`outside`](#outside)(D, F);
  - [`read_of`](js-dataflow.rofl.md#read_of)(D, R);
  - [`home_of`](js-dataflow.rofl.md#home_of)(R, F);
  - [`at`](#at)(R, something, LR);
  - [`waits_in`](#waits_in)(X, F, LA);
  - LR < LA;
  - unless [`assign`](#assign)(something, R, something).

<a id="race"></a>`race`(W, X) either:

1. if all of:
   - [`read_before`](#read_before)(D, F, X);
   - [`write_of`](js-dataflow.rofl.md#write_of)(D, W);
   - [`home_of`](js-dataflow.rofl.md#home_of)(W, F);
   - [`at`](#at)(W, something, LW);
   - [`waits_in`](#waits_in)(X, F, LA);
   - LA < LW;
2. if all of:
   - [`read_before`](#read_before)(D, F, X);
   - [`write_of`](js-dataflow.rofl.md#write_of)(D, W);
   - [`inside`](#inside)(W, X).

> `x = x + await f()`: the left operand is read before the right one waits

<a id="inline_wait"></a>`inline_wait`(D, L, X, W) either:

1. if all of:
   - [`outside`](#outside)(D, F);
   - [`write_of`](js-dataflow.rofl.md#write_of)(D, W);
   - [`home_of`](js-dataflow.rofl.md#home_of)(W, F);
   - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
   - [`inside`](#inside)(W, X);
   - [`binary`](#binary)(N, something, L, X) in the value;
   - [`inside`](#inside)(W, N);
2. if all of:
   - [`outside`](#outside)(D, F);
   - [`write_of`](js-dataflow.rofl.md#write_of)(D, W);
   - [`home_of`](js-dataflow.rofl.md#home_of)(W, F);
   - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
   - [`inside`](#inside)(W, X);
   - [`binary`](#binary)(N, something, L, Rt) in the value;
   - [`inside`](#inside)(Rt, X);
   - [`inside`](#inside)(W, N).

`race`(W, X) either:

1. if [`inline_wait`](#inline_wait)(D, L, X, W) and [`read_of`](js-dataflow.rofl.md#read_of)(D, L);
2. if all of:
   - [`inline_wait`](#inline_wait)(D, L, X, W);
   - [`read_of`](js-dataflow.rofl.md#read_of)(D, R);
   - [`inside`](#inside)(L, R);
3. if all of:
   - [`cw_binder`](js-dataflow.rofl.md#cw_binder)(W, D);
   - [`outside`](#outside)(D, F);
   - [`home_of`](js-dataflow.rofl.md#home_of)(W, F);
   - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
   - [`inside`](#inside)(W, X).

> A LOOP THAT WAITS: an await in the body of a loop of the same function, unless what it gives goes to a binding the
> next turn reads (it is declared outside the loop)

<a id="loop_wait"></a>`loop_wait`(X, L) if all of:
  - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
  - [`repeats`](#repeats)(L, B);
  - [`inside`](#inside)(B, X);
  - [`home_of`](js-dataflow.rofl.md#home_of)(L, F);
  - unless [`carried`](#carried)(X, L).

<a id="carried"></a>`carried`(X, L) if all of:
  - [`repeats`](#repeats)(L, B);
  - [`inside`](#inside)(B, X);
  - [`suspends`](js-controlflow.rofl.md#suspends)(X, something, `later`) in the value;
  - [`write_of`](js-dataflow.rofl.md#write_of)(D, W);
  - [`inside`](#inside)(W, X);
  - unless [`inside`](#inside)(L, D).

> TWO AWAITS IN A ROW: a step declares what an await gives (`const x = await f()`), the next step awaits too and
> reads none of the names the first declared

<a id="kept_await"></a>`kept_await`(S, X) if all of:
  - [`suspends`](js-controlflow.rofl.md#suspends)(X, F, `later`) in the value;
  - [`var_decl`](js-dataflow.rofl.md#var_decl)(D);
  - [`assign`](#assign)(D, something, X);
  - [`inside`](#inside)(S, D);
  - [`nth`](#nth)(something, something, S);
  - [`home_of`](js-dataflow.rofl.md#home_of)(S, F).

<a id="gives_name"></a>`gives_name`(S, Name) if all of:
  - [`kept_await`](#kept_await)(S, something);
  - [`inside`](#inside)(S, B);
  - [`binds`](#binds)(B, Name).

<a id="next_await"></a>`next_await`(S, T, B) if all of:
  - [`kept_await`](#kept_await)(S, something);
  - [`nth`](#nth)(Q, I, S);
  - [`nth`](#nth)(Q, J, T);
  - J is I + 1;
  - [`suspends`](js-controlflow.rofl.md#suspends)(B, F, `later`) in the value;
  - [`inside`](#inside)(T, B);
  - [`home_of`](js-dataflow.rofl.md#home_of)(T, F).

<a id="reads_given"></a>`reads_given`(S, T) if all of:
  - [`next_await`](#next_await)(S, T, something);
  - [`gives_name`](#gives_name)(S, Name);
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
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
   - F [is async](js-controlflow.rofl.md#async_body).

> SHARED: what a task reads or writes of a binding outside it

<a id="touches"></a>`touches`(F, D, N) either:

1. if [`task`](#task)(F, something), [`outside`](#outside)(D, F), and N is `write`;
2. if all of:
   - [`task`](#task)(F, something);
   - [`read_of`](js-dataflow.rofl.md#read_of)(D, R);
   - [`home_of`](js-dataflow.rofl.md#home_of)(R, F);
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

