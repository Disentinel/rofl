---
world: js-walk-forms
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-forms

> js-walk-forms.rofl — FORMS OF THE LANGUAGE THAT HAND A VALUE ON, each a step or two of the walk (js-walk.rofl). What V8 runs over
> examples/notebook/forms is what the model must say it runs there (`npm run test:nb -- --only forms`).

> what a promise comes to: what is handed to `resolve`, wherever it is called; what is handed to `reject` it holds under
> `rejected`, and `.catch(e => ..)`, `.then(f, e => ..)` and a `catch` round an `await` read it there

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-controlflow, in the flow: [caught_value](js-controlflow.rofl.md#caught_value)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_node](js-dataflow.rofl.md#arg_node), [member_key](js-dataflow.rofl.md#member_key), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-guards, in the gate: [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-named-calls: [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in)
- from js-prototypes: [field](js-prototypes.rofl.md#field), [own_layer](js-prototypes.rofl.md#own_layer)
- from js-structure, in the code: [for_of](js-structure.rofl.md#for_of), [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [store_sym](js-surface.rofl.md#store_sym)
- from js-taint-checks, in the taint: [settles](js-taint-checks.rofl.md#settles)
- from js-text: [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [x_await](js-text.rofl.md#x_await), [x_catch](js-text.rofl.md#x_catch), [x_refuse](js-text.rofl.md#x_refuse), [x_then](js-text.rofl.md#x_then), [x_try](js-text.rofl.md#x_try), [x_use](js-text.rofl.md#x_use)
- from js-walk-copies: [empty_object](js-walk-copies.rofl.md#empty_object)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-language: [by_caller](js-walk-language.rofl.md#by_caller)
- from js-walk-lists: [host_list](js-walk-lists.rofl.md#host_list), [list_call](js-walk-lists.rofl.md#list_call), [list_op](js-walk-lists.rofl.md#list_op)
- from js-walk-objects: [own_mem](js-walk-objects.rofl.md#own_mem)
- from js-walk-throws: [k_catch](js-walk-throws.rofl.md#k_catch), [on_reject](js-walk-throws.rofl.md#on_reject)
- from outside these files, in the tree:
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="construct"></a>`construct`
  - <a id="iterates"></a>`iterates`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="tagged"></a>`tagged`
  - <a id="template_part"></a>`template_part`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- Fl(C) hands on at(`each`, J) if [`flat_asks`](#flat_asks)(C, something, J).

`hands_q`(C, X) if all of:
  - [`settles`](js-taint-checks.rofl.md#settles)(R, C, 0) in the walk;
  - an invocation R [gets](js-jsx.rofl.md#arg) at 0 a node X;
  - unless [`by_caller`](js-walk-language.rofl.md#by_caller)(C, X).

`lands`(X, J), in the walk if all of:
  - [`settles`](js-taint-checks.rofl.md#settles)(R, C, 1) in the walk;
  - an invocation R [gets](js-jsx.rofl.md#arg) at 0 a node X;
  - a node C [is asked](js-bundles.rofl.md#does) at(`rejected`, J).

> whatever the promise is of, `then` hands its first function what the promise comes to, and is what that function gives back.
> (Asked where that function itself reads the value, runs it or gives it back; one only handed on, `p.then(v => done(v))` in a
> helper every promise goes through, and a queue, `this.last = this.last.then(() => task())`, bring every promise of the program
> together: whole src/vs of vscode does not end)

A node U is the value of a node X either:

1. if all of:
   - [`then_does`](#then_does)(something, X, F);
   - [`param`](js-named-calls.rofl.md#param)(U, F, 0);
   - [`stands_here`](#stands_here)(U);
2. if all of:
   - [`then_does`](#then_does)(U, something, F);
   - F [returns](js-dataflow.rofl.md#returns) X;
   - unless [`queued`](#queued)(U).

<a id="then_first"></a>`then_first`(U) if [`then_does`](#then_does)(something, something, F) and [`param`](js-named-calls.rofl.md#param)(U, F, 0).

<a id="stands_here"></a>`stands_here`(U) either:

1. if [`then_first`](#then_first)(U) and some node [reads a key of](js-structure.rofl.md#object_of) a node U;
2. if [`then_first`](#then_first)(U) and [`callee`](js-jsx.rofl.md#callee)(something, U) in the value;
3. if [`then_first`](#then_first)(U) and some function [returns](js-dataflow.rofl.md#returns) a node U;
4. if [`then_first`](#then_first)(U) and [`put_in_a_list`](#put_in_a_list)(U).

<a id="put_in_a_list"></a>`put_in_a_list`(U) either:

1. if [`array`](#array)(L) and [`nth`](#nth)(L, something, U);
2. if [`put_in_a_list`](#put_in_a_list)(E) and [`passes`](js-fields.rofl.md#passes)(E, U) in the value.

<a id="queued"></a>`queued`(M) if [`assign`](#assign)(something, L, M) and a node L [reads a key of](js-structure.rofl.md#object_of) some node.

<a id="then_does"></a>`then_does`(M, X, F) if all of:
  - [`x_then`](js-text.rofl.md#x_then)(M, X, "then");
  - an invocation M [is handed](js-dataflow.rofl.md#arg_node) at 0 a node F;
  - F [is a function value](js-surface.rofl.md#fn_value).

`has`(C, `rejected`, V) if [`x_refuse`](js-text.rofl.md#x_refuse)(C) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

A node

- reads the key of a node X `rejected` if all of:
  - [`on_reject`](js-walk-throws.rofl.md#on_reject)(M, X, I);
  - an invocation M [is handed](js-dataflow.rofl.md#arg_node) at an index I a node F;
  - [`param`](js-named-calls.rofl.md#param)(it, F, 0).
- is asked at(`rejected`, to(a node U)) if [`caught_wait`](#caught_wait)(U, it) and U [is asked something](js-walk-effects.rofl.md#busy).

`asker`(U) if [`caught_wait`](#caught_wait)(U, something).

<a id="caught_wait"></a>`caught_wait`(U, X) if all of:
  - [`x_await`](js-text.rofl.md#x_await)(Y, X);
  - [`x_try`](js-text.rofl.md#x_try)(Y, T);
  - [`x_catch`](js-text.rofl.md#x_catch)(T, P);
  - [`x_use`](js-text.rofl.md#x_use)(U, P).

A node is asked at(`rejected`, J) if all of:
  - [`x_then`](js-text.rofl.md#x_then)(M, it, something);
  - a node M [is asked](js-bundles.rofl.md#does) at(`rejected`, J);
  - unless [`k_catch`](js-walk-throws.rofl.md#k_catch)(M).

A key N is asked for either:

1. if [`x_then`](js-text.rofl.md#x_then)(something, something, something) and N is `rejected`;
2. if [`x_await`](js-text.rofl.md#x_await)(something, something) and N is `rejected`.

> `try { throw x } catch (e) { e.f() }`: e is x

A node is the value of a node V if [`x_use`](js-text.rofl.md#x_use)(it, P) and a node P [catches](js-controlflow.rofl.md#caught_value) V.

> `for (const k in o) o[k]()`, `handlers[name]()`: any function of the table, where the table is in sight and not a parameter
> (every options object of a program goes through one `merge(o)`, and each would be asked for all it holds)
> (by the call the text itself makes of the member: asked for every call its value comes to, `return methods[key]` in the
> `get` of a proxy would run every method of the table at each read of a proxy. And a step of the walk, not a text of
> `takes`: which names a list holds is read of `takes`, and a table is found by a field)

A node is asked run(C) if all of:
  - [`from_table`](#from_table)(U, it);
  - [`called_here`](#called_here)(C, U);
  - unless [`key_goes_along`](#key_goes_along)(C, U).

> `merge[k](to[k], from[k])` hands the function of k what lies under k: with k not told, each function would be handed what lies under every name

<a id="key_goes_along"></a>`key_goes_along`(C, U) if [`same_key`](#same_key)(C, U, something, something).

<a id="same_key"></a>`same_key`(C, U, I, X) if all of:
  - [`from_table`](#from_table)(U, something);
  - [`called_here`](#called_here)(C, U);
  - a node U [has the computed key](js-dataflow.rofl.md#computed_key) P;
  - P [sees](js-dataflow.rofl.md#sees_binder) D;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - Y [has the computed key](js-dataflow.rofl.md#computed_key) Q;
  - Q [sees](js-dataflow.rofl.md#sees_binder) D;
  - Y [reads a key of](js-structure.rofl.md#object_of) a node X.

> so the function of each key is handed what lies under that key alone: its parameter is the member of that name. A function that
> stands under several keys, `mergeObjects` of `props` and of `methods`, joins what lies under one to what lies under another (vue did
> not end, even asked only what it runs): what that one is handed stays unknown

A node is asked at(K, to(a node N)) if [`lies_under`](#lies_under)(N, it, K) and N [is asked something](js-walk-effects.rofl.md#busy).

`asker`(N) if [`lies_under`](#lies_under)(N, something, something).

<a id="lies_under"></a>`lies_under`(N, X, K) if all of:
  - [`same_key`](#same_key)(C, U, I, X);
  - [`from_table`](#from_table)(U, V);
  - [the member](js-dataflow.rofl.md#member_value) K of some node holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`param`](js-named-calls.rofl.md#param)(N, F, I);
  - unless [`of_two_keys`](#of_two_keys)(F).

<a id="of_two_keys"></a>`of_two_keys`(F) if [`fn_under`](#fn_under)(O, K, F), [`fn_under`](#fn_under)(O, Q, F), and Q differs from K.

<a id="fn_under"></a>`fn_under`(O, K, F) if all of:
  - [`read_by_key`](#read_by_key)(O);
  - [the member](js-dataflow.rofl.md#member_value) K of a node O holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="read_by_key"></a>`read_by_key`(O) if all of:
  - a node U [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - U [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [holds the node](js-dataflow.rofl.md#node_of) O.

<a id="called_here"></a>`called_here`(C, U) either:

1. if [`to_table`](#to_table)(U) and an invocation C [calls what is at](js-jsx.rofl.md#callee) a node U;
2. if all of:
   - [`called_here`](#called_here)(C, F);
   - a node F [is the value of](js-bundles.rofl.md#takes) a node U;
   - [`to_table`](#to_table)(U).

<a id="to_table"></a>`to_table`(U) if [`in_sight_table`](#in_sight_table)(U).

<a id="in_sight_table"></a>`in_sight_table`(U) if [`from_table`](#from_table)(U, something).

`to_table`(F) if [`to_table`](#to_table)(U) and a node F [is the value of](js-bundles.rofl.md#takes) a node U.

<a id="from_table"></a>`from_table`(U, V) if all of:
  - a node U [is an element of](js-text.rofl.md#elof) a node X;
  - [`table_at`](#table_at)(X, O);
  - [`table_fn`](#table_fn)(O, V).

<a id="table_at"></a>`table_at`(X, O) either:

1. if a node X [is the value of](js-bundles.rofl.md#takes) a node O and [`table_fn`](#table_fn)(O, something);
2. if [`table_fn`](#table_fn)(X, something) and O is X;
3. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`table_at`](#table_at)(Y, O);
4. if all of:
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
   - CD [holds for its objects](js-prototypes.rofl.md#field) K and O;
   - [`table_fn`](#table_fn)(O, something).

<a id="table_fn"></a>`table_fn`(O, V) if all of:
  - [`has`](js-jsx.rofl.md#has)(O, something, V);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

`lands`(V, J), in the walk if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(O, `each`, J) in the walk;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - [`written`](js-guards.rofl.md#written)(O, `by_name`, V) in the walk;
  - unless [`by_written_key`](#by_written_key)(J).

<a id="by_written_key"></a>`by_written_key`(to(U)) if a node U [has the computed key](js-dataflow.rofl.md#computed_key) Q and [`literal`](#literal)(Q, something).

`has_k`(O, `each`) if a node O [is asked](js-bundles.rofl.md#does) put(`by_name`, something) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

> (`reg(k, f) { cbs[k] = f }`: under a key each call says, and one of all for who asks for any, where what the
> table holds is called in sight, `cbs[name]()`; not `set(o, k, v) { o[k] = v }`, which would put every value of the program into every object)

`puts`(O, `by_name`, V) if all of:
  - [`store_sym`](js-surface.rofl.md#store_sym)(X);
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`own_table`](#own_table)(O).

<a id="own_table"></a>`own_table`(O) either:

1. if all of:
   - [`run_table`](#run_table)(X);
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and K;
   - CD [reads its own key](js-walk-objects.rofl.md#own_mem) O and K;
2. if all of:
   - [`run_table`](#run_table)(X);
   - a node X [is the value of](js-bundles.rofl.md#takes) a node B;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(B);
   - a node O [is the value of](js-bundles.rofl.md#takes) B;
3. if [`own_table`](#own_table)(L) and [`logical`](#logical)(O, something, L, something).

<a id="run_table"></a>`run_table`(X) either:

1. if a node U [is an element of](js-text.rofl.md#elof) a node X and some invocation [calls what is at](js-jsx.rofl.md#callee) U;
2. if all of:
   - a node U [is an element of](js-text.rofl.md#elof) a node X;
   - a node F [is the value of](js-bundles.rofl.md#takes) U;
   - some invocation [calls what is at](js-jsx.rofl.md#callee) F.

> `o[k] ||= v`

`puts`(O, `each`, R) if all of:
  - [`logical`](#logical)(X, something, L, R);
  - [`assign`](#assign)(X, L, something);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`in_view`](#in_view)(O).

> `(this.on[k] ||= []).push(f)`, `this.on[k].push(f)`: a list kept in a table of `this` or in sight

`puts`(X, `each`, V) if [`put_in`](js-named-calls.rofl.md#put_in)(X, V) and [`in_table`](#in_table)(X).

<a id="in_table"></a>`in_table`(X) either:

1. if all of:
   - a node X [is an element of](js-text.rofl.md#elof) a node T;
   - [`in_view`](#in_view)(T);
   - unless [`elof_at`](js-text.rofl.md#elof_at)(X, something);
2. if all of:
   - [`logical`](#logical)(X, something, L, R);
   - [`assign`](#assign)(X, L, something);
   - a node L [is an element of](js-text.rofl.md#elof) a node T;
   - [`host_list`](js-walk-lists.rofl.md#host_list)(R);
   - [`in_view`](#in_view)(T).

<a id="in_view"></a>`in_view`(T) either:

1. if some class [reads its own key](js-walk-objects.rofl.md#own_mem) T and some key;
2. if a node T [is the value of](js-bundles.rofl.md#takes) a node B and [`literal_obj`](js-bundles.rofl.md#literal_obj)(B);
3. if a node T [is the value of](js-bundles.rofl.md#takes) a node B and [`empty_object`](js-walk-copies.rofl.md#empty_object)(B).

> a tagged template is a call of the tag: the values stand after the list of the strings

An invocation gets at an index J a node Y if all of:
  - [`tagged`](#tagged)(it, something, T);
  - [`template_part`](#template_part)(T, I, Y);
  - J is I + 1 / 2;
  - unless [`literal`](#literal)(Y, something).

> a pattern whose place is a member: `[o.f, o.g] = pair`, `for (o.f of xs)`

`puts`(O, K, into(T)) if [`into_at`](#into_at)(T) and [`member_key`](js-dataflow.rofl.md#member_key)(T, O, K).

<a id="into_at"></a>`into_at`(T) either:

1. if [`pattern_elem`](#pattern_elem)(something, something, T) and a node T [reads a key of](js-structure.rofl.md#object_of) some node;
2. if [`iterates`](#iterates)(something, T, something) and a node T [reads a key of](js-structure.rofl.md#object_of) some node.

Into(T) reads the key of a node P nth(I) if [`pattern_elem`](#pattern_elem)(P, I, T) and [`into_at`](#into_at)(T).

A node is the value of a node I if all of:
  - [`assign`](#assign)(something, it, I);
  - [`pattern_elem`](#pattern_elem)(it, something, T);
  - [`into_at`](#into_at)(T).

Into(T) is an element of a node X if all of:
  - [`iterates`](#iterates)(S, T, X);
  - a node S [is a for of](js-structure.rofl.md#for_of);
  - [`into_at`](#into_at)(T).

> `fs.reduce((a, f) => f(a), x)`: f is an element

<a id="far_el"></a>`far_el`(U, X) if all of:
  - [`list_op`](js-walk-lists.rofl.md#list_op)(C, X, "reduce");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - [`param`](js-named-calls.rofl.md#param)(U, F, 1).

> `xss.flat()` holds what the lists in xss hold, and what in it is no list

`gives_list` includes "flat".

A node is asked at(`each`, fl(C)) if [`flat_asks`](#flat_asks)(C, it, something).

<a id="flat_asks"></a>`flat_asks`(C, X, J) if [`list_op`](js-walk-lists.rofl.md#list_op)(C, X, "flat") and a node C [is asked](js-bundles.rofl.md#does) at(`each`, J) or at(nth(something), J).

> the prototype given by hand: `{ __proto__: p }`, `Object.setPrototypeOf(o, p)`

`spread`(O, P) if [`has`](js-jsx.rofl.md#has)(O, "__proto__", P) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

`puts`(O, `copied`, P) if all of:
  - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "setPrototypeOf";
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 1;
  - unless [`own_layer`](js-prototypes.rofl.md#own_layer)(O, P).

> `new F()` of a function that gives back an object is that object

A node is the value of a node X if all of:
  - [`construct`](#construct)(it);
  - it [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - F [returns](js-dataflow.rofl.md#returns) X;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(X).

> `xs.concat(ys, z)` holds what ys holds, and z

`lands`(X, J), in the walk if [`cat_asks`](#cat_asks)(X, J).

A node is asked at(`each`, J) if [`cat_asks`](#cat_asks)(it, J).

<a id="cat_asks"></a>`cat_asks`(X, J) either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "concat";
   - C [is asked](js-bundles.rofl.md#does) at(`each`, J);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "concat";
   - C [is asked](js-bundles.rofl.md#does) at(nth(something), J);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index.

`puts`(O, el(K), V) if [`list_call`](js-walk-lists.rofl.md#list_call)(C, "concat", O, K) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at some index.

