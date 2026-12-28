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

- from js-bundles: [literal_obj](js-bundles.rofl.md#literal_obj), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-dataflow, in the code: [free_global](js-dataflow.rofl.md#free_global), [rest_at](js-dataflow.rofl.md#rest_at), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [decl_value](js-dataflow.rofl.md#decl_value), [entry_misses](js-dataflow.rofl.md#entry_misses), [lit_of](js-dataflow.rofl.md#lit_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [runs_plain](js-jsx.rofl.md#runs_plain)
- from js-named-calls, in the main: [place_no](js-named-calls.rofl.md#place_no)
- from js-named-calls: [bound_so](js-named-calls.rofl.md#bound_so), [by_maker](js-named-calls.rofl.md#by_maker), [handed_far](js-named-calls.rofl.md#handed_far), [invokes](js-named-calls.rofl.md#invokes), [other_way](js-named-calls.rofl.md#other_way), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls)
- from js-structure, in the code: [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint-checks, in the taint: [if_test](js-taint-checks.rofl.md#if_test)
- from js-text, in the main: [says_other](js-text.rofl.md#says_other), [says_same](js-text.rofl.md#says_same)
- from js-text: [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret)
- from js-walk: [at_keeper](js-walk.rofl.md#at_keeper), [tested_at](js-walk.rofl.md#tested_at)
- from js-walk-closures: [framed_arg](js-walk-closures.rofl.md#framed_arg), [one_site](js-walk-closures.rofl.md#one_site)
- from js-walk-literals, in the main: [length_op](js-walk-literals.rofl.md#length_op)
- from js-walk-literals: [asked](js-walk-literals.rofl.md#asked), [has_default](js-walk-literals.rofl.md#has_default)
- from js-walk-made: [initialiser](js-walk-made.rofl.md#initialiser)
- from js-walk-objects: [may_hold](js-walk-objects.rofl.md#may_hold), [own_run_in](js-walk-objects.rofl.md#own_run_in), [ran](js-walk-objects.rofl.md#ran), [ran_on](js-walk-objects.rofl.md#ran_on)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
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

<a id="of_test"></a>`of_test`(S, F, G) if [`stands_in`](#stands_in)(F, something, S) and [`if_test`](js-taint-checks.rofl.md#if_test)(S, G) in the walk.

`of_test`(S, F, X) if [`of_test`](#of_test)(S, F, G) and [`parent`](#parent)(G, X).

`if_test`(S, G), in the walk if [`oxc_k`](#oxc_k)(S, `if_statement`) and [`oxc_c`](#oxc_c)(S, `test`, 0, G).

<a id="stands_in"></a>`stands_in`(F, K, S) if all of:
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
   - [`stands_in`](#stands_in)(F, K, S);
   - [`stands_in`](#stands_in)(F, J, T);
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
   - [`asked`](js-walk-literals.rofl.md#asked)(E, `each`, T);
   - [`list_in_arm`](#list_in_arm)(E);
   - [`rest`](js-text.rofl.md#rest)(E, something, P);
   - [`takes_arm`](#takes_arm)(C, E);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - I >= P;
2. if all of:
   - [`asked`](js-walk-literals.rofl.md#asked)(E, nth(K), T);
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

<a id="sort"></a>`sort`(X, N) either:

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
10. if X [refers to the free](js-dataflow.rofl.md#free_global) "undefined" in some file and N is `undefined`;
11. if [`const_read`](#const_read)(X, V) and [`sort`](#sort)(V, N).

> (an argument that is itself a parameter read in an arm: `if (isFunction(base)) return ..; this.produce(base, recipe)`)

`sort`(X, N) either:

1. if [`told`](#told)(X, type("function"), `yes`) and N is `fn`;
2. if [`told`](#told)(X, type("function"), `no`) and N is `no_fn`.

<a id="word"></a>`word`(Y, V) either:

1. if [`literal`](#literal)(Y, V);
2. if [`const_read`](#const_read)(Y, X) and [`literal`](#literal)(X, V).

<a id="worded"></a>`worded`(X) if [`word`](#word)(X, something).

<a id="const_read"></a>`const_read`(X, V) either:

1. if all of:
   - [`is_arg`](#is_arg)(X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`decl`](#decl)(D, `const`);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node V;
2. if all of:
   - [`is_arg`](#is_arg)(X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) V;
   - V [is a function value](js-surface.rofl.md#fn_value).

<a id="is_arg"></a>`is_arg`(X) if some invocation [passes](js-dataflow.rofl.md#arg_at) a node X at some index.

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

<a id="fits_at"></a>`fits_at`(C, E, I) either:

1. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`told_of`](#told_of)(E, I);
   - unless [`plain_site`](#plain_site)(C);
2. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at I;
   - unless [`sorted_arg`](#sorted_arg)(X);
3. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at I;
   - [`sort`](#sort)(X, S);
   - unless [`clash`](#clash)(E, I, S);
   - unless [`named_at`](#named_at)(E, I);
   - unless [`worded`](#worded)(X);
4. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at I;
   - [`word`](#word)(X, V);
   - [`sort`](#sort)(X, S);
   - unless [`clash`](#clash)(E, I, S);
   - unless [`named_at`](#named_at)(E, I);
   - unless [`not_that`](#not_that)(E, I, V);
5. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at I;
   - [`word`](#word)(X, V);
   - [`is_that`](#is_that)(E, I, V);
6. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at I;
   - [`sort`](#sort)(X, S);
   - [`none_as`](#none_as)(S, V);
   - [`is_that`](#is_that)(E, I, V);
7. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - [`place_no`](js-named-calls.rofl.md#place_no)(I);
   - [`given_n`](#given_n)(C, N);
   - I >= N;
   - unless [`clash`](#clash)(E, I, `undefined`);
   - unless [`named_none`](#named_none)(E, I);
8. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, I);
   - [`place_no`](js-named-calls.rofl.md#place_no)(I);
   - [`given_n`](#given_n)(C, N);
   - I >= N;
   - [`armed`](#armed)(F, E, something);
   - [`filled_in_place`](#filled_in_place)(F, I);
9. if all of:
   - [`may_come`](#may_come)(C, E);
   - [`plain_site`](#plain_site)(C);
   - [`told_of`](#told_of)(E, `count`);
   - [`given_n`](#given_n)(C, N);
   - I is `count`;
   - unless [`clash_n`](#clash_n)(E, N).

`may_come`(C, E) either:

1. if [`armed`](#armed)(F, E, something) and [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
2. if [`armed`](#armed)(F, E, something) and [`ran_on`](js-walk-objects.rofl.md#ran_on)(something, C, F);
3. if [`armed`](#armed)(F, E, something) and [`ran`](js-walk-objects.rofl.md#ran)(something, C, F).

<a id="filled_in_place"></a>`filled_in_place`(F, I) if [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value and [`has_default`](js-walk-literals.rofl.md#has_default)(P).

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

<a id="handed_by"></a>`handed_by`(F, N, X) either:

1. if all of:
   - [`takes_arm`](#takes_arm)(C, E);
   - [`armed`](#armed)(F, E, I);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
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
  - [`armed`](#armed)(F, E, I);
  - F [is asked of its argument](#socket) at ar(E) some job;
  - [`ran_on`](js-walk-objects.rofl.md#ran_on)(O, C, F);
  - [`takes_arm`](#takes_arm)(C, E);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

A node is asked run_on(O, C) if all of:
  - [`armed`](#armed)(F, E, I);
  - F [is asked of its argument](#socket) at ar(E) run(C);
  - [`own_run_in`](js-walk-objects.rofl.md#own_run_in)(F, C, CD);
  - [`ran`](js-walk-objects.rofl.md#ran)(O, X, F);
  - [`may_hold`](js-walk-objects.rofl.md#may_hold)(O, CD);
  - [`takes_arm`](#takes_arm)(X, E);
  - an invocation X [gets](js-jsx.rofl.md#arg) at an index I it.

> WHAT IS GIVEN BACK IN AN ARM: `if (xs.length === 0) return () => 'none'`. It does not come back to a call that goes the other way

`said_at`(E, F, I, W, Held) if all of:
  - [`arm_says`](#arm_says)(N, F, I, W, Held);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`inside`](#inside)(N, E).

<a id="given_in_arm"></a>`given_in_arm`(F, E) if [`said_at`](#said_at)(E, F, something, something, something) and F [gives back](js-text.rofl.md#ret) a node E.

<a id="seen_call"></a>`seen_call`(C, E) if all of:
  - [`given_in_arm`](#given_in_arm)(F, E);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`plain_site`](#plain_site)(C).

`other_way`(C, E) either:

1. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`told_of`](#told_of)(E, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`sort`](#sort)(X, S);
   - [`clash`](#clash)(E, I, S);
2. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`not_that`](#not_that)(E, I, V);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`word`](#word)(X, V);
3. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`named_at`](#named_at)(E, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`word`](#word)(X, V);
   - unless [`is_that`](#is_that)(E, I, V);
4. if all of:
   - [`seen_call`](#seen_call)(C, E);
   - [`off_unsaid`](#off_unsaid)(E, I);
   - [`place_no`](js-named-calls.rofl.md#place_no)(I);
   - [`given_n`](#given_n)(C, N);
   - I >= N;
   - [`given_in_arm`](#given_in_arm)(F, E);
   - unless [`filled_in_place`](#filled_in_place)(F, I);
5. if [`seen_call`](#seen_call)(C, E), [`given_n`](#given_n)(C, N), and [`clash_n`](#clash_n)(E, N).

<a id="off_unsaid"></a>`off_unsaid`(E, I) either:

1. if [`clash`](#clash)(E, I, `undefined`);
2. if [`named_none`](#named_none)(E, I).

<a id="by_call"></a>`by_call`(E) if [`other_way`](js-named-calls.rofl.md#other_way)(something, E).

