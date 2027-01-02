---
world: js-libraries
books: code, effect, flow, main, value, walk
default: walk
---

# js-libraries

> js-libraries.rofl — WHAT A LIBRARY DOES WITH A FUNCTION IT IS HANDED. The library's own code is not in the program, so
> each is a row, by the package and the name it exports (`""` the module itself, `import throttle from "lodash/throttle"`):
>   lib_gives(P, F, I)        the call gives a function that runs argument I with the arguments it is called with
>   lib_runs(P, F, I, When)   the call runs argument I (at_once, or later: after the program has gone on)
>   lib_runs_key(P, F, K)     ...the function under the key K of its options, in the call
>   lib_member_runs(P, F, K, M) the member M of what the call gives runs the function under the key K of its options
>   lib_same(P, F)            the call gives back what its function returned
> A call is the library's where its name is imported from it, or walks back to a name that is (a wrapper of the program:
> `export const createAppThunk = createAsyncThunk.withTypes<..>()`).
> Redux is told by the name `dispatch`: what is handed on as `dispatch` came from a store, through hooks and parameters
> typed by hand, and a function given to it is a thunk, run at once.

Reads:

- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at), [api_call](js-api-effects.rofl.md#api_call)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [external_module](js-dataflow.rofl.md#external_module), [free_global](js-dataflow.rofl.md#free_global)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [result](js-jsx.rofl.md#result)
- from js-text: [x_async](js-text.rofl.md#x_async), [x_ret](js-text.rofl.md#x_ret)
- from js-walk: [hruns](js-walk.rofl.md#hruns)
- from js-walk-effects: [asked_of](js-walk-effects.rofl.md#asked_of), [o_site](js-walk-effects.rofl.md#o_site)
- from js-walk-questions: [jobs_in](js-walk-questions.rofl.md#jobs_in), [leads](js-walk-questions.rofl.md#leads)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner)
- from js-walk-throws: [waited](js-walk-throws.rofl.md#waited)
- from outside these files, in the value:
  - <a id="construct"></a>`construct`
  - <a id="ref"></a>`ref`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="rd_t"></a>Rd(T, M) waits on a key if [`member_met`](#member_met)(something, rd(T, M)).

Declared as facts:

- <a id="lib_gives"></a>`lib_gives` — rows in this file
- <a id="lib_runs"></a>`lib_runs` — rows in this file
- <a id="lib_runs_key"></a>`lib_runs_key` — rows in this file
- <a id="lib_member_runs"></a>`lib_member_runs` — rows in this file
- <a id="lib_same"></a>`lib_same` — rows in this file
- <a id="lib_also"></a>`lib_also` — rows in this file
- <a id="redux_lib"></a>`redux_lib` — rows in this file

> one library under several names

`lib_also` lists:

| arg 1 | arg 2 |
|---|---|
| "lodash-es" | "lodash" |
| "underscore" | "lodash" |
| "react-query" | "@tanstack/react-query" |
| "@tanstack/vue-query" | "@tanstack/react-query" |
| "@tanstack/solid-query" | "@tanstack/react-query" |
| "@tanstack/svelte-query" | "@tanstack/react-query" |
| "preact/hooks" | "react" |
| "preact/compat" | "react" |

`lib_gives` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "lodash" | "throttle" | 0 |
| "lodash" | "debounce" | 0 |
| "lodash" | "once" | 0 |
| "lodash" | "memoize" | 0 |
| "lodash" | "negate" | 0 |
| "lodash" | "unary" | 0 |
| "lodash" | "ary" | 0 |
| "lodash" | "curry" | 0 |
| "lodash" | "after" | 1 |
| "lodash" | "before" | 1 |
| "throttle-debounce" | "throttle" | 1 |
| "throttle-debounce" | "debounce" | 1 |
| "lodash.throttle" | "" | 0 |
| "lodash.debounce" | "" | 0 |
| "lodash.once" | "" | 0 |
| "lodash.memoize" | "" | 0 |
| "memoize-one" | "" | 0 |
| "p-memoize" | "" | 0 |
| "p-debounce" | "" | 0 |
| "p-throttle" | "" | 0 |
| "use-debounce" | "useDebouncedCallback" | 0 |
| "once" | "" | 0 |
| "wrappy" | "" | 0 |
| "debounce" | "" | 0 |
| "react" | "useCallback" | 0 |
| "react" | "useEffectEvent" | 0 |
| "react" | "memo" | 0 |
| "react" | "forwardRef" | 0 |
| "react" | "cache" | 0 |
| "mobx" | "action" | 0 |
| "mobx-react-lite" | "observer" | 0 |
| "mobx-react" | "observer" | 0 |

> `dispatch(fetchUser(id))`: the thunk runs the payload creator with id

`lib_gives` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "@reduxjs/toolkit" | "createAsyncThunk" | 1 |

`lib_runs` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| "react" | "useMemo" | 0 | `at_once` |
| "react" | "useState" | 0 | `at_once` |
| "react" | "startTransition" | 0 | `at_once` |
| "react" | "useEffect" | 0 | `later` |
| "react" | "useLayoutEffect" | 0 | `later` |
| "react" | "useInsertionEffect" | 0 | `later` |
| "react-dom" | "flushSync" | 0 | `at_once` |
| "react-dom" | "unstable_batchedUpdates" | 0 | `at_once` |
| "react-redux" | "batch" | 0 | `at_once` |
| "mobx" | "runInAction" | 0 | `at_once` |
| "mobx" | "transaction" | 0 | `at_once` |
| "p-retry" | "" | 0 | `at_once` |
| "async-retry" | "" | 0 | `at_once` |
| "p-map" | "" | 1 | `at_once` |
| "p-queue" | "" | 0 | `at_once` |
| "lodash" | "forEach" | 1 | `at_once` |
| "lodash" | "each" | 1 | `at_once` |
| "lodash" | "map" | 1 | `at_once` |
| "lodash" | "filter" | 1 | `at_once` |
| "lodash" | "reduce" | 1 | `at_once` |
| "lodash" | "find" | 1 | `at_once` |
| "lodash" | "some" | 1 | `at_once` |
| "lodash" | "every" | 1 | `at_once` |
| "lodash" | "flatMap" | 1 | `at_once` |
| "lodash" | "mapValues" | 1 | `at_once` |
| "lodash" | "keyBy" | 1 | `at_once` |
| "lodash" | "groupBy" | 1 | `at_once` |
| "lodash" | "sortBy" | 1 | `at_once` |
| "lodash" | "uniqBy" | 1 | `at_once` |
| "lodash" | "times" | 1 | `at_once` |
| "lodash" | "attempt" | 0 | `at_once_caught` |
| "lodash" | "defer" | 0 | `later` |
| "lodash" | "delay" | 0 | `later` |

`lib_same` lists:

| arg 1 | arg 2 |
|---|---|
| "react" | "useMemo" |
| "react-dom" | "flushSync" |
| "mobx" | "runInAction" |
| "mobx" | "transaction" |
| "p-retry" | "" |
| "async-retry" | "" |

`lib_runs_key` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "@tanstack/react-query" | "useQuery" | "queryFn" |
| "@tanstack/react-query" | "useInfiniteQuery" | "queryFn" |
| "@tanstack/react-query" | "useSuspenseQuery" | "queryFn" |

> host_runs_key(R, M, K): node's M of the module R runs the function under the key K of its options: how a request is given its
> socket, and how a name is looked up (`lookup` given to http itself is not named: where the socket is made by a function it is
> net that runs it, and of 27 names over the records 25 were at the wrong call)

In the main:

<a id="host_runs_key"></a>`host_runs_key`(N, M, E) either:

1. if [`http_asks`](#http_asks)(M), N is "http", and E is "createConnection";
2. if [`http_asks`](#http_asks)(M), N is "https", and E is "createConnection".

`host_runs_key` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "net" | "connect" | "lookup" |
| "net" | "createConnection" | "lookup" |
| "tls" | "connect" | "lookup" |

> new_runs_key(C, K): `new C({ [K]: f })`, a class every host has, runs f while it is made (the standard of streams)

<a id="new_runs_key"></a>`new_runs_key` lists:

| arg 1 | arg 2 |
|---|---|
| "ReadableStream" | "start" |
| "TransformStream" | "start" |
| "WritableStream" | "start" |

`http_asks` includes "request", "get".

`lib_member_runs` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| "@tanstack/react-query" | "useMutation" | "mutationFn" | "mutate" |
| "@tanstack/react-query" | "useMutation" | "mutationFn" | "mutateAsync" |

Declared as facts:

- <a id="http_asks"></a>`http_asks` — rows in this file

> lib_lays(P, F): the call puts what its other arguments hold on the first, and gives the first back

`lib_lays` lists:

| arg 1 | arg 2 |
|---|---|
| "lodash" | "extend" |
| "lodash" | "assign" |
| "lodash" | "assignIn" |
| "lodash" | "defaults" |
| "lodash" | "merge" |
| "lodash.assign" | "" |
| "lodash.defaults" | "" |
| "lodash.merge" | "" |
| "object-assign" | "" |

`redux_lib` includes "redux", "react-redux", "@reduxjs/toolkit", "redux-thunk".

Declared as facts:

- <a id="lib_lays"></a>`lib_lays` — rows in this file

> THE CALLS OF THEM

In the walk:

<a id="lib_known"></a>`lib_known`(P, F) either:

1. if [`lib_gives`](#lib_gives)(P, F, something);
2. if [`lib_runs`](#lib_runs)(P, F, something, something);
3. if [`lib_runs_key`](#lib_runs_key)(P, F, something);
4. if [`lib_member_runs`](#lib_member_runs)(P, F, something, something);
5. if [`lib_lays`](#lib_lays)(P, F).

> a package's own spelling: `lodash/throttle` is throttle of lodash

<a id="lib_in"></a>`lib_in`(P, N, F) either:

1. if [`lib_known`](#lib_known)(P, F) and N is P;
2. if [`lib_known`](#lib_known)(N, F) and [`lib_also`](#lib_also)(P, N).

<a id="lib_name"></a>`lib_name`(Q, F, P, F) if [`lib_in`](#lib_in)(Q, P, F).

`lib_name`(S, "", P, F) if [`lib_in`](#lib_in)(Q, P, F), F differs from "", and S is concat(Q, concat("/", F)).

<a id="lib_text"></a>`lib_text`(T, P, F) either:

1. if [`lib_name`](#lib_name)(Q, K, P, F), K differs from "", and T is concat(Q, concat(".", K));
2. if [`lib_name`](#lib_name)(T, K, P, F) and K is "".

<a id="lib_site"></a>`lib_site`(C, P, F) if [`lib_here`](#lib_here)(C, P, F).

<a id="lib_here"></a>`lib_here`(C, P, F) either:

1. if [`lib_name`](#lib_name)(Q, K, P, F) and [`api_call`](js-api-effects.rofl.md#api_call)(C, Q, K);
2. if all of:
   - [`lib_name`](#lib_name)(Q, F, P, F);
   - [`api_call`](js-api-effects.rofl.md#api_call)(C, Q, K);
   - K is "default";
   - F is "".

`lib_site`(C, P, F) if [`lib_text`](#lib_text)(T, P, F) and [`o_site`](js-walk-effects.rofl.md#o_site)(C, T, "").

A key K is asked for if [`lib_name`](#lib_name)(something, K, something, something).

<a id="hands_q"></a>`hands_q`(C, X) if [`typed_same`](#typed_same)(C, X).

<a id="typed_same"></a>`typed_same`(C, X) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K and K is "withTypes".

> WHAT THEY RUN, said to the walk

<a id="same"></a>`same`(C, X) if all of:
  - [`lib_site`](#lib_site)(C, P, F);
  - [`lib_gives`](#lib_gives)(P, F, I);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="x_cb"></a>`x_cb`(C, I, W) either:

1. if [`lib_site`](#lib_site)(C, P, F) and [`lib_runs`](#lib_runs)(P, F, I, W);
2. if [`opt_run`](#opt_run)(C, K, something), I is opt(K), and W is `at_once_caught`.

> a function the host is handed under a key of its options, which stand first or after a url, a port or a path

`x_cb`(C, opt(K), `at_once`) if [`host_opt`](#host_opt)(C, K, something).

A key K is asked for if [`host_runs_key`](#host_runs_key)(something, something, K).

<a id="jobs"></a>A job hands on it if [`host_opt`](#host_opt)(C, K, something) and it is hrun(C, opt(K)).

A key K is asked for if [`new_runs_key`](#new_runs_key)(something, K).

<a id="host_opt"></a>`host_opt`(C, K, O) either:

1. if all of:
   - [`construct`](#construct)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) M in some file;
   - [`new_runs_key`](#new_runs_key)(M, K);
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 a node O;
2. if all of:
   - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and M;
   - [`host_runs_key`](#host_runs_key)(R, M, K);
   - C [gets](js-jsx.rofl.md#arg) at some index a node O.

A node is asked at(K, hrun(C, opt(K))) if [`host_opt`](#host_opt)(C, K, it).

<a id="opt_run"></a>`opt_run`(C, K, V) if all of:
  - [`lib_site`](#lib_site)(C, P, F);
  - [`lib_runs_key`](#lib_runs_key)(P, F, K);
  - an invocation C [gets](js-jsx.rofl.md#arg) at 0 a node O;
  - [`has`](js-jsx.rofl.md#has)(O, K, V).

A node is asked hrun(C, opt(K)) if [`opt_run`](#opt_run)(C, K, it).

> `const { mutate } = useMutation({ mutationFn })`: what is done with the member is done with the function

<a id="gives_member"></a>`gives_member`(C, M, V) if all of:
  - [`lib_site`](#lib_site)(C, P, F);
  - [`lib_member_runs`](#lib_member_runs)(P, F, K, M);
  - an invocation C [gets](js-jsx.rofl.md#arg) at 0 a node O;
  - [`has`](js-jsx.rofl.md#has)(O, K, V).

<a id="lib_key"></a>`lib_key`(M) if [`lib_member_runs`](#lib_member_runs)(something, something, something, M).

A key M is asked for if [`lib_key`](#lib_key)(M).

<a id="member_met"></a>`member_met`(V, J) either:

1. if [`gives_member`](#gives_member)(C, M, V) and [`asked_of`](js-walk-effects.rofl.md#asked_of)(C, at(M, J));
2. if all of:
   - [`gives_member`](#gives_member)(C, M, V);
   - [`asked_of`](js-walk-effects.rofl.md#asked_of)(C, T);
   - a job T [leads to the key](js-walk-questions.rofl.md#leads) M;
   - J is rd(T, M).

<a id="obj_key"></a>`obj_key`(M) if [`lib_key`](#lib_key)(M).

<a id="looked"></a>`looked`(T) if [`member_met`](#member_met)(something, T).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `member_met` | `run` |
| `member_met` | `back` |
| `member_met` | `hrun` |

A node is asked a job J if all of:
  - [`member_met`](#member_met)(it, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, J);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`member_met`, Kind).

> ts-pattern, `match(x).with('a', () => A).otherwise(() => B)`: the last call of the chain gives what one of its functions gave

`pat_arm` includes "with", "when", "otherwise".

`pat_end` includes "otherwise", "exhaustive", "run".

<a id="matching"></a>`matching`(C) either:

1. if [`api_call`](js-api-effects.rofl.md#api_call)(C, "ts-pattern", "match");
2. if [`matching`](#matching)(X) and C [calls a member](js-callgraph.rofl.md#member_call) of a node X some key.

<a id="pat_fn"></a>`pat_fn`(C, I) if all of:
  - [`matching`](#matching)(X);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`pat_arm`](#pat_arm)(K);
  - C [passes](js-dataflow.rofl.md#arg_at) some node at an index I;
  - an index J is I + 1;
  - unless C [passes](js-dataflow.rofl.md#arg_at) some node at J.

`x_cb`(C, I, `at_once`) if [`pat_fn`](#pat_fn)(C, I).

<a id="chain_end"></a>`chain_end`(C) if all of:
  - [`matching`](#matching)(X);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key K;
  - [`pat_end`](#pat_end)(K).

<a id="chain_asked"></a>`chain_asked`(C, J) if [`chain_end`](#chain_end)(C) and an invocation C [is asked of its result](js-jsx.rofl.md#result) J.

`chain_asked`(C, J) if [`chain_end`](#chain_end)(C), and a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and J.

`chain_asked`(X, J) if all of:
  - [`chain_asked`](#chain_asked)(C, J);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X some key;
  - [`matching`](#matching)(X).

A node is asked a job J if all of:
  - [`pat_fn`](#pat_fn)(C, I);
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, F);
  - [`x_ret`](js-text.rofl.md#x_ret)(F, it);
  - [`chain_asked`](#chain_asked)(C, J).

Declared as facts:

- <a id="pat_arm"></a>`pat_arm` — rows in this file
- <a id="pat_end"></a>`pat_end` — rows in this file

> a thunk

<a id="redux_here"></a>`redux_here`(S) if a module S [is an external module](js-dataflow.rofl.md#external_module) and [`redux_lib`](#redux_lib)(S).

<a id="on_dispatch"></a>`on_dispatch`(C) either:

1. if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K and K is "dispatch";
2. if [`callee`](js-jsx.rofl.md#callee)(C, N) in the value, [`ref`](#ref)(N, K), and K is "dispatch".

<a id="dispatches"></a>`dispatches`(C) if [`on_dispatch`](#on_dispatch)(C) and [`redux_here`](#redux_here)(something).

`x_cb`(C, 0, `at_once`) if [`dispatches`](#dispatches)(C).

<a id="hands_back"></a>`hands_back`(C, N) either:

1. if [`dispatches`](#dispatches)(C) and N is 0;
2. if [`lib_site`](#lib_site)(C, P, F), [`lib_same`](#lib_same)(P, F), and N is 0.

A node is asked a job J if all of:
  - [`hands_back`](#hands_back)(C, I);
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, F);
  - [`x_ret`](js-text.rofl.md#x_ret)(F, it);
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) J.

<a id="born_by_host"></a>`born_by_host`(F, X) if all of:
  - [`hands_back`](#hands_back)(C, I);
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, F);
  - [`waited`](js-walk-throws.rofl.md#waited)(C, X);
  - [`x_async`](js-text.rofl.md#x_async)(F).

