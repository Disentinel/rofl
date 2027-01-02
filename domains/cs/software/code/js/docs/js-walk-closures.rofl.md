---
world: js-walk-closures
books: code, flow, tree, value, walk
default: walk
---

# js-walk-closures

> js-walk-closures.rofl — THE SCOPE OF A FUNCTION BORN IN ANOTHER, and what a function handed over is handed on to. A part of the walk (js-walk.rofl says what a job is).

> THE SCOPE OF A FUNCTION BORN IN ANOTHER: what it gives back may hang on a parameter or on `this` of the function
> around it. Born for the call C (its frame), it takes them from C; with no frame, from every call.

Reads:

- from js-answers, in the effect: [by_class](js-answers.rofl.md#by_class)
- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [export_member](js-callgraph.rofl.md#export_member), [fn_node](js-callgraph.rofl.md#fn_node), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [handed_in](js-callgraph.rofl.md#handed_in), [last_arg](js-callgraph.rofl.md#last_arg), [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [ends_in](js-concurrency.rofl.md#ends_in), [turned](js-concurrency.rofl.md#turned)
- from js-controlflow, in the code: [guarded](js-controlflow.rofl.md#guarded)
- from js-dataflow, in the code: [given_out](js-dataflow.rofl.md#given_out), [param_rest](js-dataflow.rofl.md#param_rest), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [decl_value](js-dataflow.rofl.md#decl_value), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [node_of](js-dataflow.rofl.md#node_of), [own_key](js-dataflow.rofl.md#own_key), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [part_of](js-dataflow.rofl.md#part_of)
- from js-errors, in the error: [lets_out](js-errors.rofl.md#lets_out)
- from js-fields, in the field: [handed_at](js-fields.rofl.md#handed_at)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [result](js-jsx.rofl.md#result), [runs_plain](js-jsx.rofl.md#runs_plain)
- from js-libraries: [jobs](js-libraries.rofl.md#jobs)
- from js-named-calls: [bound_so](js-named-calls.rofl.md#bound_so), [by_ctor](js-named-calls.rofl.md#by_ctor), [by_maker](js-named-calls.rofl.md#by_maker), [getter](js-named-calls.rofl.md#getter), [gives_fn](js-named-calls.rofl.md#gives_fn), [gives_written](js-named-calls.rofl.md#gives_written), [handed_far](js-named-calls.rofl.md#handed_far), [invokes](js-named-calls.rofl.md#invokes), [made_as_this](js-named-calls.rofl.md#made_as_this), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in), [run_afar](js-named-calls.rofl.md#run_afar), [twin_of](js-named-calls.rofl.md#twin_of), [wrapper](js-named-calls.rofl.md#wrapper), [wraps_fn](js-named-calls.rofl.md#wraps_fn)
- from js-prototypes: [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at)
- from js-text: [elof](js-text.rofl.md#elof), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [rest](js-text.rofl.md#rest), [this_of](js-text.rofl.md#this_of), [x_pdef](js-text.rofl.md#x_pdef)
- from js-walk-arms: [is_arg](js-walk-arms.rofl.md#is_arg), [socket](js-walk-arms.rofl.md#socket)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said), [class_by_call](js-walk-derived.rofl.md#class_by_call), [named_call](js-walk-derived.rofl.md#named_call)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-language: [framed](js-walk-language.rofl.md#framed), [keyed_by](js-walk-language.rofl.md#keyed_by), [src](js-walk-language.rofl.md#src)
- from js-walk-objects: [of_scope](js-walk-objects.rofl.md#of_scope)
- from js-walk-origins: [handed_as](js-walk-origins.rofl.md#handed_as), [known_step](js-walk-origins.rofl.md#known_step)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few)
- from js-walk-sources: [from_call](js-walk-sources.rofl.md#from_call), [inner](js-walk-sources.rofl.md#inner), [of_param_k](js-walk-sources.rofl.md#of_param_k), [via](js-walk-sources.rofl.md#via)
- from js-walk-tables: [nothing_said](js-walk-tables.rofl.md#nothing_said)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="decl"></a>`decl`
  - <a id="ref"></a>`ref`
  - <a id="spread_args"></a>`spread_args`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

<a id="captures"></a>`captures`(B, F, I, `run`, N) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
  - F differs from B;
  - unless [`handed_as`](js-walk-origins.rofl.md#handed_as)(B, N).

`captures`(B, F, I, call(K), X) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - K [is asked for](js-jsx.rofl.md#known);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B;
  - unless [`by_ctor`](js-named-calls.rofl.md#by_ctor)(E).

`captures`(B, F, I, read(K), X) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`of_param_k`](js-walk-sources.rofl.md#of_param_k)(E, X, K, F, I);
  - F differs from B.

`captures`(B, F, I, `it`, E) if all of:
  - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - F differs from B.

<a id="captures_this"></a>`captures_this`(B, CD, X) either:

1. if all of:
   - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - B [is a function](js-text.rofl.md#is_fn);
   - X is call(K);
   - unless [`by_ctor`](js-named-calls.rofl.md#by_ctor)(E);
   - unless B [is a member of a class](js-prototypes.rofl.md#member_fn);
2. if all of:
   - ret(B) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk;
   - B [is a function](js-text.rofl.md#is_fn);
   - X is read(K);
   - unless B [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="onward"></a>`onward`(Y, W, E) either:

1. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
   - [`captures`](#captures)(B, F, I, W, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - C [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - E is fm(B, C);
   - unless Y [is the this of some class](js-walk-objects.rofl.md#of_scope);
2. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `none` and some job;
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `none`);
3. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `top` and some job;
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `top`);
4. if all of:
   - B [is asked with no call at hand](#loose) some job;
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `loose`);
5. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
   - [`captures_this`](#captures_this)(B, something, W);
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
   - E is fm(B, C);
   - unless Y [is the this of some class](js-walk-objects.rofl.md#of_scope).

<a id="free_this"></a>`free_this`(CD, W, E) either:

1. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
   - R [is the this of some class](js-walk-objects.rofl.md#of_scope);
   - E is fm(B, C);
2. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `none` and some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `none`);
3. if all of:
   - B [is asked in its frame](js-walk-language.rofl.md#framed) `top` and some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `top`);
4. if all of:
   - B [is asked with no call at hand](#loose) some job;
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `loose`).

`need`(N, K, E) either:

1. if [`free_this`](#free_this)(CD, call(K), J), N is any(CD), and E is back(J);
2. if [`free_this`](#free_this)(CD, read(K), E) and N is any(CD).

> (`this.ensure(cb)`, where `ensure(f) { f(this) }`: the object itself)

Any(CD) asks of the object J if [`free_this`](#free_this)(CD, `it`, T) and a job T [hands on](js-libraries.rofl.md#jobs) J.

`lands`(X, T), in the walk if [`onward`](#onward)(X, `it`, T).

> so what is done with the result is done to the argument of the same call

<a id="hangs"></a>`hangs`(C, X, W) if all of:
  - [`via`](js-walk-sources.rofl.md#via)(F, I, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(C);
  - unless [`named_call`](js-walk-derived.rofl.md#named_call)(C, F, something).

> `if (x) f = () => ..; return f()`: the parameter is written there too, and what is put in its place answers beside the argument
> (a default, `f = () => ..` in the head, only where nothing is handed, js-walk-language.rofl)

`hangs`(C, S, W) if all of:
  - [`instead`](#instead)(F, S, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(C);
  - unless [`named_call`](js-walk-derived.rofl.md#named_call)(C, F, something).

`onward`(S, W, fm(B, C)) if all of:
  - B [is asked in its frame](js-walk-language.rofl.md#framed) C and some job;
  - [`captures`](#captures)(B, F, something, W, X);
  - [`stands_for_arg`](#stands_for_arg)(X, F, S);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

<a id="instead"></a>`instead`(F, S, Y) either:

1. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`stands_for_arg`](#stands_for_arg)(N, F, S);
   - Y is `run`;
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - K [is asked for](js-jsx.rofl.md#known);
   - [`stands_for_arg`](#stands_for_arg)(X, F, S);
   - Y is call(K).

<a id="stands_for_arg"></a>`stands_for_arg`(X, F, S) either:

1. if all of:
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
   - a node X [is the value of](js-bundles.rofl.md#takes) a node S;
   - unless [`in_param`](#in_param)(S, F);
   - unless [`a_default`](#a_default)(S);
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`stands_for_arg`](#stands_for_arg)(Y, F, S).

<a id="a_default"></a>`a_default`(D) if [`x_pdef`](js-text.rofl.md#x_pdef)(something, something, D).

`onward`(X, W, N) either:

1. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - a node C [is asked something](js-walk-effects.rofl.md#busy);
   - N is to(C);
   - unless a node X [is the this of some class](js-walk-objects.rofl.md#of_scope);
2. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - key(X, K) [comes from the call](js-walk-sources.rofl.md#from_call) C;
   - [`keyed`](js-text.rofl.md#keyed)(key(X, K), something);
   - N is ks(X, K);
   - unless a node X [is the this of some class](js-walk-objects.rofl.md#of_scope);
3. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - ret(F) [comes from the call](js-walk-sources.rofl.md#from_call) C;
   - C [is asked within](js-walk-sources.rofl.md#inner) some frame and some job;
   - N is fr(C);
   - unless a node X [is the this of some class](js-walk-objects.rofl.md#of_scope);
   - unless [`in_param`](#in_param)(X, F).

`in_param` of A and B is read through its rules and never stored.

<a id="in_param"></a>`in_param`(X, F) if [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

A node X is asked a job N either:

1. if [`onward`](#onward)(X, `run`, J) and N is back(J);
2. if [`onward`](#onward)(X, call(K), J) and N is at(K, back(J));
3. if [`onward`](#onward)(X, read(K), J) and N is at(K, J);
4. if [`onward`](#onward)(X, read(K), J), `int` is type_of(K), and N is at(nth(K), J).

<a id="loose_t"></a>`loose_t`(F, T) if [`run_for`](#run_for)(F, T).

<a id="run_for"></a>`run_for`(F, T) if a node F [is asked](js-bundles.rofl.md#does) back(T) and F [is a function](js-text.rofl.md#is_fn).

<a id="loose"></a>F is asked with no call at hand J if [`does_few`](js-walk-questions.rofl.md#does_few)(F, J) and F [is a getter](js-named-calls.rofl.md#getter).

> THE OTHER HALF OF A CLOSURE: what it hands on. `map(fn) { return derived(() => fn(this.get())) }`: the function that `fn`
> is was handed at a call X of `map`, so the argument beside it is worked out for the same X: `this` is what X is made on,
> a parameter of `map` is X's argument. `cp(F, I)`: all that is asked of the parameter I of F.

<a id="inner_call"></a>An invocation runs the parameter of M at an index J if it [calls what is at](js-jsx.rofl.md#callee) a node N and [`as_param`](#as_param)(N, M, J).

> (`wrapAsync(fn)`, which gives back fn itself or one made of it, is still what was handed)

<a id="as_param"></a>`as_param`(Y, M, J) if [`is_param`](js-dataflow.rofl.md#is_param)(Y, M, J) in the walk.

`as_param`(Y, M, J) if [`gives_same`](#gives_same)(Y, X) and [`as_param`](#as_param)(X, M, J).

`as_param`(N, M, J) if all of:
  - a node N [is the value of](js-bundles.rofl.md#takes) a node Y;
  - [`gives_same`](#gives_same)(Y, X);
  - [`as_param`](#as_param)(X, M, J).

<a id="gives_same"></a>`gives_same`(Y, X) if all of:
  - a call Y [resolves to](js-callgraph.rofl.md#resolves) H;
  - [`gives_written`](js-named-calls.rofl.md#gives_written)(H, E);
  - [`param`](js-named-calls.rofl.md#param)(E, H, I);
  - [`guarded`](js-controlflow.rofl.md#guarded)(E) in the walk;
  - Y [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

> another object of the class of `this` is not `this`: what hangs on it does not hang on the call around

<a id="hung"></a>`hung`(C, I, E) if an invocation C [runs the parameter](#inner_call) of some function at some index and C [gets](js-jsx.rofl.md#arg) at an index I a node E.

`hung`(C, I, X) if all of:
  - [`hung`](#hung)(C, I, E);
  - a node E [is the value of](js-bundles.rofl.md#takes) a node X;
  - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
  - unless [`twin_of`](js-named-calls.rofl.md#twin_of)(E, something).

<a id="hangs_in"></a>`hangs_in`(C, I, M, L, Y, E) either:

1. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - [`param`](js-named-calls.rofl.md#param)(E, M, L);
   - Y is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, L) in the walk;
   - Y is `run`;
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is call(K);
   - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
4. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(K);
5. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - E [is an element of](js-text.rofl.md#elof) a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(`each`);
6. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - [`by_hand`](#by_hand)(E, M, L);
   - Y is read(`each`).

<a id="hangs_on"></a>`hangs_on`(C, I, M, L, W, E) if [`hangs_in`](#hangs_in)(C, I, M, L, W, E).

> `const once = (make, arg) => make(() => arg)`, `once((get) => .. get() .., fn)`: what `get()` gives is the argument beside the function
> it stands in, of the same call of `once`.   beside_fn(X, X0, C, I, M): X is such a call, X0 the call of `once`, C in M hands it its function at I

<a id="beside_fn"></a>`beside_fn`(X, X0, C, I, M) if all of:
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
  - [`handed_in`](js-callgraph.rofl.md#handed_in)(X0, M, J, F) in the walk;
  - an invocation C [runs the parameter](#inner_call) of M at an index J;
  - unless [`lets_out`](js-errors.rofl.md#lets_out)(M, J) in the walk.

<a id="given_beside"></a>`given_beside`(X, Y) if all of:
  - [`beside_fn`](#beside_fn)(X, X0, C, I, M);
  - [`lends_arg`](#lends_arg)(C, I, M, L);
  - an invocation X0 [gets](js-jsx.rofl.md#arg) at an index L a node Y;
  - unless [`given_unlike`](#given_unlike)(X).

<a id="lends_arg"></a>`lends_arg`(C, I, M, L) if all of:
  - [`arg_is_fn`](#arg_is_fn)(C, I, M, E);
  - [`gives_written`](js-named-calls.rofl.md#gives_written)(E, V);
  - [`as_param`](#as_param)(V, M, L).

<a id="given_unlike"></a>`given_unlike`(X) either:

1. if [`beside_fn`](#beside_fn)(X, something, C, I, something), unless [`lends_arg`](#lends_arg)(C, I, something, something);
2. if all of:
   - [`beside_fn`](#beside_fn)(X, something, C, I, M);
   - [`arg_is_fn`](#arg_is_fn)(C, I, M, E);
   - [`gives_written`](js-named-calls.rofl.md#gives_written)(E, V);
   - unless [`as_param`](#as_param)(V, M, something);
   - unless [`nothing_said`](js-walk-tables.rofl.md#nothing_said)(V);
   - unless [`goes_on_to`](#goes_on_to)(V).

<a id="arg_is_fn"></a>`arg_is_fn`(C, I, M, E) if all of:
  - an invocation C [runs the parameter](#inner_call) of M at some index;
  - C [gets](js-jsx.rofl.md#arg) at an index I a node E;
  - E [is a function](js-text.rofl.md#is_fn).

`goes_on_to` of A is read through its rules and never stored.

<a id="goes_on_to"></a>`goes_on_to`(V) if a node V [is the value of](js-bundles.rofl.md#takes) some node.

<a id="by_path"></a>`by_path`(X) if [`given_beside`](#given_beside)(X, something).

A node Y is asked a job J either:

1. if [`given_beside`](#given_beside)(X, Y) and an invocation X [is asked of its result](js-jsx.rofl.md#result) J;
2. if [`given_beside`](#given_beside)(X, Y), and a node X [is asked within](js-walk-sources.rofl.md#inner) some frame and J.

> AN ITERATOR MADE BY HAND: `const next = iterator(xs); const el = next(); f(el.value)`, where `iterator(xs) { return () => ({ value: xs[++i] }) }`:
> what lies under `value` is an element of xs.   steps_over(H, I, K): H gives back a function whose results hold an element of H's I under K

<a id="by_hand"></a>`by_hand`(E, M, L) if all of:
  - a node E [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - X [is the value of](js-bundles.rofl.md#takes) a node D;
  - D [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [is the value of](js-bundles.rofl.md#takes) a node T;
  - T [resolves to](js-callgraph.rofl.md#resolves) H;
  - [`steps_over`](#steps_over)(H, I, K);
  - T [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - [`is_param`](js-dataflow.rofl.md#is_param)(Y, M, L) in the walk.

<a id="steps_over"></a>`steps_over`(H, I, K) either:

1. if all of:
   - [`gives_fn`](js-named-calls.rofl.md#gives_fn)(H, R);
   - [`gives_written`](js-named-calls.rofl.md#gives_written)(R, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - a node V [is an element of](js-text.rofl.md#elof) a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, H, I) in the walk;
2. if all of:
   - [`gives_written`](js-named-calls.rofl.md#gives_written)(H, D);
   - a call D [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`steps_over`](#steps_over)(G, J, K);
   - D [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J;
   - [`is_param`](js-dataflow.rofl.md#is_param)(Y, H, I) in the walk.

> `wrapped(v, f) { return run(v, (z) => f(z)) }`: z is what `run` hands the function written there, and that hangs on the same call of
> `wrapped`, where `run` does nothing with that function but call it, each time with what came beside it

`hangs_on`(C, I, M, L, W, E) if all of:
  - [`hung`](#hung)(C, I, E);
  - an invocation C [runs the parameter](#inner_call) of M at some index;
  - [`param`](js-named-calls.rofl.md#param)(E, G, K);
  - [`handed_in`](js-callgraph.rofl.md#handed_in)(Y, H, J, G) in the walk;
  - [`inside`](#inside)(M, Y);
  - [`beside_it`](#beside_it)(H, J, K, N, W);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index N a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk.

`handed_in`(Y, H, J, G), in the walk either:

1. if all of:
   - an invocation Y [gets](js-jsx.rofl.md#arg) at an index J a node G;
   - G [is a function](js-text.rofl.md#is_fn);
   - Y [resolves to](js-callgraph.rofl.md#resolves) H;
2. if all of:
   - an invocation Y [gets](js-jsx.rofl.md#arg) at an index J a node G;
   - G [is a function](js-text.rofl.md#is_fn);
   - Y [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) K and H;
   - H [is a function](js-text.rofl.md#is_fn);
   - unless [`below_too`](#below_too)(CD, K).

<a id="below_too"></a>`below_too`(CD, K) if all of:
  - a class CD [holds for its objects](js-prototypes.rofl.md#field) K and some node;
  - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) CD;
  - B differs from CD;
  - B [holds for its objects](js-prototypes.rofl.md#field) K and some node.

<a id="beside_it"></a>`beside_it`(H, J, K, N, W) if all of:
  - an invocation C [runs the parameter](#inner_call) of H at an index J;
  - [`hangs_in`](#hangs_in)(C, K, H, N, W, something);
  - unless [`lets_out`](js-errors.rofl.md#lets_out)(H, J) in the walk;
  - unless [`else_with`](#else_with)(H, J, K).

<a id="else_with"></a>`else_with`(H, J, K) if all of:
  - [`hung_place`](#hung_place)(H, J, K);
  - an invocation C [runs the parameter](#inner_call) of H at an index J;
  - unless [`hangs_at`](#hangs_at)(C, K).

<a id="hung_place"></a>`hung_place`(H, J, K) if an invocation C [runs the parameter](#inner_call) of H at an index J and [`hangs_at`](#hangs_at)(C, K).

<a id="hangs_at"></a>`hangs_at`(C, K) if [`hangs_in`](#hangs_in)(C, K, something, something, something, something).

`lets_out`(H, J), in the walk if all of:
  - [`handed_in`](js-callgraph.rofl.md#handed_in)(something, H, J, something) in the walk;
  - H [takes](js-dataflow.rofl.md#param_of) P at an index J;
  - H [uses](js-dataflow.rofl.md#param_use) P at a node N;
  - unless [`callee`](js-jsx.rofl.md#callee)(something, N) in the value;
  - unless [`param`](js-named-calls.rofl.md#param)(H, J, N) in the value.

<a id="hangs_this"></a>`hangs_this`(C, I, M, X) either:

1. if all of:
   - [`hung`](#hung)(C, I, T);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - a node T [is the this of](js-text.rofl.md#this_of) M;
   - X is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) M;
   - X is call(K);
   - unless [`made_as_this`](js-named-calls.rofl.md#made_as_this)(E, something);
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - an invocation C [runs the parameter](#inner_call) of M at some index;
   - a node E [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) M;
   - X is read(K).

> `each(f) { for (const [, e] of this.map) f(e.value) }`: what lies in the map of the very object `each` is called on

`hangs_this`(C, I, M, read(K)) if all of:
  - [`hung`](#hung)(C, I, E);
  - an invocation C [runs the parameter](#inner_call) of M at some index;
  - [`in_member`](#in_member)(M, CD);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk.

<a id="in_member"></a>`in_member`(M, CD) if a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M, and M [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="framed_arg"></a>`framed_arg`(C, I) either:

1. if [`hangs_on`](#hangs_on)(C, I, something, something, something, something);
2. if [`hangs_this`](#hangs_this)(C, I, something, something).

> `cloneAndChange(o, fn) { return _clone(o, fn) }`: the function goes on to the one that runs it, and the value goes beside it.
> `on_to(Y, C, M, G, J)`: call Y in M hands M's own parameter J to G, where C runs it

<a id="cb_of"></a>`cb_of`(C, M, J) either:

1. if an invocation C [runs the parameter](#inner_call) of M at an index J;
2. if [`on_to`](#on_to)(something, C, M, something, J).

<a id="on_to"></a>`on_to`(Y, C, M, G, J) if all of:
  - [`cb_of`](#cb_of)(C, G, L);
  - [`goes_into`](#goes_into)(Y, G);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index L a node X;
  - [`as_param`](#as_param)(X, M, J).

> (what a wrapper made of a function is, `const each = awaitify(plain, 3)`, goes to that function with all it was handed; so does what a
> maker gave back, `limited(n)(xs, f)`)

<a id="goes_into"></a>`goes_into`(Y, G) either:

1. if a call Y [resolves to](js-callgraph.rofl.md#resolves) G;
2. if an invocation Y [calls what is at](js-jsx.rofl.md#callee) a node N and [`wrapped_as`](#wrapped_as)(N, G);
3. if all of:
   - an invocation Y [calls what is at](js-jsx.rofl.md#callee) a node D;
   - D [resolves to](js-callgraph.rofl.md#resolves) H;
   - [`gives_fn`](js-named-calls.rofl.md#gives_fn)(H, G).

<a id="wrapped_as"></a>`wrapped_as`(S, a [function](js-callgraph.rofl.md#fn_node) G) if [`wraps_fn`](js-named-calls.rofl.md#wraps_fn)(S, X) and a node X [holds the node](js-dataflow.rofl.md#node_of) G.

`wrapped_as`(N, G) if a node N [is the value of](js-bundles.rofl.md#takes) a node S and [`wrapped_as`](#wrapped_as)(S, G).

`wrapped_as`(N, G) if [`imp`](js-text.rofl.md#imp)(N, S) and [`wrapped_as`](#wrapped_as)(S, G).

<a id="passes_all"></a>`passes_all`(G) if [`wrapper`](js-named-calls.rofl.md#wrapper)(F, something) and [`gives_fn`](js-named-calls.rofl.md#gives_fn)(F, G).

<a id="beside"></a>`beside`(C, I, M, L, W) either:

1. if [`hangs_on`](#hangs_on)(C, I, M, L, W, something);
2. if [`with_it`](#with_it)(something, C, I, M, something, something, W, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk.

<a id="with_it"></a>`with_it`(Y, C, I, M, G, L, W, X) if all of:
  - [`on_to`](#on_to)(Y, C, M, G, something);
  - [`beside`](#beside)(C, I, G, L, W);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index L a node X.

> `const plain = (f) => (v, i, done) => f(v, done); each(xs, plain(f))`: each hands v to the function plain made, and that hands it to f.
> `hands_made(Y, C, M, J, Q, L, G)`: call Y in M hands Q at L the function G that a maker made of M's parameter J, and C in G runs J

<a id="hands_made"></a>`hands_made`(Y, C, M, J, Q, L, G) if all of:
  - [`hands_turned`](#hands_turned)(Y, L, C, G, X);
  - [`as_param`](#as_param)(X, M, J);
  - [`goes_into`](#goes_into)(Y, Q);
  - [`runs_its`](#runs_its)(Q, L).

<a id="hands_turned"></a>`hands_turned`(Y, L, C, G, X) if [`turned`](js-concurrency.rofl.md#turned)(Z, C, G, X) in the walk and an invocation Y [passes](js-dataflow.rofl.md#arg_at) a node Z at an index L.

`turned`(Y, C, G, X), in the walk if all of:
  - an invocation C [runs the parameter](#inner_call) of H at an index I;
  - [`gives_fn`](js-named-calls.rofl.md#gives_fn)(H, G);
  - [`inside`](#inside)(G, C);
  - a call Y [resolves to](js-callgraph.rofl.md#resolves) H;
  - Y [passes](js-dataflow.rofl.md#arg_at) a node X at I.

<a id="runs_its"></a>`runs_its`(Q, L) if [`cb_of`](#cb_of)(something, Q, L).

`cb_of`(C, M, J) if [`hands_made`](#hands_made)(something, C, M, J, something, something, something).

> (C hands on at I what B in Q handed G at K)

<a id="passed_by"></a>`passed_by`(Y, C, I, M, B, K, Q) if all of:
  - [`hands_made`](#hands_made)(Y, C, M, something, Q, L, G);
  - [`cb_of`](#cb_of)(B, Q, L);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node V;
  - [`param`](js-named-calls.rofl.md#param)(V, G, K).

`beside`(C, I, M, N, W) if all of:
  - [`passed_by`](#passed_by)(Y, C, I, M, B, K, Q);
  - [`beside`](#beside)(B, K, Q, L, W);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index L a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, N) in the walk.

`framed_arg`(C, I) if [`passed_by`](#passed_by)(something, C, I, something, B, K, something) and [`framed_arg`](#framed_arg)(B, K).

<a id="astray"></a>`astray`(C, I, M) if [`passed_by`](#passed_by)(something, C, I, M, B, K, Q) and [`astray`](#astray)(B, K, Q).

`onward`(V, `it`, cp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, something, M);
  - [`passed_by`](#passed_by)(something, C, I, M, B, K, something);
  - an invocation B [gets](js-jsx.rofl.md#arg) at an index K a node V;
  - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
  - unless [`framed_arg`](#framed_arg)(B, K).

> G calls itself for each element of the same value: what fn does to the value it does to all inside it

<a id="again"></a>`again`(Y, C, I, G, L) if [`with_it`](#with_it)(Y, C, I, G, G, L, `it`, X) and [`part_of`](js-dataflow.rofl.md#part_of)(X, G, L) in the walk.

<a id="deep"></a>`deep`(C, I, G, L) if [`again`](#again)(something, C, I, G, L).

`deep`(C, I, M, N) if all of:
  - [`on_to`](#on_to)(Y, C, M, G, something);
  - [`deep`](#deep)(C, I, G, L);
  - an invocation Y [gets](js-jsx.rofl.md#arg) at an index L a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, N) in the walk.

<a id="goes_beside"></a>`goes_beside`(Y, C, I) if [`with_it`](#with_it)(Y, C, I, M, something, something, something, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, something) in the walk.

`goes_beside`(Y, C, I) if [`again`](#again)(Y, C, I, something, something).

`goes_beside`(X, C, I) if all of:
  - [`passed_by`](#passed_by)(Y, C, I, something, something, something, something);
  - an invocation Y [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`turned`](js-concurrency.rofl.md#turned)(X, C, something, something) in the walk.

> a value of M's own handed beside the function belongs to no call of M: there the argument stays with the function

`astray`(C, I, M) either:

1. if all of:
   - [`on_to`](#on_to)(Y, C, M, something, something);
   - [`framed_arg`](#framed_arg)(C, I);
   - unless [`goes_beside`](#goes_beside)(Y, C, I);
2. if [`on_to`](#on_to)(something, C, M, G, something) and [`astray`](#astray)(C, I, G).

<a id="covers"></a>`covers`(C, I, M) either:

1. if [`beside`](#beside)(C, I, M, something, something), unless [`astray`](#astray)(C, I, M);
2. if [`hangs_this`](#hangs_this)(C, I, M, something), unless [`astray`](#astray)(C, I, M).

`handed_at`(F, X), in the walk if an invocation X [gets](js-jsx.rofl.md#arg) at some index a node F and F [is a function](js-text.rofl.md#is_fn).

> ...and one with a name that is only ever handed over: `const see = (x) => ..; run('a', see)`

`handed_at`(F, X), in the walk if all of:
  - [`hand_only`](#hand_only)(F);
  - [`hand_read`](#hand_read)(Y, F);
  - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at some index.

<a id="hand_only"></a>`hand_only`(F) if all of:
  - [`hand_read`](#hand_read)(X, F);
  - [`is_arg`](js-walk-arms.rofl.md#is_arg)(X);
  - unless [`used_else`](#used_else)(F);
  - unless [`given_out`](js-dataflow.rofl.md#given_out)(F) in the walk.

<a id="hand_read"></a>`hand_read`(U, F) either:

1. if all of:
   - [`decl`](#decl)(D, `const`);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node F;
   - F [is a function](js-text.rofl.md#is_fn);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`ref`](#ref)(U, something);
2. if all of:
   - U [sees the declaration](js-dataflow.rofl.md#sees_decl) F;
   - F [is a function](js-text.rofl.md#is_fn);
   - [`ref`](#ref)(U, something).

<a id="used_else"></a>`used_else`(F) if [`hand_read`](#hand_read)(U, F), unless [`is_arg`](js-walk-arms.rofl.md#is_arg)(U).

`given_out`(F), in the walk either:

1. if [`hand_read`](#hand_read)(something, F) and [`export_member`](js-callgraph.rofl.md#export_member)(something, something, F);
2. if all of:
   - [`hand_read`](#hand_read)(something, F);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) F;
   - [`export_member`](js-callgraph.rofl.md#export_member)(something, something, D).

<a id="one_site"></a>`one_site`(F) if [`handed_at`](js-fields.rofl.md#handed_at)(F, something) in the walk.

<a id="runs_any"></a>`runs_any`(X, G) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(X, G) in the walk, unless [`passes_all`](#passes_all)(G);
2. if [`runs`](js-callgraph.rofl.md#runs)(wr(X), G) in the walk.

<a id="for_call"></a>`for_call`(C, I, F, X, M) if all of:
  - [`covers`](#covers)(C, I, M);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`handed_at`](js-fields.rofl.md#handed_at)(F, X) in the walk;
  - [`runs_any`](#runs_any)(X, M).

`handed_by`(F, I, X) either:

1. if all of:
   - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - unless [`framed_arg`](#framed_arg)(C, I);
   - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I);
   - unless [`by_maker`](js-named-calls.rofl.md#by_maker)(C, I, F);
   - unless [`by_class`](js-answers.rofl.md#by_class)(C, F, I) in the walk;
   - unless [`known_step`](js-walk-origins.rofl.md#known_step)(C, I, F);
2. if [`handed_far`](js-named-calls.rofl.md#handed_far)(F, I, X).

> `task(...args, done)`, `args.push(done); task.apply(this, args)`: handed over after a list of unknown length, done is what
> task has last

`handed_far`(F, I, X) if all of:
  - [`after_list`](#after_list)(C, X);
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
  - [`last_param`](#last_param)(F, I).

`lands`(X, T), in the walk if all of:
  - [`rest`](js-text.rofl.md#rest)(U, F, something);
  - a node U [is asked](js-bundles.rofl.md#does) at(`each`, T);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`after_list`](#after_list)(C, X).

<a id="last_param"></a>`last_param`(F, I) if all of:
  - F [takes](js-dataflow.rofl.md#param_of) some name at an index I;
  - an index J is I + 1;
  - unless F [takes](js-dataflow.rofl.md#param_of) some name at J;
  - unless [`has_rest`](#has_rest)(F).

<a id="has_rest"></a>`has_rest`(F) if F [has the rest parameter](js-dataflow.rofl.md#param_rest) at some index some node and some name.

<a id="after_list"></a>`after_list`(C, X) either:

1. if all of:
   - [`after_spread`](js-dataflow.rofl.md#after_spread)(C, I) in the code;
   - an invocation C [is given](js-structure.rofl.md#argument_at) at an index I a node X;
   - an index N is I + 1;
   - unless C [is given](js-structure.rofl.md#argument_at) at N some node;
   - unless [`spread_args`](#spread_args)(C, I, something);
2. if all of:
   - [`spread_args`](#spread_args)(C, something, L);
   - [`ends_in`](js-concurrency.rofl.md#ends_in)(L, X) in the walk;
   - unless [`after_spread_any`](#after_spread_any)(C);
3. if all of:
   - an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by "apply";
   - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
   - [`ends_in`](js-concurrency.rofl.md#ends_in)(L, X) in the walk.

<a id="after_spread_any"></a>`after_spread_any`(C) if [`after_spread`](js-dataflow.rofl.md#after_spread)(C, something) in the code.

`ends_in`(L, X), in the walk either:

1. if all of:
   - an invocation L [calls a member](js-callgraph.rofl.md#member_call) of some node "concat";
   - [`last_arg`](js-callgraph.rofl.md#last_arg)(L, X);
   - X is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`reads_param`](#reads_param)(L, F, N);
   - [`reads_param`](#reads_param)(R, F, N);
   - [`put_in`](js-named-calls.rofl.md#put_in)(R, X);
   - X is a [function](js-callgraph.rofl.md#fn_node).

<a id="reads_param"></a>`reads_param`(L, F, N) if F [uses](js-dataflow.rofl.md#param_use) N at a node L.

`handed_far`(F, I, X) if all of:
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, F);
  - [`far_arg`](#far_arg)(C, F, I, X);
  - unless [`bound_so`](js-named-calls.rofl.md#bound_so)(F, I).

<a id="far_arg"></a>`far_arg`(C, F, I, Y) either:

1. if [`run_afar`](js-named-calls.rofl.md#run_afar)(C, F, I, Y), unless [`one_site`](#one_site)(F);
2. if all of:
   - [`run_afar`](js-named-calls.rofl.md#run_afar)(C, F, I, Y);
   - [`handed_at`](js-fields.rofl.md#handed_at)(F, X) in the walk;
   - [`runs_any`](#runs_any)(X, G);
   - [`brings_to`](#brings_to)(G, C);
   - unless [`covers`](#covers)(C, I, G);
3. if all of:
   - [`run_afar`](js-named-calls.rofl.md#run_afar)(C, F, I, Y);
   - [`handed_at`](js-fields.rofl.md#handed_at)(F, X) in the walk;
   - [`runs_any`](#runs_any)(X, G);
   - unless [`runs_handed`](#runs_handed)(G).

> (a function known to run what it is handed at other calls than C is not why F came to C)

<a id="brings_to"></a>`brings_to`(G, C) if [`cb_of`](#cb_of)(C, G, something).

<a id="runs_handed"></a>`runs_handed`(G) if [`cb_of`](#cb_of)(something, G, something).

`run_afar`(C, F, I, X) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`framed_arg`](#framed_arg)(C, I);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

`onward`(Y, W, E) either:

1. if all of:
   - [`for_call`](#for_call)(C, I, F, X, M);
   - [`beside`](#beside)(C, I, M, L, W);
   - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index L a node Y;
   - E is cp(F, I);
   - unless Y [is the this of some class](js-walk-objects.rofl.md#of_scope);
2. if all of:
   - [`for_call`](#for_call)(C, I, F, X, M);
   - [`hangs_this`](#hangs_this)(C, I, M, W);
   - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
   - E is cp(F, I);
   - unless Y [is the this of some class](js-walk-objects.rofl.md#of_scope).

`free_this`(CD, W, cp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, X, M);
  - [`hangs_this`](#hangs_this)(C, I, M, W);
  - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
  - R [is the this of the class](js-prototypes.rofl.md#in_class) CD.

Cp(F, an index I) hands on a job J if F [is asked of its argument](js-walk-arms.rofl.md#socket) at I J and [`one_site`](#one_site)(F).

<a id="plain_t"></a>`plain_t`(cp(F, I)) if cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job.

> `dp(F, I)`: the same done to an element, and to each element inside it

`onward`(Y, read(`each`), dp(F, I)) if all of:
  - [`for_call`](#for_call)(C, I, F, X, M);
  - [`deep`](#deep)(C, I, M, L);
  - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
  - an invocation X [gets](js-jsx.rofl.md#arg) at an index L a node Y;
  - unless Y [is the this of some class](js-walk-objects.rofl.md#of_scope).

<a id="deep_fn"></a>`deep_fn`(F, I) if [`for_call`](#for_call)(C, I, F, something, M) and [`deep`](#deep)(C, I, M, something).

A job N hands on a job J either:

1. if [`deep_fn`](#deep_fn)(F, I), cp(F, I) [hands on](js-libraries.rofl.md#jobs) J, and N is dp(F, I);
2. if all of:
   - [`deep_fn`](#deep_fn)(F, I);
   - cp(F, I) [hands on](js-libraries.rofl.md#jobs) some job;
   - N is dp(F, I);
   - J is at(`each`, dp(F, I)).

`plain_t`(dp(F, I)) if dp(F, I) [hands on](js-libraries.rofl.md#jobs) some job.

> A MAP PUT INTO AND READ BY A KEY THE CALL SAYS: `add(k, v) { table.set(k, v) }`, `find(k) { return table.get(k) }`: `find('p')` gives
> what a call of `add` said 'p' for

<a id="map_puts"></a>`map_puts`(F, J, I, M) if all of:
  - [`keyed_by`](js-walk-language.rofl.md#keyed_by)(C, X, `put`, Y);
  - [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, J) in the walk;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) M.

<a id="map_reads"></a>`map_reads`(F, J, M) if all of:
  - [`keyed_by`](js-walk-language.rofl.md#keyed_by)(C, X, `get`, Y);
  - [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, J) in the walk;
  - [`gives_written`](js-named-calls.rofl.md#gives_written)(F, C);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) M.

<a id="under_word"></a>`under_word`(M, K, V) if all of:
  - [`map_puts`](#map_puts)(F, J, I, M);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node X;
  - X [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - C [gets](js-jsx.rofl.md#arg) at an index I a node V.

`lands`(V, rs(C)), in the walk if [`asks_word`](#asks_word)(C, M, K) and [`under_word`](#under_word)(M, K, V).

<a id="asks_word"></a>`asks_word`(C, M, K) if all of:
  - [`asks_map`](#asks_map)(C, J, M);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node X;
  - X [holds the literal](js-dataflow.rofl.md#lit_of) K.

<a id="asks_map"></a>`asks_map`(C, J, M) if [`map_reads`](#map_reads)(F, J, M) and [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

Rs(an invocation C) hands on a job T if all of:
  - [`map_reads`](#map_reads)(F, something, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - C [is asked of its result](js-jsx.rofl.md#result) T.

