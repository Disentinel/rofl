---
world: js-walk-derived
books: code, flow, value, walk
default: walk
---

# js-walk-derived

> js-walk-derived.rofl — A CLASS MADE BY COPYING THE PROTOTYPE OF AN OBJECT, for the walk of values (js-walk.rofl):
>   type(from, options) { const proto = clone(Object.getPrototypeOf(from)); const made = from._assign(Object.create(proto));
>     for (const name of Object.keys(options.rules)) proto[name] = options.rules[name].method;  return made }
>   const num = any.extend({ type: 'number', rules: { min: { method(n) { .. } } } })
> One function makes all the classes of the program; what tells them apart is what each call hands it. So the class is the call,
> as in js-walk-made.rofl, and what the call gives back is an object of it: `any.extend(..)` is a class and its first object.
>   class_maker[walk](F, I, P)   F copies the prototype of its parameter I at P and gives back an object that stands on the copy
>   class_call[walk](E, X, M, L) the call E of M makes a class: X the object it goes from, L what its members are taken from

> the function that copies a prototype, stands an object on the copy and gives the object back

Reads:

- from js-bundles: [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [new_of](js-callgraph.rofl.md#new_of), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [hands_over](js-concurrency.rofl.md#hands_over)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [lit_of](js-dataflow.rofl.md#lit_of), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [returns](js-dataflow.rofl.md#returns)
- from js-declared-host, in the main: [hands_out](js-declared-host.rofl.md#hands_out)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [result](js-jsx.rofl.md#result)
- from js-named-calls: [got_proto](js-named-calls.rofl.md#got_proto), [name_of](js-named-calls.rofl.md#name_of), [part_at](js-named-calls.rofl.md#part_at), [row_at](js-named-calls.rofl.md#row_at), [under_name](js-named-calls.rofl.md#under_name)
- from js-prototypes: [copy_made](js-prototypes.rofl.md#copy_made), [name_kept](js-prototypes.rofl.md#name_kept), [names_kept](js-prototypes.rofl.md#names_kept)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [imp](js-text.rofl.md#imp), [loop_decl](js-text.rofl.md#loop_decl), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of)

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A class stands as a class if [`class_by_call`](#class_by_call)(it).

<a id="proto_copy"></a>`proto_copy`(P, F, I) either:

1. if all of:
   - [`copy_made`](js-prototypes.rofl.md#copy_made)(P, X);
   - [`got_proto`](js-named-calls.rofl.md#got_proto)(X, T);
   - F [uses](js-dataflow.rofl.md#param_use) N at a node T;
   - F [takes](js-dataflow.rofl.md#param_of) N at an index I;
2. if all of:
   - P [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`got_proto`](js-named-calls.rofl.md#got_proto)(X, T);
   - F [uses](js-dataflow.rofl.md#param_use) N at a node T;
   - F [takes](js-dataflow.rofl.md#param_of) N at an index I.

<a id="the_copy"></a>`the_copy`(P, N) either:

1. if [`proto_copy`](#proto_copy)(P, something, something) and N is P;
2. if P [is the value of](js-bundles.rofl.md#takes) a node Y and [`the_copy`](#the_copy)(Y, N).

<a id="on_copy"></a>`on_copy`(O, P) either:

1. if all of:
   - a call O [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - O [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`the_copy`](#the_copy)(X, P);
2. if a node O [is the value of](js-bundles.rofl.md#takes) a node Y and [`on_copy`](#on_copy)(Y, P).

> (`from._assign(Object.create(proto))`: a method that gives back what it was handed)

`on_copy`(C, P) if all of:
  - [`on_copy`](#on_copy)(O, P);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at an index I;
  - C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
  - [`gives_arg`](#gives_arg)(K, I).

<a id="gives_arg"></a>`gives_arg`(K, I) if all of:
  - some class [has the open method](js-dataflow.rofl.md#class_method) M;
  - M [spells](js-structure.rofl.md#key_name) K;
  - M [returns](js-dataflow.rofl.md#returns) a node U;
  - M [uses](js-dataflow.rofl.md#param_use) N at U;
  - M [takes](js-dataflow.rofl.md#param_of) N at an index I.

<a id="class_maker"></a>`class_maker`(F, I, P) if all of:
  - [`proto_copy`](#proto_copy)(P, F, I);
  - [`on_copy`](#on_copy)(O, P);
  - F [gives back](js-text.rofl.md#ret) a node O.

> WHAT IT LAYS ON THE COPY, by the place in its parameter J: `none` the parameter itself (or a copy of it), K what it holds under K

<a id="handed_whole"></a>`handed_whole`(X, F, J) if all of:
  - [`class_maker`](#class_maker)(F, I, something);
  - F [takes](js-dataflow.rofl.md#param_of) N at an index J;
  - I differs from J;
  - F [uses](js-dataflow.rofl.md#param_use) N at a node X.

`handed_whole`(X, F, J) if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`handed_whole`](#handed_whole)(Y, F, J).

`handed_whole`(C, F, J) if [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(X, C) and [`handed_whole`](#handed_whole)(X, F, J).

<a id="handed_part"></a>`handed_part`(X, F, J, N) either:

1. if [`handed_whole`](#handed_whole)(X, F, J) and N is `none`;
2. if X [reads the key](js-bundles.rofl.md#mem) of a node Y N and [`handed_whole`](#handed_whole)(Y, F, J);
3. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`handed_part`](#handed_part)(Y, F, J, N).

> `Object.assign(proto, options.overrides)`

<a id="lays_all"></a>`lays_all`(F, J, K) if all of:
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, C);
  - [`the_copy`](#the_copy)(T, P);
  - [`class_maker`](#class_maker)(F, something, P);
  - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C);
  - [`handed_part`](#handed_part)(S, F, J, K).

> `proto._definition = options`

<a id="lays_it"></a>`lays_it`(F, J, K, N) if all of:
  - [`the_copy`](#the_copy)(T, P);
  - [`class_maker`](#class_maker)(F, something, P);
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(T, N, V);
  - [`handed_part`](#handed_part)(V, F, J, K).

> `for (const name of Object.keys(options.rules)) { let m = options.rules[name].method; if (!m) m = function () { .. name .. }; proto[name] = m }`

<a id="row_put"></a>`row_put`(X, F, J, K) if all of:
  - [`under_name`](js-named-calls.rofl.md#under_name)(X, T, B);
  - [`the_copy`](#the_copy)(T, P);
  - [`class_maker`](#class_maker)(F, something, P);
  - [`turns_over`](#turns_over)(B, S);
  - [`handed_part`](#handed_part)(S, F, J, K).

<a id="turns_over"></a>`turns_over`(B, S) if all of:
  - [`under_name`](js-named-calls.rofl.md#under_name)(something, something, B);
  - [`loop_decl`](js-text.rofl.md#loop_decl)(B, X);
  - [`names_all`](#names_all)(X, S).

<a id="names_all"></a>`names_all`(C, S) if a call C [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node S at 0.

<a id="lays_rows"></a>`lays_rows`(F, J, K, M) if all of:
  - [`row_put`](#row_put)(X, F, J, K);
  - [`part_at`](js-named-calls.rofl.md#part_at)(X, M, R);
  - [`row_of_part`](#row_of_part)(R, F, J, K).

<a id="lays_own"></a>`lays_own`(F, J, K, G) if all of:
  - [`row_put`](#row_put)(X, F, J, K);
  - [`row_at`](js-named-calls.rofl.md#row_at)(X, V);
  - a node V [is a function value](js-surface.rofl.md#fn_value);
  - V [holds the node](js-dataflow.rofl.md#node_of) G.

<a id="row_of_part"></a>`row_of_part`(R, F, J, K) if all of:
  - a node R [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - R [reads a key of](js-structure.rofl.md#object_of) a node S;
  - [`handed_part`](#handed_part)(S, F, J, K).

> `for (const other of [].concat(rule.alias)) proto[other] = rule.method`

<a id="lays_other"></a>`lays_other`(F, J, K, M, N) if all of:
  - [`under_name`](js-named-calls.rofl.md#under_name)(Y, T, B);
  - [`the_copy`](#the_copy)(T, P);
  - [`class_maker`](#class_maker)(F, something, P);
  - [`part_at`](js-named-calls.rofl.md#part_at)(Y, M, R);
  - [`row_of_part`](#row_of_part)(R, F, J, K);
  - [`loop_decl`](js-text.rofl.md#loop_decl)(B, X);
  - [`listed_in`](#listed_in)(X, Q);
  - a node Q [reads the key](js-bundles.rofl.md#mem) of a node R2 a key N;
  - [`row_name`](#row_name)(R2, R).

<a id="listed_in"></a>`listed_in`(X, N) either:

1. if all of:
   - [`under_name`](js-named-calls.rofl.md#under_name)(something, something, B);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(B, X);
   - N is X;
2. if [`listed_in`](#listed_in)(X, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) N;
3. if all of:
   - [`listed_in`](#listed_in)(X, C);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "concat";
   - C [passes](js-dataflow.rofl.md#arg_at) N at some index.

<a id="row_name"></a>`row_name`(X, R) if a node X [is the value of](js-bundles.rofl.md#takes) a node R and R [has the computed key](js-dataflow.rofl.md#computed_key) some node.

> WHO MAKES ONE: a call of it, or of a function that hands its own on, `extend(options) { return Extend.type(this, options) }`.
> The argument I of a call of M is the object it goes from, its argument J what F has as J2

<a id="derives"></a>`derives`(F, I, N, J, E) either:

1. if all of:
   - [`class_maker`](#class_maker)(F, I, something);
   - [`handed_whole`](#handed_whole)(something, F, J);
   - N is F;
   - E is J;
2. if all of:
   - [`hands_over`](js-concurrency.rofl.md#hands_over)(C, F, G) in the walk;
   - [`derives`](#derives)(G, Z, N, B, E);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index Z;
   - [`own_one`](#own_one)(X, F, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index B;
   - [`own_one`](#own_one)(Y, F, J).

`hands_over`(C, M, G), in the walk if all of:
  - [`derives`](#derives)(G, something, something, something, something);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
  - M [returns](js-dataflow.rofl.md#returns) C.

<a id="own_one"></a>`own_one`(X, M, I) either:

1. if all of:
   - [`hands_over`](js-concurrency.rofl.md#hands_over)(something, M, something) in the walk;
   - M [takes](js-dataflow.rofl.md#param_of) N at an index I;
   - M [uses](js-dataflow.rofl.md#param_use) N at a node X;
2. if all of:
   - [`hands_over`](js-concurrency.rofl.md#hands_over)(something, M, something) in the walk;
   - a node X [is the this of](js-text.rofl.md#this_of) M;
   - I is -1.

> `any.extend({ .. })`: a method is told by its name and by the class of what it is called on, as the names lead there

<a id="may_derive"></a>`may_derive`(E, X, M, J) if all of:
  - [`derives`](#derives)(M, -1, something, J, something);
  - a node M [spells](js-structure.rofl.md#key_name) W;
  - an invocation E [calls a member](js-callgraph.rofl.md#member_call) of a node X W.

<a id="class_call"></a>`class_call`(E, X, M, L) either:

1. if all of:
   - [`may_derive`](#may_derive)(E, X, M, J);
   - [`sprung_of`](#sprung_of)(X, CD);
   - [`method_there`](#method_there)(CD, M);
   - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node L at an index J;
2. if all of:
   - [`derives`](#derives)(M, I, something, J, something);
   - an index I >= 0;
   - a call E [resolves to](js-callgraph.rofl.md#resolves) M;
   - E [passes](js-dataflow.rofl.md#arg_at) X at I;
   - E [passes](js-dataflow.rofl.md#arg_at) a node L at an index J;
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at L.

<a id="leads_to_it"></a>`leads_to_it`(X, N) either:

1. if [`may_derive`](#may_derive)(something, X, something, something) and N is X;
2. if all of:
   - [`derives`](#derives)(M, I, something, something, something);
   - a call E [resolves to](js-callgraph.rofl.md#resolves) M;
   - E [passes](js-dataflow.rofl.md#arg_at) X at an index I;
   - N is X;
3. if [`leads_to_it`](#leads_to_it)(X, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) N;
4. if [`leads_to_it`](#leads_to_it)(X, Y) and [`imp`](js-text.rofl.md#imp)(Y, N).

<a id="sprung_of"></a>`sprung_of`(X, CD) either:

1. if [`leads_to_it`](#leads_to_it)(X, N) and [`new_of`](js-callgraph.rofl.md#new_of)(N, CD) in the flow;
2. if [`leads_to_it`](#leads_to_it)(X, CD) and [`class_by_call`](#class_by_call)(CD).

<a id="method_there"></a>`method_there`(CD, M) if all of:
  - [`may_derive`](#may_derive)(something, something, M, something);
  - a class X [has the open method](js-dataflow.rofl.md#class_method) M;
  - a class CD [is said to stand on](#above_said) X.

<a id="class_by_call"></a>`class_by_call`(E) if [`class_call`](#class_call)(E, something, something, something).

<a id="from_what"></a>`from_what`(E, CD) if [`class_call`](#class_call)(E, X, something, something) and [`sprung_of`](#sprung_of)(X, CD).

> THE CLASS E, and the object the call E gives back

`stands_on`(E, CD) if [`from_what`](#from_what)(E, CD).

<a id="above_said"></a>A class is said to stand on a class X if [`from_what`](#from_what)(it, CD) and a class CD [is said to stand on](#above_said) X.

`new_at`(E) if [`class_by_call`](#class_by_call)(E).

`new_seen`(E, E) if [`class_by_call`](#class_by_call)(E).

> ITS MEMBERS

<a id="members_of"></a>`members_of`(E, F, J, L) if [`class_call`](#class_call)(E, something, M, L) and [`derives`](#derives)(M, something, F, something, J).

<a id="part_of_it"></a>`part_of_it`(E, F, J, X, N) either:

1. if all of:
   - [`members_of`](#members_of)(E, F, J, L);
   - a node L [holds the node](js-dataflow.rofl.md#node_of) N;
   - X is `none`;
2. if all of:
   - [`members_of`](#members_of)(E, F, J, L);
   - a node L [holds the node](js-dataflow.rofl.md#node_of) O;
   - [`some_part`](#some_part)(F, J, X);
   - [`has`](js-jsx.rofl.md#has)(O, X, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) N.

<a id="some_part"></a>`some_part`(F, J, K) if [`handed_part`](#handed_part)(something, F, J, K).

<a id="row_of_it"></a>`row_of_it`(E, F, J, K, W, R) if all of:
  - [`part_of_it`](#part_of_it)(E, F, J, K, N);
  - [`row_put`](#row_put)(something, F, J, K);
  - [`has`](js-jsx.rofl.md#has)(N, W, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) R.

<a id="laid_so"></a>`laid_so`(E, W, V) either:

1. if all of:
   - [`lays_all`](#lays_all)(F, J, K);
   - [`part_of_it`](#part_of_it)(E, F, J, K, N);
   - [`has`](js-jsx.rofl.md#has)(N, W, V);
2. if all of:
   - [`lays_rows`](#lays_rows)(F, J, K, M);
   - [`row_of_it`](#row_of_it)(E, F, J, K, W, R);
   - [`has`](js-jsx.rofl.md#has)(R, M, V);
3. if all of:
   - [`lays_other`](#lays_other)(F, J, K, M, Also);
   - [`row_of_it`](#row_of_it)(E, F, J, K, something, R);
   - [`has`](js-jsx.rofl.md#has)(R, M, V);
   - [`has`](js-jsx.rofl.md#has)(R, Also, X);
   - [`names_said`](#names_said)(X, W);
4. if [`lays_it`](#lays_it)(F, J, K, W) and [`part_of_it`](#part_of_it)(E, F, J, K, V).

<a id="names_said"></a>`names_said`(X, W) if all of:
  - [`lays_other`](#lays_other)(something, something, something, something, Also);
  - [`has`](js-jsx.rofl.md#has)(something, Also, X);
  - a node X [holds the literal](js-dataflow.rofl.md#lit_of) W.

A class E holds for its objects W and G either:

1. if [`laid_so`](#laid_so)(E, W, V) and a node V [holds the node](js-dataflow.rofl.md#node_of) G;
2. if all of:
   - [`lays_own`](#lays_own)(F, J, K, G);
   - [`row_of_it`](#row_of_it)(E, F, J, K, W, something);
   - unless [`laid_by`](#laid_by)(E, W).

<a id="laid_by"></a>`laid_by`(E, W) if [`laid_so`](#laid_so)(E, W, something).

A node G is a member of a class either:

1. if all of:
   - [`laid_so`](#laid_so)(something, something, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a function value](js-surface.rofl.md#fn_value);
2. if [`lays_own`](#lays_own)(something, something, something, G).

> A FUNCTION MADE FOR EACH NAME, `for (const type of names) root[type] = function (...args) { return generate(this, types[type], args) }`:
> all the calls `root.string()`, `root.number()` run one function, and each gives back what the table holds under its own name

<a id="picks_named"></a>`picks_named`(F, S) if all of:
  - [`under_name`](js-named-calls.rofl.md#under_name)(X, something, B);
  - [`row_at`](js-named-calls.rofl.md#row_at)(X, V);
  - a node V [is a function value](js-surface.rofl.md#fn_value);
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`hands_out`](js-declared-host.rofl.md#hands_out)(F, Y) in the walk;
  - a node Y [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`name_of`](js-named-calls.rofl.md#name_of)(N, B);
  - Y [reads a key of](js-structure.rofl.md#object_of) a node S.

`hands_out`(F, Y), in the walk either:

1. if [`makes_named`](#makes_named)(F) and F [returns](js-dataflow.rofl.md#returns) a node Y;
2. if all of:
   - [`makes_named`](#makes_named)(F);
   - F [returns](js-dataflow.rofl.md#returns) a node C;
   - C [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`back_as`](#back_as)(G, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
   - unless [`back_else`](#back_else)(G, I).

<a id="makes_named"></a>`makes_named`(F) if all of:
  - [`under_name`](js-named-calls.rofl.md#under_name)(X, something, something);
  - [`row_at`](js-named-calls.rofl.md#row_at)(X, V);
  - a node V [is a function value](js-surface.rofl.md#fn_value);
  - V [holds the node](js-dataflow.rofl.md#node_of) F.

> G gives back its parameter I and nothing besides, or what a call handed that parameter makes of it, `schema._definition.args(schema, ...args)`

<a id="back_as"></a>`back_as`(G, I) if all of:
  - G [returns](js-dataflow.rofl.md#returns) a node U;
  - G [uses](js-dataflow.rofl.md#param_use) N at U;
  - G [takes](js-dataflow.rofl.md#param_of) N at an index I.

<a id="back_else"></a>`back_else`(G, I) if all of:
  - [`back_as`](#back_as)(G, I);
  - G [returns](js-dataflow.rofl.md#returns) a node U;
  - unless [`back_so`](#back_so)(G, I, U).

<a id="back_so"></a>`back_so`(G, I, U) if all of:
  - G [returns](js-dataflow.rofl.md#returns) a node U;
  - G [uses](js-dataflow.rofl.md#param_use) N at U;
  - G [takes](js-dataflow.rofl.md#param_of) N at an index I.

`back_so`(G, I, C) if all of:
  - G [returns](js-dataflow.rofl.md#returns) a node C;
  - C [passes](js-dataflow.rofl.md#arg_at) a node U at some index;
  - G [uses](js-dataflow.rofl.md#param_use) N at U;
  - G [takes](js-dataflow.rofl.md#param_of) N at an index I.

> the names the table holds, and those said for one of them: `for (const alias of Object.keys(aliases)) root[alias] = root[aliases[alias]]`

<a id="holds_name"></a>`holds_name`(F, K, N) either:

1. if all of:
   - [`picks_named`](#picks_named)(F, S);
   - [`names_laid`](#names_laid)(S, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, something);
   - N is K;
2. if [`also_named`](#also_named)(K, N) and [`holds_name`](#holds_name)(F, N, N).

<a id="names_laid"></a>`names_laid`(S, O) either:

1. if [`picks_named`](#picks_named)(something, S) and a node S [holds the node](js-dataflow.rofl.md#node_of) O;
2. if all of:
   - [`picks_named`](#picks_named)(something, S);
   - a node S [reads the key](js-bundles.rofl.md#mem) of a node X a key P;
   - X [holds the node](js-dataflow.rofl.md#node_of) L;
   - [`has`](js-jsx.rofl.md#has)(L, P, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) O.

<a id="also_named"></a>`also_named`(K, K2) if all of:
  - [`under_name`](js-named-calls.rofl.md#under_name)(X, something, B);
  - [`row_at`](js-named-calls.rofl.md#row_at)(X, V);
  - a node V [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`name_kept`](js-prototypes.rofl.md#name_kept)(N, Y);
  - a node Y [has the computed key](js-dataflow.rofl.md#computed_key) N3;
  - [`name_of`](js-named-calls.rofl.md#name_of)(N3, B);
  - [`names_kept`](js-prototypes.rofl.md#names_kept)(Y, O);
  - [`has`](js-jsx.rofl.md#has)(O, K, T);
  - a node T [holds the literal](js-dataflow.rofl.md#lit_of) K2.

> the call by such a name

<a id="named_call"></a>`named_call`(C, F, K2) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K and [`holds_name`](#holds_name)(F, K, K2).

A node is asked at(K, rs(an invocation C)) if all of:
  - [`named_call`](#named_call)(C, F, K);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`picks_named`](#picks_named)(F, it);
  - C [is asked of its result](js-jsx.rofl.md#result) some job.

Rs(an invocation C) hands on a job J if all of:
  - [`named_call`](#named_call)(C, F, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - C [is asked of its result](js-jsx.rofl.md#result) J.

> WHAT IS LAID THERE IS HANDED THE OBJECT IT WAS TAKEN FROM, `const def = schema._definition; def.manifest.build(schema, terms)`: the parameter
> of `build` written for a string is a string, and not whatever `schema` may be there

<a id="of_laid"></a>`of_laid`(X, P, E) either:

1. if all of:
   - [`lays_it`](#lays_it)(something, something, something, N);
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node P a key N;
   - E is `none`;
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`of_laid`](#of_laid)(Y, P, E);
3. if a node X [reads the key](js-bundles.rofl.md#mem) of a node Y E and [`of_laid`](#of_laid)(Y, P, `none`);
4. if all of:
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node Y a key K2;
   - [`of_laid`](#of_laid)(Y, P, K);
   - `string` is type_of(K);
   - K differs from `none`;
   - E is way(K, K2).

<a id="hands_owner"></a>`hands_owner`(C, I, W) if all of:
  - [`of_laid`](#of_laid)(N, P, W);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node P [sees](js-dataflow.rofl.md#sees_binder) B;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - X [sees](js-dataflow.rofl.md#sees_binder) B.

<a id="laid_way"></a>`laid_way`(E, N, O) either:

1. if all of:
   - [`lays_it`](#lays_it)(F, J, K, something);
   - [`part_of_it`](#part_of_it)(E, F, J, K, O);
   - N is `none`;
2. if all of:
   - [`laid_way`](#laid_way)(E, `none`, L);
   - [`has`](js-jsx.rofl.md#has)(L, N, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) O;
3. if all of:
   - [`laid_way`](#laid_way)(E, K, L);
   - `string` is type_of(K);
   - [`has`](js-jsx.rofl.md#has)(L, K2, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) O;
   - N is way(K, K2).

A node is the this of the class E if all of:
  - [`hands_owner`](#hands_owner)(something, I, W);
  - [`laid_way`](#laid_way)(E, W, G);
  - G [takes](js-dataflow.rofl.md#param_of) N at an index I;
  - G [uses](js-dataflow.rofl.md#param_use) N at it.

