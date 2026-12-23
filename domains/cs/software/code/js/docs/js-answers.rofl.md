---
world: js-answers
books: code, effect, error, flow, typed, value, walk
default: code
---

# js-answers

> js-answers.rofl — THE QUESTIONS OF THE MODEL, ANSWERED BY THE WALK: what a call runs, who catches a throw, what a
> function does outside.

Reads:

- from js-callgraph: [call_site](js-callgraph.rofl.md#call_site), [runs](js-callgraph.rofl.md#runs), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [held](js-callgraph.rofl.md#held)
- from js-controlflow: [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow: [dead_site](js-dataflow.rofl.md#dead_site)
- from js-dataflow, in the flow: [external_value](js-dataflow.rofl.md#external_value)
- from js-errors, in the error: [throw_fn](js-errors.rofl.md#throw_fn)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label), [fn_value](js-surface.rofl.md#fn_value)
- from js-text, in the walk: [by_slot](js-text.rofl.md#by_slot), [callee](js-text.rofl.md#callee), [getter](js-text.rofl.md#getter), [new](js-text.rofl.md#new), [slot_fn](js-text.rofl.md#slot_fn), [x_cb](js-text.rofl.md#x_cb)
- from js-types, in the typed: [owner_label](js-types.rofl.md#owner_label), [up](js-types.rofl.md#up)
- from js-walk, in the walk: [a_mem](js-walk.rofl.md#a_mem), [enters](js-walk.rofl.md#enters), [hruns](js-walk.rofl.md#hruns), [sets](js-walk.rofl.md#sets)
- from js-walk-effects, in the walk: [de](js-walk-effects.rofl.md#de), [pkg_of](js-walk-effects.rofl.md#pkg_of), [te](js-walk-effects.rofl.md#te)
- from js-walk-throws, in the walk: [is_try](js-walk-throws.rofl.md#is_try), [starts](js-walk-throws.rofl.md#starts)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the value:
  - <a id="throws"></a>`throws`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="may_run"></a>An invocation may run F if [`walked`](#walked)(it, F).
- <a id="runs_here"></a>An invocation ends up running F if [`walked`](#walked)(it, F).

<a id="walked"></a>`walked`(C, F) either:

1. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`callee`](js-text.rofl.md#callee)(C, something);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C);
2. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`new`](js-text.rofl.md#new)(C, something);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

> `x.size` where size is a getter runs it

`walked`(N, G) if [`read_runs`](#read_runs)(N, G), unless [`dead_site`](js-dataflow.rofl.md#dead_site)(N).

In the walk:

<a id="read_runs"></a>`read_runs`(N, G) either:

1. if all of:
   - [`enters`](js-walk.rofl.md#enters)(N, G);
   - [`getter`](js-text.rofl.md#getter)(G);
   - [`a_mem`](js-walk.rofl.md#a_mem)(N);
   - unless a member N [is only written](js-controlflow.rofl.md#only_written);
2. if [`sets`](js-walk.rofl.md#sets)(N, G).

In the code:

<a id="callers"></a>`callers`(B, N, X) either:

1. if all of:
   - [`read_runs`](#read_runs)(N, G);
   - [`fn_label`](js-surface.rofl.md#fn_label)(G, B);
   - X [is nearest to](#nearest_v) a node N;
2. if all of:
   - [`read_runs`](#read_runs)(N, G);
   - [`owner_label`](js-types.rofl.md#owner_label)(G, B);
   - X [is nearest to](#nearest_v) a node N.

`walked`(C, F) either:

1. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(C, I, F);
   - [`x_cb`](js-text.rofl.md#x_cb)(C, I, `at_once`);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C);
2. if all of:
   - [`by_slot`](js-text.rofl.md#by_slot)(C, S);
   - [`held`](js-callgraph.rofl.md#held)(S, something) in the walk;
   - [`slot_fn`](js-text.rofl.md#slot_fn)(S, F);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

In the effect:

<a id="direct_effect"></a>The direct effect of F is an effect E if [`de`](js-walk-effects.rofl.md#de)(F, E) and [`fn_or_file`](#fn_or_file)(F).

<a id="transitive_effect"></a>The effect by its calls of F is an effect E if [`te`](js-walk-effects.rofl.md#te)(F, E) and [`fn_or_file`](#fn_or_file)(F).

<a id="effect_of"></a>The effect of F is an effect E either:

1. if [the direct effect](#direct_effect) of F is E;
2. if [the effect by its calls](#transitive_effect) of F is E.

In the walk:

<a id="fn_or_file"></a>`fn_or_file`(F) either:

1. if [`fn_value`](js-surface.rofl.md#fn_value)(F);
2. if some node [runs at the top of](js-callgraph.rofl.md#top_call) F.

In the effect:

<a id="handed_run"></a>`handed_run`(C, G) if [`handed_run`](#handed_run)(C, G) in the walk.

> a call that runs code of a package the corpus does not hold

In the code:

<a id="external_call"></a>An invocation C calls the library S either:

1. if C [comes out of](js-dataflow.rofl.md#external_value) S and C [is a call site](js-callgraph.rofl.md#call_site) in some file;
2. if [`pkg_of`](js-walk-effects.rofl.md#pkg_of)(C, S) and [`callee`](js-text.rofl.md#callee)(C, something).

> the way of a throw, from where it stands up to the try that takes it, walked for the throw that is asked

In the walk:

<a id="ends"></a>`ends`(S, N) either:

1. if [`starts`](js-walk-throws.rofl.md#starts)(S, N);
2. if [`ends`](#ends)(S, F) and [`up`](js-types.rofl.md#up)(N, F) in the walk.

In the error:

<a id="throw_caught"></a>`throw_caught`(Fn, S, T) if all of:
  - [`throw_fn`](js-errors.rofl.md#throw_fn)(S, something, Fn);
  - [`ends`](#ends)(S, T);
  - [`is_try`](js-walk-throws.rofl.md#is_try)(T).

In the flow:

<a id="thrown_by"></a>F throws out a node V if all of:
  - [`throws`](#throws)(S, V);
  - [`ends`](#ends)(S, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

In the error:

<a id="called_in_corpus"></a>`called_in_corpus`(F) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(something, F) in the walk;
2. if [`slot_fn`](js-text.rofl.md#slot_fn)(something, F).

