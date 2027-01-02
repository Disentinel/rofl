---
world: js-answers
books: code, effect, fixpointplan, flow, tree, typed, value, walk
default: code
---

# js-answers

> js-answers.rofl — THE QUESTIONS OF THE MODEL, ANSWERED BY THE WALK: what a call runs, who catches a throw, what a
> function does outside.

Reads:

- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at), [api_full](js-api-effects.rofl.md#api_full), [call_effect](js-api-effects.rofl.md#call_effect), [es_done](js-api-effects.rofl.md#es_done)
- from js-bundles, in the walk: [mem](js-bundles.rofl.md#mem)
- from js-callgraph: [call_site](js-callgraph.rofl.md#call_site), [callee_of](js-callgraph.rofl.md#callee_of), [fn_node](js-callgraph.rofl.md#fn_node), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [runs](js-callgraph.rofl.md#runs), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call), [written_arg](js-callgraph.rofl.md#written_arg)
- from js-callgraph, in the flow: [declared_lib](js-callgraph.rofl.md#declared_lib), [member_call](js-callgraph.rofl.md#member_call)
- from js-controlflow: [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow: [binder](js-dataflow.rofl.md#binder), [class_slot](js-dataflow.rofl.md#class_slot), [dead_site](js-dataflow.rofl.md#dead_site), [free_global](js-dataflow.rofl.md#free_global), [obj_prop](js-dataflow.rofl.md#obj_prop), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [external_value](js-dataflow.rofl.md#external_value), [is_param](js-dataflow.rofl.md#is_param)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [new](js-jsx.rofl.md#new), [result](js-jsx.rofl.md#result)
- from js-libraries, in the walk: [x_cb](js-libraries.rofl.md#x_cb)
- from js-modules: [require_site](js-modules.rofl.md#require_site)
- from js-named-calls, in the walk: [could_enter](js-named-calls.rofl.md#could_enter), [getter](js-named-calls.rofl.md#getter), [told_at](js-named-calls.rofl.md#told_at)
- from js-structure: [key_name](js-structure.rofl.md#key_name)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label), [fn_value](js-surface.rofl.md#fn_value)
- from js-text, in the walk: [x_then](js-text.rofl.md#x_then)
- from js-types, in the typed: [dispatch](js-types.rofl.md#dispatch), [owner_label](js-types.rofl.md#owner_label), [up](js-types.rofl.md#up)
- from js-walk, in the walk: [enters](js-walk.rofl.md#enters), [hruns](js-walk.rofl.md#hruns)
- from js-walk-container, in the walk: [open_run](js-walk-container.rofl.md#open_run)
- from js-walk-effects, in the walk: [answer](js-walk-effects.rofl.md#answer), [as_heir](js-walk-effects.rofl.md#as_heir), [awaited](js-walk-effects.rofl.md#awaited), [by_default](js-walk-effects.rofl.md#by_default), [de](js-walk-effects.rofl.md#de), [does_it](js-walk-effects.rofl.md#does_it), [does_out](js-walk-effects.rofl.md#does_out), [does_too](js-walk-effects.rofl.md#does_too), [heir_says](js-walk-effects.rofl.md#heir_says), [lent_wait](js-walk-effects.rofl.md#lent_wait), [on_class](js-walk-effects.rofl.md#on_class), [open_class](js-walk-effects.rofl.md#open_class), [open_wait](js-walk-effects.rofl.md#open_wait), [pkg_of](js-walk-effects.rofl.md#pkg_of), [pooled](js-walk-effects.rofl.md#pooled), [runs_kept](js-walk-effects.rofl.md#runs_kept), [te](js-walk-effects.rofl.md#te), [waits_pool](js-walk-effects.rofl.md#waits_pool)
- from js-walk-lists, in the walk: [host_list](js-walk-lists.rofl.md#host_list)
- from js-walk-sources, in the walk: [a_mem](js-walk-sources.rofl.md#a_mem)
- from js-walk-tables, in the walk: [off_its_test](js-walk-tables.rofl.md#off_its_test)
- from js-walk-throws, in the walk: [sets](js-walk-throws.rofl.md#sets), [starts](js-walk-throws.rofl.md#starts)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="call"></a>`call`
  - <a id="super"></a>`super`
  - <a id="throws"></a>`throws`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="may_run"></a>An invocation may run F if [`walked`](#walked)(it, F).

<a id="walked"></a>`walked`(C, F) either:

1. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C);
2. if [`runs`](js-callgraph.rofl.md#runs)(bd(C, something), F) in the walk, unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

> `s.emit('open', a)` runs what `s.on('open', h)` was handed

`walked`(C, F) either:

1. if all of:
   - [`told_at`](js-named-calls.rofl.md#told_at)(X, C);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C);
2. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`news_one`](#news_one)(C);
   - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

In the walk:

<a id="news_one"></a>`news_one`(C) if a node C [makes an object of](js-jsx.rofl.md#new) some class.

> `x.size` where size is a getter runs it

In the code:

`walked`(N, G) if [`read_runs`](#read_runs)(N, G), unless [`dead_site`](js-dataflow.rofl.md#dead_site)(N).

In the walk:

<a id="read_runs"></a>`read_runs`(N, G) either:

1. if all of:
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(N, G);
   - G [is a getter](js-named-calls.rofl.md#getter);
   - [`a_mem`](js-walk-sources.rofl.md#a_mem)(N);
   - unless a member N [is only written](js-controlflow.rofl.md#only_written);
2. if [`sets`](js-walk-throws.rofl.md#sets)(N, G).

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

<a id="runs_named"></a>`runs_named`(B, N, G) if [`read_runs`](#read_runs)(N, G) and [`fn_label`](js-surface.rofl.md#fn_label)(G, B).

> A NAME THAT HOLDS WHAT A CALL GAVE BACK (`updateScene = batched(fn)`, `const save = useCallback(fn)`) is a function's name to who
> reads it: its calls are those that run what the call W gave, and those of the variable itself; what it calls is what the
> function written in W calls.

<a id="given_name"></a>`given_name`(W, N, D) either:

1. if D [binds](js-dataflow.rofl.md#binder) N to a node W in some file and W [is a call site](js-callgraph.rofl.md#call_site) in some file;
2. if all of:
   - [`class_slot`](js-dataflow.rofl.md#class_slot)(something, D);
   - [`value`](#value)(D, W);
   - a call W [is a call site](js-callgraph.rofl.md#call_site) in some file;
   - D [spells](js-structure.rofl.md#key_name) N;
3. if all of:
   - some node [has the property](js-dataflow.rofl.md#obj_prop) D holding a node W;
   - W [is a call site](js-callgraph.rofl.md#call_site) in some file;
   - D [spells](js-structure.rofl.md#key_name) N.

<a id="given_run"></a>`given_run`(W, C) either:

1. if [`given_name`](#given_name)(W, something, something) and an invocation W [is asked of its result](js-jsx.rofl.md#result) run(C);
2. if all of:
   - [`given_name`](#given_name)(W, something, D);
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
   - [the callee](js-callgraph.rofl.md#callee_of) of C is E.

<a id="given_fn"></a>`given_fn`(W, a [function](js-callgraph.rofl.md#fn_node) F) if [`given_name`](#given_name)(W, something, something) and a call W [is written as the argument](js-callgraph.rofl.md#written_arg) at some index F.

`callers`(N, C, X) either:

1. if all of:
   - [`given_name`](#given_name)(W, N, something);
   - [`given_run`](#given_run)(W, C);
   - X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if all of:
   - [`given_name`](#given_name)(W, N, something);
   - [`given_run`](#given_run)(W, C);
   - a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

`runs_named`(N, C, D) if [`given_name`](#given_name)(W, N, D) and [`given_run`](#given_run)(W, C).

<a id="callees"></a>`callees`(N, C, Y) if all of:
  - [`given_name`](#given_name)(W, N, something);
  - [`given_fn`](#given_fn)(W, F);
  - [`inside`](#inside)(F, C);
  - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) Y.

<a id="defined"></a>`defined`(N, D) either:

1. if [`given_name`](#given_name)(W, N, D) and [`given_run`](#given_run)(W, something);
2. if [`given_name`](#given_name)(W, N, D) and [`given_fn`](#given_fn)(W, something).

> EVERYBODY ABOVE f, ANY NUMBER OF CALLS UP, asked in one question and never kept: `callers_all[code]("f", Fn, How, Site, Caller)`.
> Fn is f, or a function that leads to f; at Site, in Caller, Fn is run (How = runs), handed on to be run later (`setTimeout(Fn)`,
> `p.then(Fn)`: How = later) or to a function of the program that runs it (How = hands_over). A call that runs whatever its function was handed
> or keeps (`new ctor(...args)` of a factory, `listener(e)` of an emitter: How = one_of_many) is said, and the climb goes on from the one
> who handed Fn over, as an effect does (js-walk-effects.rofl), not from everybody who hands anything there. f is what `callers[code]` takes,
> or the place of one function, at("src/a.ts", 12). `rofl ask` draws the rows as a tree from f up (src/bin/rofl/tree.rs):
> `tree_of[fixpointplan]` says the relation and its book, the columns a branch grows from and leads to, the How that goes without saying,
> the one the climb stops at, and the question that names the roots.

<a id="callers_all"></a>`callers_all`(Y, G, How, C, X) either:

1. if something is type_of(A), [`led_up`](#led_up)(A, G), and [`step_up`](#step_up)(G, How, C, X);
2. if all of:
   - something is type_of(A);
   - [`callers`](#callers)(A, C, X);
   - G is A;
   - How is `runs`;
   - unless [`runs_named`](#runs_named)(A, C, something).

<a id="led_from"></a>`led_from`(X, G) either:

1. if something is type_of(A) and [`runs_named`](#runs_named)(A, something, G);
2. if something is type_of(A) and [`fn_label`](js-surface.rofl.md#fn_label)(G, A);
3. if something is type_of(A) and [`owner_label`](js-types.rofl.md#owner_label)(G, A);
4. if all of:
   - something is type_of(A);
   - [`callers`](#callers)(A, C, something);
   - G is A;
   - unless [`runs_named`](#runs_named)(A, C, something);
5. if G is a [function](js-callgraph.rofl.md#fn_node), [`at`](#at)(G, File, L), and X is at(File, L).

<a id="led_up"></a>`led_up`(Y, G) if something is type_of(Y) and [`led_from`](#led_from)(Y, G).

`led_up`(Y, X) if all of:
  - something is type_of(Y);
  - [`callers`](#callers)(Y, C, X);
  - unless [`runs_named`](#runs_named)(Y, C, something).

`led_up`(Y, X) if all of:
  - something is type_of(Y);
  - [`led_up`](#led_up)(Y, G);
  - [`step_up`](#step_up)(G, How, something, X);
  - How differs from `one_of_many`.

<a id="step_up"></a>`step_up`(G, E, C, X) either:

1. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - [`stands_in`](#stands_in)(C, X);
   - E is `runs`;
   - unless [`any_run`](#any_run)(C, G);
2. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - [`stands_in`](#stands_in)(C, X);
   - [`any_run`](#any_run)(C, G);
   - E is `one_of_many`;
3. if [`read_runs`](#read_runs)(C, G), X [is nearest to](#nearest_v) a node C, and E is `runs`;
4. if all of:
   - [`does_too`](js-walk-effects.rofl.md#does_too)(C, X, G);
   - E is `hands_over`;
   - unless an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - unless [`awaited`](js-walk-effects.rofl.md#awaited)(C, G);
   - unless [`hruns`](js-walk.rofl.md#hruns)(C, something, G).

<a id="any_run"></a>`any_run`(C, G) either:

1. if [`handed_run`](#handed_run)(C, G) in the walk;
2. if [`open_run`](js-walk-container.rofl.md#open_run)(C) and [`enters`](js-walk.rofl.md#enters)(C, G).

`step_up`(D, N, C, X) either:

1. if all of:
   - [`given_name`](#given_name)(W, something, D);
   - [`given_run`](#given_run)(W, C);
   - [`stands_in`](#stands_in)(C, X);
   - N is `runs`;
2. if all of:
   - [`given_fn`](#given_fn)(W, D);
   - [`given_run`](#given_run)(W, C);
   - [`stands_in`](#stands_in)(C, X);
   - N is `runs`;
3. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, D);
   - [`stands_in`](#stands_in)(C, X);
   - N is `later`;
   - unless C [runs before it returns](js-callgraph.rofl.md#runs_now) D.

<a id="stands_in"></a>`stands_in`(C, X) either:

1. if X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

<a id="callers_all_unsure"></a>`callers_all_unsure`(Y, C, X) if all of:
  - something is type_of(Y);
  - [`led_up`](#led_up)(Y, G);
  - [`unsure`](#unsure)(C, G);
  - [`stands_in`](#stands_in)(C, X).

<a id="tree_of"></a>`tree_of` lists:

| arg 1 | arg 2 | arg 3 | arg 4 | arg 5 | arg 6 | arg 7 |
|---|---|---|---|---|---|---|
| `callers_all` | `code` | 1 | 4 | `runs` | `one_of_many` | "led_from[code]($1, F)" |

<a id="nn_name"></a>`nn_name`(N) if [`given_name`](#given_name)(something, N, something) and `string` is type_of(N).

`walked`(C, F) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, F);
  - [`x_cb`](js-libraries.rofl.md#x_cb)(C, I, `at_once`);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

<a id="runs_here"></a>An invocation ends up running F if [`walked`](#walked)(it, F), unless [`off_its_test`](js-walk-tables.rofl.md#off_its_test)(it, F).

In the effect:

<a id="direct_effect"></a>The direct effect of F is an effect E if [`de`](js-walk-effects.rofl.md#de)(F, E) and [`fn_or_file`](#fn_or_file)(F).

<a id="transitive_effect"></a>The effect by its calls of F is an effect E either:

1. if [`te`](js-walk-effects.rofl.md#te)(F, E) and [`fn_or_file`](#fn_or_file)(F);
2. if [`by_default`](js-walk-effects.rofl.md#by_default)(F, something, E) and [`fn_or_file`](#fn_or_file)(F).

<a id="effect_of"></a>The effect of F is an effect E either:

1. if [the direct effect](#direct_effect) of F is E;
2. if [the effect by its calls](#transitive_effect) of F is E;
3. if [`as_heir`](js-walk-effects.rofl.md#as_heir)(F, something, E).

In the walk:

<a id="fn_or_file"></a>`fn_or_file`(F) either:

1. if F [is a function value](js-surface.rofl.md#fn_value);
2. if some node [runs at the top of](js-callgraph.rofl.md#top_call) F.

In the effect:

<a id="handed_run"></a>`handed_run`(C, G) if [`handed_run`](#handed_run)(C, G) in the walk.

> WHAT IS DONE BY CODE THE FUNCTION DOES NOT NAME is not in effect_of. `open_call[effect](C, G)`: C runs what the function was
> handed or keeps, or waits for it, and G is one of the several it may be; which one, the caller knows. `heard[effect](C, G, E)`: C, on the very
> object it is called on, runs the listener G, and G does E.

`open_call` of C and G is read through its rules and never stored.

<a id="open_call"></a>`open_call`(C, G) either:

1. if [`open_at`](#open_at)(C, G);
2. if [`waits_pool`](js-walk-effects.rofl.md#waits_pool)(C, P) and [`pooled`](js-walk-effects.rofl.md#pooled)(G, P).

<a id="open_at"></a>`open_at`(C, G) either:

1. if [`open_run`](js-walk-container.rofl.md#open_run)(C) and [`answer`](js-walk-effects.rofl.md#answer)(C, G);
2. if [`open_run`](js-walk-container.rofl.md#open_run)(C) and [`runs_kept`](js-walk-effects.rofl.md#runs_kept)(C, G);
3. if [`open_wait`](js-walk-effects.rofl.md#open_wait)(C) and [`awaited`](js-walk-effects.rofl.md#awaited)(C, G);
4. if [`lent_wait`](js-walk-effects.rofl.md#lent_wait)(C, G).

> what C may do for all it may run, once: not each of the hundreds a queue may hold, for each effect

<a id="open_does"></a>`open_does`(C, E) either:

1. if [`open_at`](#open_at)(C, G) and [the effect](#effect_of) of G is an effect E;
2. if [`waits_pool`](js-walk-effects.rofl.md#waits_pool)(C, P) and [`pool_does`](#pool_does)(P, E).

<a id="pool_does"></a>`pool_does`(P, E) if [`pooled`](js-walk-effects.rofl.md#pooled)(G, P) and [the effect](#effect_of) of G is an effect E.

<a id="heard"></a>`heard`(C, G, E) if [`heard`](#heard)(C, G) in the walk and [the effect](#effect_of) of G is an effect E.

> one step of either, by the function the call stands in: E is not said of F, and the call that may do it is

<a id="by_other"></a>`by_other`(F, C, E) either:

1. if [`open_does`](#open_does)(C, E) and [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
2. if [`heard`](#heard)(C, something, E) and [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
3. if all of:
   - [`from_hand`](#from_hand)(C, G);
   - [the effect](#effect_of) of G is E;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
4. if all of:
   - [`left_later`](#left_later)(C, G);
   - [the effect](#effect_of) of G is E;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - unless [the effect](#effect_of) of F is E;
5. if all of:
   - [`by_class`](#by_class)(C, something, E);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - unless [the effect](#effect_of) of F is E.

> `dispatcher.close()`, a method that does E for some of its heirs: whose object it is C does not say

<a id="by_class"></a>`by_class`(C, G, E) if all of:
  - [`as_heir`](js-walk-effects.rofl.md#as_heir)(G, something, E);
  - [`enters`](js-walk.rofl.md#enters)(C, G);
  - unless [`open_run`](js-walk-container.rofl.md#open_run)(C);
  - unless [`does_out`](js-walk-effects.rofl.md#does_out)(G, E).

> what C does because of the class of the object it runs a method on, or hands on to be run

<a id="by_known"></a>`by_known`(C, E) either:

1. if all of:
   - [`as_heir`](js-walk-effects.rofl.md#as_heir)(G, D, E);
   - [`on_class`](js-walk-effects.rofl.md#on_class)(C, G, D);
   - unless [`open_run`](js-walk-container.rofl.md#open_run)(C);
   - unless [`open_class`](js-walk-effects.rofl.md#open_class)(C);
2. if [`as_heir`](js-walk-effects.rofl.md#as_heir)(G, D, E) and [`heir_says`](js-walk-effects.rofl.md#heir_says)(C, D, G);
3. if [`does_out`](js-walk-effects.rofl.md#does_out)(G, E) and [`heir_says`](js-walk-effects.rofl.md#heir_says)(C, something, G);
4. if [`as_heir`](js-walk-effects.rofl.md#as_heir)(G, D, E) and [`given_run`](#given_run)(C, D, G) in the walk;
5. if [`does_out`](js-walk-effects.rofl.md#does_out)(G, E) and [`given_run`](#given_run)(C, something, G) in the walk.

> C runs G, which the function, or the object it is a method of, was handed: who handed it does what G does

<a id="from_hand"></a>`from_hand`(C, G) if [`handed_run`](#handed_run)(C, G) in the walk, unless [`open_run`](js-walk-container.rofl.md#open_run)(C).

> `p.then(G)`, which the function does not wait for: G runs when it has ended

<a id="left_later"></a>`left_later`(C, G) if [`x_then`](js-text.rofl.md#x_then)(C, something, something) and [`hruns`](js-walk.rofl.md#hruns)(C, something, G).

> a call that runs code of a package the corpus does not hold

In the code:

<a id="external_call"></a>An invocation C calls the library S either:

1. if C [comes out of](js-dataflow.rofl.md#external_value) S and C [is a call site](js-callgraph.rofl.md#call_site) in some file;
2. if [`pkg_of`](js-walk-effects.rofl.md#pkg_of)(C, S) and C [calls what is at](js-jsx.rofl.md#callee) some node.

> THE WAY OF A THROW, from where it stands up to the try that takes it. Most of the calls of a program go round in one ring,
> the waits for its promises in another, and a way that comes into a ring goes wherever the ring goes. So what is above the
> ring is kept once, and `from`, a way of its own, stops at it. A ring is known by a place H in it, one of the half a dozen
> most ways go through (`heart`, and only where more ways go through it than there are throws). `ends(S, N)`: the throw at S
> comes to N.

In the walk:

<a id="n_throws"></a>`n_throws`(N) if N is the number of S such that ([`starts`](js-walk-throws.rofl.md#starts)(S, something)).

<a id="ways_on"></a>`ways_on`(F, N) if [`up`](js-types.rofl.md#up)(something, F) in the walk and N is the number of G such that ([`up`](js-types.rofl.md#up)(G, F) in the walk).

<a id="comes_by"></a>`comes_by`(F, N) if [`up`](js-types.rofl.md#up)(F, something) in the walk and N is the number of G such that ([`up`](js-types.rofl.md#up)(F, G) in the walk).

<a id="hub"></a>`hub`(F, W) if all of:
  - [`ways_on`](#ways_on)(F, X);
  - [`comes_by`](#comes_by)(F, B);
  - W is X * B;
  - [`n_throws`](#n_throws)(N);
  - W > N.

<a id="heart"></a>`heart`(H) if [`hub`](#hub)(H, W), N is the number of F such that ([`hub`](#hub)(F, V) and V > W), and N < 6.

<a id="over_ring"></a>`over_ring`(H, N) either:

1. if [`heart`](#heart)(H) and N is H;
2. if [`over_ring`](#over_ring)(H, F) and [`up`](js-types.rofl.md#up)(N, F) in the walk.

<a id="under_ring"></a>`under_ring`(H, N) either:

1. if [`heart`](#heart)(H) and N is H;
2. if [`under_ring`](#under_ring)(H, G) and [`up`](js-types.rofl.md#up)(G, N) in the walk.

<a id="in_ring"></a>`in_ring`(F, H) if [`over_ring`](#over_ring)(H, F) and [`under_ring`](#under_ring)(H, F).

<a id="rings"></a>`rings`(F) if [`in_ring`](#in_ring)(F, something).

<a id="from"></a>`from`(X, N) either:

1. if [`starts`](js-walk-throws.rofl.md#starts)(something, X) and N is X;
2. if all of:
   - [`from`](#from)(X, F);
   - [`up`](js-types.rofl.md#up)(N, F) in the walk;
   - unless [`rings`](#rings)(F).

<a id="into_ring"></a>`into_ring`(S, H) if all of:
  - [`starts`](js-walk-throws.rofl.md#starts)(S, X);
  - [`from`](#from)(X, F);
  - [`in_ring`](#in_ring)(F, H).

`ends` of S and N is read through its rules and never stored.

<a id="ends"></a>`ends`(S, N) either:

1. if [`starts`](js-walk-throws.rofl.md#starts)(S, X) and [`from`](#from)(X, N);
2. if [`into_ring`](#into_ring)(S, H) and [`over_ring`](#over_ring)(H, N).

`thrown_by` of F and V is read through its rules and never stored.

In the flow:

<a id="thrown_by"></a>F throws out a node V if all of:
  - [`throws`](#throws)(S, V);
  - [`ends`](#ends)(S, F);
  - F [is a function value](js-surface.rofl.md#fn_value).

> A CALL THE MODEL DOES NOT KNOW: no object came to the receiver R and no name says what runs. Where the value was lost, one
> step back: a parameter, a field, what a call gave back, or another place. The type of R is not taken for an answer.

In the code:

<a id="unknown_call"></a>`unknown_call`(C, Why) either:

1. if [`unknown_at`](#unknown_at)(C, R) and [`lost_at`](#lost_at)(R, Why);
2. if all of:
   - [`unknown_at`](#unknown_at)(C, R);
   - Why is `other`;
   - unless [`is_param`](js-dataflow.rofl.md#is_param)(R, something, something) in the walk;
   - unless a node R [reads the key](js-bundles.rofl.md#mem) of some node some key;
   - unless R [calls what is at](js-jsx.rofl.md#callee) some node.

In the walk:

<a id="unknown_at"></a>`unknown_at`(C, R) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R some key;
  - unless C [may run](#may_run) some function;
  - unless C [calls the library](#external_call) some module;
  - unless [`host_receiver`](#host_receiver)(R);
  - unless C [has the effect of its api](js-api-effects.rofl.md#call_effect) some effect;
  - unless [`es_done`](js-api-effects.rofl.md#es_done)(C);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

> `f()`, `make()()`: no function came to the name itself

`unknown_at`(C, N) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`call`](#call)(C);
  - [`bare_name`](#bare_name)(N);
  - unless C [may run](#may_run) some function;
  - unless C [calls the library](#external_call) some module;
  - unless C [goes to the api](js-api-effects.rofl.md#api_at) some api and some key;
  - unless C [is a require site](js-modules.rofl.md#require_site);
  - unless [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

<a id="bare_name"></a>`bare_name`(N) if all of:
  - some invocation [calls what is at](js-jsx.rofl.md#callee) a node N;
  - unless [`a_mem`](js-walk-sources.rofl.md#a_mem)(N);
  - unless N [refers to the free](js-dataflow.rofl.md#free_global) some name in some file;
  - unless [`super`](#super)(N).

<a id="host_receiver"></a>`host_receiver`(R) either:

1. if a node R [is declared of the library](js-callgraph.rofl.md#declared_lib) some prototype;
2. if [`host_list`](js-walk-lists.rofl.md#host_list)(R).

> `Object.values(d)`, `Math.max(a, b)`: a name no file declares is the host's

`host_receiver`(R) if a node R [refers to the free](js-dataflow.rofl.md#free_global) some name in some file.

<a id="lost_at"></a>`lost_at`(R, N) either:

1. if [`is_param`](js-dataflow.rofl.md#is_param)(R, something, something) in the walk and N is `param`;
2. if R [reads the key](js-bundles.rofl.md#mem) of some node a key K and N is field(K);
3. if R [calls what is at](js-jsx.rofl.md#callee) some node, X is R, and N is result(X).

> WHAT AGENTS ASK MOST: a world evaluated for one of these holds them all (src/bin/rofl/unsaid.rs), so that no first
> question of its kind waits

<a id="asked_often"></a>`asked_often` lists:

| arg 1 | arg 2 |
|---|---|
| `callers` | `code` |
| `callers_all` | `code` |
| `callees` | `code` |
| `uses` | `code` |
| `defined` | `code` |
| `unused_export` | `code` |
| `writes_field` | `field` |
| `passes` | `field` |
| `sends` | `field` |
| `throw_caught` | `error` |
| `throw_out` | `error` |
| `caught_by` | `error` |
| `would_catch` | `error` |
| `effect_why` | `effect` |
| `effect_of` | `effect` |
| `config_use` | `taint` |

> (and the names, for the nearest to one misspelt)

`asked_often` lists:

| arg 1 | arg 2 |
|---|---|
| `near_name` | `code` |
| `does` | `search` |

> WHAT MAKES AN ANSWER SHORT is said under it (`short_by[fixpointplan]`, src/bin/rofl/unsaid.rs): an empty answer about a call the
> model lost would read as "there is none". `callees_unknown[code]("f", C, Why)`: C is written in f and what it runs is not known, or
> is code of the package Why = package(S), which is not in the scan

In the code:

<a id="callees_unknown"></a>`callees_unknown`(Y, C, Why) either:

1. if all of:
   - [`unknown_call`](#unknown_call)(C, Why);
   - [`fn_label`](js-surface.rofl.md#fn_label)(X, Y);
   - [`inside`](#inside)(X, C);
2. if all of:
   - C [calls the library](#external_call) S;
   - [`fn_label`](js-surface.rofl.md#fn_label)(X, Y);
   - [`inside`](#inside)(X, C);
   - Why is package(S);
   - unless [`api_full`](js-api-effects.rofl.md#api_full)(C, something).

<a id="short_by"></a>`short_by` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `callees` | `code` | "callees_unknown[code]($1, AtCall, Why)" | "calls written there of which the model cannot say what they run; Why is where it lost it, or the package that is not in the scan" |
| `callers_all` | `code` | "callers_all_unsure[code]($1, AtCall, Caller)" | "calls that may run one of these by the type of their receiver, whose object the model does not know: the tree may go on there" |
| `effect_of` | `effect` | "unknown_below[effect]($1, AtCall)" | "calls there, or the nearest below, that may do more than the rows say: what they run is not known, or is one of several" |
| `transitive_effect` | `effect` | "unknown_below[effect]($1, AtCall)" | "calls there, or the nearest below, that may do more than the rows say: what they run is not known, or is one of several" |
| `area_of` | `effect` | "unknown_below[effect]($1, AtCall)" | "calls there, or the nearest below, that may do more than the rows say: what they run is not known, or is one of several" |
| `direct_effect` | `effect` | "blind_in[effect]($1, AtCall)" | "calls there that may do more than the rows say: what they run is not known, or is one of several" |
| `throw_out` | `error` | "callers_unsure[code]($1, AtCall, Caller)" | "calls that may run it by the type of their receiver, whose object the model does not know: the throw may go up there too" |
| `throw_caught` | `error` | "callers_unsure[code]($1, AtCall, Caller)" | "calls that may run it by the type of their receiver, whose object the model does not know: the throw may go up there too" |
| `caught_by` | `error` | "callers_unsure[code]($1, AtCall, Caller)" | "calls that may run it by the type of their receiver, whose object the model does not know: the throw may go up there too" |

> what its receiver's type allows such a call to run, said apart and never mixed in: a list to look through, not an answer

<a id="unsure"></a>`unsure`(C, M) if [`unknown_call`](#unknown_call)(C, something) and [`dispatch`](js-types.rofl.md#dispatch)(C, M).

<a id="callers_unsure"></a>`callers_unsure`(B, C, X) either:

1. if all of:
   - [`unsure`](#unsure)(C, M);
   - [`fn_label`](js-surface.rofl.md#fn_label)(M, B);
   - X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if all of:
   - [`unsure`](#unsure)(C, M);
   - [`fn_label`](js-surface.rofl.md#fn_label)(M, B);
   - a node C [runs at the top of](js-callgraph.rofl.md#top_call) X;
3. if all of:
   - [`unsure`](#unsure)(C, M);
   - [`owner_label`](js-types.rofl.md#owner_label)(M, B);
   - X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
4. if all of:
   - [`unsure`](#unsure)(C, M);
   - [`owner_label`](js-types.rofl.md#owner_label)(M, B);
   - a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

