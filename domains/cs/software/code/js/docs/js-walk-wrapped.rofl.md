---
world: js-walk-wrapped
books: code, flow, value, walk
default: walk
---

# js-walk-wrapped

> js-walk-wrapped.rofl — A FUNCTION WRAPPED IN A FUNCTION, for the walk of values (js-walk.rofl): what a helper lays on an object it is handed, what a
> bound method gives back, what is read from a field, wrapped and put back in it. What was handed belongs to the call that made the wrapper.

> `Object.defineProperty(o, k, d)` gives back o

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [returns](js-dataflow.rofl.md#returns)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-named-calls: [describes_with](js-named-calls.rofl.md#describes_with), [gives_self](js-named-calls.rofl.md#gives_self), [param](js-named-calls.rofl.md#param)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [elof](js-text.rofl.md#elof), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of)
- from js-walk-derived: [laid_by](js-walk-derived.rofl.md#laid_by)
- from js-walk-lists: [list_op](js-walk-lists.rofl.md#list_op)
- from js-walk-made: [has_part](js-walk-made.rofl.md#has_part), [the_new](js-walk-made.rofl.md#the_new)

A node is the value of a node O if it [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" or "defineProperties" of "Object" from some release and it [passes](js-dataflow.rofl.md#arg_at) O at 0.

> A GETTER A HELPER LAYS FOR A NAME: `function lazily(o, k, make) { Object.defineProperty(o, k, { get() { return make() } }) }`. Reading o.k at the
> call C of the helper is what the function handed to C gives back, `laid(C, k)`, and not what any other call handed.
>   lays_get[walk](H, G, I, KN)  H lays the getter G on its parameter I, under the name KN
>   got_by[walk](G, X)           what G gives back, by its text

<a id="lays_get"></a>`lays_get`(H, G, I, KN) if all of:
  - [`describes_with`](js-named-calls.rofl.md#describes_with)(M, D);
  - [`has`](js-jsx.rofl.md#has)(D, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - an invocation M [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - [`param`](js-named-calls.rofl.md#param)(O, H, I);
  - M [passes](js-dataflow.rofl.md#arg_at) a node KN at 1.

<a id="got_by"></a>`got_by`(G, X) either:

1. if [`lays_get`](#lays_get)(something, G, something, something) and G [returns](js-dataflow.rofl.md#returns) a node X;
2. if [`got_by`](#got_by)(G, E) and a node E [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="lays_run"></a>`lays_run`(H, G, I, N, J) if all of:
  - [`lays_get`](#lays_get)(H, G, I, KN);
  - [`param`](js-named-calls.rofl.md#param)(KN, H, N);
  - [`got_by`](#got_by)(G, E);
  - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, H, J) in the walk.

`laid_by`(C, G, O, K, X) if all of:
  - [`lays_run`](#lays_run)(H, G, I, N, J);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at an index I;
  - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index N;
  - B [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J.

> `for (const k in makers) { const make = makers[k]; Object.defineProperty(o, k, { get() { return make(this) } }) }`: one for each name of the table handed

<a id="gets_of"></a>`gets_of`(G, X) either:

1. if [`got_by`](#got_by)(G, E) and [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
2. if [`gets_of`](#gets_of)(G, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) X.

<a id="lays_each"></a>`lays_each`(H, G, I, J) if all of:
  - [`lays_get`](#lays_get)(H, G, I, something);
  - [`gets_of`](#gets_of)(G, U);
  - a node U [is an element of](js-text.rofl.md#elof) a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, H, J) in the walk.

`laid_by`(C, G, O, K, X) if all of:
  - [`lays_each`](#lays_each)(H, G, I, J);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at an index I;
  - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index J;
  - B [holds the node](js-dataflow.rofl.md#node_of) T;
  - [`has`](js-jsx.rofl.md#has)(T, K, X).

`puts`(O, K, laid(C, K)) if [`laid_by`](js-walk-derived.rofl.md#laid_by)(C, something, O, K, something).

<a id="asked_laid"></a>`asked_laid`(C, K, T) if [`laid_by`](js-walk-derived.rofl.md#laid_by)(C, something, something, K, something) and laid(C, K) [is asked](js-bundles.rofl.md#does) a job T.

A node is asked back(T) if [`laid_by`](js-walk-derived.rofl.md#laid_by)(C, something, something, K, it) and [`asked_laid`](#asked_laid)(C, K, T).

A job N hands on a job E either:

1. if [`asked_laid`](#asked_laid)(something, something, at(K, T)), N is at(K, T), and E is at(K, T);
2. if [`asked_laid`](#asked_laid)(something, something, put(K, V)), N is put(K, V), and E is put(K, V).

> the getter's own `this` is the object it is laid on

A node is asked a job J if all of:
  - [`laid_by`](js-walk-derived.rofl.md#laid_by)(something, G, it, something, something);
  - a node T [is the this of](js-text.rofl.md#this_of) G;
  - T [is asked](js-bundles.rofl.md#does) J.

> WHAT IS PUT ON THE OBJECT A CLASS OF A MAKER IS MAKING BY WHO IT IS HANDED TO: `make('Num', (inst, def) => { inst.parse = ..; memo.attach(inst) })`,
> and there `attach(inst) { const base = inst.parse; inst.parse = (x) => base(x) }`. The objects of that class have both
>   on_new[walk](U, E)    U is an object of the class E, in a function it is handed to while it is made

<a id="on_new"></a>`on_new`(U, E) either:

1. if all of:
   - [`the_new`](js-walk-made.rofl.md#the_new)(T, E);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at an index I;
   - C [resolves to](js-callgraph.rofl.md#resolves) H;
   - [`param`](js-named-calls.rofl.md#param)(U, H, I);
2. if all of:
   - [`the_new`](js-walk-made.rofl.md#the_new)(T, E);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at an index I;
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads the key](js-bundles.rofl.md#mem) of some node a key K;
   - [`has`](js-jsx.rofl.md#has)(something, K, H);
   - [`param`](js-named-calls.rofl.md#param)(U, H, I).

`laid_fn`(E, K, V, F) if all of:
  - [`on_new`](#on_new)(U, E);
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(U, K, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

`laid_fn`(part(E, P), K, V, F) if all of:
  - [`on_new`](#on_new)(U, E);
  - a node X [reads the key](js-bundles.rofl.md#mem) of a node U a key P;
  - [`has_part`](js-walk-made.rofl.md#has_part)(E, P);
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, K, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> WHAT A BOUND METHOD GIVES BACK: `const d = this.dispatch.bind(this); d(opts).wrap()`, where dispatch gives back `this`: what it was bound to

`back_to`(C, R) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`bound_as`](#bound_as)(N, B);
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node R at 0.

<a id="bound_as"></a>`bound_as`(B, X) either:

1. if an invocation B [calls a member](js-callgraph.rofl.md#member_call) of some node "bind" and X is B;
2. if [`bound_as`](#bound_as)(M, X) and a node B [is the value of](js-bundles.rofl.md#takes) a node M;
3. if all of:
   - [`bound_as`](#bound_as)(E, X);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`runs`](js-callgraph.rofl.md#runs)(B, F) in the walk.

> (`function (...args) { const f = args.shift(); args[0](f) }`: once the first is taken off, a place holds the one after it too)

`lands`(X, T), in the walk if all of:
  - [`asked`](js-concurrency.rofl.md#asked)(U, nth(K), T) in the walk;
  - [`rest`](js-text.rofl.md#rest)(U, F, P);
  - [`first_off`](#first_off)(F);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an index I is P + K + 1;
  - an invocation C [gets](js-jsx.rofl.md#arg) at I a node X.

<a id="first_off"></a>`first_off`(F) if [`list_op`](js-walk-lists.rofl.md#list_op)(something, X, "shift") and [`rest`](js-text.rofl.md#rest)(X, F, something).

