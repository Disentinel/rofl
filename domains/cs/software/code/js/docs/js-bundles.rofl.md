---
world: js-bundles
books: code, flow, value, walk
default: walk
---

# js-bundles

> js-bundles.rofl — MANY MODULES PACKED INTO ONE FILE (webpack, esbuild), read back as modules.
> 
> A packer turns each module into a function handed `module`, `exports` and the packer's own `require`, and one helper makes
> `{ exports: {} }` for whichever module is asked. As written that literal is one object, and every export of every module
> would lie in it: yarn packed into one file of 5 MB has 982 modules, and the walk did not end. Here each module has an
> object of its own, `unit(F)`, and `require(12)` names the module 12.
> 
>   packed(F, E, M)    F is a module's function: its parameter E is `exports`, M is `module`
>   asks_unit(C, F)    the call C gives what the module F exports

> WEBPACK: `(function (modules) { function R(id) { .. modules[id].call(m.exports, m, m.exports, R) .. } })([f0, f1])`; or the
> table in a variable beside R and `modules[id](m, m.exports, R)`.

Reads:

- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [resolves](js-callgraph.rofl.md#resolves)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [obj_method](js-dataflow.rofl.md#obj_method), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl)
- from js-dataflow, in the flow: [array_elem](js-dataflow.rofl.md#array_elem), [decl_value](js-dataflow.rofl.md#decl_value), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives)
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="literal"></a>`literal`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="mem"></a>Def(C) reads the key of a node X "default" if [`pack_default`](#pack_default)(C, X).

<a id="pack_run"></a>`pack_run`(C, R, X) if all of:
  - [`runs_module`](#runs_module)(C, X, N);
  - R [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
  - R [uses](js-dataflow.rofl.md#param_use) some name at a node N;
  - [`hands_itself`](#hands_itself)(C, R).

<a id="runs_module"></a>`runs_module`(C, X, N) either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, L) in the value;
   - a node L [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - L [reads a key of](js-structure.rofl.md#object_of) a node X;
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, Q) in the value;
   - a node Q [names the key](js-structure.rofl.md#prop_name) of a node L "call";
   - L [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - L [reads a key of](js-structure.rofl.md#object_of) a node X.

<a id="hands_itself"></a>`hands_itself`(C, R) if all of:
  - [`runs_module`](#runs_module)(C, something, something);
  - an invocation C [is given](js-structure.rofl.md#argument_at) at some index a node X;
  - X [sees the declaration](js-dataflow.rofl.md#sees_decl) R.

<a id="pack_table"></a>`pack_table`(R, T) either:

1. if all of:
   - [`pack_run`](#pack_run)(something, R, X);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node T;
2. if all of:
   - [`pack_run`](#pack_run)(something, R, X);
   - B [uses](js-dataflow.rofl.md#param_use) P at a node X;
   - B [takes](js-dataflow.rofl.md#param_of) P at an index I;
   - [`callee`](js-jsx.rofl.md#callee)(C, B) in the value;
   - an invocation C [is given](js-structure.rofl.md#argument_at) at I a node T.

<a id="pack_holds"></a>`pack_holds`(R, K, F) either:

1. if all of:
   - [`pack_table`](#pack_table)(R, T);
   - a node T [has the element](js-dataflow.rofl.md#array_elem) at an index K F;
   - F is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`pack_table`](#pack_table)(R, T);
   - [`has`](js-jsx.rofl.md#has)(T, K, F);
   - F is a [function](js-callgraph.rofl.md#fn_node).

<a id="packed"></a>`packed`(F, 1, 0) if [`pack_holds`](#pack_holds)(something, something, F).

> the packer's `require` by its own name, and by the third parameter of each module

<a id="pack_ask"></a>`pack_ask`(N, R) either:

1. if all of:
   - [`pack_holds`](#pack_holds)(R, something, F);
   - F [takes](js-dataflow.rofl.md#param_of) P at 2;
   - F [uses](js-dataflow.rofl.md#param_use) P at a node N;
2. if [`pack_run`](#pack_run)(something, R, something) and N [sees the declaration](js-dataflow.rofl.md#sees_decl) R.

<a id="asks_unit"></a>`asks_unit`(C, F) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`pack_ask`](#pack_ask)(N, R);
  - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 a node X;
  - [`pack_key`](#pack_key)(X, K);
  - [`pack_holds`](#pack_holds)(R, K, F).

<a id="pack_key"></a>`pack_key`(X, K) either:

1. if [`pack_asked`](#pack_asked)(X) and [`literal`](#literal)(X, K);
2. if all of:
   - [`pack_asked`](#pack_asked)(X);
   - [`assign`](#assign)(X, something, V);
   - [`literal`](#literal)(V, K).

<a id="pack_asked"></a>`pack_asked`(X) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`pack_ask`](#pack_ask)(N, something);
  - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 a node X.

> `R.d(exports, "a", function () { return x })`: the module exports x as `a`; `R.d(exports, { a: () => x })` says many at once

<a id="pack_word"></a>`pack_word`(C, W) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [names the key](js-structure.rofl.md#prop_name) of a node O a key W;
  - [`pack_ask`](#pack_ask)(O, something).

<a id="gives_name"></a>`gives_name`(U, K, X) either:

1. if all of:
   - [`pack_word`](#pack_word)(C, "d");
   - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 a node U;
   - C [is given](js-structure.rofl.md#argument_at) at 1 a node Y;
   - [`literal`](#literal)(Y, K);
   - C [is given](js-structure.rofl.md#argument_at) at 2 a node G;
   - G [returns](js-dataflow.rofl.md#returns) a node X;
2. if all of:
   - [`pack_word`](#pack_word)(C, "d");
   - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 a node U;
   - C [is given](js-structure.rofl.md#argument_at) at 1 a node L;
   - [`has`](js-jsx.rofl.md#has)(L, K, G);
   - G [returns](js-dataflow.rofl.md#returns) a node X.

<a id="puts"></a>`puts`(U, K, X) if [`gives_name`](#gives_name)(U, K, X).

> `R.n(m)` is a function that gives the default of m, or m itself where m says no default; `R.n(m).a` is the same

<a id="pack_default"></a>`pack_default`(C, X) if [`pack_word`](#pack_word)(C, "n") and an invocation C [is given](js-structure.rofl.md#argument_at) at 0 a node X.

<a id="defaults"></a>`defaults`(N, C) either:

1. if [`pack_default`](#pack_default)(C, something) and a node N [is the value of](#takes) a node C;
2. if [`pack_default`](#pack_default)(N, something) and C is N.

<a id="default_of"></a>`default_of`(U, C) either:

1. if [`defaults`](#defaults)(N, C) and a node U [names the key](js-structure.rofl.md#prop_name) of a node N "a";
2. if [`defaults`](#defaults)(N, C) and [`callee`](js-jsx.rofl.md#callee)(U, N) in the value.

<a id="takes"></a>A node U is the value of a node X either:

1. if [`default_of`](#default_of)(U, C) and [`pack_default`](#pack_default)(C, X);
2. if [`default_of`](#default_of)(U, C) and X is def(C).

> ESBUILD: `var W = (cb, mod) => () => { .. cb((mod = { exports: {} }).exports, mod) .. }`, `var ask = W((exports, module) => {..})`,
> `ask().open()`; before it is made small the module is a method, `W({ "src/a.js"(exports, module) {..} })`.

<a id="wraps_unit"></a>`wraps_unit`(W, I) if all of:
  - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 a node E;
  - E [names the key](js-structure.rofl.md#prop_name) of a node S "exports";
  - [`unit_made`](#unit_made)(S);
  - a node G [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
  - W [returns](js-dataflow.rofl.md#returns) G;
  - [`runs_param`](#runs_param)(C, W, I).

<a id="unit_made"></a>`unit_made`(S) if [`assign`](#assign)(S, something, L) and [`has`](js-jsx.rofl.md#has)(L, "exports", something).

<a id="runs_param"></a>`runs_param`(C, W, I) if all of:
  - [`ran_from`](#ran_from)(C, N);
  - W [uses](js-dataflow.rofl.md#param_use) P at a node N;
  - W [takes](js-dataflow.rofl.md#param_of) P at an index I.

<a id="ran_from"></a>`ran_from`(C, N) if all of:
  - [`unit_made`](#unit_made)(S);
  - a node E [names the key](js-structure.rofl.md#prop_name) of a node S "exports";
  - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 E;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

`ran_from`(C, X) if [`ran_from`](#ran_from)(C, N) and [`gives`](js-walk-effects.rofl.md#gives)(N, X) in the value.

`ran_from`(C, O) if all of:
  - [`ran_from`](#ran_from)(C, N);
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - N [reads a key of](js-structure.rofl.md#object_of) a node O.

<a id="wrapped_unit"></a>`wrapped_unit`(S, X) if all of:
  - [`wraps_unit`](#wraps_unit)(W, I);
  - a call S [resolves to](js-callgraph.rofl.md#resolves) W;
  - S [is given](js-structure.rofl.md#argument_at) at an index I a node X.

<a id="unit_of"></a>`unit_of`(S, a [function](js-callgraph.rofl.md#fn_node) X) if [`wrapped_unit`](#wrapped_unit)(S, X).

`unit_of`(S, M) if [`wrapped_unit`](#wrapped_unit)(S, X) and [`obj_method`](js-dataflow.rofl.md#obj_method)(X, M).

`packed`(F, 0, 1) if [`unit_of`](#unit_of)(something, F).

`asks_unit`(C, F) if all of:
  - [`unit_of`](#unit_of)(S, F);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node S;
  - a node N [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

> the object of a module: what `exports`, `module.exports` and each call that asks for it are

<a id="unit_seen"></a>`unit_seen`(U, F) either:

1. if [`packed`](#packed)(F, I, something) and [`param_at`](#param_at)(U, F, I);
2. if all of:
   - [`packed`](#packed)(F, something, I);
   - [`param_at`](#param_at)(M, F, I);
   - U [names the key](js-structure.rofl.md#prop_name) of a node M "exports";
3. if [`asks_unit`](#asks_unit)(U, F).

<a id="param_at"></a>`param_at`(U, F, I) if all of:
  - [`packed`](#packed)(F, something, something);
  - F [takes](js-dataflow.rofl.md#param_of) N at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) N at a node U.

<a id="literal_obj"></a>`literal_obj`(unit(F)) if [`packed`](#packed)(F, something, something).

A node U is the value of a node N either:

1. if [`unit_seen`](#unit_seen)(U, F) and N is unit(F);
2. if all of:
   - [`unit_seen`](#unit_seen)(U, F);
   - [`unit_seen`](#unit_seen)(L, F);
   - [`assign`](#assign)(X, L, N);
   - X [is plain](js-dataflow.rofl.md#plain_assign).

> (the packer's own functions are run as written, and each module by the helper)

A node

- <a id="does"></a>is asked run(C) if [`callee`](js-jsx.rofl.md#callee)(C, N) in the value and [`pack_ask`](#pack_ask)(N, it).
- is asked run(C) if all of:
  - [`pack_word`](#pack_word)(C, W);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`pack_ask`](#pack_ask)(O, R);
  - [`pack_fn`](#pack_fn)(R, W, it).
- is asked run(C) if [`unit_by`](#unit_by)(it, W) and [`runs_param`](#runs_param)(C, W, something).

<a id="unit_by"></a>`unit_by`(F, W) if [`unit_of`](#unit_of)(S, F) and a call S [resolves to](js-callgraph.rofl.md#resolves) W.

<a id="pack_fn"></a>`pack_fn`(R, W, a [function](js-callgraph.rofl.md#fn_node) G) if all of:
  - [`pack_run`](#pack_run)(something, R, something);
  - a node U [sees the declaration](js-dataflow.rofl.md#sees_decl) R;
  - a node L [names the key](js-structure.rofl.md#prop_name) of U a key W;
  - [`assign`](#assign)(something, L, G).

> so the helper hands the module nothing of its own, and gives nothing back

<a id="packs"></a>`packs`(C) either:

1. if [`pack_run`](#pack_run)(C, something, something);
2. if [`pack_word`](#pack_word)(C, "d" or "n");
3. if [`runs_param`](#runs_param)(C, W, something) and [`wraps_unit`](#wraps_unit)(W, something);
4. if [`asks_unit`](#asks_unit)(C, something).

