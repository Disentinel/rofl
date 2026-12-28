---
world: js-concurrency
books: code, effect, error, flow, main, race, task, tree, value, walk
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
>   floating_sometimes[task](X)  the same of a call that gives a promise at one end of its function and not at another
>   race_at[race](W, A)       W writes a value another task may write, and the task read it before the await A
>                             (`x += await f()`, `if (!c) c = await f()`), with the other roles of
>                             ../../concurrency/races.rofl, which says race, race_kind, acts_twice and harms from them:
>                             feeds (the read is in the value, or in the value of a binding the value reads), anew
>                             (`x += ...`, or the value reads the binding again), guard (the condition the write executes
>                             on, or one that returns before the await, reads the binding: `<`, `>`, `<=`, `>=` ask a
>                             value, `==`/`!=` too unless the other side is null or undefined, anything else asks done),
>                             work (the awaited call's effect, a library call's own or the function's it resolves to)
>                             A callback run in a later turn is a wait too, A the call that hands it on
>   stale_use[task](R, T, C)  the test T finds a place there, C hands on a function, and R in it uses the place with no
>                             second look, though another function writes it (`if (this.ws) setTimeout(() => this.ws.send())`)
>   stale_path[task](W, A)    A asks the disk about a path, and W changes the file of that path in a later turn
>                             (of a callback, or of a chain of promises)
>   stuck_flag[task](W, C, A) W raises a flag only the timer C takes down, and the turn of A drops the timer and leaves it up
>   port_let_go[task](R, C)   R uses behind the close C the port the server listened on: anybody may hold it by then
>   reads_unfilled[task](R, W) R reads at the end of one stream what W puts there from another the first feeds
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
> fields of `this` across an await (across a callback they are) and of other objects, a sync helper that touches shared
> state for the task that calls it, the order in which events come beyond the shapes above, and what a package not in the scan keeps.

Reads:

- from js-answers, in the code: [external_call](js-answers.rofl.md#external_call), [may_run](js-answers.rofl.md#may_run)
- from js-answers, in the effect: [effect_of](js-answers.rofl.md#effect_of)
- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-bundles, in the walk: [gives_name](js-bundles.rofl.md#gives_name)
- from js-callgraph, in the code: [call_site](js-callgraph.rofl.md#call_site), [call_spreads](js-callgraph.rofl.md#call_spreads), [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back), [fn_node](js-callgraph.rofl.md#fn_node), [resolves](js-callgraph.rofl.md#resolves)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body), [sync_body](js-controlflow.rofl.md#sync_body)
- from js-controlflow, in the execution: [suspends](js-controlflow.rofl.md#suspends)
- from js-dataflow, in the code: [assign_binder](js-dataflow.rofl.md#assign_binder), [bin_op](js-dataflow.rofl.md#bin_op), [cw_binder](js-dataflow.rofl.md#cw_binder), [dead_site](js-dataflow.rofl.md#dead_site), [logic_op](js-dataflow.rofl.md#logic_op), [obj_lit](js-dataflow.rofl.md#obj_lit), [sees_binder](js-dataflow.rofl.md#sees_binder), [un_op](js-dataflow.rofl.md#un_op), [var_decl](js-dataflow.rofl.md#var_decl)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [bhome](js-dataflow.rofl.md#bhome), [decl_value](js-dataflow.rofl.md#decl_value), [home_of](js-dataflow.rofl.md#home_of), [node_of](js-dataflow.rofl.md#node_of), [param_node](js-dataflow.rofl.md#param_node), [param_use](js-dataflow.rofl.md#param_use), [read_of](js-dataflow.rofl.md#read_of), [reassigned](js-dataflow.rofl.md#reassigned), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [write_of](js-dataflow.rofl.md#write_of)
- from js-errors, in the error: [io_promise](js-errors.rofl.md#io_promise), [promise_call](js-errors.rofl.md#promise_call)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-prototypes, in the walk: [fn_class](js-prototypes.rofl.md#fn_class), [in_class](js-prototypes.rofl.md#in_class)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [param_read](js-surface.rofl.md#param_read)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language, in the walk: [leaves_bare](js-walk-language.rofl.md#leaves_bare), [names_a_use](js-walk-language.rofl.md#names_a_use), [pair_held](js-walk-language.rofl.md#pair_held), [pair_of](js-walk-language.rofl.md#pair_of)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="construct"></a>`construct`
  - <a id="discards"></a>`discards`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="generator"></a>`generator`
  - <a id="key"></a>`key`
  - <a id="literal"></a>`literal`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="ref"></a>`ref`
  - <a id="repeats"></a>`repeats`
  - <a id="rest_params"></a>`rest_params`
  - <a id="this"></a>`this`
  - <a id="unary"></a>`unary`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="checked"></a>`checked`(W) if [`guards`](#guards)(W, something, something).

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
> (`xs.map(async f)` runs f and gives a list, and an object may have a `then` of its own that gives nothing)

<a id="promise"></a>`promise`(C) either:

1. if [`runs_itself`](#runs_itself)(C, G) and G [is async](js-controlflow.rofl.md#async_body);
2. if [`promise_call`](js-errors.rofl.md#promise_call)(C, something, something), unless [`own_method`](#own_method)(C).

<a id="runs_itself"></a>`runs_itself`(C, G) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) G;
  - unless C [calls back](js-callgraph.rofl.md#calls_back) G some when;
  - unless [`hands_over`](#hands_over)(C, G);
  - unless [`behind`](#behind)(C, G) in the walk.

<a id="hands_over"></a>`hands_over`(C, G) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) a node G;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - X [holds the node](js-dataflow.rofl.md#node_of) G.

<a id="own_method"></a>`own_method`(C) if all of:
  - [`promise_call`](js-errors.rofl.md#promise_call)(C, something, something);
  - [`runs_itself`](#runs_itself)(C, G);
  - [`at`](#at)(G, something, something);
  - unless [`hands_then_on`](#hands_then_on)(G).

<a id="hands_then_on"></a>`hands_then_on`(G) if [`promise_call`](js-errors.rofl.md#promise_call)(E, something, something) and G [returns](js-dataflow.rofl.md#returns) a node E.

`promise`(C) either:

1. if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at some key;
2. if [`io_promise`](js-errors.rofl.md#io_promise)(C).

> ..and a call of a function that is not async and gives a promise back: `return new Promise(..)`, `return load(p)`. One that
> comes to its promise by a test may be told to call back instead (`if (cb) { ..; return } return new Promise(..)`): it
> `wants_fn` at J, by itself or where it hands its own parameter on, and a call that may give it one is not said

`promise`(C) if [`runs_giver`](#runs_giver)(C, something), unless [`cb_passed_on`](#cb_passed_on)(C).

<a id="runs_giver"></a>`runs_giver`(C, G) if all of:
  - [`runs_itself`](#runs_itself)(C, G);
  - [`gives_promise`](#gives_promise)(G);
  - unless [`told_call_back`](#told_call_back)(C);
  - unless [`one_gives_none`](#one_gives_none)(C);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

> one of the functions C may run never gives one

<a id="one_gives_none"></a>`one_gives_none`(C) if all of:
  - [`runs_itself`](#runs_itself)(C, G);
  - G [runs its body at once](js-controlflow.rofl.md#sync_body);
  - unless [`may_give`](#may_give)(G).

<a id="may_give"></a>`may_give`(G) if G [returns](js-dataflow.rofl.md#returns) a node E, unless [`plain_value`](#plain_value)(E).

<a id="wants_one"></a>`wants_one`(G) either:

1. if [`wants_fn`](#wants_fn)(G, something);
2. if [`wants_fn_from`](#wants_fn_from)(G, something).

<a id="plain_value"></a>`plain_value`(E) either:

1. if some function [returns](js-dataflow.rofl.md#returns) a node E and [`literal`](#literal)(E, something);
2. if some function [returns](js-dataflow.rofl.md#returns) a node E and E [is an object literal](js-dataflow.rofl.md#obj_lit);
3. if some function [returns](js-dataflow.rofl.md#returns) a node E and [`array`](#array)(E);
4. if some function [returns](js-dataflow.rofl.md#returns) E and E is a [function](js-callgraph.rofl.md#fn_node);
5. if some function [returns](js-dataflow.rofl.md#returns) a node E and [`un_op`](js-dataflow.rofl.md#un_op)(E, something, something);
6. if some function [returns](js-dataflow.rofl.md#returns) a node E and [`bin_op`](js-dataflow.rofl.md#bin_op)(E, something, something, something);
7. if some function [returns](js-dataflow.rofl.md#returns) a node E and [`this`](#this)(E);
8. if all of:
   - some function [returns](js-dataflow.rofl.md#returns) a node E;
   - [`construct`](#construct)(E);
   - unless E [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at some key.

<a id="gives_promise"></a>`gives_promise`(G) if all of:
  - G [returns](js-dataflow.rofl.md#returns) a node E;
  - [`holds_promise`](#holds_promise)(E);
  - G [runs its body at once](js-controlflow.rofl.md#sync_body);
  - unless [`generator`](#generator)(G).

<a id="holds_promise"></a>`holds_promise`(E) either:

1. if all of:
   - [`promise`](#promise)(E);
   - unless [`handled`](#handled)(E);
   - unless [`runs_own`](#runs_own)(something, something, E);
2. if [`runs_giver`](#runs_giver)(E, something), unless [`runs_own`](#runs_own)(something, something, E);
3. if [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value and [`holds_promise`](#holds_promise)(X);
4. if [`passes`](js-fields.rofl.md#passes)(E, X) in the value and [`holds_promise`](#holds_promise)(X);
5. if all of:
   - [`own_binder`](#own_binder)(E, D);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
   - [`holds_promise`](#holds_promise)(X);
6. if all of:
   - [`own_binder`](#own_binder)(E, D);
   - W [is written into](js-dataflow.rofl.md#assign_binder) D;
   - [`assign`](#assign)(W, something, X);
   - [`holds_promise`](#holds_promise)(X);
7. if [`pair_held`](js-walk-language.rofl.md#pair_held)(something, E, "promise");
8. if all of:
   - [`pair_of`](js-walk-language.rofl.md#pair_of)(P, something);
   - [`pattern_prop`](#pattern_prop)(P, "promise", T);
   - [`names_a_use`](js-walk-language.rofl.md#names_a_use)(T, E).

> a name of the same function: a promise kept outside it is somebody else's to wait for

<a id="own_binder"></a>`own_binder`(E, D) if all of:
  - G [returns](js-dataflow.rofl.md#returns) a node E;
  - E [sees](js-dataflow.rofl.md#sees_binder) a node D;
  - G [is nearest to](#nearest_v) D.

> `invoke(fn) { return fn(this); }` gives what the function handed over gives, to each call by itself

`promise`(C) either:

1. if [`given_back`](#given_back)(C, F) and F [is async](js-controlflow.rofl.md#async_body);
2. if [`given_back`](#given_back)(C, F) and [`gives_promise`](#gives_promise)(F).

<a id="given_back"></a>`given_back`(C, a [function](js-callgraph.rofl.md#fn_node) F) if all of:
  - [`runs_itself`](#runs_itself)(C, G);
  - [`gives_back`](#gives_back)(G, J);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
  - X [holds the node](js-dataflow.rofl.md#node_of) F.

<a id="gives_back"></a>`gives_back`(G, J) either:

1. if [`ends_in`](#ends_in)(G, E) and [`runs_own`](#runs_own)(G, J, E);
2. if all of:
   - [`ends_in`](#ends_in)(G, E);
   - [`runs_itself`](#runs_itself)(E, H);
   - [`gives_back`](#gives_back)(H, I);
   - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - G [reads the parameter](js-surface.rofl.md#param_read) at J X.

<a id="runs_own"></a>`runs_own`(G, J, E) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(E, N) in the value;
  - G [reads the parameter](js-surface.rofl.md#param_read) at an index J a node N;
  - G [is nearest to](#nearest_v) a node E.

<a id="ends_in"></a>`ends_in`(G, E) if G [returns](js-dataflow.rofl.md#returns) a node E.

`ends_in`(G, X) if [`ends_in`](#ends_in)(G, E) and [`gives`/`passes`](js-walk-effects.rofl.md#gives)(E, X) in the value.

`ends_in`(G, X) if all of:
  - [`ends_in`](#ends_in)(G, E);
  - [`own_binder`](#own_binder)(E, D);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X.

> ..and G may end with a promise once and with something else another time (`if (a > 5) return wait(a); return a;`): the call
> C of it is `sometimes` one, said apart from those that always are

<a id="sometimes"></a>`sometimes`(C) if [`runs_giver`](#runs_giver)(C, G) and [`part_promise`](#part_promise)(G).

> (`app[name](..)` runs any method of app, `done(e)` any callback given, and one of them gives none)

`sometimes`(C) if all of:
  - [`promise`](#promise)(C);
  - [`runs_itself`](#runs_itself)(C, G);
  - [`gives_no_promise`](#gives_no_promise)(G);
  - unless [`given_back`](#given_back)(C, something);
  - unless [`promise_call`](js-errors.rofl.md#promise_call)(C, something, something).

<a id="gives_no_promise"></a>`gives_no_promise`(G) if all of:
  - G [runs its body at once](js-controlflow.rofl.md#sync_body);
  - unless [`gives_promise`](#gives_promise)(G);
  - unless [`gives_back`](#gives_back)(G, something).

<a id="part_promise"></a>`part_promise`(G) either:

1. if all of:
   - [`gives_promise`](#gives_promise)(G);
   - G [returns](js-dataflow.rofl.md#returns) a node E;
   - unless [`wants_one`](#wants_one)(G);
   - unless [`holds_promise`](#holds_promise)(E);
2. if all of:
   - [`gives_promise`](#gives_promise)(G);
   - G [returns](js-dataflow.rofl.md#returns) a node E;
   - [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
   - unless [`wants_one`](#wants_one)(G);
   - unless [`holds_promise`](#holds_promise)(X);
3. if all of:
   - [`gives_promise`](#gives_promise)(G);
   - [`leaves_bare`](js-walk-language.rofl.md#leaves_bare)(G);
   - unless [`wants_one`](#wants_one)(G);
4. if all of:
   - [`gives_promise`](#gives_promise)(G);
   - G [returns](js-dataflow.rofl.md#returns) a node E;
   - [`comes_sometimes`](#comes_sometimes)(E).

<a id="comes_sometimes"></a>`comes_sometimes`(E) either:

1. if [`sometimes`](#sometimes)(E);
2. if [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value and [`comes_sometimes`](#comes_sometimes)(X);
3. if [`passes`](js-fields.rofl.md#passes)(E, X) in the value and [`comes_sometimes`](#comes_sometimes)(X);
4. if all of:
   - [`own_binder`](#own_binder)(E, D);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
   - [`comes_sometimes`](#comes_sometimes)(X).

<a id="told_call_back"></a>`told_call_back`(C) either:

1. if all of:
   - [`cb_slot`](#cb_slot)(C, X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`cb_slot`](#cb_slot)(C, X);
   - unless some function [reads the parameter](js-surface.rofl.md#param_read) at some index a node X;
   - unless [`lit_or_object`](#lit_or_object)(X);
3. if all of:
   - C [may run](js-answers.rofl.md#may_run) G;
   - [`wants_fn`](#wants_fn)(G, something);
   - [`call_spreads`](js-callgraph.rofl.md#call_spreads)(C).

> (`if (Array.isArray(data)) return data.map(..)`: a list is given a list)

`told_call_back`(C) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) G;
  - [`gives_list`](#gives_list)(G, J);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
  - [`array`](#array)(X).

<a id="gives_list"></a>`gives_list`(G, J) if all of:
  - [`by_test`](#by_test)(G);
  - G [uses](js-dataflow.rofl.md#param_use) Name at a node X;
  - an invocation T [passes](js-dataflow.rofl.md#arg_at) X at 0;
  - T [is a callback site](js-callgraph.rofl.md#callback_site) of "Array" at "isArray";
  - [`param_node`](js-dataflow.rofl.md#param_node)(G, J, Name, something).

<a id="cb_passed_on"></a>`cb_passed_on`(C) if [`cb_slot`](#cb_slot)(C, X) and some function [reads the parameter](js-surface.rofl.md#param_read) at some index a node X.

<a id="cb_slot"></a>`cb_slot`(C, X) either:

1. if all of:
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
   - [`wants_fn`](#wants_fn)(G, J);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
2. if all of:
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
   - [`wants_fn_from`](#wants_fn_from)(G, R);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
   - J >= R.

<a id="lit_or_object"></a>`lit_or_object`(X) either:

1. if [`cb_slot`](#cb_slot)(something, X) and [`literal`](#literal)(X, something);
2. if [`cb_slot`](#cb_slot)(something, X) and X [is an object literal](js-dataflow.rofl.md#obj_lit);
3. if [`cb_slot`](#cb_slot)(something, X) and [`array`](#array)(X).

<a id="wants_fn"></a>`wants_fn`(G, J) either:

1. if all of:
   - [`by_test`](#by_test)(G);
   - G [uses](js-dataflow.rofl.md#param_use) Name at a node X;
   - [`tried_out`](#tried_out)(X);
   - [`param_node`](js-dataflow.rofl.md#param_node)(G, J, Name, something);
2. if all of:
   - G [returns](js-dataflow.rofl.md#returns) a node E;
   - [`returns_call`](#returns_call)(E, C);
   - [`cb_slot`](#cb_slot)(C, Y);
   - G [reads the parameter](js-surface.rofl.md#param_read) at J a node Y.

<a id="wants_fn_from"></a>`wants_fn_from`(G, J) if [`by_test`](#by_test)(G) and [`rest_params`](#rest_params)(G, J, something).

<a id="tried_out"></a>`tried_out`(X) either:

1. if [`callee`](js-jsx.rofl.md#callee)(something, X) in the value;
2. if [`un_op`](js-dataflow.rofl.md#un_op)(something, something, X);
3. if some node [is a logical operation](js-dataflow.rofl.md#logic_op) by some operator of X and some node;
4. if [`bin_op`](js-dataflow.rofl.md#bin_op)(something, Op, X, something) and [`same_or_not`](#same_or_not)(Op).

`same_or_not` includes "==", "===", "!=", "!==".

`tried_out`(X) if [`executes_if`](#executes_if)(something, X, something).

<a id="returns_call"></a>`returns_call`(E, N) either:

1. if all of:
   - some function [returns](js-dataflow.rofl.md#returns) a node E;
   - E [is a call site](js-callgraph.rofl.md#call_site) in some file;
   - N is E;
2. if all of:
   - some function [returns](js-dataflow.rofl.md#returns) a node E;
   - [`gives`](js-walk-effects.rofl.md#gives)(E, N) in the value;
   - N [is a call site](js-callgraph.rofl.md#call_site) in some file.

Declared as facts:

- <a id="same_or_not"></a>`same_or_not` — rows in this file

> G ends in more than one way

<a id="by_test"></a>`by_test`(G) either:

1. if G [returns](js-dataflow.rofl.md#returns) a node E and [`gives`](js-walk-effects.rofl.md#gives)(E, something) in the value;
2. if all of:
   - G [returns](js-dataflow.rofl.md#returns) a node E;
   - E [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`reassigned`](js-dataflow.rofl.md#reassigned)(D);
3. if all of:
   - [`exits`](#exits)(R, `return`);
   - G [is nearest to](#nearest_v) a node R;
   - [`executes_if`](#executes_if)(X, something, something);
   - [`inside`](#inside)(X, R);
   - G [is nearest to](#nearest_v) a node X;
4. if all of:
   - [`exits`](#exits)(R, `return`);
   - G [is nearest to](#nearest_v) a node R;
   - [`executes_if`](#executes_if)(R, something, something).

> a chain that ends in a handler (`.catch(f)`, `.then(f, g)`) is waited for by the handler

<a id="handled"></a>`handled`(X) either:

1. if [`promise_call`](js-errors.rofl.md#promise_call)(X, something, "catch");
2. if [`promise_call`](js-errors.rofl.md#promise_call)(X, something, "then") and X [has the number of arguments](js-surface.rofl.md#arg_count) 2.

<a id="floating"></a>`floating`(X) if all of:
  - [`promise`](#promise)(X);
  - [`discards`](#discards)(something, X);
  - unless [`sometimes`](#sometimes)(X);
  - unless [`handled`](#handled)(X).

<a id="floating_sometimes"></a>`floating_sometimes`(X) if all of:
  - [`sometimes`](#sometimes)(X);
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

<a id="may_race"></a>`may_race`(W, X) either:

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

`may_race`(W, X) either:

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

> ...and not where nothing can be lost: W, the one write of the binding, puts the same constant whoever runs it and no
> check decides it (`ready = true`), or the binding is made anew for each run of F (`(async () => { .. })()`)

In the race:

<a id="race_at"></a>`race_at`(W, X) if all of:
  - [`may_race`](#may_race)(W, X);
  - unless [`same_again`](#same_again)(W);
  - unless [`own_run`](#own_run)(W).

In the task:

<a id="same_again"></a>`same_again`(W) if all of:
  - [`race_on`](#race_on)(W, D, something);
  - [`assign`](#assign)(W, something, V);
  - [`literal`](#literal)(V, something);
  - unless [`written_else`](#written_else)(D, W);
  - unless [`checked`](#checked)(W).

<a id="written_else"></a>`written_else`(D, W) if all of:
  - [`race_on`](#race_on)(W, D, something);
  - a node D [is written at](js-dataflow.rofl.md#write_of) a node W2;
  - W2 differs from W.

<a id="own_run"></a>`own_run`(W) if all of:
  - [`race_on`](#race_on)(W, D, F);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`bhome`](js-dataflow.rofl.md#bhome)(D, H);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - unless [`turned`](#turned)(C);
  - unless [`written_out`](#written_out)(D, F).

<a id="turned"></a>`turned`(C) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`race_on`](#race_on)(something, something, F);
  - [`repeats`](#repeats)(something, B);
  - [`inside`](#inside)(B, C).

<a id="written_out"></a>`written_out`(D, F) if all of:
  - [`race_on`](#race_on)(something, D, F);
  - a node D [is written at](js-dataflow.rofl.md#write_of) a node W2;
  - W2 [stands in the function](js-dataflow.rofl.md#home_of) G;
  - G differs from F.

> WHAT A RACE COSTS: the roles of ../../concurrency/races.rofl

<a id="race_on"></a>`race_on`(W, D, F) if all of:
  - [`may_race`](#may_race)(W, something);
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

1. if all of:
   - [`may_race`](#may_race)(W, X);
   - [`assign`](#assign)(W, something, W);
   - [`inside`](#inside)(W, X);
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
   - [`may_race`](#may_race)(W, X);
   - [`cond_reads`](#cond_reads)(G, W);
   - [`executes_if`](#executes_if)(N, G, something);
   - [`inside`](#inside)(N, W);
2. if all of:
   - [`may_race`](#may_race)(W, X);
   - [`cond_reads`](#cond_reads)(G, W);
   - [`executes_if`](#executes_if)(N, G, something);
   - [`exits`](#exits)(J, `return`);
   - [`inside`](#inside)(N, J);
   - [`at`](#at)(G, something, LG);
   - [`at`](#at)(X, something, LA);
   - LG < LA;
3. if all of:
   - [`may_race`](#may_race)(W, X);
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

1. if all of:
   - [`race_at`](#race_at)(W, X);
   - [`guards`](#guards)(W, X, G);
   - [`value_test`](#value_test)(G);
   - N is `value`;
2. if all of:
   - [`race_at`](#race_at)(W, X);
   - [`guards`](#guards)(W, X, G);
   - N is `done`;
   - unless [`value_test`](#value_test)(G).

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

> A CALLBACK IS A WAIT TOO. The call C, in F, hands on a function that runs in another turn; `behind(C, H)`: H runs behind
> C, it or a function written in it. Its code finds what other turns left: a place F asked before C (`if (!token)
> request(o, () => { token = .. })`) is written behind C with no second look; or it is read behind C as a thing that is
> there, and another function writes it (`if (this.ws) setTimeout(() => this.ws.send(m))`).
> A place is a binding outside the function, or a field of the object a class makes, `f(CD, K)`.

In the task:

<a id="puts_off"></a>`puts_off`(C, G) if a call C [calls back](js-callgraph.rofl.md#calls_back) G `later` and [`inside`](#inside)(C, G).

> (a package not in the scan may run it at once: whoever reads the answer is told `may`)

`puts_off`(C, G) if all of:
  - an invocation C [calls the library](js-answers.rofl.md#external_call) some module;
  - C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - unless C [calls back](js-callgraph.rofl.md#calls_back) G some when.

<a id="puts_off_in"></a>`puts_off_in`(C, F) if [`puts_off`](#puts_off)(C, something) and a node C [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="behind"></a>`behind`(C, G) if [`puts_off`](#puts_off)(C, G).

`behind`(C, H) if all of:
  - [`puts_off`](#puts_off)(C, G);
  - [`inside`](#inside)(G, H);
  - H [is a function value](js-surface.rofl.md#fn_value).

<a id="self_name"></a>`self_name`(U, CD) either:

1. if all of:
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) T;
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
   - unless [`reassigned`](js-dataflow.rofl.md#reassigned)(D);
2. if a node U [is the this of the class](js-prototypes.rofl.md#in_class) CD.

<a id="field_at"></a>`field_at`(N, f(CD, K)) if all of:
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node T;
  - [`self_name`](#self_name)(T, CD);
  - N [selects](js-dataflow.rofl.md#selects) K.

<a id="put"></a>`put`(W, P, F) either:

1. if all of:
   - [`assign`](#assign)(W, L, something);
   - [`field_at`](#field_at)(L, P);
   - a node W [stands in the function](js-dataflow.rofl.md#home_of) F;
2. if all of:
   - [`unary`](#unary)(W, "delete", L);
   - [`field_at`](#field_at)(L, P);
   - a node W [stands in the function](js-dataflow.rofl.md#home_of) F;
3. if P [is written at](js-dataflow.rofl.md#write_of) a node W and W [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="only_put"></a>`only_put`(L) either:

1. if [`assign`](#assign)(X, L, V), [`field_at`](#field_at)(L, something), and V differs from X;
2. if [`unary`](#unary)(something, "delete", L) and [`field_at`](#field_at)(L, something).

<a id="seen"></a>`seen`(N, P, F) either:

1. if all of:
   - [`field_at`](#field_at)(N, P);
   - a node N [stands in the function](js-dataflow.rofl.md#home_of) F;
   - unless [`only_put`](#only_put)(N);
2. if all of:
   - P [is read at](js-dataflow.rofl.md#read_of) a node N;
   - N [stands in the function](js-dataflow.rofl.md#home_of) F;
   - unless [`assign`](#assign)(something, N, something).

<a id="asks_of"></a>`asks_of`(F, P, T, N) either:

1. if all of:
   - [`seen`](#seen)(R, P, F);
   - [`executes_if`](#executes_if)(N, T, something);
   - [`inside`](#inside)(T, R);
2. if [`seen`](#seen)(T, P, F) and [`executes_if`](#executes_if)(N, T, something).

<a id="quits"></a>`quits`(N) either:

1. if [`exits`](#exits)(N, H) and [`quit_how`](#quit_how)(H);
2. if all of:
   - [`executes_if`](#executes_if)(N, something, something);
   - [`parent`](#parent)(J, N);
   - [`exits`](#exits)(J, H);
   - [`quit_how`](#quit_how)(H).

`quit_how` includes `return`, `throw`.

<a id="asked"></a>`asked`(P, T, C) either:

1. if all of:
   - [`puts_off_in`](#puts_off_in)(C, F);
   - [`asks_of`](#asks_of)(F, P, T, N);
   - [`inside`](#inside)(N, C);
2. if all of:
   - [`puts_off_in`](#puts_off_in)(C, F);
   - [`asks_of`](#asks_of)(F, P, T, N);
   - [`quits`](#quits)(N);
   - [`at`](#at)(T, something, LT);
   - [`at`](#at)(C, something, LC);
   - LT < LC.

Declared as facts:

- <a id="quit_how"></a>`quit_how` — rows in this file

> F writes the place itself before it hands the function on: the next turn finds it taken

<a id="taken"></a>`taken`(P, C) if all of:
  - [`asked`](#asked)(P, T, C);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`put`](#put)(W, P, F);
  - [`at`](#at)(T, something, LT);
  - [`at`](#at)(W, something, LW);
  - [`at`](#at)(C, something, LC);
  - LT <= LW;
  - LW <= LC.

<a id="asked_anew"></a>`asked_anew`(P, C) if all of:
  - [`asked`](#asked)(P, something, C);
  - [`behind`](#behind)(C, H);
  - [`asks_of`](#asks_of)(H, P, something, something).

<a id="callback_race"></a>`callback_race`(W, T, C) if all of:
  - [`asked`](#asked)(P, T, C);
  - [`behind`](#behind)(C, H);
  - [`put`](#put)(W, P, H);
  - unless [`taken`](#taken)(P, C);
  - unless [`asked_anew`](#asked_anew)(P, C).

In the race:

`race_at`(W, C) if [`callback_race`](#callback_race)(W, something, C).

In the task:

`guards`(W, C, T) if [`callback_race`](#callback_race)(W, T, C).

In the race:

`work`(C, E) if [`callback_race`](#callback_race)(something, something, C) and an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E.

In the task:

<a id="stale_use"></a>`stale_use`(R, T, C) if all of:
  - [`asked`](#asked)(P, T, C);
  - [`behind`](#behind)(C, H);
  - [`seen`](#seen)(R, P, H);
  - some node [reads a key of](js-structure.rofl.md#object_of) a node R;
  - [`put_apart`](#put_apart)(P, C);
  - unless [`asked_anew`](#asked_anew)(P, C).

<a id="put_apart"></a>`put_apart`(P, C) if all of:
  - [`asked`](#asked)(P, something, C);
  - [`put`](#put)(something, P, G);
  - unless [`behind`](#behind)(C, G);
  - unless a node C [stands in the function](js-dataflow.rofl.md#home_of) G;
  - unless [`makes_it`](#makes_it)(G).

<a id="makes_it"></a>`makes_it`(G) either:

1. if [`key`](#key)(G, "constructor");
2. if [`fn_class`](js-prototypes.rofl.md#fn_class)(G).

> A FILE ASKED ABOUT IN ONE TURN AND CHANGED IN A LATER ONE, by the same path: `fs.stat(p, () => fs.mkdir(p))`, `await
> fs.access(p); await fs.unlink(p)`. Any other task, or program, may come between. The path is one binding, handed on to a
> function of the corpus or not

`looks` includes `disk_meta`, `disk_read`.

`changes` includes `disk_write`, `disk_delete`.

<a id="looks_at"></a>`looks_at`(C, X) if all of:
  - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E;
  - [`looks`](#looks)(E);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - unless [`changes_disk`](#changes_disk)(C).

<a id="changes_disk"></a>`changes_disk`(C) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E and [`changes`](#changes)(E).

<a id="named_by"></a>`named_by`(X, D) either:

1. if [`looks_at`](#looks_at)(something, X) and a node X [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - [`looks_at`](#looks_at)(something, X);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node X;
   - [`param_node`](js-dataflow.rofl.md#param_node)(F, something, Name, D).

<a id="acts_by"></a>`acts_by`(W, X, N) either:

1. if all of:
   - [`changes_disk`](#changes_disk)(W);
   - an invocation W [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - N is W;
2. if all of:
   - [`acts_by`](#acts_by)(something, Y, N);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node Y;
   - [`param_node`](js-dataflow.rofl.md#param_node)(F, I, Name, something);
   - a call W [resolves to](js-callgraph.rofl.md#resolves) F;
   - W [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="acts_at"></a>`acts_at`(C, D, W) either:

1. if [`acts_by`](#acts_by)(C, X, W) and a node X [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - [`acts_by`](#acts_by)(C, X, W);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node X;
   - [`param_node`](js-dataflow.rofl.md#param_node)(F, something, Name, D).

<a id="stale_path"></a>`stale_path`(W, Z) either:

1. if all of:
   - [`looks_at`](#looks_at)(Z, X);
   - [`named_by`](#named_by)(X, D);
   - [`acts_at`](#acts_at)(C, D, W);
   - [`behind`](#behind)(Z, H);
   - a node C [stands in the function](js-dataflow.rofl.md#home_of) H;
2. if all of:
   - [`looks_at`](#looks_at)(Z, X);
   - [`named_by`](#named_by)(X, D);
   - [`acts_at`](#acts_at)(C, D, W);
   - [`awaits`](#awaits)(Y, Z);
   - a node Y [stands in the function](js-dataflow.rofl.md#home_of) F;
   - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`at`](#at)(Y, something, LY);
   - [`at`](#at)(C, something, LC);
   - LY < LC.

Declared as facts:

- <a id="looks"></a>`looks` — rows in this file
- <a id="changes"></a>`changes` — rows in this file

> ..and in a later step of one chain of promises: `x.then(() => stat(p)).delay(3).then(() => fs.openSync(p, 'w'))`

`stale_path`(W, Y) if all of:
  - [`looks_at`](#looks_at)(Y, X);
  - [`named_by`](#named_by)(X, D);
  - [`acts_at`](#acts_at)(C, D, W);
  - a node Y [stands in the function](js-dataflow.rofl.md#home_of) G;
  - [`steps_on`](#steps_on)(G, H);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) H.

<a id="look_step"></a>`look_step`(Y, G) if all of:
  - [`looks_at`](#looks_at)(X, something);
  - a node X [stands in the function](js-dataflow.rofl.md#home_of) G;
  - [`then_step`](#then_step)(Y, G).

<a id="then_step"></a>`then_step`(X, G) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call X [selects](js-dataflow.rofl.md#selects) "then";
  - X [passes](js-dataflow.rofl.md#arg_at) a node G at 0;
  - G [is a function value](js-surface.rofl.md#fn_value).

<a id="look_chain"></a>`look_chain`(X, G) either:

1. if all of:
   - [`look_step`](#look_step)(Y, G);
   - a node M [reads a key of](js-structure.rofl.md#object_of) a node Y;
   - [the callee](js-callgraph.rofl.md#callee_of) of a call X is M;
2. if all of:
   - [`look_chain`](#look_chain)(Y, G);
   - a node M [reads a key of](js-structure.rofl.md#object_of) a node Y;
   - [the callee](js-callgraph.rofl.md#callee_of) of a call X is M.

<a id="steps_on"></a>`steps_on`(G, H) if [`look_chain`](#look_chain)(X, G) and [`then_step`](#then_step)(X, H).

> A FLAG LEFT UP. `this.busy = true; t = setTimeout(() => { .. this.busy = false })`: the timer alone takes the flag down, so who
> drops the timer and leaves the flag leaves it up for good. `stuck_flag(W, C, A)`: W raises it, C sets the timer, and A drops
> the timer, in a turn that has no other word to the flag

`sets_timer` includes "setTimeout", "setInterval", "setImmediate".

`clears_timer` includes "clearTimeout", "clearInterval", "clearImmediate".

<a id="timer_kept"></a>`timer_kept`(C, D, F) either:

1. if [`timer_set`](#timer_set)(C, F) and D [takes its value from](js-dataflow.rofl.md#decl_value) a node C;
2. if all of:
   - [`timer_set`](#timer_set)(C, F);
   - [`assign`](#assign)(W, something, C);
   - D [is written at](js-dataflow.rofl.md#write_of) a node W;
3. if [`timer_set`](#timer_set)(C, F), [`assign`](#assign)(W, L, C), and [`field_at`](#field_at)(L, D).

<a id="timer_set"></a>`timer_set`(C, F) if all of:
  - [`sets_timer`](#sets_timer)(K);
  - [`ref`](#ref)(X, K);
  - [`callee`](js-jsx.rofl.md#callee)(C, X) in the value;
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="raised"></a>`raised`(W, P, F) if all of:
  - [`put`](#put)(W, P, F);
  - [`assign`](#assign)(W, something, V);
  - [`literal`](#literal)(V, `true`).

<a id="flag_timer"></a>`flag_timer`(W, P, C, D) if all of:
  - [`timer_kept`](#timer_kept)(C, D, F);
  - [`raised`](#raised)(W, P, F);
  - [`behind`](#behind)(C, H);
  - [`lowers`](#lowers)(H, P);
  - unless [`raised_aside`](#raised_aside)(W, C).

<a id="raised_aside"></a>`raised_aside`(W, C) if all of:
  - [`timer_kept`](#timer_kept)(C, something, F);
  - [`raised`](#raised)(W, something, F);
  - [`executes_if`](#executes_if)(T, something, something);
  - [`inside`](#inside)(T, W);
  - a node T [stands in the function](js-dataflow.rofl.md#home_of) F;
  - unless [`inside`](#inside)(T, C).

<a id="timer_flag"></a>`timer_flag`(P) if [`timer_kept`](#timer_kept)(something, something, F) and [`raised`](#raised)(something, P, F).

<a id="lowers"></a>`lowers`(H, P) either:

1. if [`timer_flag`](#timer_flag)(P) and [`put`](#put)(W, P, H), unless [`raised`](#raised)(W, P, H);
2. if all of:
   - [`lowers`](#lowers)(G, P);
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
   - C [stands in the function](js-dataflow.rofl.md#home_of) H.

Declared as facts:

- <a id="sets_timer"></a>`sets_timer` — rows in this file
- <a id="clears_timer"></a>`clears_timer` — rows in this file

> the calls a dropped timer is reached by, and of them those whose function leaves the flag: it is taken down beside the drop only
> where no test stands over the one and not over the other (`fn && fn()`, which lowers it, may not run)

<a id="drop_step"></a>`drop_step`(X, G, D) either:

1. if all of:
   - [`flag_timer`](#flag_timer)(something, something, something, D);
   - [`timer_let_go`](#timer_let_go)(X, D);
   - a node X [stands in the function](js-dataflow.rofl.md#home_of) G;
2. if all of:
   - [`drop_step`](#drop_step)(something, H, D);
   - an invocation X [may run](js-answers.rofl.md#may_run) H;
   - X [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="may_lower"></a>`may_lower`(W, G, P) either:

1. if [`timer_flag`](#timer_flag)(P) and [`put`](#put)(W, P, G), unless [`raised`](#raised)(W, P, G);
2. if [`flag_timer`](#flag_timer)(something, P, W, something) and W [stands in the function](js-dataflow.rofl.md#home_of) G;
3. if all of:
   - [`may_lower`](#may_lower)(something, H, P);
   - W [may run](js-answers.rofl.md#may_run) H;
   - W [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="lower_test"></a>`lower_test`(W, N) either:

1. if all of:
   - [`may_lower`](#may_lower)(W, something, something);
   - [`executes_if`](#executes_if)(W, something, something);
   - N is W;
2. if all of:
   - [`may_lower`](#may_lower)(W, G, something);
   - [`executes_if`](#executes_if)(N, something, something);
   - [`inside`](#inside)(N, W);
   - N [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="lower_tested"></a>`lower_tested`(W) if [`lower_test`](#lower_test)(W, something).

<a id="lower_step"></a>`lower_step`(W, G, P) either:

1. if [`may_lower`](#may_lower)(W, G, P) and [`put`](#put)(W, P, G);
2. if [`may_lower`](#may_lower)(W, G, P) and [`flag_timer`](#flag_timer)(something, P, W, something);
3. if all of:
   - [`lowers_all`](#lowers_all)(H, P);
   - W [may run](js-answers.rofl.md#may_run) H;
   - [`may_lower`](#may_lower)(W, G, P).

<a id="lowers_all"></a>`lowers_all`(G, P) if [`lower_step`](#lower_step)(W, G, P), unless [`lower_tested`](#lower_tested)(W).

<a id="timer_let_go"></a>`timer_let_go`(X, D) either:

1. if [`timer_cleared`](#timer_cleared)(X) and a node X [sees](js-dataflow.rofl.md#sees_binder) D;
2. if [`timer_cleared`](#timer_cleared)(X) and [`field_at`](#field_at)(X, D).

<a id="timer_cleared"></a>`timer_cleared`(Y) if all of:
  - [`clears_timer`](#clears_timer)(K);
  - [`ref`](#ref)(X, K);
  - [`callee`](js-jsx.rofl.md#callee)(C, X) in the value;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0.

<a id="stuck_flag"></a>`stuck_flag`(W, C, X) if all of:
  - [`flag_timer`](#flag_timer)(W, P, C, D);
  - [`leaves_up`](#leaves_up)(X, G, D, P);
  - [`turn_starts`](#turn_starts)(G);
  - unless [`behind`](#behind)(C, G).

> the drop A, and each function G above it that has not taken the flag down either

<a id="leaves_up"></a>`leaves_up`(X, G, D, P) either:

1. if all of:
   - [`flag_timer`](#flag_timer)(something, P, something, D);
   - [`timer_let_go`](#timer_let_go)(X, D);
   - [`drop_step`](#drop_step)(X, G, D);
   - unless [`taken_down`](#taken_down)(X, P);
2. if all of:
   - [`leaves_up`](#leaves_up)(X, H, D, P);
   - an invocation C [may run](js-answers.rofl.md#may_run) H;
   - [`drop_step`](#drop_step)(C, G, D);
   - unless [`taken_down`](#taken_down)(C, P).

<a id="taken_down"></a>`taken_down`(X, P) if all of:
  - [`drop_step`](#drop_step)(X, G, D);
  - [`flag_timer`](#flag_timer)(something, P, something, D);
  - [`lower_step`](#lower_step)(L, G, P);
  - unless [`lowers_apart`](#lowers_apart)(L, X).

<a id="lowers_apart"></a>`lowers_apart`(L, X) if all of:
  - [`lower_test`](#lower_test)(L, T);
  - a node L [stands in the function](js-dataflow.rofl.md#home_of) G;
  - [`drop_step`](#drop_step)(X, G, something);
  - unless [`inside`](#inside)(T, X).

<a id="turn_starts"></a>`turn_starts`(G) either:

1. if [`drop_step`](#drop_step)(something, G, something) and some invocation [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
2. if [`drop_step`](#drop_step)(something, G, something), unless [`run_by_ours`](#run_by_ours)(G).

<a id="run_by_ours"></a>`run_by_ours`(G) if [`drop_step`](#drop_step)(something, G, something) and some invocation [may run](js-answers.rofl.md#may_run) G.

> A PORT ASKED FOR AND LET GO. `s.listen(0, () => { const { port } = s.address(); s.close(() => give(port)) })`: behind the close
> anybody may take the port. `port_let_go(R, C)`: R uses the port behind the close C

<a id="port_heard"></a>`port_heard`(L, D) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call L is a node M;
  - M [selects](js-dataflow.rofl.md#selects) "listen";
  - M [reads a key of](js-structure.rofl.md#object_of) a node X;
  - X [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="port_freed"></a>`port_freed`(C, D) if all of:
  - [`port_heard`](#port_heard)(L, D);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - M [selects](js-dataflow.rofl.md#selects) "close";
  - M [reads a key of](js-structure.rofl.md#object_of) a node X;
  - X [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`behind`](#behind)(L, H);
  - [`inside`](#inside)(H, C).

<a id="address_of"></a>`address_of`(Y, D) if all of:
  - [`port_freed`](#port_freed)(something, D);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call Y is a node M;
  - M [selects](js-dataflow.rofl.md#selects) "address";
  - M [reads a key of](js-structure.rofl.md#object_of) a node X;
  - X [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="port_name"></a>`port_name`(V, D) if [`port_said`](#port_said)(X, D) and V [takes its value from](js-dataflow.rofl.md#decl_value) a node X.

`port_name`(B, D) if all of:
  - [`port_said`](#port_said)(X, D);
  - [`assign`](#assign)(V, something, X);
  - V [is a variable](js-dataflow.rofl.md#var_decl);
  - [`inside`](#inside)(V, B);
  - some node [sees](js-dataflow.rofl.md#sees_binder) B.

<a id="port_said"></a>`port_said`(Y, D) if [`address_of`](#address_of)(Y, D).

`port_said`(X, D) if [`address_of`](#address_of)(Y, D) and a node X [reads a key of](js-structure.rofl.md#object_of) a node Y.

<a id="port_let_go"></a>`port_let_go`(R, C) if all of:
  - [`port_freed`](#port_freed)(C, D);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node H at 0;
  - [`port_name`](#port_name)(B, D);
  - a node R [sees](js-dataflow.rofl.md#sees_binder) B;
  - [`inside`](#inside)(H, R).

> READ AT THE END OF ONE STREAM WHAT ANOTHER STILL FILLS. `zip.on('entry', (e) => { e.pipe(p); p.on('text', (t) => all.push(t)) })
> .on('close', () => use(all))`: the zip closes when it has given its entries out, and p may still be reading them.
> `reads_unfilled(R, W)`: R reads behind the end of the one what W puts there behind the other

`stream_end` includes "close", "end", "finish".

`stream_put` includes "push", "unshift", "add", "set".

<a id="on_event"></a>`on_event`(C, Ev, X, H) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - M [selects](js-dataflow.rofl.md#selects) "on";
  - M [reads a key of](js-structure.rofl.md#object_of) a node X;
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - [`literal`](#literal)(Y, Ev);
  - C [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
  - H [is a function value](js-surface.rofl.md#fn_value).

<a id="piped"></a>`piped`(G, D) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C [selects](js-dataflow.rofl.md#selects) "pipe";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - X [sees](js-dataflow.rofl.md#sees_binder) D;
  - C [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="fed_put"></a>`fed_put`(G, Q, W) if all of:
  - [`piped`](#piped)(G, D);
  - [`on_event`](#on_event)(C, something, X, H);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) G;
  - a node W [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`puts_into`](#puts_into)(W, Q);
  - unless [`inside`](#inside)(G, Q).

<a id="fed_param"></a>`fed_param`(G, I, W) if all of:
  - [`piped`](#piped)(G, D);
  - [`on_event`](#on_event)(C, something, X, H);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) G;
  - a node W [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`put_obj`](#put_obj)(W, O);
  - G [uses](js-dataflow.rofl.md#param_use) N at a node O;
  - [`param_node`](js-dataflow.rofl.md#param_node)(G, I, N, something).

<a id="puts_into"></a>`puts_into`(W, Q) if [`put_obj`](#put_obj)(W, O) and a node O [sees](js-dataflow.rofl.md#sees_binder) Q.

<a id="put_obj"></a>`put_obj`(W, O) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call W is a node M;
  - M [selects](js-dataflow.rofl.md#selects) K;
  - [`stream_put`](#stream_put)(K);
  - M [reads a key of](js-structure.rofl.md#object_of) a node O.

Declared as facts:

- <a id="stream_end"></a>`stream_end` — rows in this file
- <a id="stream_put"></a>`stream_put` — rows in this file

> the listener H1 fills the place D by itself, or by a function it hands D to

<a id="feed_of"></a>`feed_of`(H1, D, W) either:

1. if all of:
   - [`on_event`](#on_event)(something, Ev, something, H1);
   - [`fed_put`](#fed_put)(H1, D, W);
   - unless [`stream_end`](#stream_end)(Ev);
2. if all of:
   - [`fed_param`](#fed_param)(G, I, W);
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - X [sees](js-dataflow.rofl.md#sees_binder) D;
   - C [stands in the function](js-dataflow.rofl.md#home_of) H1;
   - [`on_event`](#on_event)(something, Ev, something, H1);
   - unless [`stream_end`](#stream_end)(Ev).

<a id="ends_with"></a>`ends_with`(H1, H2) if all of:
  - [`feed_of`](#feed_of)(H1, something, something);
  - [`on_event`](#on_event)(C1, something, something, H1);
  - [`on_one`](#on_one)(C1, C2);
  - [`on_event`](#on_event)(C2, Ev, something, H2);
  - [`stream_end`](#stream_end)(Ev).

<a id="on_one"></a>`on_one`(C1, C2) either:

1. if [`on_event`](#on_event)(C2, something, C1, something) and [`on_event`](#on_event)(C1, something, something, something);
2. if [`on_one`](#on_one)(C1, C) and [`on_one`](#on_one)(C, C2);
3. if all of:
   - [`on_event`](#on_event)(C1, something, X, something);
   - [`on_event`](#on_event)(C2, something, Y, something);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - a node Y [sees](js-dataflow.rofl.md#sees_binder) D;
   - C1 differs from C2.

<a id="feed_read"></a>`feed_read`(R, D, G) if all of:
  - [`feed_of`](#feed_of)(something, D, something);
  - a node R [sees](js-dataflow.rofl.md#sees_binder) D;
  - R [stands in the function](js-dataflow.rofl.md#home_of) G.

`feed_read`(R, D, F) if all of:
  - [`feed_read`](#feed_read)(R, D, G);
  - an invocation C [may run](js-answers.rofl.md#may_run) G;
  - C [stands in the function](js-dataflow.rofl.md#home_of) F.

`feed_read`(R, D, F) if [`feed_read`](#feed_read)(R, D, G) and F [is nearest to](#nearest_v) a node G.

<a id="reads_unfilled"></a>`reads_unfilled`(R, W) if all of:
  - [`feed_of`](#feed_of)(H1, D, W);
  - [`ends_with`](#ends_with)(H1, H2);
  - [`feed_read`](#feed_read)(R, D, H2).

> A LOOP THAT WAITS: an await in the body of a loop of the same function, unless what it gives goes to a binding the
> next turn reads (it is declared outside the loop)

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

> 1 trailing comments on rule lines are not carried over.

