---
world: js-effect-under
books: code, effect, fixpointplan, flow, gate, main, tree, value, walk
default: effect
---

# js-effect-under

> js-effect-under.rofl — WHAT AN EFFECT HANGS ON. `effect_of[effect](F, E)` is a MAY: a helper that prints in its `catch`, called by every
> test, has `log` in the same words as one that prints each time. Here the same rows, each with the least that must hold for it:
> 
>   effect_under[effect](F, E, When)        every row of effect_of, once. When, from the surest:
>       "always"        a way to E with no test on it: F runs, E happens
>       "under a test"  each way goes through a test, of something F keeps or finds out (`if (this.open)`, a loop, one class of object of several)
>       "only if"       ... of something a function on the way was handed (`if (opts.watch)`, `if (!isRaw(value)) return`, a default nobody replaced)
>       "in a catch"    each way goes through a `catch` or a `.catch(h)`: it takes a failure
>   effect_under_at[effect](Name, C, When, E)   the same of each call C in the function named Name, by where C stands there and what it runs
> 
> A way is as unsure as the least sure step of it, and F is as sure as its surest way: a `min` lattice over the steps te[walk]
> takes (js-walk-effects.rofl). Which value of which argument a test asks for is `effect_when[gate]` (js-guards.rofl).

Reads:

- from js-answers, in the code: [given_run](js-answers.rofl.md#given_run)
- from js-answers: [effect_of](js-answers.rofl.md#effect_of), [handed_run](js-answers.rofl.md#handed_run)
- from js-api-effects: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-bundles, in the walk: [mem](js-bundles.rofl.md#mem)
- from js-callgraph, in the flow: [field_init](js-callgraph.rofl.md#field_init)
- from js-controlflow, in the code: [after_exit](js-controlflow.rofl.md#after_exit), [exit_out](js-controlflow.rofl.md#exit_out)
- from js-dataflow, in the code: [arm_under](js-dataflow.rofl.md#arm_under)
- from js-dataflow, in the flow: [is_param](js-dataflow.rofl.md#is_param), [param_use](js-dataflow.rofl.md#param_use)
- from js-guards, in the gate: [case_reads](js-guards.rofl.md#case_reads)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-libraries, in the walk: [x_cb](js-libraries.rofl.md#x_cb)
- from js-structure, in the code: [seq_at](js-structure.rofl.md#seq_at)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label)
- from js-text, in the walk: [x_pdef](js-text.rofl.md#x_pdef), [x_then](js-text.rofl.md#x_then)
- from js-walk, in the walk: [enters](js-walk.rofl.md#enters), [hruns](js-walk.rofl.md#hruns)
- from js-walk-container, in the walk: [open_run](js-walk-container.rofl.md#open_run)
- from js-walk-effects, in the walk: [as_heir](js-walk-effects.rofl.md#as_heir), [by_default](js-walk-effects.rofl.md#by_default), [does_it](js-walk-effects.rofl.md#does_it), [does_out](js-walk-effects.rofl.md#does_out), [does_too](js-walk-effects.rofl.md#does_too), [heir_says](js-walk-effects.rofl.md#heir_says), [its_body](js-walk-effects.rofl.md#its_body), [loaned](js-walk-effects.rofl.md#loaned), [might](js-walk-effects.rofl.md#might), [on_class](js-walk-effects.rofl.md#on_class), [open_class](js-walk-effects.rofl.md#open_class), [put_does](js-walk-effects.rofl.md#put_does), [turns_at](js-walk-effects.rofl.md#turns_at)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="executes_if"></a>`executes_if`

`imports` lists:

| book | book |
|---|---|
| `effect` | `walk` |
| `effect` | `flow` |
| `effect` | `code` |
| `effect` | `tree` |
| `effect` | `value` |

`when_says` lists:

| arg 1 | arg 2 |
|---|---|
| 0 | "always" |
| 1 | "under a test" |
| 2 | "only if" |
| 3 | "in a catch" |

Declared as facts:

- <a id="when_says"></a>`when_says` — rows in this file

> THE STEPS: at C, F does E itself, or what G does

<a id="under_step"></a>`under_step`(C, F, G) either:

1. if all of:
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - [`has_out`](#has_out)(G);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk;
   - unless [`open_run`](js-walk-container.rofl.md#open_run)(C);
2. if [`does_too`](js-walk-effects.rofl.md#does_too)(C, F, G) and [`has_out`](#has_out)(G).

<a id="has_out"></a>`has_out`(G) either:

1. if [`does_out`](js-walk-effects.rofl.md#does_out)(G, something);
2. if [`as_heir`](js-walk-effects.rofl.md#as_heir)(G, something, something).

<a id="under_site"></a>`under_site`(C) either:

1. if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) some effect;
2. if [`under_step`](#under_step)(C, something, something);
3. if [`on_class`](js-walk-effects.rofl.md#on_class)(C, something, something);
4. if [`heir_says`](js-walk-effects.rofl.md#heir_says)(C, something, something);
5. if [`given_run`](js-answers.rofl.md#given_run)(C, something, something) in the walk.

> WHERE C STANDS in its own function: the arms over it that are written there, and what stands after a step that may leave

<a id="may_not"></a>`may_not`(X) if [`turns_at`](js-walk-effects.rofl.md#turns_at)(X), unless [`field_init`](js-callgraph.rofl.md#field_init)(something, X) in the code.

<a id="over_site"></a>`over_site`(C, X) either:

1. if [`under_site`](#under_site)(C), [`may_not`](#may_not)(X), and X is C;
2. if all of:
   - [`under_site`](#under_site)(C);
   - [`inside`](#inside)(X, C);
   - [`may_not`](#may_not)(X);
   - F [is nearest to](#nearest_v) C;
   - F [is nearest to](#nearest_v) X;
3. if all of:
   - [`under_site`](#under_site)(C);
   - [`inside`](#inside)(X, C);
   - [`may_not`](#may_not)(X);
   - unless some function [is nearest to](#nearest_v) C.

<a id="over_arm"></a>`over_arm`(X) if [`over_site`](#over_site)(something, X).

<a id="arm_is"></a>`arm_is`(X, N) either:

1. if [`over_arm`](#over_arm)(X) and N is 1;
2. if [`arm_test`](#arm_test)(X, T), [`asks_handed`](#asks_handed)(T), and N is 2;
3. if [`over_arm`](#over_arm)(X), [`executes_if`](#executes_if)(X, something, `thrown`), and N is 3.

<a id="arm_test"></a>`arm_test`(X, T) either:

1. if all of:
   - [`over_arm`](#over_arm)(X);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(X, T, How);
   - How differs from `thrown`;
2. if [`over_arm`](#over_arm)(X) and [`executes_if`](#executes_if)(X, T, `defined`);
3. if all of:
   - [`over_arm`](#over_arm)(X);
   - [`parent`](#parent)(C, X);
   - [`case_reads`](js-guards.rofl.md#case_reads)(C, T).

> (`if (!isRaw(v)) return v;` before it)

`arm_test`(S, T) if all of:
  - [`over_arm`](#over_arm)(S);
  - [`after_exit`](js-controlflow.rofl.md#after_exit)(S);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - B [runs in order](js-structure.rofl.md#seq_at) at an index I a step X;
  - I < J;
  - [`exit_out`](js-controlflow.rofl.md#exit_out)(X, something, something);
  - [`left_by`](#left_by)(X, T).

<a id="left_by"></a>`left_by`(X, T) if all of:
  - [`exit_out`](js-controlflow.rofl.md#exit_out)(X, something, something);
  - [`arm_under`](js-dataflow.rofl.md#arm_under)(X, T, How);
  - How differs from `thrown`.

`left_by`(P, T) if all of:
  - [`left_by`](#left_by)(X, T);
  - [`parent`](#parent)(P, X);
  - [`exit_out`](js-controlflow.rofl.md#exit_out)(P, something, something).

<a id="asks_handed"></a>`asks_handed`(T) either:

1. if [`arm_test`](#arm_test)(something, T) and [`of_handed`](#of_handed)(T);
2. if all of:
   - [`arm_test`](#arm_test)(something, T);
   - [`inside`](#inside)(T, X);
   - [`of_handed`](#of_handed)(X).

<a id="of_handed"></a>`of_handed`(X) either:

1. if some function [uses](js-dataflow.rofl.md#param_use) some name at a node X;
2. if [`loaned`](js-walk-effects.rofl.md#loaned)(X, `handed`).

> a function run for each of many, `xs.forEach(f)`: for none of an empty list

<a id="each_of"></a>`each_of`(C, G) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, G);
  - [`x_cb`](js-libraries.rofl.md#x_cb)(C, I, `at_once`);
  - unless [`x_cb`](js-libraries.rofl.md#x_cb)(C, I, `at_once_caught`).

<a id="arm_each"></a>`arm_each`(C, G, N) either:

1. if [`each_of`](#each_of)(C, G), [`over_handed`](#over_handed)(C), and N is 2;
2. if [`each_of`](#each_of)(C, G) and N is 1, unless [`over_handed`](#over_handed)(C).

<a id="over_handed"></a>`over_handed`(C) if all of:
  - [`each_of`](#each_of)(C, something);
  - [`called_on`](#called_on)(C, X);
  - [`of_handed`](#of_handed)(X).

<a id="called_on"></a>`called_on`(C, X) if all of:
  - [`under_site`](#under_site)(C);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node X some key.

> `p.catch(h)`, `p.then(f, h)`

<a id="on_fail"></a>`on_fail`(G) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, something, "catch") and [`hruns`](js-walk.rofl.md#hruns)(M, 0, G);
2. if [`x_then`](js-text.rofl.md#x_then)(M, something, "then") and [`hruns`](js-walk.rofl.md#hruns)(M, 1, G).

`eff_rank` keeps the greatest R for each C.

<a id="eff_rank"></a>`eff_rank`(C, 0), in the effect if [`under_site`](#under_site)(C).

> (`(x, log = print) => log(x)`: the default runs where nobody hands another)

`eff_rank`(C, E), in the effect either:

1. if all of:
   - [`under_site`](#under_site)(C);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`has_default`](#has_default)(N);
   - E is 2;
2. if all of:
   - [`under_site`](#under_site)(C);
   - [`called_on`](#called_on)(C, X);
   - [`has_default`](#has_default)(X);
   - E is 2.

<a id="has_default"></a>`has_default`(N) if [`is_param`](js-dataflow.rofl.md#is_param)(N, M, I) in the walk and [`x_pdef`](js-text.rofl.md#x_pdef)(M, I, something).

`eff_rank`(C, R), in the effect if [`over_site`](#over_site)(C, X) and [`arm_is`](#arm_is)(X, R).

<a id="step_rank"></a>`step_rank`(C, F, G, R) either:

1. if all of:
   - [`under_step`](#under_step)(C, F, G);
   - [`eff_rank`](#eff_rank)(C, R) in the effect;
   - unless [`arm_each`](#arm_each)(C, G, something);
   - unless [`on_fail`](#on_fail)(G);
2. if all of:
   - [`under_step`](#under_step)(C, F, G);
   - [`arm_each`](#arm_each)(C, G, E);
   - [`eff_rank`](#eff_rank)(C, S) in the effect;
   - R is max(S, E);
   - unless [`on_fail`](#on_fail)(G);
3. if [`under_step`](#under_step)(C, F, G), [`on_fail`](#on_fail)(G), and R is 3.

`eff_way` keeps the least R for each F and G.

<a id="eff_way"></a>`eff_way`(F, G, R), in the effect if [`step_rank`](#step_rank)(something, F, G, R).

`eff_least` keeps the least R for each F and E.

<a id="eff_least"></a>`eff_least`(F, E, R), in the effect either:

1. if all of:
   - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, R) in the effect;
2. if all of:
   - [`eff_way`](#eff_way)(F, G, S) in the effect;
   - [`eff_least`](#eff_least)(G, E, Q) in the effect;
   - R is max(S, Q).

> by the class of the object: on one of class D the method F does E

`eff_least_on` keeps the least R for each F, D and E.

<a id="eff_least_on"></a>`eff_least_on`(F, D, E, R), in the effect either:

1. if all of:
   - [`heir_says`](js-walk-effects.rofl.md#heir_says)(C, D, G);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, S) in the effect;
   - [`eff_least`](#eff_least)(G, E, Q) in the effect;
   - R is max(S, Q);
2. if all of:
   - [`heir_says`](js-walk-effects.rofl.md#heir_says)(C, D, G);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, S) in the effect;
   - [`eff_least_on`](#eff_least_on)(G, D, E, Q) in the effect;
   - R is max(S, Q).

> (G does it by a default of its own)

`eff_least_on`(F, D, E, R), in the effect either:

1. if all of:
   - [`heir_says`](js-walk-effects.rofl.md#heir_says)(C, D, G);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, S) in the effect;
   - [`by_default`](js-walk-effects.rofl.md#by_default)(G, something, E);
   - R is max(S, 2);
2. if [`its_body`](js-walk-effects.rofl.md#its_body)(F, G) and [`eff_least_on`](#eff_least_on)(G, D, E, R) in the effect.

`eff_least`(F, E, R), in the effect either:

1. if all of:
   - [`on_class`](js-walk-effects.rofl.md#on_class)(C, M, D);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, S) in the effect;
   - [`eff_least_on`](#eff_least_on)(M, D, E, Q) in the effect;
   - R is max(S, Q);
   - unless [`open_run`](js-walk-container.rofl.md#open_run)(C);
   - unless [`open_class`](js-walk-effects.rofl.md#open_class)(C);
2. if all of:
   - [`given_run`](js-answers.rofl.md#given_run)(C, D, M) in the walk;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, S) in the effect;
   - [`eff_least_on`](#eff_least_on)(M, D, E, Q) in the effect;
   - R is max(S, Q).

> what was put into an object and is run by it, when it comes to that

`eff_least`(F, E, 1), in the effect if all of:
  - [`might`](js-walk-effects.rofl.md#might)(Y, O, E);
  - [`put_does`](js-walk-effects.rofl.md#put_does)(O, E);
  - [`does_it`](js-walk-effects.rofl.md#does_it)(Y, F).

> the default nobody replaced, and one class of object of several, where no surer way is

`eff_said` keeps the least R for each F and E.

<a id="eff_said"></a>`eff_said`(F, E, R), in the effect either:

1. if [`eff_least`](#eff_least)(F, E, R) in the effect;
2. if [`by_default`](js-walk-effects.rofl.md#by_default)(F, something, E) and R is 2;
3. if [`eff_least_on`](#eff_least_on)(F, something, E, Q) in the effect and R is max(Q, 1).

<a id="effect_under"></a>`effect_under`(F, E, W) if all of:
  - [the effect](js-answers.rofl.md#effect_of) of F is an effect E;
  - [`eff_said`](#eff_said)(F, E, R) in the effect;
  - [`when_says`](#when_says)(R, W).

<a id="effect_under_at"></a>`effect_under_at`(Name, C, W, E) either:

1. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`eff_rank`](#eff_rank)(C, R) in the effect;
   - [`when_says`](#when_says)(R, W);
2. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`step_rank`](#step_rank)(C, F, G, S);
   - [`eff_least`](#eff_least)(G, E, Q) in the effect;
   - R is max(S, Q);
   - [`when_says`](#when_says)(R, W).

`asked_often` lists:

| arg 1 | arg 2 |
|---|---|
| `effect_under` | `effect` |
| `effect_under_at` | `effect` |

