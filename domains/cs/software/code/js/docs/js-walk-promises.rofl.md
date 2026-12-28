---
world: js-walk-promises
books: code, flow, tree, value, walk
default: walk
---

# js-walk-promises

> js-walk-promises.rofl — A PROMISE IS NOT WHAT IT BRINGS. `await p` that asks a thing of the value goes on to p, and p hands it to what
> it is settled with (js-walk-forms.rofl). Here is what belongs to the promise itself, to the call it was handed by, and to the
> object that keeps it.
> 
>   made_promise(E, C)   E is the promise made at C, by the names of one function alone
>   own_put(C, K, V)     V is written on that promise under K
>   kept_settler(C, CD, K)   the function that settles C is kept under K of the class CD

> WHAT IS WRITTEN ON A PROMISE IS OF THE PROMISE: `promise.cancel = () => ..; return promise`. It is found by `promise.cancel()` and by
> `make().cancel()`; not by `(await promise).cancel()`, which is the value's, and nothing of it lies on the value. What `Object.assign`
> copies onto a promise (`copied`, no name) still goes to its value too

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts)
- from js-callgraph, in the code: [expr_class](js-callgraph.rofl.md#expr_class), [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [reassigned](js-callgraph.rofl.md#reassigned)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body)
- from js-dataflow, in the code: [binder](js-dataflow.rofl.md#binder), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [is_param](js-dataflow.rofl.md#is_param), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [own_read](js-dataflow.rofl.md#own_read), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [this_host](js-dataflow.rofl.md#this_host)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [runs_plain](js-jsx.rofl.md#runs_plain)
- from js-libraries: [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [param](js-named-calls.rofl.md#param)
- from js-prototypes: [in_class](js-prototypes.rofl.md#in_class)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint-checks, in the taint: [settled_in](js-taint-checks.rofl.md#settled_in)
- from js-text: [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_then](js-text.rofl.md#x_then)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said)
- from js-walk-forms: [stands_here](js-walk-forms.rofl.md#stands_here), [then_does](js-walk-forms.rofl.md#then_does)
- from js-walk-language: [kept](js-walk-language.rofl.md#kept), [src](js-walk-language.rofl.md#src)
- from js-walk-objects: [own_mem](js-walk-objects.rofl.md#own_mem)
- from js-walk-questions: [reader](js-walk-questions.rofl.md#reader)
- from outside these files, in the tree:
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A key K is asked for if [`own_put`](#own_put)(something, K, something).

<a id="made_promise"></a>`made_promise`(C, N) either:

1. if [`x_exec`](js-text.rofl.md#x_exec)(C, something) and N is C;
2. if all of:
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [is async](js-controlflow.rofl.md#async_body);
   - N is C;
3. if [`x_comb`](js-text.rofl.md#x_comb)(C, something) and N is C;
4. if all of:
   - [`x_then`](js-text.rofl.md#x_then)(C, X, something);
   - [`made_promise`](#made_promise)(X, something);
   - N is C;
5. if [`made_promise`](#made_promise)(X, N) and [`passes`](js-fields.rofl.md#passes)(C, X) in the value;
6. if all of:
   - [`made_promise`](#made_promise)(X, N);
   - D [binds](js-dataflow.rofl.md#binder) some name to a node X in some file;
   - C [sees](js-dataflow.rofl.md#sees_binder) D;
   - unless [`reassigned`](js-callgraph.rofl.md#reassigned)(D);
7. if all of:
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`made_promise`](#made_promise)(E, N);
   - unless [`or_else`](#or_else)(F);
   - unless F [is async](js-controlflow.rofl.md#async_body).

<a id="or_else"></a>`or_else`(F) if all of:
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - F [returns](js-dataflow.rofl.md#returns) a node X;
  - X differs from E.

<a id="own_put"></a>`own_put`(C, K, V) if all of:
  - [`made_promise`](#made_promise)(O, C);
  - [`puts`](js-bundles.rofl.md#puts)(O, K, V);
  - `string` is type_of(K).

<a id="on_promise"></a>`on_promise`(O, K) if all of:
  - [`made_promise`](#made_promise)(O, something);
  - [`puts`](js-bundles.rofl.md#puts)(O, K, something);
  - `string` is type_of(K).

> (read in the same function it is that and nothing else)

`own_read`(N, V), in the walk if all of:
  - [`made_promise`](#made_promise)(P, C);
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(P, K, V);
  - [`made_promise`](#made_promise)(O, C);
  - a node N [names the key](js-structure.rofl.md#prop_name) of a node O a key K.

<a id="of_promise"></a>`of_promise`(N) if [`own_read`](js-dataflow.rofl.md#own_read)(N, something) in the walk.

A node is the value of a node V if [`own_read`](js-dataflow.rofl.md#own_read)(it, V) in the walk.

`born`(C) if [`own_put`](#own_put)(C, something, something).

`has_k`(C, K) if [`own_put`](#own_put)(C, K, something).

`lands`(V, E), in the walk either:

1. if all of:
   - [`own_put`](#own_put)(C, K, V);
   - a node C [is asked](js-bundles.rofl.md#does) at(K, to(N));
   - E is to(N);
   - unless [`of_value`](#of_value)(N);
2. if all of:
   - [`own_put`](#own_put)(C, K, V);
   - a node C [is asked](js-bundles.rofl.md#does) at(K, R);
   - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
   - E is to(N);
   - unless [`of_value`](#of_value)(N).

<a id="read_by"></a>`read_by`(R) if all of:
  - [`own_put`](#own_put)(C, K, something);
  - a node C [is asked](js-bundles.rofl.md#does) at(K, a job R);
  - R [waits on a key](js-libraries.rofl.md#rd_t).

<a id="of_value"></a>`of_value`(N) if all of:
  - [`own_put`](#own_put)(something, K, something);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node O a key K;
  - [`waited_out`](#waited_out)(O).

<a id="waited_out"></a>`waited_out`(E) either:

1. if a node E [is of the class](js-callgraph.rofl.md#expr_class) `e_await`;
2. if [`waited_out`](#waited_out)(X) and [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
3. if all of:
   - [`waited_out`](#waited_out)(X);
   - D [binds](js-dataflow.rofl.md#binder) some name to a node X in some file;
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
4. if [`then_value`](#then_value)(E).

<a id="then_value"></a>`then_value`(U) if [`then_does`](js-walk-forms.rofl.md#then_does)(something, something, F) and [`param`](js-named-calls.rofl.md#param)(U, F, 0).

> A HELPER THAT WAITS FOR ITS CALLER: `function pass(p, done) { p.then(v => done(v)) }`, `p.then(done)`. The value of p goes to the
> `done` of the same call: G is given as its argument L what the call C hands as p

<a id="settled_to"></a>`settled_to`(F, I, J, L) either:

1. if all of:
   - [`then_does`](js-walk-forms.rofl.md#then_does)(something, X, H);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - [`param`](js-named-calls.rofl.md#param)(U, H, 0);
   - an invocation S [gets](js-jsx.rofl.md#arg) at an index L a node U;
   - S [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, J) in the walk;
2. if all of:
   - [`x_then`](js-text.rofl.md#x_then)(M, X, "then");
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - an invocation M [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
   - [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, J) in the walk;
   - L is 0.

`settled_in`(C, I, J, L), in the walk if [`settled_to`](#settled_to)(F, I, J, L) and [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F).

`handed_by`(G, L, X) if all of:
  - [`settled_in`](js-taint-checks.rofl.md#settled_in)(C, I, J, L) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - C [gets](js-jsx.rofl.md#arg) at an index J a node B;
  - B [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is a function value](js-surface.rofl.md#fn_value).

> a promise made in sight is one, and may be handed on

A node is the value of a node X if all of:
  - [`then_does`](js-walk-forms.rofl.md#then_does)(something, X, F);
  - [`made_promise`](#made_promise)(X, something);
  - [`param`](js-named-calls.rofl.md#param)(it, F, 0).

> `p => p.then(v => v)`: v is what p brings, told by its own step, and no thing that stands there

<a id="brought_by"></a>`brought_by`(U) if [`then_value`](#then_value)(U) and [`stands_here`](js-walk-forms.rofl.md#stands_here)(U).

> `this.last = this.last.then(() => task()); return this.last`: what this call put there, and no other call's

A node is the value of a node M if [`just_put`](#just_put)(it, M).

<a id="just_put"></a>`just_put`(R, M) if all of:
  - [`x_then`](js-text.rofl.md#x_then)(M, something, something);
  - [`assign`](#assign)(X, L, M);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node T;
  - some node [hosts](js-dataflow.rofl.md#this_host) T;
  - [`nth`](#nth)(B, I, X);
  - J is I + 1;
  - [`nth`](#nth)(B, J, Q);
  - [`returns`](js-dataflow.rofl.md#returns)(Q, R) in the value;
  - a node R [reads a key of](js-structure.rofl.md#object_of) a node T2;
  - some node [hosts](js-dataflow.rofl.md#this_host) T2;
  - L [selects](js-dataflow.rofl.md#selects) K;
  - R [selects](js-dataflow.rofl.md#selects) K.

<a id="put_now"></a>`put_now`(R) if [`just_put`](#just_put)(R, something).

> A PROMISE KEPT BY AN OBJECT AND SETTLED THROUGH IT: `this.p = new Promise((c) => { this.done = c })`, `complete(v) { this.done(v) }`. What `p`
> of an object is worth is what that object was completed with

<a id="kept_settler"></a>`kept_settler`(C, CD, K) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, E);
  - [`param`](js-named-calls.rofl.md#param)(N, E, 0);
  - [`puts`](js-bundles.rofl.md#puts)(T, K, N);
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

<a id="by_field"></a>`by_field`(C, X) if all of:
  - [`kept_settler`](#kept_settler)(C, CD, K);
  - a class B [reads its own key](js-walk-objects.rofl.md#own_mem) N and K;
  - B [is said to stand on](js-walk-derived.rofl.md#above_said) a class CD;
  - an invocation R [calls what is at](js-jsx.rofl.md#callee) N;
  - R [gets](js-jsx.rofl.md#arg) at 0 a node X.

Key(CD, P) is filled from a node X if [`by_field`](#by_field)(C, X) and key(CD, P) [is filled from](js-walk-language.rofl.md#src) a node C.

`by_caller`(C, X) if [`by_field`](#by_field)(C, X), and some class [keeps](js-walk-language.rofl.md#kept) some key and C.

