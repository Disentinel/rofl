---
world: js-walk-arms
books: ast_oxc, code, flow, main, tree, value, walk
default: walk
---

# js-walk-arms

> js-walk-arms.rofl — A BRANCH IS OF THE CALLS THAT TAKE IT. A part of the walk (js-walk.rofl says what a job is).
>   arm_says[walk](N, F, I, What, Held)  in the arm N of F the parameter I of F is (yes) or is not (no) What: type(T), true, is(V),
>                                        and of their number, I = count: n(Op, K)
>   armed[walk](F, E, I)                 E reads the parameter I of F in an arm that a test on another one opens
>   takes_arm[walk](C, E)                the call C may come to E, by what it hands to the parameters tested
> `function on(el, opts, cb) { if (typeof opts === 'function') { cb = opts; opts = {} } .. }`, `if (isFunction(base) && !isFunction(recipe))
> { return function curried(state = recipe) { .. } }`: what is done there with `recipe` is done to what those calls hand that enter,
> and `produce(base, draft => ..)` does not. The parameter read there is asked as a parameter of its own, `as(F, ar(E))`.

> WHAT A TEST SAYS OF A PARAMETER

Reads:

- from js-answers, in the code: [stands_in](js-answers.rofl.md#stands_in)
- from js-bundles: [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-controlflow, in the code: [deferred_body](js-controlflow.rofl.md#deferred_body)
- from js-dataflow, in the code: [assign_binder](js-dataflow.rofl.md#assign_binder), [free_global](js-dataflow.rofl.md#free_global), [lexical_binder](js-dataflow.rofl.md#lexical_binder), [rest_at](js-dataflow.rofl.md#rest_at), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [decl_value](js-dataflow.rofl.md#decl_value), [entry_misses](js-dataflow.rofl.md#entry_misses), [lit_of](js-dataflow.rofl.md#lit_of), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-effect-under, in the effect: [has_default](js-effect-under.rofl.md#has_default)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-guards, in the gate: [fallen_into](js-guards.rofl.md#fallen_into), [hands_on](js-guards.rofl.md#hands_on), [switched](js-guards.rofl.md#switched)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [runs_plain](js-jsx.rofl.md#runs_plain)
- from js-named-calls, in the main: [place_no](js-named-calls.rofl.md#place_no)
- from js-named-calls: [bound_so](js-named-calls.rofl.md#bound_so), [by_maker](js-named-calls.rofl.md#by_maker), [handed_far](js-named-calls.rofl.md#handed_far), [invokes](js-named-calls.rofl.md#invokes), [other_way](js-named-calls.rofl.md#other_way), [own_to](js-named-calls.rofl.md#own_to), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint-checks, in the taint: [if_test](js-taint-checks.rofl.md#if_test), [stands](js-taint-checks.rofl.md#stands)
- from js-text, in the main: [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [is_fn](js-text.rofl.md#is_fn), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret)
- from js-walk: [at_keeper](js-walk.rofl.md#at_keeper), [tested_at](js-walk.rofl.md#tested_at)
- from js-walk-closures: [framed_arg](js-walk-closures.rofl.md#framed_arg), [one_site](js-walk-closures.rofl.md#one_site)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-literals, in the main: [length_op](js-walk-literals.rofl.md#length_op)
- from js-walk-made: [initialiser](js-walk-made.rofl.md#initialiser)
- from js-walk-objects: [may_hold](js-walk-objects.rofl.md#may_hold), [own_run_in](js-walk-objects.rofl.md#own_run_in), [ran](js-walk-objects.rofl.md#ran), [ran_on](js-walk-objects.rofl.md#ran_on)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="executes_if"></a>`executes_if`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="ref"></a>`ref`
  - <a id="spread_args"></a>`spread_args`
  - <a id="template"></a>`template`
  - <a id="unary"></a>`unary`

<a id="arm_param"></a>`arm_param`(O, F, I) if all of:
  - F [takes](js-dataflow.rofl.md#param_of) N at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) N at a node O;
  - unless [`entry_misses`](js-dataflow.rofl.md#entry_misses)(F, N, O).

<a id="only_param"></a>`only_param`(O, F, I) either:

1. if [`arm_param`](#arm_param)(O, F, I), unless [`takes_more`](#takes_more)(O);
2. if [`rest_at`](js-dataflow.rofl.md#rest_at)(O, F, I) in the walk.

> (`if (!tests) { tests = prefs }`: at the test itself it is still what was handed, the name is written nowhere above)

`only_param`(O, F, I) if all of:
  - [`test_in`](#test_in)(S, F, O);
  - [`arm_param`](#arm_param)(O, F, I);
  - unless [`set_by_then`](#set_by_then)(S, O).

<a id="test_in"></a>`test_in`(S, F, O) if [`of_test`](#of_test)(S, F, O) and [`arm_param`](#arm_param)(O, F, something).

<a id="of_test"></a>`of_test`(S, F, G) if [`stands_in`](js-answers.rofl.md#stands_in)(F, something, S) in the walk and [`if_test`](js-taint-checks.rofl.md#if_test)(S, G) in the walk.

`of_test`(S, F, X) if [`of_test`](#of_test)(S, F, G) and [`parent`](#parent)(G, X).

`if_test`(S, G), in the walk if [`oxc_k`](#oxc_k)(S, `if_statement`) and [`oxc_c`](#oxc_c)(S, `test`, 0, G).

`stands_in`(F, K, S), in the walk if all of:
  - [`body`](#body)(F, B);
  - [`nth`](#nth)(B, K, S);
  - [`writes_param`](#writes_param)(F, something, something).

<a id="writes_param"></a>`writes_param`(F, I, L) if all of:
  - F [takes](js-dataflow.rofl.md#param_of) N at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) N at a node L;
  - [`assign`](#assign)(something, L, something).

<a id="set_by_then"></a>`set_by_then`(S, O) either:

1. if all of:
   - [`test_in`](#test_in)(S, F, O);
   - [`arm_param`](#arm_param)(O, F, I);
   - [`writes_param`](#writes_param)(F, I, L);
   - [`stands_in`](js-answers.rofl.md#stands_in)(F, K, S) in the walk;
   - [`stands_in`](js-answers.rofl.md#stands_in)(F, J, T) in the walk;
   - J < K;
   - [`inside`](#inside)(T, L);
2. if all of:
   - [`test_in`](#test_in)(S, F, O);
   - [`arm_param`](#arm_param)(O, F, I);
   - [`writes_param`](#writes_param)(F, I, L);
   - [`of_test`](#of_test)(S, F, L).

<a id="takes_more"></a>`takes_more`(O) if a node O [is the value of](js-bundles.rofl.md#takes) some node and [`arm_param`](#arm_param)(O, something, something).

<a id="test_of"></a>`test_of`(G, F, I, N, E) either:

1. if all of:
   - [`type_test`](#type_test)(G, O, T, `yes`);
   - [`only_param`](#only_param)(O, F, I);
   - N is type(T);
   - E is `yes`;
2. if all of:
   - [`type_test`](#type_test)(G, O, T, `no`);
   - [`only_param`](#only_param)(O, F, I);
   - N is type(T);
   - E is `no`;
3. if [`asked_true`](#asked_true)(G), [`only_param`](#only_param)(G, F, I), N is `true`, and E is `yes`.

<a id="asked_true"></a>`asked_true`(G) if [`tested_at`](js-walk.rofl.md#tested_at)(something, G, something).

`asked_true`(X) if [`asked_true`](#asked_true)(G) and [`logical`](#logical)(G, something, X, something).

`asked_true`(X) if [`asked_true`](#asked_true)(G) and [`logical`](#logical)(G, something, something, X).

`asked_true`(X) if [`asked_true`](#asked_true)(G) and [`unary`](#unary)(G, "!", X).

`test_of`(G, F, I, N, E) either:

1. if all of:
   - [`same_test`](#same_test)(G, O, V, `yes`);
   - [`only_param`](#only_param)(O, F, I);
   - N is is(V);
   - E is `yes`;
2. if all of:
   - [`same_test`](#same_test)(G, O, V, `no`);
   - [`only_param`](#only_param)(O, F, I);
   - N is is(V);
   - E is `no`.

<a id="type_test"></a>`type_test`(G, O, T, N) either:

1. if all of:
   - [`unary`](#unary)(Q, "typeof", O);
   - [`binary`](#binary)(G, Op, Q, S);
   - a node S [holds the literal](js-dataflow.rofl.md#lit_of) T;
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - N is `yes`;
2. if all of:
   - [`unary`](#unary)(Q, "typeof", O);
   - [`binary`](#binary)(G, Op, Q, S);
   - a node S [holds the literal](js-dataflow.rofl.md#lit_of) T;
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - N is `no`.

> ...asked through a function that only says so: `const isFunction = (x) => typeof x === 'function'`

`type_test`(G, O, T, Held) if all of:
  - [`type_teller`](#type_teller)(H, J, T, Held);
  - a call G [resolves to](js-callgraph.rofl.md#resolves) H;
  - G [passes](js-dataflow.rofl.md#arg_at) a node O at an index J.

<a id="type_teller"></a>`type_teller`(H, J, T, Held) if all of:
  - [`type_test`](#type_test)(G, O, T, Held);
  - H [returns](js-dataflow.rofl.md#returns) a node G;
  - [`arm_param`](#arm_param)(O, H, J);
  - unless [`half_test`](#half_test)(G).

<a id="half_test"></a>`half_test`(G) either:

1. if [`logical`](#logical)(something, something, G, something);
2. if [`logical`](#logical)(something, something, something, G).

<a id="same_test"></a>`same_test`(G, O, V, N) either:

1. if all of:
   - [`binary`](#binary)(G, Op, O, S);
   - [`literal`](#literal)(S, V);
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - N is `yes`;
2. if all of:
   - [`binary`](#binary)(G, Op, O, S);
   - [`literal`](#literal)(S, V);
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - N is `no`;
3. if all of:
   - [`binary`](#binary)(G, Op, O, S);
   - [`ref`](#ref)(S, "undefined");
   - [`says_same`](js-text.rofl.md#says_same)(Op);
   - V is `undefined`;
   - N is `yes`;
4. if all of:
   - [`binary`](#binary)(G, Op, O, S);
   - [`ref`](#ref)(S, "undefined");
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - V is `undefined`;
   - N is `no`.

> how many came: `arguments.length === 1`, `xs.length === 0` of a rest, `!arguments.length`

`test_of`(G, F, E, X, Y) either:

1. if all of:
   - [`binary`](#binary)(G, Op, L, S);
   - [`all_given`](#all_given)(L, F, P);
   - [`literal`](#literal)(S, K);
   - `int` is type_of(K);
   - [`length_op`](js-walk-literals.rofl.md#length_op)(Op);
   - N is K + P;
   - E is `count`;
   - X is n(Op, N);
   - Y is `yes`;
2. if all of:
   - [`tested_at`](js-walk.rofl.md#tested_at)(something, G, something);
   - [`all_given`](#all_given)(G, F, P);
   - E is `count`;
   - X is n(">", P);
   - Y is `yes`.

<a id="all_given"></a>`all_given`(L, F, P) if a node L [names the key](js-structure.rofl.md#prop_name) of a node U "length" and [`rest`](js-text.rofl.md#rest)(U, F, P).

> AN ARM, by the way its test went (a read E of the parameter is one that what was handed still comes to)

<a id="arm_says"></a>`arm_says`(N, F, I, W, Held) either:

1. if [`test_of`](#test_of)(G, F, I, W, Held) and [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `truthy`);
2. if all of:
   - [`test_of`](#test_of)(G, F, I, W, `yes`);
   - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `falsy`);
   - Held is `no`;
3. if all of:
   - [`test_of`](#test_of)(G, F, I, W, `no`);
   - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `falsy`);
   - Held is `yes`.

> `switch (setting) { case 'etag': this.set('etag fn', compileETag(val)); break; .. }`: a case no other falls into is of its word,
> and the default of a word no case names

<a id="switch_case"></a>`switch_case`(S, K, N) if [`oxc_c`](#oxc_c)(S, `cases`, K, N).

> (apart from what reads the walk: a rule over the raw tree takes all it reads below the lemmas a `why` stops at)

<a id="switch_on"></a>`switch_on`(S, O) if [`oxc_k`](#oxc_k)(S, `switch_statement`) and [`oxc_c`](#oxc_c)(S, `discriminant`, 0, O).

`switched`(S, F, I), in the walk if [`switch_on`](#switch_on)(S, O) and [`only_param`](#only_param)(O, F, I).

<a id="case_word"></a>`case_word`(N, T, V) if all of:
  - [`switch_case`](#switch_case)(something, something, N);
  - [`oxc_c`](#oxc_c)(N, `test`, 0, T);
  - [`literal`](#literal)(T, V).

<a id="case_tested"></a>`case_tested`(N) if [`switch_case`](#switch_case)(something, something, N) and [`oxc_c`](#oxc_c)(N, `test`, 0, something).

`fallen_into`(N), in the walk if all of:
  - [`switch_case`](#switch_case)(S, K, N);
  - J is K - 1;
  - [`switch_case`](#switch_case)(S, J, P);
  - unless [`case_leaves`](#case_leaves)(P).

<a id="case_leaves"></a>`case_leaves`(P) if all of:
  - [`switch_case`](#switch_case)(something, something, P);
  - [`oxc_c`](#oxc_c)(P, `consequent`, something, X);
  - [`leaves_case`](#leaves_case)(X).

<a id="leaves_case"></a>`leaves_case`(X) if [`leaving`](#leaving)(Kind) and [`oxc_k`](#oxc_k)(X, Kind).

`leaves_case`(B) if all of:
  - [`oxc_k`](#oxc_k)(B, `block_statement`);
  - [`oxc_c`](#oxc_c)(B, `body`, something, X);
  - [`oxc_k`](#oxc_k)(X, Kind);
  - [`leaving`](#leaving)(Kind).

`leaving` includes `break_statement`, `return_statement`, `throw_statement`, `continue_statement`.

`test_of`(T, F, I, is(V), `yes`) if all of:
  - [`switched`](js-guards.rofl.md#switched)(S, F, I) in the walk;
  - [`switch_case`](#switch_case)(S, something, N);
  - [`case_word`](#case_word)(N, T, V).

`arm_says`(N, F, I, E, X) either:

1. if all of:
   - [`switched`](js-guards.rofl.md#switched)(S, F, I) in the walk;
   - [`switch_case`](#switch_case)(S, something, N);
   - [`case_word`](#case_word)(N, something, V);
   - E is is(V);
   - X is `yes`;
   - unless [`fallen_into`](js-guards.rofl.md#fallen_into)(N) in the walk;
2. if all of:
   - [`switched`](js-guards.rofl.md#switched)(S, F, I) in the walk;
   - [`switch_case`](#switch_case)(S, something, N);
   - [`switch_case`](#switch_case)(S, something, M);
   - [`case_word`](#case_word)(M, something, V);
   - E is is(V);
   - X is `no`;
   - unless [`case_tested`](#case_tested)(N);
   - unless [`fallen_into`](js-guards.rofl.md#fallen_into)(N) in the walk.

Declared as facts:

- <a id="leaving"></a>`leaving` — rows in this file

> E, IN ALL THE ARMS AROUND IT

<a id="said_at"></a>`said_at`(E, F, I, W, Held) either:

1. if all of:
   - [`arm_says`](#arm_says)(N, F, I, W, Held);
   - [`arm_param`](#arm_param)(E, F, J);
   - I differs from J;
   - [`inside`](#inside)(N, E);
2. if all of:
   - [`arm_says`](#arm_says)(E, F, I, W, Held);
   - [`arm_param`](#arm_param)(E, F, J);
   - I differs from J.

> `if (!tests) { tests = prefs; prefs = null }`: past it `prefs` is what was handed only where the arm was not taken

`said_at`(E, F, I, W, Held) if all of:
  - [`set_anew`](#set_anew)(S, F, J, I, W, Held);
  - [`nth`](#nth)(P, K, S);
  - [`nth`](#nth)(P, M, T);
  - M > K;
  - [`inside`](#inside)(T, E);
  - [`arm_param`](#arm_param)(E, F, J).

<a id="set_anew"></a>`set_anew`(S, F, J, I, W, Held) if all of:
  - [`if_test`](js-taint-checks.rofl.md#if_test)(S, G) in the walk;
  - [`left_so`](#left_so)(G, F, I, W, Held);
  - [`executes_if`](#executes_if)(N, G, `truthy`);
  - [`nth`](#nth)(N, something, X);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - [`assign`](#assign)(X, L, something);
  - [`writes_param`](#writes_param)(F, J, L);
  - I differs from J.

<a id="left_so"></a>`left_so`(G, F, I, W, N) either:

1. if [`test_of`](#test_of)(G, F, I, W, `yes`) and N is `no`;
2. if [`test_of`](#test_of)(G, F, I, W, `no`) and N is `yes`;
3. if [`unary`](#unary)(G, "!", X), [`test_of`](#test_of)(X, F, I, W, `yes`), and N is `yes`;
4. if [`unary`](#unary)(G, "!", X), [`test_of`](#test_of)(X, F, I, W, `no`), and N is `no`.

> `if (!base || !isObjectish(base)) return recipe(base)`: neither side is said alone; what both leave out does not go in

`arm_says`(N, F, I, E, Z) either:

1. if all of:
   - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `truthy`);
   - [`logical`](#logical)(G, "||", X, Y);
   - [`test_about`](#test_about)(X, F, I);
   - [`test_about`](#test_about)(Y, F, I);
   - E is either(G);
   - Z is `yes`;
2. if all of:
   - [`tested_at`](js-walk.rofl.md#tested_at)(N, G, `falsy`);
   - [`logical`](#logical)(G, "&&", X, Y);
   - [`test_about`](#test_about)(X, F, I);
   - [`test_about`](#test_about)(Y, F, I);
   - E is either(G);
   - Z is `no`.

<a id="test_about"></a>`test_about`(G, F, I) either:

1. if [`test_of`](#test_of)(G, F, I, something, something);
2. if [`unary`](#unary)(G, "!", X) and [`test_about`](#test_about)(X, F, I).

<a id="test_off"></a>`test_off`(G, S, N) either:

1. if all of:
   - [`test_of`](#test_of)(G, something, something, W, Held);
   - [`off_by`](#off_by)(S, W, Held);
   - N is `yes`;
2. if all of:
   - [`test_of`](#test_of)(G, something, something, W, `yes`);
   - [`off_by`](#off_by)(S, W, `no`);
   - N is `no`;
3. if all of:
   - [`test_of`](#test_of)(G, something, something, W, `no`);
   - [`off_by`](#off_by)(S, W, `yes`);
   - N is `no`;
4. if [`unary`](#unary)(G, "!", X), [`test_off`](#test_off)(X, S, `yes`), and N is `no`;
5. if [`unary`](#unary)(G, "!", X), [`test_off`](#test_off)(X, S, `no`), and N is `yes`.

> (what its own test says of the parameter goes for all that comes to it: `isFunction(base) && !isFunction(recipe)`, no function is there)

<a id="no_call"></a>`no_call`(E) if [`told`](#told)(E, type("function"), `no`).

<a id="told"></a>`told`(E, W, Held) either:

1. if all of:
   - [`arm_says`](#arm_says)(N, F, I, W, Held);
   - [`only_param`](#only_param)(E, F, I);
   - [`inside`](#inside)(N, E);
2. if [`arm_says`](#arm_says)(E, F, I, W, Held) and [`only_param`](#only_param)(E, F, I).

> `typeof elems[0] === 'function' ? elems[0].call(el) : elems`: the list of all that came, read in an arm

`said_at`(E, F, I, W, Held) if all of:
  - [`arm_says`](#arm_says)(N, F, I, W, Held);
  - [`rest`](js-text.rofl.md#rest)(E, F, something);
  - [`inside`](#inside)(N, E).

<a id="list_in_arm"></a>`list_in_arm`(E) if [`said_at`](#said_at)(E, F, something, something, something) and [`rest`](js-text.rofl.md#rest)(E, F, something).

<a id="may_come"></a>`may_come`(C, E) if all of:
  - [`list_in_arm`](#list_in_arm)(E);
  - [`rest`](js-text.rofl.md#rest)(E, F, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

`lands`(X, T), in the walk either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(E, `each`, T) in the walk;
   - [`list_in_arm`](#list_in_arm)(E);
   - [`rest`](js-text.rofl.md#rest)(E, something, P);
   - [`takes_arm`](#takes_arm)(C, E);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - I >= P;
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(E, nth(K), T) in the walk;
   - [`list_in_arm`](#list_in_arm)(E);
   - [`rest`](js-text.rofl.md#rest)(E, something, P);
   - [`takes_arm`](#takes_arm)(C, E);
   - an index I is P + K;
   - an invocation C [gets](js-jsx.rofl.md#arg) at I a node X.

<a id="armed"></a>`armed`(F, E, I) if all of:
  - [`said_at`](#said_at)(E, F, J, something, something);
  - [`arm_param`](#arm_param)(E, F, I);
  - [`handed_in_order`](#handed_in_order)(F).

<a id="in_arm"></a>`in_arm`(E) if [`armed`](#armed)(something, E, something).

<a id="handed_in_order"></a>`handed_in_order`(F) if [`test_of`](#test_of)(something, F, something, something, something), unless [`one_site`](js-walk-closures.rofl.md#one_site)(F).

> WHAT A CALL HANDS, where its text says it: sort[walk](A, S), S one of fn, no_fn, obj, text, number, undefined, null, true, false, "", 0

<a id="kind"></a>`kind`(X, N) either:

1. if X [is a function value](js-surface.rofl.md#fn_value) and N is `fn`;
2. if X [stands as a class](js-prototypes.rofl.md#cls) and N is `fn`;
3. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(X) and N is `obj`;
4. if [`array`](#array)(X) and N is `obj`;
5. if [`construct`](#construct)(X) and N is `obj`;
6. if all of:
   - [`literal`](#literal)(X, V);
   - `string` is type_of(V);
   - N is `text`;
   - unless [`plain_word`](#plain_word)(V);
7. if all of:
   - [`literal`](#literal)(X, V);
   - `int` is type_of(V);
   - N is `number`;
   - unless [`plain_word`](#plain_word)(V);
8. if [`literal`](#literal)(X, N) and [`plain_word`](#plain_word)(N);
9. if [`template`](#template)(X) and N is `text`;
10. if X [refers to the free](js-dataflow.rofl.md#free_global) "undefined" in some file and N is `undefined`.

<a id="sort"></a>`sort`(X, S) either:

1. if [`is_arg`](#is_arg)(X) and [`kind`](#kind)(X, S);
2. if [`const_read`](#const_read)(X, V) and [`kind`](#kind)(V, S);
3. if [`const_read`](#const_read)(X, V) and [`sort`](#sort)(V, S).

> (`const base = createState()`, `let s; beforeEach(() => { s = createState() })`: by all that createState gives back, by all that is put there)

`sort`(X, S) either:

1. if [`is_arg`](#is_arg)(X) and [`gives_kind`](#gives_kind)(X, S);
2. if [`const_read`](#const_read)(X, V) and [`gives_kind`](#gives_kind)(V, S);
3. if [`let_read`](#let_read)(X, V) and [`kind`](#kind)(V, S);
4. if [`let_read`](#let_read)(X, V) and [`gives_kind`](#gives_kind)(V, S).

> (`let servers; if (..) servers = []; this.install(gallery, servers)`: what the function that reads or fills it declares may be given nothing yet)

`sort`(X, N) either:

1. if all of:
   - [`let_read`](#let_read)(X, something);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - F [is nearest to](#nearest_v) X;
   - [`inside`](#inside)(F, D);
   - N is `undefined`;
2. if all of:
   - [`let_read`](#let_read)(X, V);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - F [is nearest to](#nearest_v) a node V;
   - [`inside`](#inside)(F, D);
   - N is `undefined`.

<a id="gives_kind"></a>`gives_kind`(C, S) if all of:
  - [`makes_kind`](#makes_kind)(F, S);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`call`](#call)(C).

<a id="makes_kind"></a>`makes_kind`(F, S) if all of:
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`ret_kind`](#ret_kind)(E, S);
  - unless [`gives_unsaid`](#gives_unsaid)(F);
  - unless F [runs its body later](js-controlflow.rofl.md#deferred_body).

<a id="gives_unsaid"></a>`gives_unsaid`(F) if F [returns](js-dataflow.rofl.md#returns) a node E, unless [`ret_kinded`](#ret_kinded)(E).

<a id="ret_kinded"></a>`ret_kinded`(E) if [`ret_kind`](#ret_kind)(E, something).

<a id="ret_kind"></a>`ret_kind`(E, S) either:

1. if some function [returns](js-dataflow.rofl.md#returns) a node E and [`kind`](#kind)(E, S);
2. if all of:
   - some function [returns](js-dataflow.rofl.md#returns) a node E;
   - E [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`decl`](#decl)(D, `const`);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node V;
   - [`kind`](#kind)(V, S).

`kinded` of A is read through its rules and never stored.

<a id="kinded"></a>`kinded`(E) if [`kind`](#kind)(E, something).

<a id="let_read"></a>`let_read`(X, V) if all of:
  - [`is_arg`](#is_arg)(X);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`let_put`](#let_put)(D, V);
  - unless [`put_unsaid`](#put_unsaid)(D).

<a id="let_put"></a>`let_put`(D, V) if all of:
  - [`bare_let`](#bare_let)(D);
  - X [is written into](js-dataflow.rofl.md#assign_binder) D;
  - [`assign`](#assign)(X, something, V).

<a id="bare_let"></a>`bare_let`(D) if D [is lexical](js-dataflow.rofl.md#lexical_binder), unless [`let_filled`](#let_filled)(D).

`let_filled` of A is read through its rules and never stored.

<a id="let_filled"></a>`let_filled`(D) if D [takes its value from](js-dataflow.rofl.md#decl_value) some node.

<a id="put_unsaid"></a>`put_unsaid`(D) if all of:
  - [`let_put`](#let_put)(D, V);
  - unless [`kinded`](#kinded)(V);
  - unless [`call_kinded`](#call_kinded)(V).

`call_kinded` of A is read through its rules and never stored.

<a id="call_kinded"></a>`call_kinded`(C) if [`gives_kind`](#gives_kind)(C, something).

> (an argument that is itself a parameter read in an arm: `if (isFunction(base)) return ..; this.produce(base, recipe)`)

`sort`(X, N) either:

1. if [`told`](#told)(X, type("function"), `yes`) and N is `fn`;
2. if [`told`](#told)(X, type("function"), `no`) and N is `no_fn`.

<a id="word"></a>`word`(Y, V) either:

1. if [`literal`](#literal)(Y, V);
2. if [`const_read`](#const_read)(Y, X) and [`literal`](#literal)(X, V).

`worded` of A is read through its rules and never stored.

<a id="worded"></a>`worded`(X) if [`word`](#word)(X, something).

<a id="const_read"></a>`const_read`(X, V) either:

1. if all of:
   - [`is_arg`](#is_arg)(X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`decl`](#decl)(D, `const`);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node V;
2. if all of:
   - [`is_arg`](#is_arg)(X);
   - X [sees the declaration](js-dataflow.rofl.md#sees_decl) V;
   - V [is a function value](js-surface.rofl.md#fn_value).

<a id="is_arg"></a>`is_arg`(X) if some invocation [passes](js-dataflow.rofl.md#arg_at) a node X at some index.

> (`produce(base as State, ..)`)

`is_arg`(X) if [`is_arg`](#is_arg)(Y) and [`passes`](js-fields.rofl.md#passes)(Y, X) in the value.

`sort`(Y, S) if all of:
  - [`is_arg`](#is_arg)(Y);
  - [`passes`](js-fields.rofl.md#passes)(Y, X) in the value;
  - [`sort`](#sort)(X, S).

`word`(Y, V) if all of:
  - [`is_arg`](#is_arg)(Y);
  - [`passes`](js-fields.rofl.md#passes)(Y, X) in the value;
  - [`word`](#word)(X, V).

<a id="sorted_arg"></a>`sorted_arg`(X) if [`is_arg`](#is_arg)(X) and [`sort`](#sort)(X, something).

> ...AND WHERE IT DOES NOT GO WITH THAT

<a id="clash"></a>`clash`(E, I, S) either:

1. if [`said_at`](#said_at)(E, something, I, W, Held) and [`off_by`](#off_by)(S, W, Held);
2. if all of:
   - [`said_at`](#said_at)(E, something, I, either(G), Held);
   - [`logical`](#logical)(G, something, X, Y);
   - [`test_off`](#test_off)(X, S, Held);
   - [`test_off`](#test_off)(Y, S, Held).

<a id="off_by"></a>`off_by`(S, W, Held) either:

1. if [`sort_off`](#sort_off)(S, W, Held);
2. if all of:
   - [`type_asked`](#type_asked)(T);
   - [`sort_type`](#sort_type)(S, U);
   - T differs from U;
   - W is type(T);
   - Held is `yes`;
3. if [`type_asked`](#type_asked)(T), [`sort_type`](#sort_type)(S, T), W is type(T), and Held is `no`;
4. if all of:
   - [`same_test`](#same_test)(something, something, V, something);
   - S is `fn`;
   - W is is(V);
   - Held is `yes`;
5. if all of:
   - [`same_test`](#same_test)(something, something, V, something);
   - S is `obj`;
   - W is is(V);
   - Held is `yes`.

<a id="type_asked"></a>`type_asked`(T) if [`type_test`](#type_test)(something, something, T, something).

`plain_word` includes `null`, `true`, `false`, "", 0.

`sort_type` lists:

| arg 1 | arg 2 |
|---|---|
| `fn` | "function" |
| `obj` | "object" |
| `null` | "object" |
| `text` | "string" |
| "" | "string" |
| `number` | "number" |
| 0 | "number" |
| `undefined` | "undefined" |
| `true` | "boolean" |
| `false` | "boolean" |

`sort_off` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `no_fn` | type("function") | `yes` |
| `fn` | `true` | `no` |
| `obj` | `true` | `no` |
| `text` | `true` | `no` |
| `number` | `true` | `no` |
| `true` | `true` | `no` |
| `undefined` | `true` | `yes` |
| `null` | `true` | `yes` |
| `false` | `true` | `yes` |
| "" | `true` | `yes` |
| 0 | `true` | `yes` |

Declared as facts:

- <a id="plain_word"></a>`plain_word` — rows in this file
- <a id="sort_type"></a>`sort_type` — rows in this file
- <a id="sort_off"></a>`sort_off` — rows in this file

> `kind === 'x'`: only that word goes in, and past it no such word

<a id="named_at"></a>`named_at`(E, I) if [`said_at`](#said_at)(E, something, I, is(something), `yes`).

<a id="is_that"></a>`is_that`(E, I, V) if [`said_at`](#said_at)(E, something, I, is(V), `yes`).

`none_as` lists:

| arg 1 | arg 2 |
|---|---|
| `undefined` | `undefined` |
| `undefined` | `null` |
| `null` | `undefined` |

<a id="not_that"></a>`not_that`(E, I, V) if [`said_at`](#said_at)(E, something, I, is(V), `no`).

<a id="named_none"></a>`named_none`(E, I) if [`said_at`](#said_at)(E, something, I, is(V), `yes`), unless [`none_as`](#none_as)(`undefined`, V).

<a id="clash_n"></a>`clash_n`(E, N) if all of:
  - [`said_at`](#said_at)(E, something, `count`, n(Op, K), Held);
  - [`few`](#few)(N);
  - [`not_many`](#not_many)(N, Op, K, Held).

<a id="not_many"></a>`not_many`(N, Op, K, E) either:

1. if all of:
   - [`few_asked`](#few_asked)(Op, K);
   - [`few`](#few)(N);
   - [`many_so`](#many_so)(N, Op, K);
   - E is `no`;
2. if all of:
   - [`few_asked`](#few_asked)(Op, K);
   - [`few`](#few)(N);
   - E is `yes`;
   - unless [`many_so`](#many_so)(N, Op, K).

<a id="few_asked"></a>`few_asked`(Op, K) if [`test_of`](#test_of)(something, something, `count`, n(Op, K), something).

<a id="many_so"></a>`many_so`(N, Op, E) either:

1. if [`few_asked`](#few_asked)(Op, N), [`says_same`](js-text.rofl.md#says_same)(Op), and E is N;
2. if all of:
   - [`few_asked`](#few_asked)(Op, E);
   - [`few`](#few)(N);
   - [`says_other`](js-text.rofl.md#says_other)(Op);
   - N differs from E;
3. if [`few_asked`](#few_asked)("<", E), [`few`](#few)(N), N < E, and Op is "<";
4. if [`few_asked`](#few_asked)(">", E), [`few`](#few)(N), N > E, and Op is ">";
5. if [`few_asked`](#few_asked)("<=", E), [`few`](#few)(N), N <= E, and Op is "<=";
6. if [`few_asked`](#few_asked)(">=", E), [`few`](#few)(N), N >= E, and Op is ">=".

`few` includes 0, 1, 2, 3, 4, 5, 6, 7.

Declared as facts:

- <a id="none_as"></a>`none_as` — rows in this file
- <a id="few"></a>`few` — rows in this file

> THE CALL COMES TO E where nothing it hands goes against what is said there: one tested parameter after another

<a id="told_of"></a>`told_of`(E, I) if [`said_at`](#said_at)(E, something, I, something, something).

<a id="then_asked"></a>`then_asked`(E, I, J) if all of:
  - [`told_of`](#told_of)(E, I);
  - [`told_of`](#told_of)(E, J);
  - [`comes_before`](#comes_before)(I, J);
  - unless [`between`](#between)(E, I, J).

<a id="between"></a>`between`(E, I, J) if all of:
  - [`told_of`](#told_of)(E, I);
  - [`told_of`](#told_of)(E, M);
  - [`told_of`](#told_of)(E, J);
  - [`comes_before`](#comes_before)(I, M);
  - [`comes_before`](#comes_before)(M, J).

<a id="comes_before"></a>`comes_before`(I, J) either:

1. if all of:
   - [`place_asked`](#place_asked)(I);
   - [`place_asked`](#place_asked)(J);
   - `int` is type_of(I);
   - `int` is type_of(J);
   - I < J;
2. if [`place_asked`](#place_asked)(I), I differs from `count`, and J is `count`.

<a id="place_asked"></a>`place_asked`(I) if [`told_of`](#told_of)(something, I).

<a id="not_first"></a>`not_first`(E, J) if [`then_asked`](#then_asked)(E, something, J).

<a id="not_last"></a>`not_last`(E, I) if [`then_asked`](#then_asked)(E, I, something).

<a id="fits_at"></a>`fits_at`(C, E, I) if all of:
  - [`may_come`](#may_come)(C, E);
  - [`told_of`](#told_of)(E, I);
  - [`site_of`](#site_of)(C, X);
  - unless [`plain_site`](#plain_site)(X).

<a id="site_of"></a>`site_of`(C, C) if [`may_come`](#may_come)(C, something) and [`runs`](js-callgraph.rofl.md#runs)(C, something) in the walk.

`site_of`(on(X, C), R) if [`stem`](#stem)(on(X, C), R).

`fits_at`(C, E, I) either:

1. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`stands`](js-taint-checks.rofl.md#stands)(C, I, X) in the walk;
   - unless [`sorted_arg`](#sorted_arg)(X);
2. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`stands`](js-taint-checks.rofl.md#stands)(C, I, X) in the walk;
   - [`sort`](#sort)(X, S);
   - unless [`clash`](#clash)(E, I, S);
   - unless [`named_at`](#named_at)(E, I);
   - unless [`worded`](#worded)(X);
3. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`stands`](js-taint-checks.rofl.md#stands)(C, I, X) in the walk;
   - [`word`](#word)(X, V);
   - [`sort`](#sort)(X, S);
   - unless [`clash`](#clash)(E, I, S);
   - unless [`named_at`](#named_at)(E, I);
   - unless [`not_that`](#not_that)(E, I, V);
4. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`stands`](js-taint-checks.rofl.md#stands)(C, I, X) in the walk;
   - [`word`](#word)(X, V);
   - [`is_that`](#is_that)(E, I, V);
5. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`stands`](js-taint-checks.rofl.md#stands)(C, I, X) in the walk;
   - [`sort`](#sort)(X, S);
   - [`none_as`](#none_as)(S, V);
   - [`is_that`](#is_that)(E, I, V);
6. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`place_no`](js-named-calls.rofl.md#place_no)(I);
   - [`count_at`](#count_at)(C, N);
   - I >= N;
   - unless [`clash`](#clash)(E, I, `undefined`);
   - unless [`named_none`](#named_none)(E, I);
7. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, I);
   - [`place_no`](js-named-calls.rofl.md#place_no)(I);
   - [`count_at`](#count_at)(C, N);
   - I >= N;
   - [`armed`](#armed)(F, E, something);
   - [`filled_in_place`](#filled_in_place)(F, I);
8. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`shown`](#shown)(C);
   - [`told_of`](#told_of)(E, `count`);
   - [`count_at`](#count_at)(C, N);
   - I is `count`;
   - unless [`clash_n`](#clash_n)(E, N).

`may_come`(C, E) either:

1. if [`armed`](#armed)(F, E, something) and [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
2. if [`armed`](#armed)(F, E, something) and [`ran_on`](js-walk-objects.rofl.md#ran_on)(something, C, F);
3. if [`armed`](#armed)(F, E, something) and [`ran`](js-walk-objects.rofl.md#ran)(something, C, F).

<a id="filled_in_place"></a>`filled_in_place`(F, I) if [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value and [`has_default`](js-effect-under.rofl.md#has_default)(P) in the walk.

<a id="plain_site"></a>`plain_site`(C) if all of:
  - [`given_n`](#given_n)(C, something);
  - unless an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by some name;
  - unless [`spreads_in`](#spreads_in)(C).

<a id="spreads_in"></a>`spreads_in`(C) if [`spread_args`](#spread_args)(C, something, something).

<a id="given_n"></a>`given_n`(C, N) either:

1. if an invocation C [has the number of arguments](js-surface.rofl.md#arg_count) N and [`call`](#call)(C);
2. if an invocation C [has the number of arguments](js-surface.rofl.md#arg_count) N and [`construct`](#construct)(C).

<a id="come_to"></a>`come_to`(C, E, I) if [`fits_at`](#fits_at)(C, E, I), unless [`not_first`](#not_first)(E, I).

`come_to`(C, E, J) if all of:
  - [`come_to`](#come_to)(C, E, I);
  - [`then_asked`](#then_asked)(E, I, J);
  - [`fits_at`](#fits_at)(C, E, J).

<a id="takes_arm"></a>`takes_arm`(C, E) if [`come_to`](#come_to)(C, E, I), unless [`not_last`](#not_last)(E, I).

> so E is asked of those calls and of no others
> (nor does it come there when what is read at E is tested itself and A is not of that kind: `if (!isFunction(recipe)) { const base = recipe .. }`)

<a id="came"></a>`came`(C, E, I, X) if all of:
  - [`takes_arm`](#takes_arm)(C, E);
  - [`armed`](#armed)(something, E, I);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`strung`](#strung)(C).

> (what the wrapper hands of its own, and its parameters where nobody in sight calls it, come from the call inside)

`came`(C, E, I, X) if all of:
  - [`takes_arm`](#takes_arm)(C, E);
  - [`armed`](#armed)(something, E, I);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - [`own_to`](js-named-calls.rofl.md#own_to)(C, something, something, something);
  - [`strung`](#strung)(C);
  - unless [`by_calls`](#by_calls)(C, I).

<a id="by_calls"></a>`by_calls`(C, I) if all of:
  - [`own_to`](js-named-calls.rofl.md#own_to)(C, I, W, something);
  - [`wrapped_in`](#wrapped_in)(C, W);
  - [`called_in_sight`](#called_in_sight)(W).

<a id="called_in_sight"></a>`called_in_sight`(W) if some call [resolves to](js-callgraph.rofl.md#resolves) W.

`came`(on(X, C), E, I, Y) if all of:
  - [`takes_arm`](#takes_arm)(on(X, C), E);
  - [`armed`](#armed)(something, E, I);
  - [`laid`](#laid)(X, C, I, Y).

<a id="well"></a>`well`(C, E, I, X) either:

1. if [`came`](#came)(C, E, I, X), unless [`own_tested`](#own_tested)(E);
2. if all of:
   - [`came`](#came)(C, E, I, X);
   - [`own_tested`](#own_tested)(E);
   - unless [`kind_said`](#kind_said)(X);
3. if all of:
   - [`came`](#came)(C, E, I, X);
   - [`own_tested`](#own_tested)(E);
   - [`sort`](#sort)(X, S);
   - unless [`own_no`](#own_no)(E, S).

<a id="own_tested"></a>`own_tested`(E) if [`own_no`](#own_no)(E, something).

`kind_said` of A is read through its rules and never stored.

<a id="kind_said"></a>`kind_said`(X) if [`sort`](#sort)(X, something).

<a id="own_no"></a>`own_no`(E, S) either:

1. if all of:
   - [`arm_says`](#arm_says)(N, F, I, W, Held);
   - [`arm_param`](#arm_param)(E, F, I);
   - [`inside`](#inside)(N, E);
   - [`off_by`](#off_by)(S, W, Held);
2. if all of:
   - [`arm_says`](#arm_says)(E, F, I, W, Held);
   - [`arm_param`](#arm_param)(E, F, I);
   - [`off_by`](#off_by)(S, W, Held).

<a id="handed_by"></a>`handed_by`(F, N, X) either:

1. if all of:
   - [`well`](#well)(C, E, I, X);
   - [`armed`](#armed)(F, E, I);
   - N is ar(E);
   - unless [`framed_arg`](js-walk-closures.rofl.md#framed_arg)(C, I);
   - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I);
   - unless [`by_maker`](js-named-calls.rofl.md#by_maker)(C, I, F);
2. if all of:
   - [`armed`](#armed)(F, E, I);
   - [`handed_far`](js-named-calls.rofl.md#handed_far)(F, I, X);
   - N is ar(E).

> (where what a function is handed is found another way, by the object it runs on, its parameter is one)

<a id="socket"></a>F is asked of its argument at an index I a job J if all of:
  - [`armed`](#armed)(F, E, I);
  - F [is asked of its argument](#socket) at ar(E) J;
  - [`initialiser`](js-walk-made.rofl.md#initialiser)(something, F, something).

<a id="into"></a>`into`(O, F, I, T) if [`armed`](#armed)(F, E, I) and [`at_keeper`](js-walk.rofl.md#at_keeper)(F, ar(E), own(O, T)).

A node is asked a job J if [`passes`](js-fields.rofl.md#passes)(F, ar(E), J) in the walk and [`handed_by`](#handed_by)(F, ar(E), it).

<a id="enter"></a>`enter`(O, X, par(F, ar(E))) if all of:
  - [`well`](#well)(C, E, something, X);
  - [`armed`](#armed)(F, E, something);
  - F [is asked of its argument](#socket) at ar(E) some job;
  - [`ran_by`](#ran_by)(O, C, F).

<a id="ran_by"></a>`ran_by`(O, C, F) if [`armed`](#armed)(F, something, something) and [`ran_on`](js-walk-objects.rofl.md#ran_on)(O, C, F).

`ran_by`(O, on(X, C), F) if all of:
  - [`armed`](#armed)(F, something, something);
  - [`ran_on`](js-walk-objects.rofl.md#ran_on)(O, C, F);
  - [`by_wrapper`](#by_wrapper)(X, C, something).

A node is asked run_on(O, C) if all of:
  - [`armed`](#armed)(F, E, something);
  - F [is asked of its argument](#socket) at ar(E) run(C);
  - [`own_run_in`](js-walk-objects.rofl.md#own_run_in)(F, C, CD);
  - [`ran_at`](#ran_at)(O, X, F);
  - [`may_hold`](js-walk-objects.rofl.md#may_hold)(O, CD);
  - [`well`](#well)(X, E, something, it).

<a id="ran_at"></a>`ran_at`(O, X, F) if [`armed`](#armed)(F, something, something) and [`ran`](js-walk-objects.rofl.md#ran)(O, X, F).

`ran_at`(O, on(X, C), F) if all of:
  - [`armed`](#armed)(F, something, something);
  - [`ran`](js-walk-objects.rofl.md#ran)(O, C, F);
  - [`by_wrapper`](#by_wrapper)(X, C, something).

> A CALL BEHIND A WRAPPER. `immer.produce = (...args) => produce(...args, listener)`, `function check(base, fn) { produce(base, fn) }`: the call C
> inside is one and stands for every call X of the wrapper W, so what stands where is read of the two together, `on(X, C)`. Where X
> is itself in such a wrapper, of the call of that one too, `on(on(Y, X), C)`, and no further
>   strings[walk](C, D, W, P)   from its place D on C hands on all that W was handed from P on
>   own_to[walk](C, I, W, J)    at its place I C hands on the parameter J of W
>   laid[walk](X, C, I, A)      at the place I of C stands A, where X called the wrapper

<a id="strings"></a>`strings`(C, D, W, P) if all of:
  - [`hands_on`](js-guards.rofl.md#hands_on)(C, D, W, P) in the walk;
  - [`spread_args`](#spread_args)(C, D, something);
  - unless [`strewn_more`](#strewn_more)(C);
  - unless an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by some name.

<a id="strewn_more"></a>`strewn_more`(C) if all of:
  - [`spread_args`](#spread_args)(C, D, something);
  - [`spread_args`](#spread_args)(C, K, something);
  - D < K.

`own_to`(C, I, W, J) if all of:
  - [`plain_site`](#plain_site)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node P at an index I;
  - [`param`](js-named-calls.rofl.md#param)(P, W, J);
  - unless [`takes_more`](#takes_more)(P);
  - unless [`hands_on`](js-guards.rofl.md#hands_on)(C, something, something, something) in the walk.

<a id="wrapped_in"></a>`wrapped_in`(C, W) either:

1. if [`strings`](#strings)(C, something, W, something);
2. if all of:
   - [`own_to`](js-named-calls.rofl.md#own_to)(C, I, W, something);
   - [`own_to`](js-named-calls.rofl.md#own_to)(C, K, W, something);
   - I < K.

<a id="strung"></a>`strung`(C) if [`wrapped_in`](#wrapped_in)(C, something).

<a id="arm_site"></a>`arm_site`(C, W) if [`wrapped_in`](#wrapped_in)(C, W) and [`may_come`](#may_come)(C, something).

<a id="wrapper_met"></a>`wrapper_met`(W) either:

1. if [`arm_site`](#arm_site)(something, W);
2. if all of:
   - [`arm_site`](#arm_site)(something, V);
   - [`enters_w`](#enters_w)(X, V);
   - [`wrapped_in`](#wrapped_in)(X, W).

<a id="enters_w"></a>`enters_w`(X, W) either:

1. if [`wrapper_met`](#wrapper_met)(W) and [`runs_plain`](js-jsx.rofl.md#runs_plain)(X, W);
2. if [`wrapper_met`](#wrapper_met)(W) and [`ran_on`](js-walk-objects.rofl.md#ran_on)(something, X, W);
3. if [`wrapper_met`](#wrapper_met)(W) and [`ran`](js-walk-objects.rofl.md#ran)(something, X, W).

<a id="by_wrapper"></a>`by_wrapper`(X, C, W) if [`arm_site`](#arm_site)(C, W) and [`enters_w`](#enters_w)(X, W), unless [`strung`](#strung)(X).

`by_wrapper`(on(Y, X), C, W) if all of:
  - [`arm_site`](#arm_site)(C, W);
  - [`enters_w`](#enters_w)(X, W);
  - [`wrapped_in`](#wrapped_in)(X, V);
  - V differs from W;
  - [`enters_w`](#enters_w)(Y, V);
  - unless [`again_in`](#again_in)(Y, V).

> (a wrapper that calls itself with what it was handed in another order. `const { produce } = immer; immer.produce = (...args) => produce(...args)`,
> a call that may be of the wrapper itself, hands it nothing new)

`by_wrapper`(X, C, W) if all of:
  - [`arm_site`](#arm_site)(C, W);
  - [`enters_w`](#enters_w)(X, W);
  - [`again_in`](#again_in)(X, W);
  - [`own_to`](js-named-calls.rofl.md#own_to)(X, something, W, something).

<a id="again_in"></a>`again_in`(X, W) if [`wrapped_in`](#wrapped_in)(X, W).

<a id="two"></a>`two`(X, C, W) either:

1. if [`by_wrapper`](#by_wrapper)(X, C, W);
2. if all of:
   - [`by_wrapper`](#by_wrapper)(on(X, C), something, something);
   - [`wrapped_in`](#wrapped_in)(C, W);
   - [`enters_w`](#enters_w)(C, W).

`may_come`(on(X, C), E) if [`by_wrapper`](#by_wrapper)(X, C, something) and [`may_come`](#may_come)(C, E).

<a id="stem"></a>`stem`(X, X) if [`two`](#two)(X, something, something) and [`runs`](js-callgraph.rofl.md#runs)(X, something) in the walk.

`stem`(on(X, C), R) if [`two`](#two)(X, C, something) and [`stem`](#stem)(X, R).

<a id="shown"></a>`shown`(C) if [`plain_site`](#plain_site)(C).

`shown`(on(X, C)) if [`stem`](#stem)(on(X, C), R) and [`plain_site`](#plain_site)(R).

`stands`(C, I, Y), in the walk if [`plain_site`](#plain_site)(C) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I.

`stands`(on(X, C), I, Y), in the walk if [`laid`](#laid)(X, C, I, Y).

<a id="held_at"></a>`held_at`(X, J, Z) if [`two`](#two)(X, something, something) and an invocation X [gets](js-jsx.rofl.md#arg) at an index J a node Z.

`held_at`(on(Y, X), J, Z) if [`two`](#two)(on(Y, X), something, something) and [`laid`](#laid)(Y, X, J, Z).

<a id="laid"></a>`laid`(X, C, I, Y) either:

1. if all of:
   - [`two`](#two)(X, C, W);
   - [`strings`](#strings)(C, D, W, P);
   - [`held_at`](#held_at)(X, N, Y);
   - N >= P;
   - I is N - P + D;
2. if all of:
   - [`two`](#two)(X, C, W);
   - [`strings`](#strings)(C, D, W, something);
   - C [passes](js-dataflow.rofl.md#arg_at) Y at I;
   - I < D;
3. if all of:
   - [`strung_n`](#strung_n)(X, C, M);
   - [`strings`](#strings)(C, D, something, something);
   - C [is given](js-structure.rofl.md#argument_at) at an index J Y;
   - J > D;
   - I is J - 1 + M;
4. if all of:
   - [`two`](#two)(X, C, W);
   - [`own_to`](js-named-calls.rofl.md#own_to)(C, I, W, J);
   - [`held_at`](#held_at)(X, J, Y);
5. if all of:
   - [`two`](#two)(X, C, W);
   - [`own_to`](js-named-calls.rofl.md#own_to)(C, something, W, something);
   - C [passes](js-dataflow.rofl.md#arg_at) Y at I;
   - unless [`own_at`](#own_at)(C, I, W);
6. if all of:
   - [`unsaid_at`](#unsaid_at)(X, C, I, W, J);
   - [`param`](js-named-calls.rofl.md#param)(W, J, P) in the value;
   - [`assign`](#assign)(something, P, Y);
7. if all of:
   - [`unsaid_at`](#unsaid_at)(X, C, I, W, J);
   - Y is `nothing`;
   - unless [`filled_in_place`](#filled_in_place)(W, J).

> (of a call that itself hands on a list nothing is known by place: there the wrapper's own parameter stands for all of them)

`laid`(X, C, I, Y) if all of:
  - [`two`](#two)(X, C, something);
  - [`stem`](#stem)(X, R);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node Y;
  - unless [`plain_site`](#plain_site)(R).

<a id="unsaid_at"></a>`unsaid_at`(X, C, I, W, J) if all of:
  - [`two`](#two)(X, C, W);
  - [`own_to`](js-named-calls.rofl.md#own_to)(C, I, W, J);
  - [`shown`](#shown)(X);
  - [`count_at`](#count_at)(X, N);
  - J >= N.

`own_at` of A, B and C is read through its rules and never stored.

<a id="own_at"></a>`own_at`(C, I, W) if [`own_to`](js-named-calls.rofl.md#own_to)(C, I, W, something).

`sort` lists:

| arg 1 | arg 2 |
|---|---|
| `nothing` | `undefined` |

<a id="strung_n"></a>`strung_n`(X, C, M) either:

1. if all of:
   - [`two`](#two)(X, C, W);
   - [`strings`](#strings)(C, something, W, P);
   - [`count_at`](#count_at)(X, N);
   - N >= P;
   - M is N - P;
2. if all of:
   - [`two`](#two)(X, C, W);
   - [`strings`](#strings)(C, something, W, P);
   - [`count_at`](#count_at)(X, N);
   - N < P;
   - M is 0.

<a id="count_at"></a>`count_at`(C, N) if [`given_n`](#given_n)(C, N).

`count_at`(on(X, C), N) if all of:
  - [`strung_n`](#strung_n)(X, C, M);
  - an invocation C [has the number of arguments](js-surface.rofl.md#arg_count) K;
  - N is K - 1 + M.

`count_at`(on(X, C), N) if all of:
  - [`two`](#two)(X, C, W);
  - [`own_to`](js-named-calls.rofl.md#own_to)(C, something, W, something);
  - [`given_n`](#given_n)(C, N).

`handed_by`(F, X, Y) either:

1. if all of:
   - [`armed`](#armed)(F, E, I);
   - [`may_come`](#may_come)(C, E);
   - [`strings`](#strings)(C, D, W, P);
   - [`handed_far`](js-named-calls.rofl.md#handed_far)(W, N, Y);
   - I is N - P + D;
   - X is ar(E);
2. if all of:
   - [`armed`](#armed)(F, E, I);
   - [`may_come`](#may_come)(C, E);
   - [`own_to`](js-named-calls.rofl.md#own_to)(C, I, W, J);
   - [`handed_far`](js-named-calls.rofl.md#handed_far)(W, J, Y);
   - X is ar(E).

> WHAT IS GIVEN BACK IN AN ARM: `if (xs.length === 0) return () => 'none'`. It does not come back to a call that goes the other way

`said_at`(E, F, I, W, Held) either:

1. if all of:
   - [`arm_says`](#arm_says)(N, F, I, W, Held);
   - [`back_part`](#back_part)(F, E);
   - [`inside`](#inside)(N, E);
2. if [`arm_says`](#arm_says)(E, F, I, W, Held) and [`back_part`](#back_part)(F, E).

<a id="given_in_arm"></a>`given_in_arm`(F, E) if [`said_at`](#said_at)(E, F, something, something, something) and [`back_part`](#back_part)(F, E).

> (`return ys.length > 1 ? 'many' : 'one'`: each side is given back by itself)

<a id="back_part"></a>`back_part`(F, E) if F [gives back](js-text.rofl.md#ret) a node E.

`back_part`(F, X) if [`back_part`](#back_part)(F, E) and [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value.

<a id="seen_call"></a>`seen_call`(C, E) if all of:
  - [`given_in_arm`](#given_in_arm)(F, E);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`plain_site`](#plain_site)(C).

`other_way`(C, E) if [`off_at`](#off_at)(C, E, I, something), unless [`some_way`](#some_way)(C, E, I).

<a id="off_at"></a>`off_at`(C, E, I, X) if all of:
  - [`seen_call`](#seen_call)(C, E);
  - [`told_of`](#told_of)(E, I);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`sort`](#sort)(X, S);
  - [`clash`](#clash)(E, I, S).

> (what may be of two sorts is off only where both are)

<a id="some_way"></a>`some_way`(C, E, I) if [`off_at`](#off_at)(C, E, I, X) and [`sort`](#sort)(X, S), unless [`clash`](#clash)(E, I, S).

`other_way`(C, E) either:

1. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`not_that`](#not_that)(E, I, V);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`word`](#word)(X, V);
2. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`named_at`](#named_at)(E, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`word`](#word)(X, V);
   - unless [`is_that`](#is_that)(E, I, V);
3. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`off_unsaid`](#off_unsaid)(E, I);
   - [`place_no`](js-named-calls.rofl.md#place_no)(I);
   - [`given_n`](#given_n)(C, N);
   - I >= N;
   - [`given_in_arm`](#given_in_arm)(F, E);
   - unless [`filled_in_place`](#filled_in_place)(F, I);
4. if [`seen_call`](#seen_call)(C, E), [`given_n`](#given_n)(C, N), and [`clash_n`](#clash_n)(E, N).

<a id="off_unsaid"></a>`off_unsaid`(E, I) either:

1. if [`clash`](#clash)(E, I, `undefined`);
2. if [`named_none`](#named_none)(E, I).

<a id="by_call"></a>`by_call`(E) if [`other_way`](js-named-calls.rofl.md#other_way)(something, E).

> `const draw = node.tag[ON_PAGE] || node.tag`: a function that holds something under that key by itself, `Suspense[ON_PAGE] = other` beside
> where it is written, is never what the second arm gives.   else_itself(U, K): U is that arm, K the key

<a id="else_itself"></a>`else_itself`(U, K) if [`arm_key`](#arm_key)(U, K) and [`holds_it`](#holds_it)(something, K).

<a id="arm_key"></a>`arm_key`(U, K) if all of:
  - [`other_arm`](#other_arm)(X, U);
  - a node X [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`bare_from`](#bare_from)(X, O);
  - [`read_alike`](#read_alike)(O, U).

<a id="other_arm"></a>`other_arm`(X, U) if [`logical`](#logical)(E, "||" or "??", X, U) and a node X [reads the key](js-bundles.rofl.md#mem) of some node some key.

<a id="read_alike"></a>`read_alike`(O, U) either:

1. if all of:
   - [`other_arm`](#other_arm)(X, U);
   - [`bare_from`](#bare_from)(X, O);
   - [`reads_the`](#reads_the)(O, B);
   - [`reads_the`](#reads_the)(U, B);
2. if all of:
   - [`other_arm`](#other_arm)(X, U);
   - [`bare_from`](#bare_from)(X, O);
   - O [reads the key](js-bundles.rofl.md#mem) of a node P a key K;
   - U [reads the key](js-bundles.rofl.md#mem) of a node Q K;
   - [`reads_the`](#reads_the)(P, B);
   - [`reads_the`](#reads_the)(Q, B).

<a id="reads_the"></a>`reads_the`(P, B) either:

1. if [`arm_read`](#arm_read)(P) and a node P [sees](js-dataflow.rofl.md#sees_binder) B;
2. if [`arm_read`](#arm_read)(P), [`param`](js-named-calls.rofl.md#param)(P, F, I), and B is at(F, I).

<a id="arm_read"></a>`arm_read`(U) either:

1. if [`other_arm`](#other_arm)(something, U);
2. if [`bare_from`](#bare_from)(something, U).

<a id="bare_from"></a>`bare_from`(X, O) either:

1. if [`other_arm`](#other_arm)(X, something) and a node X [reads a key of](js-structure.rofl.md#object_of) a node O;
2. if [`bare_from`](#bare_from)(X, E) and [`passes`](js-fields.rofl.md#passes)(E, O) in the value.

`arm_read`(Q) either:

1. if [`other_arm`](#other_arm)(something, U) and a node U [reads the key](js-bundles.rofl.md#mem) of a node Q some key;
2. if [`bare_from`](#bare_from)(something, O) and a node O [reads the key](js-bundles.rofl.md#mem) of a node Q some key.

`guard`(U, `falsy`, holds(K)), in the walk if [`else_itself`](#else_itself)(U, K).

<a id="lets_fn"></a>`lets_fn`(F, U) if all of:
  - [`else_itself`](#else_itself)(U, K);
  - F [is a function](js-text.rofl.md#is_fn);
  - unless [`holds_it`](#holds_it)(F, K).

<a id="holds_it"></a>`holds_it`(F, K) either:

1. if all of:
   - [`key_laid`](#key_laid)(X, F, K);
   - G [is nearest to](#nearest_v) a node X;
   - G [is nearest to](#nearest_v) a node F;
   - unless [`maybe_laid`](#maybe_laid)(X);
2. if all of:
   - [`key_laid`](#key_laid)(X, F, K);
   - unless [`maybe_laid`](#maybe_laid)(X);
   - unless [`in_a_fn`](#in_a_fn)(X);
   - unless [`in_a_fn`](#in_a_fn)(F).

<a id="key_laid"></a>`key_laid`(X, F, K) if all of:
  - [`arm_key`](#arm_key)(something, K);
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, K, V);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function](js-text.rofl.md#is_fn);
  - unless [`literal`](#literal)(V, something).

<a id="in_a_fn"></a>`in_a_fn`(X) either:

1. if [`key_laid`](#key_laid)(X, something, something) and some function [is nearest to](#nearest_v) a node X;
2. if [`key_laid`](#key_laid)(something, X, something) and some function [is nearest to](#nearest_v) a node X.

<a id="maybe_laid"></a>`maybe_laid`(X) if all of:
  - [`key_laid`](#key_laid)(X, something, something);
  - [`inside`](#inside)(N, X);
  - [`executes_if`](#executes_if)(N, something, something).

