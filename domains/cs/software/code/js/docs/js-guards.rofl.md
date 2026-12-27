---
world: js-guards
books: code, effect, flow, gate, main, tree, value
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
>                                                  the variable) is `truthy` or `falsy`; `open`: under an argument the
>                                                  model cannot read
>   effect_if[gate](F, E)                          F has E only under a condition: no way of it is `always` or `open`
>   effect_at[gate](S, E)                          the call S of a function of the program has E, as S calls it
>   effect_off[gate](S, E)                         the call S does not have E that its callee may: S's arguments turn
>                                                  it off
>   effect_dead[gate](C, E)                        the outside call C has E but sits where nothing runs (`if (false)`)
> 
> `rofl why 'effect_off(S, E)'` and `rofl whynot 'effect_at(S, E)'` say which argument turned it off. A test the model
> cannot read (`opts.mode === 'w'`, a call) is no condition: the effect stays a way `always` there, a MAY as the
> effects are.

Reads:

- from js-answers, in the effect: [effect_of](js-answers.rofl.md#effect_of)
- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect)
- from js-callgraph, in the code: [call_passes](js-callgraph.rofl.md#call_passes), [call_spreads](js-callgraph.rofl.md#call_spreads), [fn_name](js-callgraph.rofl.md#fn_name), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly)
- from js-dataflow, in the code: [arm_under](js-dataflow.rofl.md#arm_under), [dead_site](js-dataflow.rofl.md#dead_site), [logic_op](js-dataflow.rofl.md#logic_op), [obj_lit](js-dataflow.rofl.md#obj_lit), [un_op](js-dataflow.rofl.md#un_op)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [lit_of](js-dataflow.rofl.md#lit_of), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of)
- from js-dataflow, in the main: [falsy_value](js-dataflow.rofl.md#falsy_value)
- from js-host, in the flow: [env_read](js-host.rofl.md#env_read)
- from js-jsx, in the walk: [has](js-jsx.rofl.md#has)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [seq_at](js-structure.rofl.md#seq_at)
- from js-surface, in the flow: [param_read](js-surface.rofl.md#param_read)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="executes_if"></a>`executes_if`
  - <a id="key"></a>`key`
  - <a id="member"></a>`member`
  - <a id="spread_props"></a>`spread_props`
  - <a id="value"></a>`value`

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
3. if all of:
   - [`gate_root`](#gate_root)(T0, H0, T, How);
   - [`env_read`](js-host.rofl.md#env_read)(T, I);
   - F [is nearest to](#nearest_v) a node T0;
   - E is `env`;
   - X is "".

> the statements after `if (T) return` (or throw, break, continue) run only when T is falsy

<a id="after_return"></a>`after_return`(S, T, `falsy`) if all of:
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I a step S1;
  - [`executes_if`](#executes_if)(X, T, `truthy`);
  - [`parent`](#parent)(S1, X);
  - [`parent`](#parent)(S1, T);
  - a node X [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
  - B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - I < J;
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
   - [`gate_on`](#gate_on)(T, H0, F, Kind, W, K, How).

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

<a id="own_way"></a>`own_way`(X, E, Kind, W, K, How) either:

1. if [`site_way`](#site_way)(X, E) and [`site_gate`](#site_gate)(X, Kind, W, K, How);
2. if all of:
   - [`site_free`](#site_free)(X, E);
   - Kind is `always`;
   - W is 0;
   - K is "";
   - How is `always`;
   - unless [`site_gated`](#site_gated)(X).

<a id="site_way"></a>`site_way`(X, E) either:

1. if [`site_free`](#site_free)(X, E);
2. if all of:
   - X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`fn_kept`](#fn_kept)(H, E);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X).

<a id="fn_kept"></a>`fn_kept`(H, E) if [`effect_when`](#effect_when)(H, E, Kind, something, something, something) and [`gate_kept`](#gate_kept)(Kind).

<a id="site_free"></a>`site_free`(X, E) either:

1. if an invocation X [has the effect of its api](js-api-effects.rofl.md#call_effect) E, unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
2. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`effect_when`](#effect_when)(H, E, `always`, something, something, something);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
3. if [`lets`](#lets)(X, H, J, K, How) and [`effect_when`](#effect_when)(H, E, `param`, J, K, How).

> a condition on an argument is met at the site that gives it, once for all the effects under it: the site lets the way
> through (`lets`), cannot say (`dim`), or hands its own caller's argument on (`carries_on`); what it shuts is not written

<a id="lets"></a>`lets`(X, H, J, K, How) if [`asks_at`](#asks_at)(X, H, J, K) and [`arg_on`](#arg_on)(X, J, K, How).

<a id="dim"></a>`dim`(X, H, J, K) either:

1. if [`asks_at`](#asks_at)(X, H, J, K) and [`arg_opaque`](#arg_opaque)(X, J);
2. if [`asks_at`](#asks_at)(X, H, J, K) and [`field_opaque`](#field_opaque)(X, J, K).

<a id="carries_on"></a>`carries_on`(X, H, J, K, I, K2) if [`asks_at`](#asks_at)(X, H, J, K) and [`arg_from`](#arg_from)(X, J, K, I, K2).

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
   - [`effect_when`](#effect_when)(H, E, `env`, N, something, How);
   - Y is `env`;
   - Z is "";
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
2. if all of:
   - an invocation X [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - [`effect_when`](#effect_when)(H, E, `open`, something, something, something);
   - Y is `open`;
   - N is 0;
   - Z is "";
   - How is `open`;
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(X);
3. if all of:
   - [`dim`](#dim)(X, H, J, K);
   - [`effect_when`](#effect_when)(H, E, `param`, J, K, something);
   - Y is `open`;
   - N is 0;
   - Z is "";
   - How is `open`;
4. if all of:
   - [`carries_on`](#carries_on)(X, H, J, K, N, Z);
   - [`effect_when`](#effect_when)(H, E, `param`, J, K, How);
   - Y is `param`.

> WHAT A SITE GIVES a callee's parameter J (Key "") or its field K: a literal (arg_val), the caller's own parameter or
> its field (arg_from), or what the model cannot read (arg_unread). Left out, or a field an object literal does not
> write, it is `undefined`.

<a id="arg_val"></a>`arg_val`(X, J, E, V) either:

1. if all of:
   - [`gate_arg`](#gate_arg)(X, J, "");
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - Y [holds the literal](js-dataflow.rofl.md#lit_of) V;
   - E is "";
2. if all of:
   - [`gate_arg`](#gate_arg)(X, J, E);
   - E differs from "";
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - Y [holds the node](js-dataflow.rofl.md#node_of) O;
   - [the member](js-dataflow.rofl.md#member_value) E of O holds a node N;
   - N [holds the literal](js-dataflow.rofl.md#lit_of) V;
3. if all of:
   - [`gate_arg`](#gate_arg)(X, J, "");
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - Y [holds the node](js-dataflow.rofl.md#node_of) O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - E is "";
   - V is `true`;
4. if all of:
   - [`gate_arg`](#gate_arg)(X, J, E);
   - V is `undefined`;
   - unless [`call_passes`](js-callgraph.rofl.md#call_passes)(X, J);
   - unless [`call_spreads`](js-callgraph.rofl.md#call_spreads)(X);
5. if all of:
   - [`gate_arg`](#gate_arg)(X, J, E);
   - E differs from "";
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - Y [holds the node](js-dataflow.rofl.md#node_of) O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - V is `undefined`;
   - unless [the member](js-dataflow.rofl.md#member_value) E of O holds some node;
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
> condition is the conclusion the reading feeds): an argument that is no literal, no object written in place and no
> parameter of the caller's; a field written in place whose value is none of these either

<a id="arg_known"></a>`arg_known`(X) either:

1. if a node X [holds the literal](js-dataflow.rofl.md#lit_of) some literal;
2. if a node X [holds the node](js-dataflow.rofl.md#node_of) O and O [is an object literal](js-dataflow.rofl.md#obj_lit);
3. if some function [reads the parameter](js-surface.rofl.md#param_read) at some index a node X;
4. if [`member`](#member)(X, O, something) and some function [reads the parameter](js-surface.rofl.md#param_read) at some index a node O.

<a id="arg_opaque"></a>`arg_opaque`(X, J) if all of:
  - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
  - X [runs before it returns](js-callgraph.rofl.md#runs_now) some function;
  - unless [`arg_known`](#arg_known)(Y).

<a id="field_opaque"></a>`field_opaque`(X, J, K) if all of:
  - an invocation X [is given](js-structure.rofl.md#argument_at) at an index J a node Y;
  - X [runs before it returns](js-callgraph.rofl.md#runs_now) some function;
  - Y [is an object literal](js-dataflow.rofl.md#obj_lit);
  - [`has`](js-jsx.rofl.md#has)(Y, P) in the value;
  - [`key`](#key)(P, K);
  - [`value`](#value)(P, V);
  - unless [`arg_known`](#arg_known)(V).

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
   - N is `falsy`.

> A FUNCTION'S WAYS are its sites' ways; code at a file's top is the file's

<a id="effect_when"></a>`effect_when`(F, E, Kind, W, K, How) either:

1. if F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node X and [`way_at`](#way_at)(X, E, Kind, W, K, How);
2. if a node X [runs at the top of](js-callgraph.rofl.md#top_call) F and [`way_at`](#way_at)(X, E, Kind, W, K, How).

<a id="effect_free_way"></a>`effect_free_way`(F, E) if [`effect_when`](#effect_when)(F, E, `always` or `open`, something, something, something).

<a id="effect_if"></a>`effect_if`(F, E) if [`effect_when`](#effect_when)(F, E, something, something, something, something), unless [`effect_free_way`](#effect_free_way)(F, E).

<a id="effect_at"></a>`effect_at`(S, E) if [`effect_site`](#effect_site)(S) and [`way_at`](#way_at)(S, E, something, something, something, something).

<a id="effect_site"></a>`effect_site`(S) if an invocation S [runs before it returns](js-callgraph.rofl.md#runs_now) H and [`has_effect`](#has_effect)(H).

<a id="fn_may"></a>`fn_may`(H, E) if [`effect_when`](#effect_when)(H, E, something, something, something, something).

<a id="effect_off"></a>`effect_off`(S, E) if all of:
  - an invocation S [runs before it returns](js-callgraph.rofl.md#runs_now) H;
  - [`fn_may`](#fn_may)(H, E);
  - unless [`effect_at`](#effect_at)(S, E);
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

