---
world: js-errors
books: code, effect, error, flow, main, tree, value, walk
default: error
---

# js-errors

> js-errors.rofl — WHAT MAY FAIL, WHERE IT IS CAUGHT, AND WHAT NOBODY CATCHES. A failure starts at a site: a `throw`,
> a library call that throws (`JSON.parse`, `new URL`, what the ES lattice says `exn`), an outside call that fails when
> the disk or the network does (`readFileSync` throws, an awaited `fetch` rejects), or a call of a function that may
> fail. A sync function fails by throwing, an async one by rejecting its promise, and the rejection becomes a throw
> where the promise is awaited. A `try` with a handler catches what fails in its block and in its own function (not a
> closure defined there and run later). What the model answers:
> 
>   may_fail[error](F)             calling F may throw (sync F) or give a promise that rejects (async F)
>   fail_at[error](N, How)         N is where a failure starts or passes: throw, builtin, io, call, await
>   caught_at[error](N, T)         the try T catches what fails at N
>   escapes[error](F, How)         an entry (exported, or held by `module.exports`) lets a failure out: `throws`
>                                  or `rejects`
>   unhandled[error](X, How)       a rejection nobody waits for (`rejection`: a promise dropped, an async callback
>                                  of a timer or an emitter), or a throw out of a callback the event loop runs (`uncaught`)
>   swallowed[error](T)            a try whose handler is empty: the failure is dropped with no trace
>   rethrown[error](T, S, How)     the handler of T throws again at S, the same error (`same`) or a new one (`wrapped`),
>                                  or hands it to the `reject` of the `new Promise` it is in
>   ends_process[error](C)         C ends the process (`process.exit`, `abort`)
>   throw_caught[error](Fn, S, T)  the `throw` at S, in the function named Fn, is caught by the try T: in its own
>                                  body or in a function that calls it (an awaited async one too), at any depth
>                                  A throw outside any function has its file for Fn: `throw_caught[error]("src/a.js", S, T)`
>   caught_by[error](Fn, S, H, Then)   the same, by the handler H (the `catch` clause, the `.catch(h)`), and what it does:
>                                  `stops` the throw, or throws on, the `same` error or a new one (`wrapped`)
>   would_catch[error](Fn, C, H, Then)  if Fn began to throw, by each call C of it: the handler it would come to, or the
>                                  entry it `gets out` of; asked by a fact, `began_to_throw[error]("f").`
>   throw_out[error](Fn, S, Out)   the `throw` at S gets out of Out with no try above it: Out is an entry, or a
>                                  function nothing in the corpus calls (a handler, a callback run later), or a
>                                  promise dropped on the floor, or the file, for a throw outside any function
>                                  A `reject(e)` in the executor of `new Promise` is a throw here too: it travels
>                                  through what returns the promise, `await`, `.then`, and is caught by a try around
>                                  the `await`, `.catch(h)` or `.then(f, h)`
> 
> `rofl why 'escapes(F, throws)'` is the chain from the entry down to the site that fails. A function value the model
> does not follow (a callback stored and called later by a library with no row) fails nowhere: what it cannot see it
> does not claim.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run), [runs_here](js-answers.rofl.md#runs_here)
- from js-answers, in the walk: [ends](js-answers.rofl.md#ends)
- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at), [call_effect](js-api-effects.rofl.md#call_effect), [promised](js-api-effects.rofl.md#promised)
- from js-callgraph, in the code: [await_arg](js-callgraph.rofl.md#await_arg), [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back), [fn_name](js-callgraph.rofl.md#fn_name), [fn_node](js-callgraph.rofl.md#fn_node), [runs](js-callgraph.rofl.md#runs)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body), [caught_here](js-controlflow.rofl.md#caught_here), [entry_point](js-controlflow.rofl.md#entry_point), [in_fn](js-controlflow.rofl.md#in_fn), [sync_body](js-controlflow.rofl.md#sync_body), [try_walk](js-controlflow.rofl.md#try_walk)
- from js-controlflow, in the flow: [reject_call](js-controlflow.rofl.md#reject_call), [rejects_with](js-controlflow.rofl.md#rejects_with)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [catch_of](js-dataflow.rofl.md#catch_of), [catch_param](js-dataflow.rofl.md#catch_param), [cjs_exports](js-dataflow.rofl.md#cjs_exports), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [tried](js-dataflow.rofl.md#tried)
- from js-effects, in the flow: [concrete_effect](js-effects.rofl.md#concrete_effect)
- from js-es-effects, in the main: [amb_es_label](js-es-effects.rofl.md#amb_es_label)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [pkg_draws](js-jsx.rofl.md#pkg_draws)
- from js-libraries, in the walk: [jobs](js-libraries.rofl.md#jobs)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint, in the taint: [comes](js-taint.rofl.md#comes)
- from js-text, in the walk: [x_fn](js-text.rofl.md#x_fn), [x_refuse](js-text.rofl.md#x_refuse), [x_try](js-text.rofl.md#x_try)
- from js-types, in the typed: [up](js-types.rofl.md#up)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-throws, in the walk: [is_try](js-walk-throws.rofl.md#is_try), [k_catch](js-walk-throws.rofl.md#k_catch), [lands_at](js-walk-throws.rofl.md#lands_at), [rejects](js-walk-throws.rofl.md#rejects)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="effect"></a>`effect`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="discards"></a>`discards`
  - <a id="exits"></a>`exits`
  - <a id="ref"></a>`ref`
  - <a id="throws"></a>`throws`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

`imports` lists:

| book | book |
|---|---|
| `error` | `value` |
| `error` | `code` |
| `error` | `flow` |
| `error` | `tree` |
| `error` | `effect` |
| `error` | `main` |
| `main` | `error` |

> WHAT FAILS OUTSIDE: the effects whose call fails when the world does, and the library calls that throw on bad input
> the ES lattice does not hold (the host's)
> what gives a promise when it is handed no callback: the member of a module or global, "" itself, "*" every member

`api_promises` lists:

| arg 1 | arg 2 |
|---|---|
| "fs/promises" | "*" |
| "fs.promises" | "*" |
| "dns/promises" | "*" |
| "dns.promises" | "*" |
| "timers/promises" | "*" |
| "stream/promises" | "*" |
| "fetch" | "" |
| "globalThis" | "fetch" |
| "window" | "fetch" |
| "self" | "fetch" |
| "caches" | "*" |
| "undici" | "fetch" |
| "undici" | "request" |
| "node-fetch" | "" |
| "cross-fetch" | "" |
| "axios" | "*" |
| "axios" | "" |
| "got" | "*" |
| "got" | "" |
| "ky" | "*" |
| "ky" | "" |
| "execa" | "" |
| "execa" | "execa" |
| "pg.Client" | "*" |
| "pg.Pool" | "*" |

`err_io_class` includes `disk`, `net`.

`err_io_effect` includes `proc_spawn`.

`err_throws` lists:

| arg 1 | arg 2 |
|---|---|
| "URL" | "" |
| "assert" | "" |
| "assert" | "*" |
| "node:assert" | "" |
| "node:assert" | "*" |
| "assert/strict" | "" |
| "assert/strict" | "*" |

`err_promise_key` includes "then", "catch", "finally".

`err_sync_suffix` includes "Sync".

<a id="io_effect"></a>`io_effect`(E) either:

1. if [`effect`](#effect)(E, K) and [`err_io_class`](#err_io_class)(K);
2. if [`err_io_effect`](#err_io_effect)(E).

<a id="io_call"></a>`io_call`(C) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E and [`io_effect`](#io_effect)(E).

Declared as facts:

- <a id="api_promises"></a>`api_promises` — rows in this file
- <a id="err_io_class"></a>`err_io_class` — rows in this file
- <a id="err_io_effect"></a>`err_io_effect` — rows in this file
- <a id="err_throws"></a>`err_throws` — rows in this file
- <a id="err_promise_key"></a>`err_promise_key` — rows in this file
- <a id="err_sync_suffix"></a>`err_sync_suffix` — rows in this file

> `readFileSync`: Node's sync forms are named so, and they throw

<a id="sync_io"></a>`sync_io`(C) if all of:
  - [`io_call`](#io_call)(C);
  - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) some api and K;
  - L is the length of K;
  - L > 4;
  - S is L - 4;
  - T is the substring of K from S of length 4;
  - [`err_sync_suffix`](#err_sync_suffix)(T).

<a id="lib_throws"></a>`lib_throws`(C) either:

1. if an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and K, and [`err_throws`](#err_throws)(R, K);
2. if an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and some key, and [`err_throws`](#err_throws)(R, "*").

> WHERE A FAILURE STARTS

<a id="fail_at"></a>`fail_at`(T, `throw`) if [`exits`](#exits)(T, `throw`).

> a library call the ES lattice says throws on its own (`exn`), not one that only may when the world does (`io`)

`fail_at`(C, N) either:

1. if all of:
   - a call C [operates](js-effects.rofl.md#concrete_effect) on a surface S by an operation Op;
   - [`amb_es_label`](js-es-effects.rofl.md#amb_es_label)(S, Op, `exn`);
   - N is `builtin`;
2. if [`lib_throws`](#lib_throws)(C) and N is `builtin`;
3. if [`sync_io`](#sync_io)(C) and N is `io`.

> A FUNCTION FAILS where a failure starts in its own body and no try of its own catches it; a sync callee's failure
> is a throw at the call, an async callee's a rejection that becomes a throw where it is awaited

<a id="caught_at"></a>`caught_at`(N, T) if [`fail_at`](#fail_at)(N, something) and a node T [holds within its try](js-controlflow.rofl.md#try_walk) N.

<a id="uncaught"></a>`uncaught`(N) if [`fail_at`](#fail_at)(N, something), unless a node N [is caught here](js-controlflow.rofl.md#caught_here).

<a id="may_fail"></a>`may_fail`(F) if [`uncaught`](#uncaught)(N) and F [is nearest to](#nearest_v) a node N.

`fail_at`(C, N) either:

1. if all of:
   - [`may_fail`](#may_fail)(G);
   - G [runs its body at once](js-controlflow.rofl.md#sync_body);
   - an invocation C [ends up running](js-answers.rofl.md#runs_here) G;
   - N is `call`;
2. if all of:
   - C [awaits](js-callgraph.rofl.md#await_arg) a node X;
   - [`rejecting`](#rejecting)(X);
   - N is `await`.

> A PROMISE THAT MAY REJECT: a call of an async function that may fail, an outside call that is not the sync form and
> takes no callback, `Promise.reject`, what a sync function returns, and a chain: `.then(f)` passes the rejection on,
> and any of `.then`/`.catch`/`.finally` rejects when its callback fails

<a id="rejecting"></a>`rejecting`(C) either:

1. if all of:
   - [`may_fail`](#may_fail)(G);
   - G [is async](js-controlflow.rofl.md#async_body);
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
2. if [`io_promise`](#io_promise)(C).

> (`socket.write`, `server.listen`, `path.resolve` go outside too, and give none: only what is known to)

<a id="io_promise"></a>`io_promise`(C) either:

1. if all of:
   - [`io_call`](#io_call)(C);
   - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and K;
   - [`api_promises`](#api_promises)(R, K);
   - unless [`takes_fn`](#takes_fn)(C);
2. if all of:
   - [`io_call`](#io_call)(C);
   - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and some key;
   - [`api_promises`](#api_promises)(R, "*");
   - unless [`takes_fn`](#takes_fn)(C);
3. if all of:
   - [`io_call`](#io_call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [holds the node](js-dataflow.rofl.md#node_of) X;
   - [`promised`](js-api-effects.rofl.md#promised)(X, something).

`rejecting`(C) either:

1. if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "reject";
2. if all of:
   - [`rejecting`](#rejecting)(X);
   - G [returns](js-dataflow.rofl.md#returns) a node X;
   - G [runs its body at once](js-controlflow.rofl.md#sync_body);
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
3. if all of:
   - [`rejecting`](#rejecting)(X);
   - [`promise_call`](#promise_call)(C, X, "then");
   - an invocation C [has the number of arguments](js-surface.rofl.md#arg_count) 1;
4. if [`rejecting`](#rejecting)(X) and [`promise_call`](#promise_call)(C, X, "finally");
5. if all of:
   - [`promise_call`](#promise_call)(C, something, something);
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F `later`;
   - [`may_fail`](#may_fail)(F).

<a id="takes_fn"></a>`takes_fn`(C) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="promise_call"></a>`promise_call`(M, X, Key) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call M is a node N;
  - N [reads a key of](js-structure.rofl.md#object_of) a node X;
  - N [selects](js-dataflow.rofl.md#selects) Key;
  - [`err_promise_key`](#err_promise_key)(Key).

> WHAT GETS OUT: an entry that fails, a promise dropped on the floor, a callback the event loop runs (a timer, an
> emitter) that fails with nobody above it. A callback of `.then`/`.catch` is not one: its failure is the chain's.
> An entry is a function a module hands out: exported, or what `module.exports` is and the functions it holds

<a id="err_entry"></a>`err_entry`(F) either:

1. if F [is an entry point](js-controlflow.rofl.md#entry_point);
2. if some file [exports by commonjs](js-dataflow.rofl.md#cjs_exports) F and F [is a function value](js-surface.rofl.md#fn_value);
3. if all of:
   - some file [exports by commonjs](js-dataflow.rofl.md#cjs_exports) a node O;
   - [the member](js-dataflow.rofl.md#member_value) some key of O holds F;
   - F [is a function value](js-surface.rofl.md#fn_value).

<a id="escapes"></a>`escapes`(F, N) either:

1. if all of:
   - [`err_entry`](#err_entry)(F);
   - [`may_fail`](#may_fail)(F);
   - F [runs its body at once](js-controlflow.rofl.md#sync_body);
   - N is `throws`;
2. if all of:
   - [`err_entry`](#err_entry)(F);
   - [`may_fail`](#may_fail)(F);
   - F [is async](js-controlflow.rofl.md#async_body);
   - N is `rejects`;
3. if all of:
   - [`err_entry`](#err_entry)(F);
   - F [runs its body at once](js-controlflow.rofl.md#sync_body);
   - F [returns](js-dataflow.rofl.md#returns) a node X;
   - [`rejecting`](#rejecting)(X);
   - N is `rejects`.

<a id="unhandled"></a>`unhandled`(X, N) either:

1. if [`rejecting`](#rejecting)(X), [`discards`](#discards)(something, X), and N is `rejection`;
2. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) X `later`;
   - X [is async](js-controlflow.rofl.md#async_body);
   - [`may_fail`](#may_fail)(X);
   - N is `rejection`;
   - unless [`promise_call`](#promise_call)(C, something, something);
3. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) X `later`;
   - X [runs its body at once](js-controlflow.rofl.md#sync_body);
   - [`may_fail`](#may_fail)(X);
   - N is `uncaught`;
   - unless [`promise_call`](#promise_call)(C, something, something).

> WHAT A HANDLER DOES WITH IT: nothing at all, or throws again
> the handler's block is the child of the clause that is not its parameter; empty, it holds no statement

<a id="handler_block"></a>`handler_block`(T, X) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [`parent`](#parent)(H, X);
  - unless [the param](js-dataflow.rofl.md#catch_param) of H is a node X.

<a id="holds_stmt"></a>`holds_stmt`(X) if [`handler_block`](#handler_block)(something, X) and [`nth`](#nth)(X, something, something).

<a id="swallowed"></a>`swallowed`(T) if [`handler_block`](#handler_block)(T, X), unless [`holds_stmt`](#holds_stmt)(X).

<a id="handler_throw"></a>`handler_throw`(T, S) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of a node T is H;
  - [`inside`](#inside)(H, S);
  - [`exits`](#exits)(S, `throw`);
  - F [is nearest to](#nearest_v) a node S;
  - F [is nearest to](#nearest_v) T.

<a id="throws_param"></a>`throws_param`(S) if all of:
  - [`handler_throw`](#handler_throw)(T, S);
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - [`throws`](#throws)(S, V);
  - [`ref`](#ref)(V, Name).

<a id="rethrown"></a>`rethrown`(T, S, N) either:

1. if [`handler_throw`](#handler_throw)(T, S), [`throws_param`](#throws_param)(S), and N is `same`;
2. if all of:
   - [`handler_throw`](#handler_throw)(T, S);
   - N is `wrapped`;
   - unless [`throws_param`](#throws_param)(S).

> a handler inside the executor of `new Promise` that hands the error to `reject` passes it on as a throw would

<a id="handler_reject"></a>`handler_reject`(T, S) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [`inside`](#inside)(H, S);
  - [`reject_call`](js-controlflow.rofl.md#reject_call)(something, S).

<a id="rejects_param"></a>`rejects_param`(S) if all of:
  - [`handler_reject`](#handler_reject)(T, S);
  - [the catch](js-dataflow.rofl.md#catch_of) of T is H;
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - [`rejects_with`](js-controlflow.rofl.md#rejects_with)(S, V);
  - [`ref`](#ref)(V, Name).

`rethrown`(T, S, N) either:

1. if [`handler_reject`](#handler_reject)(T, S), [`rejects_param`](#rejects_param)(S), and N is `same`;
2. if all of:
   - [`handler_reject`](#handler_reject)(T, S);
   - N is `wrapped`;
   - unless [`rejects_param`](#rejects_param)(S).

<a id="ends_process"></a>`ends_process`(C) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_exit`.

> WHERE ONE THROW ENDS: at the first try around a call it passes. A function with no name (an executor, a callback) goes
> by the named one it is written in, and is `(anonymous)` where there is none

<a id="thrower_name"></a>`thrower_name`(G, N) either:

1. if G [answers to](js-callgraph.rofl.md#fn_name) a name N;
2. if all of:
   - G is a [function](js-callgraph.rofl.md#fn_node);
   - P [is nearest to](#nearest_v) G;
   - [`thrower_name`](#thrower_name)(P, N);
   - unless [`named_thrower`](#named_thrower)(G);
3. if all of:
   - G is a [function](js-callgraph.rofl.md#fn_node);
   - N is "(anonymous)";
   - unless [`named_thrower`](#named_thrower)(G);
   - unless [`written_in`](#written_in)(G).

<a id="named_thrower"></a>`named_thrower`(G) if G [answers to](js-callgraph.rofl.md#fn_name) some name.

<a id="written_in"></a>`written_in`(G) if a [function](js-callgraph.rofl.md#fn_node) P [is nearest to](#nearest_v) a node G.

<a id="throw_fn"></a>`throw_fn`(S, V, N) if all of:
  - [`throws`](#throws)(S, V);
  - G [is nearest to](#nearest_v) a node S;
  - [`thrower_name`](#thrower_name)(G, N).

> a `reject(V)` in the executor of `new Promise` is a throw too, said in the function that makes the promise

`throw_fn`(S, V, N) either:

1. if all of:
   - [`reject_call`](js-controlflow.rofl.md#reject_call)(C, S);
   - [`rejects_with`](js-controlflow.rofl.md#rejects_with)(S, V);
   - G [is nearest to](#nearest_v) a node C;
   - [`thrower_name`](#thrower_name)(G, N);
2. if all of:
   - [`x_refuse`](js-text.rofl.md#x_refuse)(S);
   - G [is nearest to](#nearest_v) S;
   - [`thrower_name`](#thrower_name)(G, N);
   - V is S.

> outside any function the file stands where the name would

`throw_fn`(S, V, File) either:

1. if all of:
   - [`throws`](#throws)(S, V);
   - [`at`](#at)(S, File, something);
   - unless a node S [is inside a function](js-controlflow.rofl.md#in_fn);
2. if all of:
   - [`reject_call`](js-controlflow.rofl.md#reject_call)(C, S);
   - [`rejects_with`](js-controlflow.rofl.md#rejects_with)(S, V);
   - [`at`](#at)(C, File, something);
   - unless a node C [is inside a function](js-controlflow.rofl.md#in_fn);
3. if all of:
   - [`x_refuse`](js-text.rofl.md#x_refuse)(S);
   - [`at`](#at)(S, File, something);
   - V is S;
   - unless a node S [is inside a function](js-controlflow.rofl.md#in_fn).

> the way of the throw is the walk's (`ends`, js-walk-throws.rofl): up the calls, and with a promise wherever it is kept or
> handed, to the try around the `await`, to `.catch(h)` or `.then(f, h)`

`throw_caught` of Fn, S and T is read through its rules and never stored.

`throw_out` of Fn, S and G is read through its rules and never stored.

<a id="throw_caught"></a>`throw_caught`(Fn, S, T) if all of:
  - [`throw_fn`](#throw_fn)(S, something, Fn);
  - [`ends`](js-answers.rofl.md#ends)(S, T);
  - [`is_try`](js-walk-throws.rofl.md#is_try)(T).

<a id="throw_out"></a>`throw_out`(Fn, S, G) if all of:
  - [`throw_fn`](#throw_fn)(S, something, Fn);
  - [`ends`](js-answers.rofl.md#ends)(S, G);
  - [`lets_out`](#lets_out)(G).

> ...and gets out of a promise nobody waits for: dropped, not awaited, returned, chained or kept

`throw_out`(Fn, S, X) either:

1. if [`throw_fn`](#throw_fn)(S, something, Fn) and [`ends`](js-answers.rofl.md#ends)(S, drop(X));
2. if all of:
   - [`throws`](#throws)(S, something);
   - [`at`](#at)(S, Fn, something);
   - X is Fn;
   - unless S [is inside a function](js-controlflow.rofl.md#in_fn);
   - unless [`tried`](js-dataflow.rofl.md#tried)(S) in the walk.

> ...with the place that takes it, the `catch` clause or the `.catch(h)`, and what the handler does then: `stops` there,
> `same` or `wrapped` when it throws on

`caught_by` of Fn, S, H and Then is read through its rules and never stored.

<a id="caught_by"></a>`caught_by`(Fn, S, H, Then) if all of:
  - [`throw_fn`](#throw_fn)(S, something, Fn);
  - [`ends`](js-answers.rofl.md#ends)(S, T);
  - [`handler_at`](#handler_at)(T, H);
  - [`goes_on`](#goes_on)(T, Then).

<a id="handler_at"></a>`handler_at`(T, H) either:

1. if [`is_try`](js-walk-throws.rofl.md#is_try)(T) and [the catch](js-dataflow.rofl.md#catch_of) of T is H;
2. if [`k_catch`](js-walk-throws.rofl.md#k_catch)(T) and H is T.

<a id="goes_on"></a>`goes_on`(T, N) either:

1. if all of:
   - [`is_try`](js-walk-throws.rofl.md#is_try)(T);
   - N is `stops`;
   - unless [`throws_on`](#throws_on)(T);
2. if [`is_try`](js-walk-throws.rofl.md#is_try)(T) and [`rethrown`](#rethrown)(T, something, N).

<a id="throws_on"></a>`throws_on`(T) if [`rethrown`](#rethrown)(T, something, something).

> IF A FUNCTION BEGAN TO THROW: the question is a fact the asker writes, `began_to_throw[error]("f").`; each call of f (or
> the `await` its rejection comes out of), the handler the throw would come to from there, and what that does; `gets out`
> at the entry nothing above catches it in

<a id="would_go"></a>`would_go`(Fn, C, N) either:

1. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`comes`](js-taint.rofl.md#comes)(C, F) in the walk;
   - [`x_try`](js-text.rofl.md#x_try)(C, N);
2. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`comes`](js-taint.rofl.md#comes)(C, F) in the walk;
   - [`x_fn`](js-text.rofl.md#x_fn)(C, N);
   - unless [`tried`](js-dataflow.rofl.md#tried)(C) in the walk;
3. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`rejects`](js-walk-throws.rofl.md#rejects)(C, F);
   - [`lands_at`](js-walk-throws.rofl.md#lands_at)(C, N);
4. if all of:
   - [`would_wait`](#would_wait)(Fn, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) wait(C);
   - [`lands_at`](js-walk-throws.rofl.md#lands_at)(C, N).

<a id="would_wait"></a>`would_wait`(Fn, T) if all of:
  - [`began_to_throw`](#began_to_throw)(Fn);
  - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
  - [`rejects`](js-walk-throws.rofl.md#rejects)(w(T), F).

`would_wait`(Fn, U) if [`would_wait`](#would_wait)(Fn, T) and [`up`](js-types.rofl.md#up)(w(U), w(T)) in the walk.

`would_go`(Fn, C, N) if [`would_go`](#would_go)(Fn, C, M) and [`up`](js-types.rofl.md#up)(N, M) in the walk.

<a id="would_catch"></a>`would_catch`(Fn, C, H, Then) either:

1. if all of:
   - [`would_go`](#would_go)(Fn, C, T);
   - [`handler_at`](#handler_at)(T, H);
   - [`goes_on`](#goes_on)(T, Then);
2. if [`would_go`](#would_go)(Fn, C, H), [`lets_out`](#lets_out)(H), and Then is "gets out".

<a id="lets_out"></a>`lets_out`(G) either:

1. if [`err_entry`](#err_entry)(G);
2. if a call C [calls back](js-callgraph.rofl.md#calls_back) G `later`, unless [`promise_call`](#promise_call)(C, something, something).

Declared as facts:

- <a id="began_to_throw"></a>`began_to_throw` — no rows: declared so a rule may read it

> a function nothing calls and nothing hands on is run from outside; one handed to a call the model does not see into
> may be run under a try there, and is claimed neither way
> a component is run by the package that draws its element (js-jsx.rofl)

`lets_out`(G) either:

1. if [`pkg_draws`](js-jsx.rofl.md#pkg_draws)(E, something) and [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
2. if G is a [function](js-callgraph.rofl.md#fn_node), unless [`called_in_corpus`](#called_in_corpus)(G).

<a id="called_in_corpus"></a>`called_in_corpus`(G) either:

1. if some invocation [ends up running](js-answers.rofl.md#runs_here) G;
2. if some invocation [may run](js-answers.rofl.md#may_run) G;
3. if [`runs`](js-callgraph.rofl.md#runs)(something, G) in the walk;
4. if some invocation [passes](js-dataflow.rofl.md#arg_at) a node X at some index and X [holds the node](js-dataflow.rofl.md#node_of) G.

