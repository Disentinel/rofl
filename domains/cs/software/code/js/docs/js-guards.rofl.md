---
world: js-guards
books: code, effect, flow, gate, main, tree, value, walk
default: gate
---

# js-guards

> js-guards.rofl — WHEN AN EFFECT HAPPENS. An effect of a function (effect_of[effect]) may hang on what the function
> is given: `if (opts.write) fs.writeFileSync(...)` writes only when the caller's options say so, `if (!dry) rm(p)`
> deletes only when the flag is off, `if (process.env.DEBUG) log(...)` only when the environment has it, and code
> under a test that is a literal (`if (false)`) never runs. A condition is read in the function that holds the call
> (an `if`, `?:`, `&&` / `||`, a `switch` case, the statements after `if (...) return`), and carried to each call of
> the function: an argument the caller writes as a literal decides it, one the caller takes from its own parameter
> carries it one function up, and one the model cannot read leaves the effect open. What the model answers:
> 
>   effect_when[gate](F, E, Kind, Who, Key, How)   a way F has E: `always`, or only when the value Kind names
>                                                  (`param` Who its index and Key the option field or ""; `env` Who
>                                                  the variable) is `truthy` or `falsy`, or is(V), isnt(V) a literal;
>                                                  `open`: under an argument the model cannot read
>   effect_if[gate](F, E)                          F has E only under a condition: no way of it is `always` or `open`
>   effect_at[gate](S, E)                          the call S of a function of the program has E, as S calls it
>   effect_off[gate](S, E)                         the call S does not have E that its callee may: S's arguments turn
>                                                  it off
>   effect_dead[gate](C, E)                        the outside call C has E but sits where nothing runs (`if (false)`)
> 
> `rofl why 'effect_off(S, E)'` and `rofl whynot 'effect_at(S, E)'` say which argument turned it off. Tests taken
> together (`a || b`, a `switch` whose cases fall into one another, an `if` in an `if`) are weighed at each call that
> writes its arguments in place (`comes_to`). A test the model cannot read (a call, `typeof x`) is no condition: the
> effect stays a way `always` there, a MAY as the effects are.

Reads:

- from js-answers, in the effect: [effect_of](js-answers.rofl.md#effect_of)
- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-bundles, in the walk: [default_of](js-bundles.rofl.md#default_of)
- from js-callgraph, in the code: [call_passes](js-callgraph.rofl.md#call_passes), [call_spreads](js-callgraph.rofl.md#call_spreads), [calls_back](js-callgraph.rofl.md#calls_back), [fn_name](js-callgraph.rofl.md#fn_name), [fn_node](js-callgraph.rofl.md#fn_node), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [bound_with_args](js-callgraph.rofl.md#bound_with_args)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked), [asks_of](js-concurrency.rofl.md#asks_of), [behind](js-concurrency.rofl.md#behind)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly)
- from js-dataflow, in the code: [apart_writes](js-dataflow.rofl.md#apart_writes), [arm_under](js-dataflow.rofl.md#arm_under), [assign_binder](js-dataflow.rofl.md#assign_binder), [bin_op](js-dataflow.rofl.md#bin_op), [binder](js-dataflow.rofl.md#binder), [call_like](js-dataflow.rofl.md#call_like), [cw_binder](js-dataflow.rofl.md#cw_binder), [dead_site](js-dataflow.rofl.md#dead_site), [free_global](js-dataflow.rofl.md#free_global), [logic_op](js-dataflow.rofl.md#logic_op), [obj_lit](js-dataflow.rofl.md#obj_lit), [param_wrap](js-dataflow.rofl.md#param_wrap), [sees_binder](js-dataflow.rofl.md#sees_binder), [un_op](js-dataflow.rofl.md#un_op)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_lit](js-dataflow.rofl.md#arg_lit), [arg_node](js-dataflow.rofl.md#arg_node), [has_lit](js-dataflow.rofl.md#has_lit), [lit_of](js-dataflow.rofl.md#lit_of), [member_value](js-dataflow.rofl.md#member_value), [param_use](js-dataflow.rofl.md#param_use)
- from js-dataflow, in the main: [falsy_value](js-dataflow.rofl.md#falsy_value), [settled_way](js-dataflow.rofl.md#settled_way), [strict_eq](js-dataflow.rofl.md#strict_eq), [truth_not](js-dataflow.rofl.md#truth_not)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-host, in the flow: [env_read](js-host.rofl.md#env_read)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [seq_at](js-structure.rofl.md#seq_at)
- from js-surface, in the flow: [param_assigned](js-surface.rofl.md#param_assigned), [param_read](js-surface.rofl.md#param_read)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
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
  - <a id="executes_if"></a>`executes_if`
  - <a id="key"></a>`key`
  - <a id="key_expr"></a>`key_expr`
  - <a id="literal"></a>`literal`
  - <a id="member"></a>`member`
  - <a id="spread_props"></a>`spread_props`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

`imports` lists:

| book | book |
|---|---|
| `gate` | `effect` |
| `gate` | `code` |
| `gate` | `flow` |
| `gate` | `value` |
| `gate` | `tree` |
| `gate` | `main` |
| `main` | `gate` |

`gate_flip` lists:

| arg 1 | arg 2 |
|---|---|
| `truthy` | `falsy` |
| `falsy` | `truthy` |

Declared as facts:

- <a id="gate_flip"></a>`gate_flip` — rows in this file

> A TEST, read as the conditions it puts on its arm, in the function F that holds it: F's parameter (`dry`) or its
> field (`opts.write`), a variable of the environment (`process.env.CI`); `!` turned over, each side of `a && b` taken
> truthy, each of `a || b` falsy

<a id="gate_root"></a>`gate_root`(T, How, T, How) if [`arm_under`](js-dataflow.rofl.md#arm_under)(something, T, How) and [`gate_flip`](#gate_flip)(How, something).

`gate_root`(T, How, T, How) if [`after_return`](#after_return)(something, T, How).

`gate_root`(T0, H0, X, H2) if all of:
  - [`gate_root`](#gate_root)(T0, H0, T, How);
  - [`un_op`](js-dataflow.rofl.md#un_op)(T, "!", X);
  - [`gate_flip`](#gate_flip)(How, H2).

`gate_root`(T0, H0, X, `truthy`) if [`gate_root`](#gate_root)(T0, H0, T, `truthy`), and a node T [is a logical operation](js-dataflow.rofl.md#logic_op) by "&&" of a node X and some node.

`gate_root`(T0, H0, X, `truthy`) if [`gate_root`](#gate_root)(T0, H0, T, `truthy`), and a node T [is a logical operation](js-dataflow.rofl.md#logic_op) by "&&" of some node and X.

`gate_root`(T0, H0, X, `falsy`) if [`gate_root`](#gate_root)(T0, H0, T, `falsy`), and a node T [is a logical operation](js-dataflow.rofl.md#logic_op) by "||" of a node X and some node.

`gate_root`(T0, H0, X, `falsy`) if [`gate_root`](#gate_root)(T0, H0, T, `falsy`), and a node T [is a logical operation](js-dataflow.rofl.md#logic_op) by "||" of some node and X.

<a id="gate_on"></a>`gate_on`(T0, H0, F, E, I, X, How) either:

1. if all of:
   - [`gate_root`](#gate_root)(T0, H0, T, How);
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node T;
   - F [is nearest to](#nearest_v) a node T0;
   - E is `param`;
   - X is "";
2. if all of:
   - [`gate_root`](#gate_root)(T0, H0, T, How);
   - [`member`](#member)(T, O, X);
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node O;
   - F [is nearest to](#nearest_v) a node T0;
   - E is `param`;
   - unless [`field_put`](#field_put)(F, X);
3. if all of:
   - [`gate_root`](#gate_root)(T0, H0, T, How);
   - [`env_read`](js-host.rofl.md#env_read)(T, I);
   - F [is nearest to](#nearest_v) a node T0;
   - E is `env`;
   - X is "".

> a test against a literal, `opts.mode === 'w'`, is the condition `is(V)`, and `isnt(V)` where it does not hold; `== null`
> takes `undefined` too and is read where a call decides (`may`, below). A case nobody falls into from above is `is(V)`.

`gate_on`(T0, H0, F, N, I, K, E) either:

1. if all of:
   - [`gate_root`](#gate_root)(T0, H0, T, H);
   - [`compares`](#compares)(T, X, V, H, `same`);
   - [`leaf`](#leaf)(F, I, K, X);
   - F [is nearest to](#nearest_v) a node T0;
   - N is `param`;
   - E is is(V);
2. if all of:
   - [`gate_root`](#gate_root)(T0, H0, T, H);
   - [`compares`](#compares)(T, X, V, H, `other`);
   - [`leaf`](#leaf)(F, I, K, X);
   - F [is nearest to](#nearest_v) a node T0;
   - N is `param`;
   - E is isnt(V).

<a id="compares"></a>`compares`(T, X, V, H, N) either:

1. if all of:
   - [`against`](#against)(T, Op, X, V);
   - [`strict_eq`](js-dataflow.rofl.md#strict_eq)(Op, B);
   - [`settled_way`](js-dataflow.rofl.md#settled_way)(B, H);
   - N is `same`;
2. if all of:
   - [`against`](#against)(T, Op, X, V);
   - [`strict_eq`](js-dataflow.rofl.md#strict_eq)(Op, B);
   - [`settled_way`](js-dataflow.rofl.md#settled_way)(B, H2);
   - [`gate_flip`](#gate_flip)(H2, H);
   - N is `other`.

<a id="against"></a>`against`(T, Op, X, V) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(T, Op, X, R) and [`literal`](#literal)(R, V);
2. if [`bin_op`](js-dataflow.rofl.md#bin_op)(T, Op, L, X) and [`literal`](#literal)(L, V).

> what a test reads of the function's arguments: the parameter itself (Key "") or a field of it, none of them written there

<a id="leaf"></a>`leaf`(F, I, N, E) either:

1. if F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node E and N is "";
2. if all of:
   - [`member`](#member)(E, O, N);
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node O;
   - unless [`field_put`](#field_put)(F, N).

<a id="field_put"></a>`field_put`(F, K) if all of:
  - [`assign`](#assign)(something, L, something);
  - [`member`](#member)(L, something, K);
  - F [is nearest to](#nearest_v) a node L.

> the statements after `if (T) return` (or throw, break, continue) run only when T is falsy

<a id="after_return"></a>`after_return`(S, T, `falsy`) if all of:
  - [`leaves_at`](#leaves_at)(B, I, T);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - I < J.

<a id="leaves_at"></a>`leaves_at`(B, I, T) if all of:
  - a node X [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
  - [`executes_if`](#executes_if)(X, T, `truthy`);
  - [`parent`](#parent)(S1, X);
  - [`parent`](#parent)(S1, T);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I a step S1;
  - unless [`falls_on`](#falls_on)(S1, T).

<a id="falls_on"></a>`falls_on`(S1, T) if all of:
  - [`executes_if`](#executes_if)(X, T, `falsy`);
  - [`parent`](#parent)(S1, X);
  - [`parent`](#parent)(S1, T).

> A SITE'S CONDITIONS: every test above it in its own function, and every `if ... return` before it there

<a id="site_gate"></a>`site_gate`(X, Kind, W, K, How) either:

1. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, H0);
   - [`inside`](#inside)(Y, X);
   - [`gate_on`](#gate_on)(T, H0, F, Kind, W, K, How);
2. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(X, T, H0);
   - [`gate_on`](#gate_on)(T, H0, F, Kind, W, K, How);
3. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`after_return`](#after_return)(S, T, H0);
   - [`inside`](#inside)(S, X);
   - [`gate_on`](#gate_on)(T, H0, F, Kind, W, K, How);
4. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`after_return`](#after_return)(X, T, H0);
   - [`gate_on`](#gate_on)(T, H0, F, Kind, W, K, How);
5. if all of:
   - [`site_case`](#site_case)(X, C);
   - [`case_reads`](#case_reads)(C, D);
   - [`leaf`](#leaf)(F, W, K, D);
   - [`case_of`](#case_of)(something, C, V);
   - F [is nearest to](#nearest_v) X;
   - Kind is `param`;
   - How is is(V);
   - unless [`fallen_into`](#fallen_into)(C).

<a id="site_gated"></a>`site_gated`(X) if [`site_gate`](#site_gate)(X, something, something, something, something).

> a site is asked of only where it has an effect: an outside call that has one, or a call of a function of the program

<a id="gate_src"></a>`gate_src`(X, F) either:

1. if an invocation X [has the effect of its api](js-api-effects.rofl.md#call_effect) some effect and F [is nearest to](#nearest_v) X;
2. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`has_effect`](#has_effect)(H);
   - F [is nearest to](#nearest_v) X.

<a id="has_effect"></a>`has_effect`(H) if [the effect](js-answers.rofl.md#effect_of) of H is some effect.

> A WAY OF AN EFFECT AT A SITE: its own conditions, or `always`; where the site calls a function of the program, the
> callee's ways through it: one under the callee's parameter is decided by the argument the site gives there

`own_way` of A, B, C, D, E and F is read through its rules and never stored.

<a id="own_way"></a>`own_way`(X, E, Kind, W, K, How) either:

1. if [`site_way`](#site_way)(X, E) and [`site_gate`](#site_gate)(X, Kind, W, K, How);
2. if all of:
   - [`site_free`](#site_free)(X, E);
   - Kind is `always`;
   - W is 0;
   - K is "";
   - How is `always`;
   - unless [`site_gated`](#site_gated)(X).

`site_way` of A and B is read through its rules and never stored.

<a id="site_way"></a>`site_way`(X, E) either:

1. if [`site_free`](#site_free)(X, E);
2. if all of:
   - X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`fn_kept`](#fn_kept)(H, E);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X).

<a id="fn_kept"></a>`fn_kept`(H, E) if [`plain_when`](#plain_when)(H, E, Kind, something, something, something) and [`gate_kept`](#gate_kept)(Kind).

<a id="site_free"></a>`site_free`(X, E) either:

1. if an invocation X [has the effect of its api](js-api-effects.rofl.md#call_effect) E, unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
2. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`plain_when`](#plain_when)(H, E, `always`, something, something, something);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
3. if [`lets`](#lets)(X, H, J, K, How) and [`plain_when`](#plain_when)(H, E, `param`, J, K, How).

> a condition on an argument is met at the site that gives it, once for all the effects under it: the site lets the way
> through (`lets`), cannot say (`dim`), or hands its own caller's argument on (`carries_on`); what it shuts is not written

<a id="lets"></a>`lets`(X, H, J, K, How) if all of:
  - [`asks_at`](#asks_at)(X, H, J, K);
  - [`straight`](#straight)(X, H);
  - [`arg_on`](#arg_on)(X, J, K, How).

<a id="dim"></a>`dim`(X, H, J, K) either:

1. if [`asks_at`](#asks_at)(X, H, J, K) and [`arg_bent`](#arg_bent)(X, H);
2. if [`asks_at`](#asks_at)(X, H, J, K) and [`arg_opaque`](#arg_opaque)(X, J);
3. if [`asks_at`](#asks_at)(X, H, J, K) and [`field_opaque`](#field_opaque)(X, J, K).

<a id="carries_on"></a>`carries_on`(X, H, J, K, I, K2) if all of:
  - [`asks_at`](#asks_at)(X, H, J, K);
  - [`straight`](#straight)(X, H);
  - [`arg_from`](#arg_from)(X, J, K, I, K2).

> (by the call first: joined on the parameter's number alone, every site would meet every function's condition on it)

<a id="asks_at"></a>`asks_at`(X, H, J, K) if all of:
  - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - [`fn_asks`](#fn_asks)(H, J, K);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X).

`gate_kept` includes `env`, `open`.

<a id="way_at"></a>`way_at`(X, E, Kind, W, K, How) if [`own_way`](#own_way)(X, E, Kind, W, K, How).

Declared as facts:

- <a id="gate_kept"></a>`gate_kept` — rows in this file

> a condition of the callee's that the site does not decide stays one: the environment's, or the argument the model
> cannot read (open), or the caller's own parameter the site hands on (carried)

`way_at`(X, E, Y, N, Z, How) either:

1. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`plain_when`](#plain_when)(H, E, `env`, N, something, How);
   - Y is `env`;
   - Z is "";
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
2. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`plain_when`](#plain_when)(H, E, `open`, something, something, something);
   - Y is `open`;
   - N is 0;
   - Z is "";
   - How is `open`;
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
3. if all of:
   - [`dim`](#dim)(X, H, J, K);
   - [`plain_when`](#plain_when)(H, E, `param`, J, K, something);
   - Y is `open`;
   - N is 0;
   - Z is "";
   - How is `open`;
4. if all of:
   - [`carries_on`](#carries_on)(X, H, J, K, N, Z);
   - [`plain_when`](#plain_when)(H, E, `param`, J, K, How);
   - Y is `param`.

<a id="plain_when"></a>`plain_when`(F, E, Kind, W, K, How) if all of:
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
  - [`way_at`](#way_at)(X, E, Kind, W, K, How);
  - unless [`weighed`](#weighed)(X).

> A SITE UNDER MORE THAN ONE TEST, or under one a single condition does not say (`a || b`, a comparison, a `switch`, a
> parameter with a default), is weighed at each call of its function: the call's arguments, where they are written
> there, say what each test may give (`may`), and where a test cannot go the site's way the call does not come to it
> (`shut`). The ways of a site it may come to pass as any other's.

<a id="comes_to"></a>`comes_to`(S, X) if [`comes_in`](#comes_in)(S, something, X).

<a id="comes_in"></a>`comes_in`(S, H, X) if all of:
  - [`weighed`](#weighed)(X);
  - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
  - an invocation S [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - unless [`shut`](#shut)(S, X);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(S).

> (what the site S does with an argument, met with the sites of the callee it comes to before any effect is asked of them)

<a id="comes_let"></a>`comes_let`(S, X, J, K, How) if [`lets`](#lets)(S, H, J, K, How) and [`comes_in`](#comes_in)(S, H, X).

<a id="comes_dim"></a>`comes_dim`(S, X, J, K) if [`dim`](#dim)(S, H, J, K) and [`comes_in`](#comes_in)(S, H, X).

<a id="comes_on"></a>`comes_on`(S, X, J, K, I, K2) if [`carries_on`](#carries_on)(S, H, J, K, I, K2) and [`comes_in`](#comes_in)(S, H, X).

`site_free`(S, E) either:

1. if [`comes_to`](#comes_to)(S, X) and [`way_at`](#way_at)(X, E, `always`, something, something, something);
2. if [`way_at`](#way_at)(X, E, `param`, J, K, How) and [`comes_let`](#comes_let)(S, X, J, K, How).

`way_at`(S, E, Y, N, Z, How) either:

1. if all of:
   - [`comes_to`](#comes_to)(S, X);
   - [`way_at`](#way_at)(X, E, `env`, N, something, How);
   - Y is `env`;
   - Z is "";
2. if all of:
   - [`comes_to`](#comes_to)(S, X);
   - [`way_at`](#way_at)(X, E, `open`, something, something, something);
   - Y is `open`;
   - N is 0;
   - Z is "";
   - How is `open`;
3. if all of:
   - [`way_at`](#way_at)(X, E, `param`, J, K, something);
   - [`comes_dim`](#comes_dim)(S, X, J, K);
   - Y is `open`;
   - N is 0;
   - Z is "";
   - How is `open`;
4. if all of:
   - [`way_at`](#way_at)(X, E, `param`, J, K, How);
   - [`comes_on`](#comes_on)(S, X, J, K, N, Z);
   - Y is `param`.

> the tests over a site, in its own function

<a id="site_test"></a>`site_test`(X, T, How) either:

1. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, How);
   - [`inside`](#inside)(Y, X);
   - [`gate_flip`](#gate_flip)(How, something);
   - F [is nearest to](#nearest_v) a node T;
2. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(X, T, How);
   - [`gate_flip`](#gate_flip)(How, something);
   - F [is nearest to](#nearest_v) a node T;
3. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`after_return`](#after_return)(S, T, How);
   - [`inside`](#inside)(S, X);
   - F [is nearest to](#nearest_v) a node T;
4. if all of:
   - [`gate_src`](#gate_src)(X, F);
   - [`after_return`](#after_return)(X, T, How);
   - F [is nearest to](#nearest_v) a node T.

<a id="site_case"></a>`site_case`(X, C) if all of:
  - [`gate_src`](#gate_src)(X, F);
  - [`case_in`](#case_in)(something, C);
  - [`inside`](#inside)(C, X);
  - F [is nearest to](#nearest_v) a node C.

<a id="weighed"></a>`weighed`(X) either:

1. if [`site_test`](#site_test)(X, T, something) and [`tells`](#tells)(T);
2. if all of:
   - [`site_case`](#site_case)(X, C);
   - [`case_reads`](#case_reads)(C, D);
   - [`arg_leaf`](#arg_leaf)(something, something, something, D).

> a test some argument may decide

<a id="tells"></a>`tells`(T) either:

1. if [`arg_leaf`](#arg_leaf)(something, something, something, T);
2. if [`under_test`](#under_test)(T, X) and [`tells`](#tells)(X).

<a id="under_test"></a>`under_test`(T, X) either:

1. if [`un_op`](js-dataflow.rofl.md#un_op)(T, "!", X);
2. if T [is a logical operation](js-dataflow.rofl.md#logic_op) by some operator of X and some node;
3. if T [is a logical operation](js-dataflow.rofl.md#logic_op) by some operator of some node and X;
4. if [`against`](#against)(T, something, X, something).

> as `leaf`, and a parameter with a default

<a id="arg_leaf"></a>`arg_leaf`(F, I, K, E) either:

1. if [`leaf`](#leaf)(F, I, K, E);
2. if [`defaulted`](#defaulted)(F, I, something, E) and K is "".

<a id="defaulted"></a>`defaulted`(F, I, Def, E) if all of:
  - [`param_wrap`](js-dataflow.rofl.md#param_wrap)(F, I, W, P);
  - [`assign`](#assign)(W, P, Def);
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node E;
  - E differs from P;
  - unless [`param_assigned`](js-surface.rofl.md#param_assigned)(F, Name);
  - unless E [sees](js-dataflow.rofl.md#sees_binder) some declarator.

> what each test may give at a call that names its callee and writes its arguments in place

<a id="direct"></a>`direct`(S, H) if [`straight`](#straight)(S, H).

<a id="hands_on"></a>`hands_on`(S) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
  - [`member`](#member)(N, something, K);
  - [`hands_key`](#hands_key)(K).

`hands_key` includes "call", "apply", "bind".

`asked`(S, T), in the gate if all of:
  - [`direct`](#direct)(S, H);
  - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
  - [`site_test`](#site_test)(X, T, something);
  - [`tells`](#tells)(T).

`asked`(S, X), in the gate if [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate and [`under_test`](#under_test)(T, X).

`asked`(S, D), in the gate if all of:
  - [`direct`](#direct)(S, H);
  - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
  - [`site_case`](#site_case)(X, C);
  - [`case_reads`](#case_reads)(C, D);
  - [`arg_leaf`](#arg_leaf)(something, something, something, D).

<a id="gives_there"></a>`gives_there`(S, D, V) either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`leaf`](#leaf)(something, I, K, D);
   - [`written`](#written)(S, I, K, V);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`defaulted`](#defaulted)(something, I, something, D);
   - [`written`](#written)(S, I, "", V);
   - V differs from `undefined`;
3. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`defaulted`](#defaulted)(something, I, Def, D);
   - [`written`](#written)(S, I, "", `undefined`);
   - [`plain`](#plain)(Def, V).

<a id="written"></a>`written`(S, I, N, V) either:

1. if all of:
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(S, I, "") in the gate;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
   - [`followed`](#followed)(Y, X);
   - [`stands_for`](#stands_for)(X, V);
   - N is "";
   - unless [`blind`](#blind)(Y);
2. if all of:
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(S, I, "") in the gate;
   - N is "";
   - V is `undefined`;
   - unless [`call_passes`](js-callgraph.rofl.md#call_passes)(S, I);
3. if all of:
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(S, I, N) in the gate;
   - an invocation S [is given](js-structure.rofl.md#argument_at) at an index I a node O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`key`](#key)(P, N);
   - [`value`](#value)(P, E);
   - [`followed`](#followed)(E, X);
   - [`stands_for`](#stands_for)(X, V);
   - unless [`part_hidden`](#part_hidden)(O);
   - unless [`blind`](#blind)(E);
4. if all of:
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(S, I, N) in the gate;
   - N differs from "";
   - an invocation S [is given](js-structure.rofl.md#argument_at) at an index I a node O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - V is `undefined`;
   - unless [`part_hidden`](#part_hidden)(O);
   - unless [`may_have`](#may_have)(O, N).

<a id="stands_for"></a>`stands_for`(X, V) either:

1. if [`followed`](#followed)(something, X) and [`plain`](#plain)(X, V);
2. if [`ends_well`](#ends_well)(X) and X [holds the literal](js-dataflow.rofl.md#lit_of) V.

<a id="may_have"></a>`may_have`(O, K) if [`has`](js-jsx.rofl.md#has)(O, P) in the value and [`key`](#key)(P, K).

`asks_of`(S, I, K), in the gate if [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate and [`arg_leaf`](#arg_leaf)(something, I, K, D).

<a id="plain"></a>`plain`(E, V) either:

1. if [`literal`](#literal)(E, V);
2. if E [refers to the free](js-dataflow.rofl.md#free_global) "undefined" in some file and V is `undefined`;
3. if E [is an object literal](js-dataflow.rofl.md#obj_lit) and V is `an_object`;
4. if [`array`](#array)(E) and V is `an_object`;
5. if E is a [function](js-callgraph.rofl.md#fn_node) and V is `an_object`.

`either` includes `true`, `false`.

<a id="may"></a>`may`(S, D, N) either:

1. if all of:
   - [`gives_there`](#gives_there)(S, D, V);
   - N is `true`;
   - unless [`falsy_value`](js-dataflow.rofl.md#falsy_value)(V);
2. if all of:
   - [`gives_there`](#gives_there)(S, D, V);
   - [`falsy_value`](js-dataflow.rofl.md#falsy_value)(V);
   - N is `false`;
3. if [`unsaid`](#unsaid)(S, D) and [`either`](#either)(N).

<a id="unsaid"></a>`unsaid`(S, D) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
  - [`arg_leaf`](#arg_leaf)(something, something, something, D);
  - unless [`gives_there`](#gives_there)(S, D, something).

`may`(S, D, B) if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
  - [`either`](#either)(B);
  - unless [`reads_test`](#reads_test)(D).

<a id="reads_test"></a>`reads_test`(D) either:

1. if [`arg_leaf`](#arg_leaf)(something, something, something, D);
2. if [`un_op`](js-dataflow.rofl.md#un_op)(D, "!", something);
3. if D [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of some node and some node, and [`two_way`](#two_way)(Op);
4. if all of:
   - [`against`](#against)(D, Op, X, something);
   - [`eq_op`](#eq_op)(Op);
   - [`arg_leaf`](#arg_leaf)(something, something, something, X).

`two_way` includes "&&", "||".

`eq_op` includes "===", "!==", "==", "!=".

`may`(S, T, B) either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - [`un_op`](js-dataflow.rofl.md#un_op)(T, "!", X);
   - [`may`](#may)(S, X, C);
   - [`truth_not`](js-dataflow.rofl.md#truth_not)(C, B);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by "&&" of a node L and R;
   - [`may`](#may)(S, L, `true`);
   - [`may`](#may)(S, R, `true`);
   - B is `true`;
3. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by "&&" of a node X and some node;
   - [`may`](#may)(S, X, `false`);
   - B is `false`;
4. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by "&&" of some node and X;
   - [`may`](#may)(S, X, `false`);
   - B is `false`;
5. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by "||" of a node X and some node;
   - [`may`](#may)(S, X, `true`);
   - B is `true`;
6. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by "||" of some node and X;
   - [`may`](#may)(S, X, `true`);
   - B is `true`;
7. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by "||" of a node L and R;
   - [`may`](#may)(S, L, `false`);
   - [`may`](#may)(S, R, `false`);
   - B is `false`;
8. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - [`against`](#against)(T, Op, X, V);
   - [`gives_there`](#gives_there)(S, X, V);
   - [`eq_gives`](#eq_gives)(Op, B, something);
9. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - [`against`](#against)(T, Op, X, V);
   - [`gives_there`](#gives_there)(S, X, W);
   - V differs from W;
   - [`eq_gives`](#eq_gives)(Op, something, B).

Declared as facts:

- <a id="hands_key"></a>`hands_key` — rows in this file
- <a id="either"></a>`either` — rows in this file
- <a id="two_way"></a>`two_way` — rows in this file
- <a id="eq_op"></a>`eq_op` — rows in this file

> `==` between two kinds turns one into the other: not said

`may`(S, T, B) either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - [`against`](#against)(T, Op, X, V);
   - [`gives_there`](#gives_there)(S, X, W);
   - V differs from W;
   - [`loose_eq`](#loose_eq)(Op);
   - [`either`](#either)(B);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - [`against`](#against)(T, something, X, something);
   - [`unsaid`](#unsaid)(S, X);
   - [`either`](#either)(B).

`eq_gives` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "===" | `true` | `false` |
| "!==" | `false` | `true` |
| "==" | `true` | `false` |
| "!=" | `false` | `true` |

`loose_eq` includes "==", "!=".

Declared as facts:

- <a id="eq_gives"></a>`eq_gives` — rows in this file
- <a id="loose_eq"></a>`loose_eq` — rows in this file

> A switch: the call comes to a case whose literal the value may be, to the default where it may be none of them, and to
> a case the one above falls into

<a id="case_in"></a>`case_in`(Sw, C) either:

1. if all of:
   - [`executes_if`](#executes_if)(C, T, `matches`);
   - [`parent`](#parent)(Sw, C);
   - [`parent`](#parent)(C, T);
2. if [`executes_if`](#executes_if)(C, something, `unmatched`) and [`parent`](#parent)(Sw, C).

<a id="case_of"></a>`case_of`(Sw, C, V) if all of:
  - [`case_in`](#case_in)(Sw, C);
  - [`executes_if`](#executes_if)(C, T, `matches`);
  - [`literal`](#literal)(T, V).

<a id="case_unread"></a>`case_unread`(Sw) if all of:
  - [`case_in`](#case_in)(Sw, C);
  - [`executes_if`](#executes_if)(C, T, `matches`);
  - unless [`literal`](#literal)(T, something).

<a id="case_lit"></a>`case_lit`(Sw, V) if [`case_of`](#case_of)(Sw, something, V).

<a id="switched"></a>`switched`(Sw, D) if [`case_in`](#case_in)(Sw, something), [`nth`](#nth)(Sw, I, D), and I is 0.

<a id="case_reads"></a>`case_reads`(C, D) if [`case_in`](#case_in)(Sw, C) and [`switched`](#switched)(Sw, D).

<a id="falls_into"></a>`falls_into`(X, B) if all of:
  - [`case_in`](#case_in)(Sw, X);
  - [`case_in`](#case_in)(Sw, B);
  - [`case_no`](#case_no)(X, I);
  - [`case_no`](#case_no)(B, J);
  - I < J;
  - unless a node X [completes abruptly](js-controlflow.rofl.md#completes_abruptly).

> the tests of a switch are numbered after what it asks, 1 on, and the number of its default is the one no test has: the
> one missing between two, or past the last

<a id="case_no"></a>`case_no`(C, J) either:

1. if all of:
   - [`case_in`](#case_in)(Sw, C);
   - [`executes_if`](#executes_if)(C, T, `matches`);
   - [`nth`](#nth)(Sw, J, T);
2. if [`default_of`](js-bundles.rofl.md#default_of)(Sw, C) in the gate and [`missing_no`](#missing_no)(Sw, J);
3. if all of:
   - [`default_of`](js-bundles.rofl.md#default_of)(Sw, C) in the gate;
   - [`nth`](#nth)(Sw, I, something);
   - J is I + 1;
   - unless [`missing_no`](#missing_no)(Sw, something);
   - unless [`nth`](#nth)(Sw, J, something).

`default_of`(Sw, C), in the gate if [`case_in`](#case_in)(Sw, C) and [`executes_if`](#executes_if)(C, something, `unmatched`).

<a id="missing_no"></a>`missing_no`(Sw, J) if all of:
  - [`default_of`](js-bundles.rofl.md#default_of)(Sw, something) in the gate;
  - [`nth`](#nth)(Sw, I, something);
  - J is I + 1;
  - [`nth`](#nth)(Sw, K, something);
  - K is J + 1;
  - unless [`nth`](#nth)(Sw, J, something).

<a id="fallen_into"></a>`fallen_into`(B) if [`falls_into`](#falls_into)(something, B).

<a id="matched"></a>`matched`(S, C) either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`switched`](#switched)(Sw, D);
   - [`case_of`](#case_of)(Sw, C, V);
   - [`gives_there`](#gives_there)(S, D, V);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`switched`](#switched)(Sw, D);
   - [`executes_if`](#executes_if)(C, D, `unmatched`);
   - [`gives_there`](#gives_there)(S, D, V);
   - unless [`case_lit`](#case_lit)(Sw, V);
3. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`switched`](#switched)(Sw, D);
   - [`case_in`](#case_in)(Sw, C);
   - [`unsaid`](#unsaid)(S, D);
4. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`switched`](#switched)(Sw, D);
   - [`case_in`](#case_in)(Sw, C);
   - [`case_unread`](#case_unread)(Sw);
5. if [`matched`](#matched)(S, X) and [`falls_into`](#falls_into)(X, C).

<a id="shut"></a>`shut`(S, X) either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, T) in the gate;
   - [`site_test`](#site_test)(X, T, How);
   - [`settled_way`](js-dataflow.rofl.md#settled_way)(B, How);
   - [`direct`](#direct)(S, H);
   - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
   - unless [`may`](#may)(S, T, B);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(S, D) in the gate;
   - [`site_case`](#site_case)(X, C);
   - [`case_reads`](#case_reads)(C, D);
   - [`direct`](#direct)(S, H);
   - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
   - unless [`matched`](#matched)(S, C).

> WHAT A SITE GIVES a callee's parameter J (Key "") or its field K: a literal (arg_val), the caller's own parameter or
> its field (arg_from), or what the model cannot read (arg_unread). Left out, or a field an object literal does not
> write, it is `undefined`.

<a id="arg_val"></a>`arg_val`(X, J, "", V) if [`gate_arg`](#gate_arg)(X, J, "") and [`arg_lit`](js-dataflow.rofl.md#arg_lit)(X, J, V).

`arg_val`(X, J, K, V) if all of:
  - [`gate_arg`](#gate_arg)(X, J, K);
  - a key K differs from "";
  - an invocation X [is handed](js-dataflow.rofl.md#arg_node) at an index J a node O;
  - [the member](js-dataflow.rofl.md#member_value) K of O holds a node N;
  - N [holds the literal](js-dataflow.rofl.md#lit_of) V.

`arg_val`(X, J, "", `an_object`) if all of:
  - [`gate_arg`](#gate_arg)(X, J, "");
  - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
  - [`followed`](#followed)(Y, O);
  - [`plain`](#plain)(O, `an_object`).

`arg_val`(X, J, K, `an_object`) if all of:
  - [`gate_arg`](#gate_arg)(X, J, K);
  - a key K differs from "";
  - [`object_at`](#object_at)(X, J, O);
  - [the member](js-dataflow.rofl.md#member_value) K of a node O holds a node V;
  - [`followed`](#followed)(V, N);
  - [`plain`](#plain)(N, `an_object`).

`arg_val`(X, J, K, `undefined`) if all of:
  - [`gate_arg`](#gate_arg)(X, J, K);
  - unless [`call_passes`](js-callgraph.rofl.md#call_passes)(X, J);
  - unless [`call_spreads`](js-callgraph.rofl.md#call_spreads)(X).

`arg_val`(X, J, K, `undefined`) if all of:
  - [`gate_arg`](#gate_arg)(X, J, K);
  - a key K differs from "";
  - an invocation X [is handed](js-dataflow.rofl.md#arg_node) at an index J a node O;
  - O [is an object literal](js-dataflow.rofl.md#obj_lit);
  - unless [the member](js-dataflow.rofl.md#member_value) K of O holds some node;
  - unless [`spread_props`](#spread_props)(O, something, something).

<a id="arg_from"></a>`arg_from`(X, J, K, I, N) either:

1. if all of:
   - [`gate_arg`](#gate_arg)(X, J, K);
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I Y;
   - F [is nearest to](#nearest_v) X;
   - N is K;
2. if all of:
   - [`gate_arg`](#gate_arg)(X, J, "");
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - [`member`](#member)(Y, O, N);
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node O;
   - F [is nearest to](#nearest_v) X;
   - K is "";
3. if all of:
   - [`gate_arg`](#gate_arg)(X, J, K);
   - K differs from "";
   - an invocation X [is given](js-structure.rofl.md#argument_at) at an index J a node Y;
   - Y [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(Y, P) in the value;
   - [`key`](#key)(P, K);
   - [`value`](#value)(P, V);
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node V;
   - F [is nearest to](#nearest_v) X;
   - N is "";
4. if all of:
   - [`gate_arg`](#gate_arg)(X, J, K);
   - K differs from "";
   - an invocation X [is given](js-structure.rofl.md#argument_at) at an index J a node Y;
   - Y [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(Y, P) in the value;
   - [`key`](#key)(P, K);
   - [`value`](#value)(P, V);
   - [`member`](#member)(V, O, N);
   - F [reads the parameter](js-surface.rofl.md#param_read) at an index I a node O;
   - F [is nearest to](#nearest_v) X.

> what the model cannot read, said of every argument and field and not only of the ones a condition asks (the
> condition is the conclusion the reading feeds). An argument is followed back in its own function: through a name to
> all that is put under it, through `c ? a : b` to both. Where every road ends at a literal, an object written there or
> a name of a constant, the values are all there; a parameter of the caller's, or a field of one, stands for itself.

<a id="followed"></a>`followed`(Z, N) either:

1. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`has_effect`](#has_effect)(H);
   - X [passes](js-dataflow.rofl.md#arg_at) a node Z at some index;
   - N is Z;
2. if all of:
   - [`followed`](#followed)(something, O);
   - a node O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`value`](#value)(P, Z);
   - N is Z;
3. if all of:
   - [`followed`](#followed)(something, O);
   - a node O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [the member](js-dataflow.rofl.md#member_value) some key of O holds a node Z;
   - N is Z;
4. if [`followed`](#followed)(Z, X) and [`gives`](js-walk-effects.rofl.md#gives)(X, N) in the value;
5. if [`followed`](#followed)(Z, X) and [`passes`](js-fields.rofl.md#passes)(X, N) in the value;
6. if all of:
   - [`followed`](#followed)(Z, X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [binds](js-dataflow.rofl.md#binder) some name to N in some file;
7. if all of:
   - [`followed`](#followed)(Z, X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - W [is written into](js-dataflow.rofl.md#assign_binder) D;
   - [`assign`](#assign)(W, something, N).

<a id="leads_on"></a>`leads_on`(X) either:

1. if [`followed`](#followed)(something, X) and [`gives`](js-walk-effects.rofl.md#gives)(X, something) in the value;
2. if [`followed`](#followed)(something, X) and [`passes`](js-fields.rofl.md#passes)(X, something) in the value;
3. if all of:
   - [`followed`](#followed)(something, X);
   - X [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [binds](js-dataflow.rofl.md#binder) some name to some node in some file;
   - unless [`cw_binder`](js-dataflow.rofl.md#cw_binder)(something, D);
   - unless [`apart_writes`](js-dataflow.rofl.md#apart_writes)(D).

<a id="ends_well"></a>`ends_well`(X) either:

1. if [`followed`](#followed)(something, X) and [`plain`](#plain)(X, something);
2. if all of:
   - [`followed`](#followed)(something, X);
   - [`has_lit`](js-dataflow.rofl.md#has_lit)(X);
   - unless X [is a call](js-dataflow.rofl.md#call_like);
   - unless [`name_here`](#name_here)(X).

<a id="name_here"></a>`name_here`(X) either:

1. if [`followed`](#followed)(something, X) and a node X [sees](js-dataflow.rofl.md#sees_binder) some declarator;
2. if [`followed`](#followed)(something, X) and some function [uses](js-dataflow.rofl.md#param_use) some name at a node X.

<a id="own_arg"></a>`own_arg`(X) either:

1. if [`followed`](#followed)(X, X) and some function [reads the parameter](js-surface.rofl.md#param_read) at some index a node X;
2. if all of:
   - [`followed`](#followed)(X, X);
   - [`member`](#member)(X, O, something);
   - some function [reads the parameter](js-surface.rofl.md#param_read) at some index a node O.

<a id="blind"></a>`blind`(Y) if all of:
  - [`followed`](#followed)(Y, X);
  - unless [`leads_on`](#leads_on)(X);
  - unless [`ends_well`](#ends_well)(X);
  - unless [`own_arg`](#own_arg)(Y).

> the object an argument is, and one whose fields are not all written by name

<a id="object_at"></a>`object_at`(X, J, O) if all of:
  - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - [`has_effect`](#has_effect)(H);
  - X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
  - [`followed`](#followed)(Y, O);
  - a node O [is an object literal](js-dataflow.rofl.md#obj_lit).

<a id="part_hidden"></a>`part_hidden`(O) either:

1. if a node O [is an object literal](js-dataflow.rofl.md#obj_lit) and [`spread_props`](#spread_props)(O, something, something);
2. if all of:
   - a node O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`key_expr`](#key_expr)(P, something).

<a id="arg_opaque"></a>`arg_opaque`(X, J) if all of:
  - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - [`has_effect`](#has_effect)(H);
  - X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
  - [`blind`](#blind)(Y).

<a id="field_opaque"></a>`field_opaque`(X, J, K) either:

1. if all of:
   - [`gate_arg`](#gate_arg)(X, J, K);
   - K differs from "";
   - [`object_at`](#object_at)(X, J, O);
   - [`part_hidden`](#part_hidden)(O);
2. if all of:
   - [`gate_arg`](#gate_arg)(X, J, K);
   - K differs from "";
   - [`object_at`](#object_at)(X, J, O);
   - [the member](js-dataflow.rofl.md#member_value) K of a node O holds a node V;
   - [`blind`](#blind)(V).

> a call whose arguments do not stand where its callee takes them: `f.call(o, x)`, a bound function, a spread, a function
> handed to be called back

<a id="arg_bent"></a>`arg_bent`(X, H) if an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H, unless [`straight`](#straight)(X, H).

<a id="straight"></a>`straight`(X, H) if all of:
  - [`called_itself`](#called_itself)(X, H);
  - [`has_effect`](#has_effect)(H);
  - unless [`call_spreads`](js-callgraph.rofl.md#call_spreads)(X);
  - unless [`hands_on`](#hands_on)(X);
  - unless [`bound_with_args`](js-callgraph.rofl.md#bound_with_args)(something, H);
  - unless a call X [calls back](js-callgraph.rofl.md#calls_back) H some when;
  - unless [`behind`](js-concurrency.rofl.md#behind)(X, H) in the walk.

> H is what the callee names, and not a function the call X was handed (`xs.forEach(h)`)

<a id="called_itself"></a>`called_itself`(X, H) either:

1. if a call X [resolves to](js-callgraph.rofl.md#resolves) H and [`callee`](js-jsx.rofl.md#callee)(X, something) in the value;
2. if [`runs`](js-callgraph.rofl.md#runs)(X, H) in the walk and [`callee`](js-jsx.rofl.md#callee)(X, something) in the value.

> a function's conditions on its arguments once each, and not once for each effect they stand over

<a id="fn_asks"></a>`fn_asks`(H, J, K) if [`effect_when`](#effect_when)(H, something, `param`, J, K, something).

<a id="gate_arg"></a>`gate_arg`(X, J, K) if [`asks_at`](#asks_at)(X, something, J, K).

> the argument lets the way through: a literal of the truth the condition asks

<a id="arg_on"></a>`arg_on`(X, J, K, N) either:

1. if all of:
   - [`arg_val`](#arg_val)(X, J, K, V);
   - N is `truthy`;
   - unless [`falsy_value`](js-dataflow.rofl.md#falsy_value)(V);
2. if all of:
   - [`arg_val`](#arg_val)(X, J, K, V);
   - [`falsy_value`](js-dataflow.rofl.md#falsy_value)(V);
   - N is `falsy`;
3. if [`asks_lit`](#asks_lit)(X, J, K, is(V)), [`arg_val`](#arg_val)(X, J, K, V), and N is is(V);
4. if all of:
   - [`asks_lit`](#asks_lit)(X, J, K, isnt(V));
   - [`arg_val`](#arg_val)(X, J, K, W);
   - V differs from W;
   - N is isnt(V).

<a id="asks_lit"></a>`asks_lit`(X, J, K, How) if all of:
  - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - [`fn_asks_lit`](#fn_asks_lit)(H, J, K, How);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X).

<a id="fn_asks_lit"></a>`fn_asks_lit`(H, J, K, N) either:

1. if [`effect_when`](#effect_when)(H, something, `param`, J, K, is(V)) and N is is(V);
2. if [`effect_when`](#effect_when)(H, something, `param`, J, K, isnt(V)) and N is isnt(V).

> A FUNCTION'S WAYS are its sites' ways; code at a file's top is the file's

<a id="effect_when"></a>`effect_when`(F, E, Kind, W, K, How) either:

1. if [`plain_when`](#plain_when)(F, E, Kind, W, K, How);
2. if all of:
   - [`weighed`](#weighed)(X);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X;
   - [`way_at`](#way_at)(X, E, Kind, W, K, How);
3. if a node X [runs at the top of](js-callgraph.rofl.md#top_call) F and [`way_at`](#way_at)(X, E, Kind, W, K, How).

`effect_free_way` of A and B is read through its rules and never stored.

<a id="effect_free_way"></a>`effect_free_way`(F, E) if [`effect_when`](#effect_when)(F, E, `always` or `open`, something, something, something).

<a id="effect_if"></a>`effect_if`(F, E) if all of:
  - [`effect_when`](#effect_when)(F, E, something, something, something, something);
  - unless [`effect_when`](#effect_when)(F, E, `always`, something, something, something);
  - unless [`effect_when`](#effect_when)(F, E, `open`, something, something, something).

`effect_at` of A and B is read through its rules and never stored.

<a id="effect_at"></a>`effect_at`(S, E) if [`effect_site`](#effect_site)(S) and [`way_at`](#way_at)(S, E, something, something, something, something).

<a id="effect_site"></a>`effect_site`(S) if an invocation S [runs before it returns](js-callgraph.rofl.md#runs_now) H and [`has_effect`](#has_effect)(H).

<a id="fn_may"></a>`fn_may`(H, E) if [`effect_when`](#effect_when)(H, E, something, something, something, something).

<a id="effect_off"></a>`effect_off`(S, E) if all of:
  - an invocation S [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - [`fn_may`](#fn_may)(H, E);
  - [the effect](js-answers.rofl.md#effect_of) of H is an effect E;
  - unless [`way_at`](#way_at)(S, E, something, something, something, something);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(S).

<a id="effect_dead"></a>`effect_dead`(C, E) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E and [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

> an effect a function has by effect_of[effect] that no way of it reaches: only from where nothing runs

<a id="effect_dead_in"></a>`effect_dead_in`(F, E) if [the effect](js-answers.rofl.md#effect_of) of F is an effect E, unless [`effect_when`](#effect_when)(F, E, something, something, something, something).

> by name and line, for a person

<a id="effect_if_named"></a>`effect_if_named`(Name, E, Kind, W, K, How) if all of:
  - [`effect_if`](#effect_if)(F, E);
  - F [answers to](js-callgraph.rofl.md#fn_name) Name;
  - [`effect_when`](#effect_when)(F, E, Kind, W, K, How).

<a id="effect_off_at"></a>`effect_off_at`(File, Line, E) if all of:
  - [`effect_off`](#effect_off)(S, E);
  - [`at`](#at)(S, File, something);
  - [`at`](#at)(S, something, Line).

