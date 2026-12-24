---
world: js-walk-effects
books: code, effect, flow, tree, walk
default: walk
---

# js-walk-effects

> WHAT A FUNCTION DOES OUTSIDE: `de(F, E)` by a call written in it, `te(F, E)` by a function it runs or waits for, `fe` either.
> A name of the host is where a use may end: `this.fs.readFile(..)` walks back to `fs`.

Reads:

- from js-answers, in the effect: [handed_run](js-answers.rofl.md#handed_run)
- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs), [top_call](js-callgraph.rofl.md#top_call)
- from js-dataflow, in the flow: [external_value](js-dataflow.rofl.md#external_value)
- from js-named-calls: [arg](js-named-calls.rofl.md#arg), [callee](js-named-calls.rofl.md#callee), [does](js-named-calls.rofl.md#does), [enters](js-named-calls.rofl.md#enters), [full](js-named-calls.rofl.md#full), [mem](js-named-calls.rofl.md#mem), [param](js-named-calls.rofl.md#param), [result](js-named-calls.rofl.md#result), [takes](js-named-calls.rofl.md#takes)
- from js-text: [cat](js-text.rofl.md#cat), [e_eff](js-text.rofl.md#e_eff), [e_made](js-text.rofl.md#e_made), [e_root](js-text.rofl.md#e_root), [has](js-text.rofl.md#has), [imp](js-text.rofl.md#imp), [x_cb](js-text.rofl.md#x_cb), [x_fn](js-text.rofl.md#x_fn)
- from js-walk: [by_param](js-walk.rofl.md#by_param), [host_door](js-walk.rofl.md#host_door), [hruns](js-walk.rofl.md#hruns), [inner](js-walk.rofl.md#inner), [j_at](js-walk.rofl.md#j_at), [j_full](js-walk.rofl.md#j_full), [open](js-walk.rofl.md#open), [plain_door](js-walk.rofl.md#plain_door)
- from js-walk-throws: [born_of](js-walk-throws.rofl.md#born_of), [w_in](js-walk-throws.rofl.md#w_in), [waits](js-walk-throws.rofl.md#waits)
- from outside these files, in the tree:
  - <a id="at"></a>`at`

A key K is asked for either:

1. if [`e_eff`](js-text.rofl.md#e_eff)(something, K, something);
2. if [`cat`](js-text.rofl.md#cat)(something, K, something).

<a id="is_host"></a>`is_host`(X, T) if [`e_root`/`e_made`](js-text.rofl.md#e_root)(X, T).

`is_host`(C, T2) if [`o_site`](#o_site)(C, T, K) and [`cat`](js-text.rofl.md#cat)(T, K, T2).

<a id="o_site"></a>`o_site`(C, T, K) if all of:
  - [`is_host`](#is_host)(X, T);
  - a node X [is asked](js-named-calls.rofl.md#does) at(K, to(a node N));
  - an invocation C [calls what is at](js-named-calls.rofl.md#callee) N.

`o_site`(C, T, "") if [`is_host`](#is_host)(X, T) and a node X [is asked](js-named-calls.rofl.md#does) run(C).

`o_site`(C, T, K) if all of:
  - [`is_host`](#is_host)(X, T);
  - a node N [reads the key](js-named-calls.rofl.md#mem) of a node X a key K;
  - N [is asked](js-named-calls.rofl.md#does) run(C).

`o_site`(C, R, K) if all of:
  - [`is_host`](#is_host)(X, T);
  - a node X [is asked](js-named-calls.rofl.md#does) run(C);
  - [`cat`](js-text.rofl.md#cat)(R, K, T).

> `promisify(read)` is read

A node is asked a job J if [`promised`](#promised)(P, it) and a node P [is asked](js-named-calls.rofl.md#does) J.

<a id="promised"></a>`promised`(P, X) if all of:
  - an invocation P [calls what is at](js-named-calls.rofl.md#callee) a node N;
  - [`e_root`](js-text.rofl.md#e_root)(N, "util.promisify");
  - P [gets](js-named-calls.rofl.md#arg) at 0 a node X.

> who does it: the function the call stands in, or the file, for code at its top

<a id="does_it"></a>`does_it`(C, F) either:

1. if [`x_fn`](js-text.rofl.md#x_fn)(C, F);
2. if C [runs at the top of](js-callgraph.rofl.md#top_call) F.

<a id="de"></a>`de`(F, E) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E and [`does_it`](#does_it)(C, F).

<a id="fe"></a>`fe`(F, E) either:

1. if [`de`](#de)(F, E);
2. if [`te`](#te)(F, E).

<a id="te"></a>`te`(F, E) if all of:
  - [`fe`](#fe)(G, E);
  - [`enters`](js-named-calls.rofl.md#enters)(C, G);
  - [`does_it`](#does_it)(C, F);
  - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk.

> `retry(save)` does what save does, and retry, which only runs what it is handed, does not, nor its other callers

`te`(F, E) if [`fe`](#fe)(G, E), [`hands_run`](#hands_run)(X, G), and [`does_it`](#does_it)(X, F).

<a id="run_by_param"></a>`run_by_param`(G) if [`by_param`](js-walk.rofl.md#by_param)(C, something) and [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk.

<a id="handed_as"></a>`handed_as`(X, G) either:

1. if an invocation X [gets](js-named-calls.rofl.md#arg) at some index a node G;
2. if [`handed_as`](#handed_as)(X, E) and a node E [is the value of](js-named-calls.rofl.md#takes) a node G;
3. if [`handed_as`](#handed_as)(X, E) and [`imp`](js-text.rofl.md#imp)(E, G).

<a id="hands_run"></a>`hands_run`(X, G) either:

1. if [`handed_as`](#handed_as)(X, G) and [`run_by_param`](#run_by_param)(G);
2. if all of:
   - [`handed_as`](#handed_as)(X, O);
   - [`has`](js-text.rofl.md#has)(O, something, G);
   - [`run_by_param`](#run_by_param)(G).

`handed_run`(C, G), in the walk if all of:
  - [`by_param`](js-walk.rofl.md#by_param)(C, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk;
  - [`hands_run`](#hands_run)(something, G).

`te`(F, E) if all of:
  - [`fe`](#fe)(G, E);
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, G);
  - [`x_cb`](js-text.rofl.md#x_cb)(C, I, `at_once` or `at_once_caught`);
  - [`does_it`](#does_it)(C, F).

> what is waited for is done by the one who waits

`te`(F, E) either:

1. if all of:
   - [`fe`](#fe)(G, E);
   - [`born_of`](js-walk-throws.rofl.md#born_of)(G, X);
   - [`does_it`](#does_it)(X, F);
2. if [`fe`](#fe)(G, E), [`born_of`](js-walk-throws.rofl.md#born_of)(G, w(T)), and F is w(T);
3. if all of:
   - [`fe`](#fe)(w(T), E);
   - [`w_in`](js-walk-throws.rofl.md#w_in)(T, U);
   - [`waits`](js-walk-throws.rofl.md#waits)(U);
   - F is w(U);
4. if [`fe`](#fe)(w(T), E), [`w_in`](js-walk-throws.rofl.md#w_in)(T, wait(w(U))), and F is w(U);
5. if all of:
   - [`fe`](#fe)(w(T), E);
   - [`w_in`](js-walk-throws.rofl.md#w_in)(T, wait(X));
   - [`does_it`](#does_it)(X, F).

`born`(X) if [`is_host`](#is_host)(X, something).

<a id="host_at"></a>`host_at`(T, K, J) if a job T [asks the key](js-walk.rofl.md#j_at) K and J, and [`host_k`](#host_k)(K).

A node is asked at(K, J) if all of:
  - it [opens](js-walk.rofl.md#open) a job T;
  - [`is_host`](#is_host)(it, something);
  - [`host_at`](#host_at)(T, K, J).

<a id="host_k"></a>`host_k`(K) either:

1. if [`e_eff`](js-text.rofl.md#e_eff)(something, K, something);
2. if [`cat`](js-text.rofl.md#cat)(something, K, something).

> WHAT A PACKAGE MADE (`this.win.focus()`, the window kept in a field, made by `electron`): the thing under the call walks
> back to where it is born, and there the text knows the package. `pkg(E, S)`: E is a thing of the package S; so are its
> members, what they give back, and what they hand a function given to them

A key K is asked for if some node [reads the key](js-named-calls.rofl.md#mem) of some node K.

<a id="pkg_here"></a>`pkg_here`(X, S) if a node X [comes out of](js-dataflow.rofl.md#external_value) a module S and [`at`](#at)(X, something, something).

`pkg_here`(E, S) if a node X [comes out of](js-dataflow.rofl.md#external_value) a module S and a node E [may be](js-api-effects.rofl.md#may_be) as `node` X.

<a id="of_pkg"></a>`of_pkg`(E) either:

1. if [`pkg_here`](#pkg_here)(E, something);
2. if [`pkg_of`](#pkg_of)(E, something).

<a id="asked_of"></a>`asked_of`(E, J) either:

1. if [`of_pkg`](#of_pkg)(E) and a node E [is asked](js-named-calls.rofl.md#does) a job J;
2. if [`of_pkg`](#of_pkg)(E) and an invocation E [is asked of its result](js-named-calls.rofl.md#result) J;
3. if [`of_pkg`](#of_pkg)(E), and a node E [is asked within](js-walk.rofl.md#inner) some frame and J.

<a id="pkg"></a>`pkg`(E, S) if [`pkg_here`](#pkg_here)(E, S) and [`asked_of`](#asked_of)(E, something).

> its jobs are said of the package and not of each thing of it: the things of one package share nearly all of them

<a id="pkg_job"></a>`pkg_job`(S, T) if all of:
  - [`pkg`](#pkg)(E, S);
  - [`asked_of`](#asked_of)(E, T);
  - a job T [holds work](js-named-calls.rofl.md#full).

`pkg_job`(S, U) if [`pkg_job`](#pkg_job)(S, T) and a job T [holds the job](js-walk.rofl.md#j_full) U.

`pkg_job`(S, gu(U)) if [`pkg_job`](#pkg_job)(S, gd(U)) and [`plain_door`/`host_door`](js-walk.rofl.md#plain_door)(U).

<a id="pkg_of"></a>`pkg_of`(N, S) if [`pkg`](#pkg)(E, S) and [`asked_of`](#asked_of)(E, at(something, to(N))).

`pkg_of`(N, S) if [`pkg_job`](#pkg_job)(S, U), and a job U [asks the key](js-walk.rofl.md#j_at) some key and to(N).

`pkg_of`(C, S) if [`pkg_of`](#pkg_of)(N, S) and an invocation C [calls what is at](js-named-calls.rofl.md#callee) a node N.

`pkg_of`(C, S) if [`pkg`](#pkg)(E, S) and [`asked_of`](#asked_of)(E, run(C)).

`pkg_of`(U, S) if all of:
  - [`pkg_of`](#pkg_of)(C, S);
  - [`handed_as`](#handed_as)(C, F);
  - [`param`](js-named-calls.rofl.md#param)(U, F, something).

`pkg`(E, S) if [`pkg_of`](#pkg_of)(E, S) and [`asked_of`](#asked_of)(E, something).

