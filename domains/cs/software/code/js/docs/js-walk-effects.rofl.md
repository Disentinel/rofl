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
- from js-search, in the search: [does](js-search.rofl.md#does)
- from js-text: [arg](js-text.rofl.md#arg), [callee](js-text.rofl.md#callee), [cat](js-text.rofl.md#cat), [e_eff](js-text.rofl.md#e_eff), [e_made](js-text.rofl.md#e_made), [e_root](js-text.rofl.md#e_root), [has](js-text.rofl.md#has), [imp](js-text.rofl.md#imp), [mem](js-text.rofl.md#mem), [param](js-text.rofl.md#param), [slot_fn](js-text.rofl.md#slot_fn), [takes](js-text.rofl.md#takes), [x_cb](js-text.rofl.md#x_cb), [x_fn](js-text.rofl.md#x_fn)
- from js-walk: [by_param](js-walk.rofl.md#by_param), [enters](js-walk.rofl.md#enters), [full](js-walk.rofl.md#full), [hruns](js-walk.rofl.md#hruns), [inner](js-walk.rofl.md#inner), [j_at](js-walk.rofl.md#j_at), [j_full](js-walk.rofl.md#j_full), [open](js-walk.rofl.md#open), [result](js-walk.rofl.md#result), [tok](js-walk.rofl.md#tok), [typed_call](js-walk.rofl.md#typed_call)
- from js-walk-throws: [born_of](js-walk-throws.rofl.md#born_of), [jobs](js-walk-throws.rofl.md#jobs), [waits](js-walk-throws.rofl.md#waits)
- from outside these files, in the tree:
  - <a id="at"></a>`at`

<a id="known"></a>`known`(K) either:

1. if [`e_eff`](js-text.rofl.md#e_eff)(something, K, something);
2. if [`cat`](js-text.rofl.md#cat)(something, K, something).

<a id="is_host"></a>`is_host`(X, T) if [`e_root`/`e_made`](js-text.rofl.md#e_root)(X, T).

`is_host`(C, T2) if [`o_site`](#o_site)(C, T, K) and [`cat`](js-text.rofl.md#cat)(T, K, T2).

<a id="o_site"></a>`o_site`(C, T, K) if all of:
  - [`is_host`](#is_host)(X, T);
  - [`does`](js-search.rofl.md#does)(X, at(K, to(N))) in the walk;
  - [`callee`](js-text.rofl.md#callee)(C, N).

`o_site`(C, T, "") if [`is_host`](#is_host)(X, T) and [`does`](js-search.rofl.md#does)(X, run(C)) in the walk.

`o_site`(C, T, K) if all of:
  - [`is_host`](#is_host)(X, T);
  - [`mem`](js-text.rofl.md#mem)(N, X, K);
  - [`does`](js-search.rofl.md#does)(N, run(C)) in the walk.

`o_site`(C, R, K) if all of:
  - [`is_host`](#is_host)(X, T);
  - [`does`](js-search.rofl.md#does)(X, run(C)) in the walk;
  - [`cat`](js-text.rofl.md#cat)(R, K, T).

> `promisify(read)` is read

`does`(X, J), in the walk if [`promised`](#promised)(P, X) and [`does`](js-search.rofl.md#does)(P, J) in the walk.

<a id="promised"></a>`promised`(P, X) if all of:
  - [`callee`](js-text.rofl.md#callee)(P, N);
  - [`e_root`](js-text.rofl.md#e_root)(N, "util.promisify");
  - [`arg`](js-text.rofl.md#arg)(P, 0, X).

> who does it: the function the call stands in, or the file, for code at its top

<a id="does_it"></a>`does_it`(C, F) either:

1. if [`x_fn`](js-text.rofl.md#x_fn)(C, F);
2. if C [runs at the top of](js-callgraph.rofl.md#top_call) F.

<a id="de"></a>`de`(F, E) if [`call_effect`](js-api-effects.rofl.md#call_effect)(C, E) and [`does_it`](#does_it)(C, F).

<a id="fe"></a>`fe`(F, E) either:

1. if [`de`](#de)(F, E);
2. if [`te`](#te)(F, E).

<a id="te"></a>`te`(F, E) if all of:
  - [`fe`](#fe)(G, E);
  - [`enters`](js-walk.rofl.md#enters)(C, G);
  - [`does_it`](#does_it)(C, F);
  - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk.

> `retry(save)` does what save does, and retry, which only runs what it is handed, does not, nor its other callers

`te`(F, E) if [`fe`](#fe)(G, E), [`hands_run`](#hands_run)(X, G), and [`does_it`](#does_it)(X, F).

<a id="run_by_param"></a>`run_by_param`(G) if all of:
  - [`by_param`](js-walk.rofl.md#by_param)(C, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk;
  - unless [`typed_call`](js-walk.rofl.md#typed_call)(C).

<a id="handed_as"></a>`handed_as`(X, G) either:

1. if [`arg`](js-text.rofl.md#arg)(X, something, G);
2. if [`handed_as`](#handed_as)(X, E) and [`takes`](js-text.rofl.md#takes)(E, G);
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
  - [`hands_run`](#hands_run)(something, G);
  - unless [`typed_call`](js-walk.rofl.md#typed_call)(C).

`te`(S, E) either:

1. if [`fe`](#fe)(G, E) and [`slot_fn`](js-text.rofl.md#slot_fn)(S, G);
2. if all of:
   - [`fe`](#fe)(G, E);
   - [`hruns`](js-walk.rofl.md#hruns)(C, I, G);
   - [`x_cb`](js-text.rofl.md#x_cb)(C, I, `at_once` or `at_once_caught`);
   - [`does_it`](#does_it)(C, S).

> what is waited for is done by the one who waits

`te`(F, E) either:

1. if all of:
   - [`fe`](#fe)(G, E);
   - [`born_of`](js-walk-throws.rofl.md#born_of)(G, X);
   - [`does_it`](#does_it)(X, F);
2. if [`fe`](#fe)(G, E), [`born_of`](js-walk-throws.rofl.md#born_of)(G, w(T)), and F is w(T);
3. if all of:
   - [`fe`](#fe)(w(T), E);
   - [`tok`](js-walk.rofl.md#tok)(T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, U);
   - [`waits`](js-walk-throws.rofl.md#waits)(U);
   - F is w(U);
4. if all of:
   - [`fe`](#fe)(w(T), E);
   - [`tok`](js-walk.rofl.md#tok)(T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, wait(w(U)));
   - F is w(U);
5. if all of:
   - [`fe`](#fe)(w(T), E);
   - [`tok`](js-walk.rofl.md#tok)(T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, wait(X));
   - [`does_it`](#does_it)(X, F).

<a id="born"></a>`born`(X) if [`is_host`](#is_host)(X, something).

<a id="host_at"></a>`host_at`(T, K, J) if [`j_at`](js-walk.rofl.md#j_at)(T, K, J) and [`host_k`](#host_k)(K).

`does`(X, at(K, J)), in the walk if all of:
  - [`open`](js-walk.rofl.md#open)(X, T);
  - [`is_host`](#is_host)(X, something);
  - [`host_at`](#host_at)(T, K, J).

<a id="host_k"></a>`host_k`(K) either:

1. if [`e_eff`](js-text.rofl.md#e_eff)(something, K, something);
2. if [`cat`](js-text.rofl.md#cat)(something, K, something).

> WHAT A PACKAGE MADE (`this.win.focus()`, the window kept in a field, made by `electron`): the thing under the call walks
> back to where it is born, and there the text knows the package. `pkg(E, S)`: E is a thing of the package S; so are its
> members, what they give back, and what they hand a function given to them

`known`(K) if [`mem`](js-text.rofl.md#mem)(something, something, K).

<a id="pkg_here"></a>`pkg_here`(X, S) if a node X [comes out of](js-dataflow.rofl.md#external_value) a module S and [`at`](#at)(X, something, something).

`pkg_here`(E, S) if a node X [comes out of](js-dataflow.rofl.md#external_value) a module S and [`may_be`](js-api-effects.rofl.md#may_be)(E, `node`, X).

<a id="asked_of"></a>`asked_of`(E, J) either:

1. if [`does`](js-search.rofl.md#does)(E, J) in the walk;
2. if [`result`](js-walk.rofl.md#result)(E, J);
3. if [`inner`](js-walk.rofl.md#inner)(E, something, J).

<a id="pkg"></a>`pkg`(E, S) if [`pkg_here`](#pkg_here)(E, S) and [`asked_of`](#asked_of)(E, something).

<a id="pkg_job"></a>`pkg_job`(E, T) if [`pkg`](#pkg)(E, something), [`asked_of`](#asked_of)(E, T), and [`full`](js-walk.rofl.md#full)(T).

`pkg_job`(E, U) if [`pkg_job`](#pkg_job)(E, T) and [`j_full`](js-walk.rofl.md#j_full)(T, U).

<a id="pkg_does"></a>`pkg_does`(E, T) either:

1. if [`pkg`](#pkg)(E, something) and [`asked_of`](#asked_of)(E, at(something, T));
2. if [`pkg_job`](#pkg_job)(E, U) and [`j_at`](js-walk.rofl.md#j_at)(U, something, T).

<a id="pkg_of"></a>`pkg_of`(N, S) if [`pkg`](#pkg)(E, S) and [`pkg_does`](#pkg_does)(E, to(N)).

`pkg_of`(C, S) if [`pkg_of`](#pkg_of)(N, S) and [`callee`](js-text.rofl.md#callee)(C, N).

`pkg_of`(C, S) if [`pkg`](#pkg)(E, S) and [`asked_of`](#asked_of)(E, run(C)).

`pkg_of`(U, S) if all of:
  - [`pkg_of`](#pkg_of)(C, S);
  - [`handed_as`](#handed_as)(C, F);
  - [`param`](js-text.rofl.md#param)(U, F, something).

`pkg`(E, S) if [`pkg_of`](#pkg_of)(E, S) and [`asked_of`](#asked_of)(E, something).

