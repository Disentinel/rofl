---
world: js-walk-forms
books: code, flow, main, value, walk
default: walk
---

# js-walk-forms

> js-walk-forms.rofl — FORMS OF THE LANGUAGE THAT HAND A VALUE ON, each a step or two of the walk (js-walk.rofl). What V8 runs over
> examples/notebook/forms is what the model must say it runs there (`npm run test:nb -- --only forms`).

> what a promise comes to: what is handed to `resolve`, wherever it is called; what is handed to `reject` it holds under
> `rejected`, and `.catch(e => ..)`, `.then(f, e => ..)` and a `catch` round an `await` read it there

Reads:

- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-controlflow, in the flow: [caught_value](js-controlflow.rofl.md#caught_value)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [free_global](js-dataflow.rofl.md#free_global)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [open_key](js-dataflow.rofl.md#open_key), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [literal_obj](js-jsx.rofl.md#literal_obj)
- from js-libraries: [does](js-libraries.rofl.md#does)
- from js-named-calls: [param](js-named-calls.rofl.md#param), [takes](js-named-calls.rofl.md#takes)
- from js-prototypes: [field](js-prototypes.rofl.md#field)
- from js-structure, in the code: [for_of](js-structure.rofl.md#for_of), [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [store_sym](js-surface.rofl.md#store_sym)
- from js-text: [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [written](js-text.rofl.md#written), [x_await](js-text.rofl.md#x_await), [x_catch](js-text.rofl.md#x_catch), [x_refuse](js-text.rofl.md#x_refuse), [x_then](js-text.rofl.md#x_then), [x_try](js-text.rofl.md#x_try), [x_use](js-text.rofl.md#x_use)
- from js-walk: [asked](js-walk.rofl.md#asked), [empty_object](js-walk.rofl.md#empty_object), [host_list](js-walk.rofl.md#host_list), [list_call](js-walk.rofl.md#list_call), [list_op](js-walk.rofl.md#list_op), [own_mem](js-walk.rofl.md#own_mem), [put_in](js-walk.rofl.md#put_in)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-throws: [k_catch](js-walk-throws.rofl.md#k_catch), [on_reject](js-walk-throws.rofl.md#on_reject), [settles](js-walk-throws.rofl.md#settles)
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="construct"></a>`construct`
  - <a id="iterates"></a>`iterates`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="tagged"></a>`tagged`
  - <a id="template_part"></a>`template_part`

`does`(X, J) if all of:
  - [`settles`](js-walk-throws.rofl.md#settles)(R, C, 0);
  - [`arg`](js-jsx.rofl.md#arg)(R, 0, X);
  - [`does`](js-libraries.rofl.md#does)(C, J).

`lands`(X, J), in the walk if all of:
  - [`settles`](js-walk-throws.rofl.md#settles)(R, C, 1);
  - [`arg`](js-jsx.rofl.md#arg)(R, 0, X);
  - [`does`](js-libraries.rofl.md#does)(C, at(`rejected`, J)).

> whatever the promise is of, `then` hands its first function what the promise comes to, and is what that function gives back

`takes`(U, X) either:

1. if [`then_does`](#then_does)(something, X, F) and [`param`](js-named-calls.rofl.md#param)(U, F, 0);
2. if [`then_does`](#then_does)(U, something, F) and F [returns](js-dataflow.rofl.md#returns) X.

<a id="then_does"></a>`then_does`(M, X, F) if all of:
  - [`x_then`](js-text.rofl.md#x_then)(M, X, "then");
  - an invocation M [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(Y, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

`has`(C, `rejected`, V) if [`x_refuse`](js-text.rofl.md#x_refuse)(C) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

`mem`(U, X, `rejected`) if all of:
  - [`on_reject`](js-walk-throws.rofl.md#on_reject)(M, X, I);
  - an invocation M [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - [`node_of`](js-dataflow.rofl.md#node_of)(Y, F);
  - [`param`](js-named-calls.rofl.md#param)(U, F, 0).

`does`(X, at(`rejected`, to(U))) if [`caught_wait`](#caught_wait)(U, X) and [`busy`](js-walk-effects.rofl.md#busy)(U).

`asker`(U) if [`caught_wait`](#caught_wait)(U, something).

<a id="caught_wait"></a>`caught_wait`(U, X) if all of:
  - [`x_await`](js-text.rofl.md#x_await)(Y, X);
  - [`x_try`](js-text.rofl.md#x_try)(Y, T);
  - [`x_catch`](js-text.rofl.md#x_catch)(T, P);
  - [`x_use`](js-text.rofl.md#x_use)(U, P).

`does`(X, at(`rejected`, J)) if all of:
  - [`x_then`](js-text.rofl.md#x_then)(M, X, something);
  - [`does`](js-libraries.rofl.md#does)(M, at(`rejected`, J));
  - unless [`k_catch`](js-walk-throws.rofl.md#k_catch)(M).

`known`(N) either:

1. if [`x_then`](js-text.rofl.md#x_then)(something, something, something) and N is `rejected`;
2. if [`x_await`](js-text.rofl.md#x_await)(something, something) and N is `rejected`.

> `try { throw x } catch (e) { e.f() }`: e is x

`takes`(U, V) if [`x_use`](js-text.rofl.md#x_use)(U, P) and a node P [catches](js-controlflow.rofl.md#caught_value) a node V.

> `for (const k in o) o[k]()`, `handlers[name]()`: any function of the table, where the table is in sight and not a parameter
> (every options object of a program goes through one `merge(o)`, and each would be asked for all it holds)

`takes`(U, V) if all of:
  - [`elof`](js-text.rofl.md#elof)(U, X);
  - [`table_at`](#table_at)(X, O);
  - [`table_fn`](#table_fn)(O, V).

<a id="table_at"></a>`table_at`(X, O) either:

1. if [`takes`](js-named-calls.rofl.md#takes)(X, O) and [`table_fn`](#table_fn)(O, something);
2. if [`table_fn`](#table_fn)(X, something) and O is X;
3. if [`takes`](js-named-calls.rofl.md#takes)(X, Y) and [`table_at`](#table_at)(Y, O);
4. if all of:
   - [`own_mem`](js-walk.rofl.md#own_mem)(CD, X, K);
   - [`field`](js-prototypes.rofl.md#field)(CD, K, O);
   - [`table_fn`](#table_fn)(O, something).

<a id="table_fn"></a>`table_fn`(O, V) if all of:
  - [`has`](js-jsx.rofl.md#has)(O, something, V);
  - [`literal_obj`](js-jsx.rofl.md#literal_obj)(O);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

`lands`(V, J), in the walk if all of:
  - [`asked`](js-walk.rofl.md#asked)(O, `each`, J);
  - [`literal_obj`](js-jsx.rofl.md#literal_obj)(O);
  - [`written`](js-text.rofl.md#written)(O, `by_name`, V);
  - unless [`by_key`](#by_key)(J).

<a id="by_key"></a>`by_key`(to(U)) if [`computed_key`](js-dataflow.rofl.md#computed_key)(U, Q) and [`literal`](#literal)(Q, something).

<a id="has_k"></a>`has_k`(O, `each`) if [`does`](js-libraries.rofl.md#does)(O, put(`by_name`, something)) and [`literal_obj`](js-jsx.rofl.md#literal_obj)(O).

> (`reg(k, f) { cbs[k] = f }`: under a key each call says, and one of all for who asks for any, where what the
> table holds is called in sight, `cbs[name]()`; not `set(o, k, v) { o[k] = v }`, which would put every value of the program into every object)

`puts`(O, `by_name`, V) if all of:
  - [`store_sym`](js-surface.rofl.md#store_sym)(X);
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - [`object_of`](js-structure.rofl.md#object_of)(L, O);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`own_table`](#own_table)(O).

<a id="own_table"></a>`own_table`(O) either:

1. if all of:
   - [`run_table`](#run_table)(X);
   - [`own_mem`](js-walk.rofl.md#own_mem)(CD, X, K);
   - [`own_mem`](js-walk.rofl.md#own_mem)(CD, O, K);
2. if all of:
   - [`run_table`](#run_table)(X);
   - [`takes`](js-named-calls.rofl.md#takes)(X, B);
   - [`literal_obj`](js-jsx.rofl.md#literal_obj)(B);
   - [`takes`](js-named-calls.rofl.md#takes)(O, B);
3. if [`own_table`](#own_table)(L) and [`logical`](#logical)(O, something, L, something).

<a id="run_table"></a>`run_table`(X) either:

1. if [`elof`](js-text.rofl.md#elof)(U, X) and [`callee`](js-jsx.rofl.md#callee)(something, U);
2. if all of:
   - [`elof`](js-text.rofl.md#elof)(U, X);
   - [`takes`](js-named-calls.rofl.md#takes)(F, U);
   - [`callee`](js-jsx.rofl.md#callee)(something, F).

> `o[k] ||= v`

`puts`(O, `each`, R) if all of:
  - [`logical`](#logical)(X, something, L, R);
  - [`assign`](#assign)(X, L, something);
  - [`open_key`](js-dataflow.rofl.md#open_key)(L) in the walk;
  - [`object_of`](js-structure.rofl.md#object_of)(L, O);
  - [`in_view`](#in_view)(O).

> `(this.on[k] ||= []).push(f)`, `this.on[k].push(f)`: a list kept in a table of `this` or in sight

`puts`(X, `each`, V) if [`put_in`](js-walk.rofl.md#put_in)(X, V) and [`in_table`](#in_table)(X).

<a id="in_table"></a>`in_table`(X) either:

1. if all of:
   - [`elof`](js-text.rofl.md#elof)(X, T);
   - [`in_view`](#in_view)(T);
   - unless [`elof_at`](js-text.rofl.md#elof_at)(X, something);
2. if all of:
   - [`logical`](#logical)(X, something, L, R);
   - [`assign`](#assign)(X, L, something);
   - [`elof`](js-text.rofl.md#elof)(L, T);
   - [`host_list`](js-walk.rofl.md#host_list)(R);
   - [`in_view`](#in_view)(T).

<a id="in_view"></a>`in_view`(T) either:

1. if [`own_mem`](js-walk.rofl.md#own_mem)(something, T, something);
2. if [`takes`](js-named-calls.rofl.md#takes)(T, B) and [`literal_obj`](js-jsx.rofl.md#literal_obj)(B);
3. if [`takes`](js-named-calls.rofl.md#takes)(T, B) and [`empty_object`](js-walk.rofl.md#empty_object)(B).

> a tagged template is a call of the tag: the values stand after the list of the strings

`arg`(X, J, Y) if all of:
  - [`tagged`](#tagged)(X, something, T);
  - [`template_part`](#template_part)(T, I, Y);
  - J is I + 1 / 2;
  - unless [`literal`](#literal)(Y, something).

> a pattern whose place is a member: `[o.f, o.g] = pair`, `for (o.f of xs)`

`puts`(O, K, into(T)) if all of:
  - [`into_at`](#into_at)(T);
  - [`object_of`](js-structure.rofl.md#object_of)(T, O);
  - T [selects](js-dataflow.rofl.md#selects) K.

<a id="into_at"></a>`into_at`(T) either:

1. if [`pattern_elem`](#pattern_elem)(something, something, T) and [`object_of`](js-structure.rofl.md#object_of)(T, something);
2. if [`iterates`](#iterates)(something, T, something) and [`object_of`](js-structure.rofl.md#object_of)(T, something).

`mem`(into(T), P, nth(I)) if [`pattern_elem`](#pattern_elem)(P, I, T) and [`into_at`](#into_at)(T).

`takes`(P, I) if all of:
  - [`assign`](#assign)(something, P, I);
  - [`pattern_elem`](#pattern_elem)(P, something, T);
  - [`into_at`](#into_at)(T).

`elof`(into(T), X) if all of:
  - [`iterates`](#iterates)(S, T, X);
  - [`for_of`](js-structure.rofl.md#for_of)(S);
  - [`into_at`](#into_at)(T).

> `fs.reduce((a, f) => f(a), x)`: f is an element

<a id="far_el"></a>`far_el`(U, X) if all of:
  - [`list_op`](js-walk.rofl.md#list_op)(C, X, "reduce");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - [`param`](js-named-calls.rofl.md#param)(U, F, 1).

> `xss.flat()` holds what the lists in xss hold, and what in it is no list

<a id="gives_list"></a>`gives_list` includes "flat".

`does`(X, at(`each`, fl(C))) if [`flat_asks`](#flat_asks)(C, X, something).

`jobs`(fl(C), at(`each`, J)) if [`flat_asks`](#flat_asks)(C, something, J).

<a id="flat_asks"></a>`flat_asks`(C, X, J) if [`list_op`](js-walk.rofl.md#list_op)(C, X, "flat") and [`does`](js-libraries.rofl.md#does)(C, at(`each`, J) or at(nth(something), J)).

> the prototype given by hand: `{ __proto__: p }`, `Object.setPrototypeOf(o, p)`

`spread`(O, P) if [`has`](js-jsx.rofl.md#has)(O, "__proto__", P) and [`literal_obj`](js-jsx.rofl.md#literal_obj)(O).

`puts`(O, `copied`, P) if all of:
  - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "setPrototypeOf";
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 1.

> `new F()` of a function that gives back an object is that object

`takes`(E, X) if all of:
  - [`construct`](#construct)(E);
  - a call E [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - F [returns](js-dataflow.rofl.md#returns) a node X;
  - [`literal_obj`](js-jsx.rofl.md#literal_obj)(X).

> `globalThis.f = v` is the free name f

`takes`(E, V) if a node E [refers to the free](js-dataflow.rofl.md#free_global) K in some file and [`global_put`](#global_put)(K, V).

<a id="global_put"></a>`global_put`(K, V) if all of:
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(O, K, V);
  - a node O [refers to the free](js-dataflow.rofl.md#free_global) G in some file;
  - [`the_global`](#the_global)(G).

`the_global` includes "globalThis", "window", "self", "global".

Declared as facts:

- <a id="the_global"></a>`the_global` — rows in this file

> `xs.concat(ys, z)` holds what ys holds, and z

`lands`(X, J), in the walk if [`cat_asks`](#cat_asks)(X, J).

`does`(X, at(`each`, J)) if [`cat_asks`](#cat_asks)(X, J).

<a id="cat_asks"></a>`cat_asks`(X, J) either:

1. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "concat");
   - [`does`](js-libraries.rofl.md#does)(C, at(`each`, J));
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
2. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, "concat");
   - [`does`](js-libraries.rofl.md#does)(C, at(nth(something), J));
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index.

`puts`(O, el(K), V) if [`list_call`](js-walk.rofl.md#list_call)(C, "concat", O, K) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at some index.

