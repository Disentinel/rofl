---
world: js-walk-throws
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-throws

> WHERE A THROW ENDS. A promise is a value: the place that waits for it (`await p`) walks back to where the promise is
> born, over the same steps as any use, through fields, arguments and results. `wait(A)`: A waits for it; `hrun(M, I)`: the
> host runs it as argument I of the call M.
> A handler of the promise itself, `p.catch(h)` or `p.then(f, h)`, waits for it as `await` does and is where the rejection
> ends: `ends_at(A, N)` says where what A waits for goes, A itself being such a handler or a promise nobody took.

Reads:

- from js-answers, in the code: [given_fn](js-answers.rofl.md#given_fn)
- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be)
- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [handed_fn](js-callgraph.rofl.md#handed_fn)
- from js-dataflow, in the code: [logic_op](js-dataflow.rofl.md#logic_op)
- from js-dataflow, in the flow: [is_param](js-dataflow.rofl.md#is_param), [tried](js-dataflow.rofl.md#tried)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-fields, in the field: [handed_at](js-fields.rofl.md#handed_at), [passes](js-fields.rofl.md#passes)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [pkg_draws](js-jsx.rofl.md#pkg_draws)
- from js-libraries: [born_by_host](js-libraries.rofl.md#born_by_host), [jobs](js-libraries.rofl.md#jobs), [rd_t](js-libraries.rofl.md#rd_t), [same](js-libraries.rofl.md#same), [x_cb](js-libraries.rofl.md#x_cb)
- from js-named-calls: [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class)
- from js-taint, in the taint: [comes](js-taint.rofl.md#comes), [hands_fn](js-taint.rofl.md#hands_fn), [written_here](js-taint.rofl.md#written_here)
- from js-taint-checks, in the taint: [says](js-taint-checks.rofl.md#says), [settles](js-taint-checks.rofl.md#settles)
- from js-text: [dropped](js-text.rofl.md#dropped), [hands](js-text.rofl.md#hands), [is_fn](js-text.rofl.md#is_fn), [keyed_set](js-text.rofl.md#keyed_set), [ret](js-text.rofl.md#ret), [setter](js-text.rofl.md#setter), [stored_at](js-text.rofl.md#stored_at), [x_async](js-text.rofl.md#x_async), [x_await](js-text.rofl.md#x_await), [x_catch](js-text.rofl.md#x_catch), [x_comb](js-text.rofl.md#x_comb), [x_exec](js-text.rofl.md#x_exec), [x_fn](js-text.rofl.md#x_fn), [x_gen](js-text.rofl.md#x_gen), [x_iter](js-text.rofl.md#x_iter), [x_nargs](js-text.rofl.md#x_nargs), [x_refuse](js-text.rofl.md#x_refuse), [x_ret](js-text.rofl.md#x_ret), [x_then](js-text.rofl.md#x_then), [x_throw](js-text.rofl.md#x_throw), [x_try](js-text.rofl.md#x_try), [x_use](js-text.rofl.md#x_use)
- from js-types, in the typed: [part](js-types.rofl.md#part)
- from js-walk: [enters](js-walk.rofl.md#enters), [hruns](js-walk.rofl.md#hruns)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives), [param_given](js-walk-effects.rofl.md#param_given), [param_run](js-walk-effects.rofl.md#param_run)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-objects: [out](js-walk-objects.rofl.md#out)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [does_full](js-walk-questions.rofl.md#does_full), [does_tok](js-walk-questions.rofl.md#does_tok), [j_at](js-walk-questions.rofl.md#j_at), [j_full](js-walk-questions.rofl.md#j_full), [j_tok](js-walk-questions.rofl.md#j_tok), [jobs_few](js-walk-questions.rofl.md#jobs_few), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner), [of_own](js-walk-sources.rofl.md#of_own)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- Val(T) is a job of its own if [`val`](#val)(T).

A node X is asked a job N either:

1. if [`x_await`](js-text.rofl.md#x_await)(Y, X) and N is wait(Y);
2. if [`k_catch`](#k_catch)(M), [`x_then`](js-text.rofl.md#x_then)(M, X, something), and N is wait(M).

> WHERE AN ERROR GOES NEXT, one step: `up(N, F)`: what leaves F comes to N, the function around the place that ran it, or
> the try around that place. The whole way is `ends` (js-answers.rofl).

`tried`(X), in the walk if [`x_try`](js-text.rofl.md#x_try)(X, something).

<a id="sync"></a>`sync`(F) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - unless [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
2. if F [stands as a class](js-prototypes.rofl.md#cls).

> `this[key] = v`, the key not known: any setter of the class may be the one run

<a id="sets"></a>`sets`(N, S) if all of:
  - [`keyed_set`](js-text.rofl.md#keyed_set)(N, T);
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - X [holds for its objects](js-prototypes.rofl.md#field) some key and S;
  - [`setter`](js-text.rofl.md#setter)(S).

An invocation gets at 0 a node V if [`keyed_set`](js-text.rofl.md#keyed_set)(it, something) and [`stored_at`](js-text.rofl.md#stored_at)(it, V).

> a generator does nothing where it is called: its body runs where its elements are asked for

A node is asked iter(L) if [`x_iter`](js-text.rofl.md#x_iter)(L, it).

`free`(iter(L)) if [`x_iter`](js-text.rofl.md#x_iter)(L, something).

<a id="iters"></a>`iters`(T) either:

1. if a job T [is a job of its own](js-walk-questions.rofl.md#tok) and T [hands on](js-libraries.rofl.md#jobs) iter(something);
2. if all of:
   - a job T [is a job of its own](js-walk-questions.rofl.md#tok);
   - T [hands on](js-libraries.rofl.md#jobs) a job U;
   - [`iters`](#iters)(U).

<a id="drawn"></a>`drawn`(F, T) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) a job T;
  - [`x_gen`](js-text.rofl.md#x_gen)(F);
  - [`iters`](#iters)(T).

`drawn`(F, U) if all of:
  - [`drawn`](#drawn)(F, T);
  - a job T [hands on](js-libraries.rofl.md#jobs) a job U;
  - [`iters`](#iters)(U).

<a id="born_of"></a>`born_of`(F, L) either:

1. if [`drawn`](#drawn)(F, T) and a job T [hands on](js-libraries.rofl.md#jobs) iter(L);
2. if F [hands out](js-walk-objects.rofl.md#out) iter(L) and [`x_gen`](js-text.rofl.md#x_gen)(F).

<a id="lands_at"></a>`lands_at`(L, T) either:

1. if [`x_iter`](js-text.rofl.md#x_iter)(L, something) and [`x_try`](js-text.rofl.md#x_try)(L, T);
2. if all of:
   - [`x_iter`](js-text.rofl.md#x_iter)(L, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(L, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(L) in the walk.

`comes`(X, F), in the walk either:

1. if all of:
   - [`enters`](js-walk.rofl.md#enters)(X, F);
   - [`sync`](#sync)(F);
   - unless [`pkg_draws`](js-jsx.rofl.md#pkg_draws)(X, something);
2. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(X, I, F);
   - [`sync`](#sync)(F);
   - [`x_cb`](js-libraries.rofl.md#x_cb)(X, I, `at_once`).

<a id="rejects"></a>`rejects`(X, F) either:

1. if [`born_by_host`](js-libraries.rofl.md#born_by_host)(F, X), unless [`lost_in`](#lost_in)(something, F);
2. if all of:
   - [`born_of`](#born_of)(F, X);
   - [`called_oddly`](#called_oddly)(F);
   - unless [`lost_in`](#lost_in)(something, F);
3. if [`born_of`](#born_of)(F, X) and [`x_gen`](js-text.rofl.md#x_gen)(F).

<a id="called_oddly"></a>`called_oddly`(F) either:

1. if all of:
   - [`x_async`](js-text.rofl.md#x_async)(F);
   - [`enters`](js-walk.rofl.md#enters)(C, F);
   - unless an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if [`x_async`](js-text.rofl.md#x_async)(F), unless [`entered`](#entered)(F).

<a id="entered"></a>`entered`(F) either:

1. if [`enters`](js-walk.rofl.md#enters)(something, F);
2. if [`hruns`](js-walk.rofl.md#hruns)(C, something, F) and [`x_then`](js-text.rofl.md#x_then)(C, something, something).

`rejects`(X, T) if [`passed`](#passed)(T, X).

`up`(N, F), in the walk if [`rejects`](#rejects)(X, F) and [`lands_at`](#lands_at)(X, N).

`lands_at`(M, N) either:

1. if [`k_catch`](#k_catch)(M) and N is M;
2. if [`x_await`](js-text.rofl.md#x_await)(M, something) and [`x_try`](js-text.rofl.md#x_try)(M, N);
3. if all of:
   - [`x_await`](js-text.rofl.md#x_await)(M, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(M, N);
   - unless [`tried`](js-dataflow.rofl.md#tried)(M) in the walk.

`up`(T, F), in the walk either:

1. if [`comes`](js-taint.rofl.md#comes)(X, F) in the walk and [`x_try`](js-text.rofl.md#x_try)(X, T);
2. if all of:
   - [`comes`](js-taint.rofl.md#comes)(X, F) in the walk;
   - [`x_fn`](js-text.rofl.md#x_fn)(X, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk;
   - unless [`givers_own`](#givers_own)(X, F).

> WHERE THE REJECTION OF THE PROMISE A CALL GIVES GOES, said of the call: to where the `await` over it stands, to the `.catch` on it, out
> of the `async` function that returns it (`async r() { return g() }` is rejected with what g is, and no try around the `return` takes it),
> to whoever called the plain function that returns it, `back(F)`. `rejects_to(C, N)`. Only a promise the text does not take where it is made
> (kept, handed on, put in a list) is looked for by the walk, by who waits for it: `later(C)`.

<a id="stands_over"></a>`stands_over`(Z, X) if [`x_await`](js-text.rofl.md#x_await)(Z, X).

`stands_over`(M, X) if [`k_catch`](#k_catch)(M) and [`x_then`](js-text.rofl.md#x_then)(M, X, something).

`stands_over`(drop(X), X) if [`dropped`](js-text.rofl.md#dropped)(X), unless [`puts_by`](#puts_by)(X).

`stands_over`(Z, Y) if [`stands_over`](#stands_over)(Z, X) and [`part`](js-types.rofl.md#part)(X, Y) in the walk.

> (`this.p = g();` keeps the promise, and drops none)

`puts_by` of A is read through its rules and never stored.

<a id="puts_by"></a>`puts_by`(X) if [`assign`](#assign)(X, something, something).

`part`(X, Y), in the walk either:

1. if [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
2. if [`gives`](js-walk-effects.rofl.md#gives)(X, Y) in the value;
3. if [`assign`](#assign)(X, something, Y);
4. if X [is a logical operation](js-dataflow.rofl.md#logic_op) by some operator of Y and some node;
5. if [`x_then`](js-text.rofl.md#x_then)(X, Y, something), unless [`k_catch`](#k_catch)(X);
6. if all of:
   - [`x_comb`](js-text.rofl.md#x_comb)(X, something);
   - X [gets](js-jsx.rofl.md#arg) at 0 a node L;
   - [`array`](#array)(L);
   - [`elem`](js-jsx.rofl.md#elem)(L, Y).

<a id="returned"></a>`returned`(F, X) if [`x_ret`](js-text.rofl.md#x_ret)(F, X).

`returned`(F, Y) if [`returned`](#returned)(F, X) and [`part`](js-types.rofl.md#part)(X, Y) in the walk.

<a id="gives_back_its"></a>`gives_back_its`(C, F) if all of:
  - [`returned`](#returned)(F, C);
  - [`could_reject`](#could_reject)(C);
  - [`sync`](#sync)(F);
  - unless [`run_by_host`](#run_by_host)(F).

> (a call that gives a promise: a plain function that returns what a plain function gives has no such way)

<a id="could_reject"></a>`could_reject`(C) either:

1. if [`refuses`](#refuses)(C);
2. if [`x_exec`](js-text.rofl.md#x_exec)(C, something);
3. if [`x_then`](js-text.rofl.md#x_then)(C, something, something);
4. if [`enters`](js-walk.rofl.md#enters)(C, G) and [`may_back`](#may_back)(G);
5. if [`hruns`](js-walk.rofl.md#hruns)(C, something, G) and [`may_back`](#may_back)(G).

<a id="may_back"></a>`may_back`(G) either:

1. if [`x_async`](js-text.rofl.md#x_async)(G);
2. if [`gives_back_its`](#gives_back_its)(something, G).

<a id="run_by_host"></a>`run_by_host`(F) if [`hruns`](js-walk.rofl.md#hruns)(M, something, F), unless [`x_then`](js-text.rofl.md#x_then)(M, something, something).

<a id="rejects_to"></a>`rejects_to`(C, N) either:

1. if [`stands_over`](#stands_over)(X, C) and [`lands_at`](#lands_at)(X, N);
2. if all of:
   - [`returned`](#returned)(N, C);
   - [`x_async`](js-text.rofl.md#x_async)(N);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(N);
3. if [`gives_back_its`](#gives_back_its)(C, F) and N is back(F).

<a id="taken_there"></a>`taken_there`(C) either:

1. if [`stands_over`](#stands_over)(something, C);
2. if all of:
   - [`returned`](#returned)(F, C);
   - [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
3. if [`returned`](#returned)(F, C) and [`sync`](#sync)(F), unless [`run_by_host`](#run_by_host)(F).

<a id="taken_here"></a>`taken_here`(C) if [`taken_there`](#taken_there)(C).

> `const p = g(); if (p instanceof Promise) return p.finally(h); return p`: by the name it was kept under, in the same function. Where the name is
> also handed on or put into something, the walk looks for the rest.

<a id="named_ret"></a>`named_ret`(C, E, F) either:

1. if all of:
   - [`returned`](#returned)(F, E);
   - a node E [is the value of](js-bundles.rofl.md#takes) a node C;
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
   - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
   - unless [`taken_there`](#taken_there)(C);
2. if all of:
   - [`named_ret`](#named_ret)(D, E, F);
   - [`part`](js-types.rofl.md#part)(D, C) in the walk;
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

`rejects_to`(C, F) either:

1. if all of:
   - [`named_ret`](#named_ret)(C, something, F);
   - [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
2. if all of:
   - [`named_ret`](#named_ret)(C, E, something);
   - a node E [is the value of](js-bundles.rofl.md#takes) a node D;
   - a node U [is the value of](js-bundles.rofl.md#takes) D;
   - [`stands_over`](#stands_over)(X, U);
   - [`lands_at`](#lands_at)(X, F).

`gives_back_its`(C, F) if all of:
  - [`named_ret`](#named_ret)(C, something, F);
  - [`could_reject`](#could_reject)(C);
  - [`sync`](#sync)(F);
  - unless [`run_by_host`](#run_by_host)(F).

`taken_here`(C) either:

1. if all of:
   - [`named_ret`](#named_ret)(C, E, F);
   - [`x_async`](js-text.rofl.md#x_async)(F);
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F);
   - unless [`strays`](#strays)(E);
2. if all of:
   - [`named_ret`](#named_ret)(C, E, F);
   - [`sync`](#sync)(F);
   - unless [`run_by_host`](#run_by_host)(F);
   - unless [`strays`](#strays)(E).

<a id="strays"></a>`strays`(E) either:

1. if [`same_kept`](#same_kept)(E, U) and some invocation [gets](js-jsx.rofl.md#arg) at some index a node U;
2. if [`same_kept`](#same_kept)(E, U) and [`has`](js-jsx.rofl.md#has)(something, something, U);
3. if [`same_kept`](#same_kept)(E, U) and [`elem`](js-jsx.rofl.md#elem)(something, U).

<a id="same_kept"></a>`same_kept`(E, U) if all of:
  - [`named_ret`](#named_ret)(something, E, something);
  - a node E [is the value of](js-bundles.rofl.md#takes) a node D;
  - a node U [is the value of](js-bundles.rofl.md#takes) D.

> `late(C, G)`: the promise C gives is rejected with what G is

<a id="late"></a>`late`(C, G) either:

1. if all of:
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - [`x_async`](js-text.rofl.md#x_async)(G);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`x_gen`](js-text.rofl.md#x_gen)(G);
   - unless [`givers_later`](#givers_later)(C, G);
2. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, G);
   - [`x_then`](js-text.rofl.md#x_then)(C, something, something);
   - unless [`givers_later`](#givers_later)(C, G);
3. if all of:
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, G);
   - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
   - unless [`x_async`](js-text.rofl.md#x_async)(G);
4. if [`refuses`](#refuses)(C) and G is C;
5. if [`by_hander`](#by_hander)(C, G, `reject`);
6. if all of:
   - [`brings_f`](#brings_f)(C, F);
   - [`backs`](#backs)(F);
   - G is back(F);
   - unless [`givers_later`](#givers_later)(C, back(F)).

<a id="brings_f"></a>`brings_f`(C, F) either:

1. if [`enters`](js-walk.rofl.md#enters)(C, F) and an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if [`hruns`](js-walk.rofl.md#hruns)(C, something, F) and [`x_then`](js-text.rofl.md#x_then)(C, something, something).

<a id="backs"></a>`backs`(F) if [`gives_back_its`](#gives_back_its)(something, F).

> nobody here calls it: the error gets out of F itself

`up`(F, back(F)), in the walk if [`backs`](#backs)(F), unless [`asked_back`](#asked_back)(F).

`asked_back` of A is read through its rules and never stored.

<a id="asked_back"></a>`asked_back`(F) if [`brings_f`](#brings_f)(something, F).

`up`(N, G), in the walk either:

1. if [`late`](#late)(C, G) and [`rejects_to`](#rejects_to)(C, N);
2. if [`late`](#late)(C, G) and N is later(C), unless [`taken_here`](#taken_here)(C);
3. if [`waited_later`](#waited_later)(C, X), [`lands_at`](#lands_at)(X, N), and G is later(C);
4. if [`waited_later`](#waited_later)(C, w(T)), N is w(T), and G is later(C).

<a id="waited_later"></a>`waited_later`(C, X) if all of:
  - [`late`](#late)(C, something);
  - [`waited`](#waited)(C, X);
  - unless [`taken_here`](#taken_here)(C).

> (`this.p = g()`, `this.m.set(k, g())`: who waits for the field)

`waited_later`(C, w(fd(P))) if all of:
  - [`late`](#late)(C, something);
  - a place P [is filled from](js-walk-language.rofl.md#src) a node C;
  - [`waits`](#waits)(fd(P));
  - unless [`taken_here`](#taken_here)(C).

> (`m.set(url, (async () => ..)())`: run where it is written, so who waits for the function waits for this call)

`waited_later`(C, X) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node F;
  - [`x_async`](js-text.rofl.md#x_async)(F);
  - [`born_of`](#born_of)(F, X);
  - unless [`taken_here`](#taken_here)(C).

> WHAT A FUNCTION THROWS THAT WAS HANDED OVER goes to him who handed it. `function w(f) { return f() }`: what f throws there comes out of w
> at the call that gave w that f, and at no other call of w. `out_of(F, M, I, C, When, How)`: what M's parameter I throws at the call C
> (`at_once`, or `later`, its promise) comes out of F, M itself or a function written in M, as a throw or by the promise F gives.

<a id="out_of"></a>`out_of`(F, M, I, C, N, How) either:

1. if all of:
   - [`run_as_given`](#run_as_given)(C, M, I);
   - [`leaves_by`](#leaves_by)(C, F, How);
   - N is `at_once`;
2. if all of:
   - [`cb_handed`](#cb_handed)(C, J, M, I);
   - [`x_cb`](js-libraries.rofl.md#x_cb)(C, J, `at_once`);
   - [`leaves_by`](#leaves_by)(C, F, How);
   - N is `at_once`;
3. if all of:
   - [`run_as_given`](#run_as_given)(C, M, I);
   - [`rejects_of`](#rejects_of)(C, F);
   - N is `later`;
   - How is `reject`;
4. if all of:
   - [`cb_handed`](#cb_handed)(C, something, M, I);
   - [`x_then`](js-text.rofl.md#x_then)(C, something, something);
   - [`rejects_of`](#rejects_of)(C, F);
   - N is `later`;
   - How is `reject`.

<a id="runs_given"></a>`runs_given`(C, M, I) either:

1. if [`param_run`](js-walk-effects.rofl.md#param_run)(C, M, I);
2. if all of:
   - C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [is the value of](js-bundles.rofl.md#takes) a node B;
   - B [reads the key](js-bundles.rofl.md#mem) of a node P some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(P, M, I) in the walk.

> (asked only of a parameter that some call hands a function, and of a call that runs one that was handed: a method called on a parameter,
> `model.getLine()`, is no such call, and there are a hundred times more of them)

<a id="run_as_given"></a>`run_as_given`(C, M, I) if all of:
  - [`given_to`](#given_to)(M, I);
  - [`runs_given`](#runs_given)(C, M, I);
  - [`runs_lent`](#runs_lent)(C).

<a id="cb_handed"></a>`cb_handed`(C, J, M, I) if all of:
  - [`given_to`](#given_to)(M, I);
  - [`param_given`](js-walk-effects.rofl.md#param_given)(C, J, M, I);
  - [`runs_lent`](#runs_lent)(C).

<a id="given_to"></a>`given_to`(M, I) either:

1. if [`hands_fn`](js-taint.rofl.md#hands_fn)(something, M, I, something) in the walk;
2. if [`along_to`](#along_to)(M, I, something, something, something).

<a id="runs_lent"></a>`runs_lent`(C) either:

1. if [`given_fn`](js-answers.rofl.md#given_fn)(G) in the walk and [`enters`](js-walk.rofl.md#enters)(C, G);
2. if [`given_fn`](js-answers.rofl.md#given_fn)(G) in the walk and [`hruns`](js-walk.rofl.md#hruns)(C, something, G).

`given_fn`(G), in the walk if [`hands_it`](#hands_it)(something, something, G).

> M handed it on, to a function that lets it out

`out_of`(F, M, I, C, When, How) either:

1. if [`passed_on`](#passed_on)(X, M, I, C, When, `throw`) and [`leaves_by`](#leaves_by)(X, F, How);
2. if all of:
   - [`passed_on`](#passed_on)(X, M, I, C, When, `reject`);
   - [`rejects_of`](#rejects_of)(X, F);
   - How is `reject`.

> F is run where it is written, or handed on there: `within(n, () => f())`, `xs.forEach(x => f(x))`

`out_of`(F, M, I, C, When, How) either:

1. if all of:
   - [`out_of`](#out_of)(H, M, I, C, When, By);
   - [`run_in`](#run_in)(M, X, H, By, `throw`);
   - [`leaves_by`](#leaves_by)(X, F, How);
2. if all of:
   - [`out_of`](#out_of)(H, M, I, C, When, By);
   - [`run_in`](#run_in)(M, X, H, By, `reject`);
   - [`rejects_of`](#rejects_of)(X, F);
   - How is `reject`.

> (only what the text of M runs: another may be handed the same H)

<a id="run_in"></a>`run_in`(M, X, H, By, How) if all of:
  - [`out_of`](#out_of)(H, M, something, something, something, By);
  - [`run_at`](#run_at)(X, H, By, How);
  - [`inside`](#inside)(M, X).

<a id="run_at"></a>`run_at`(X, H, N, E) either:

1. if all of:
   - [`written_here`](js-taint.rofl.md#written_here)(X, H) in the walk;
   - [`comes`](js-taint.rofl.md#comes)(X, H) in the walk;
   - N is `throw`;
   - E is `throw`;
2. if all of:
   - X [calls what is at](js-jsx.rofl.md#callee) H;
   - H [is a function](js-text.rofl.md#is_fn);
   - N is `reject`;
   - E is `reject`;
3. if all of:
   - X [gets](js-jsx.rofl.md#arg) at some index H;
   - [`hruns`](js-walk.rofl.md#hruns)(X, something, H);
   - [`x_then`](js-text.rofl.md#x_then)(X, something, something);
   - [`both_ways`](#both_ways)(N);
   - E is `reject`;
4. if all of:
   - X [gets](js-jsx.rofl.md#arg) at some index H;
   - [`hruns`](js-walk.rofl.md#hruns)(X, something, H);
   - [`x_exec`](js-text.rofl.md#x_exec)(X, something);
   - N is `throw`;
   - E is `reject`;
5. if [`hands_at`](#hands_at)(X, something, H, `at_once`, E) and N is `throw`;
6. if [`hands_at`](#hands_at)(X, something, H, `later`, E) and N is `reject`;
7. if [`hands_at`](#hands_at)(X, something, back(H), `later`, E) and N is `reject`.

`both_ways` includes `throw`, `reject`.

`written_here`(X, H), in the walk either:

1. if an invocation X [calls what is at](js-jsx.rofl.md#callee) a node H and H [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`x_cb`](js-libraries.rofl.md#x_cb)(X, I, `at_once`);
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index I a node H;
   - H [is a function](js-text.rofl.md#is_fn).

Declared as facts:

- <a id="both_ways"></a>`both_ways` — rows in this file

> a throw at X leaves the function F around it, a rejection at X makes the promise of F one

<a id="leaves_by"></a>`leaves_by`(X, F, N) either:

1. if all of:
   - [`asked_way`](#asked_way)(X);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, F);
   - [`sync`](#sync)(F);
   - N is `throw`;
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk;
2. if all of:
   - [`asked_way`](#asked_way)(X);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, F);
   - [`x_async`](js-text.rofl.md#x_async)(F);
   - N is `reject`;
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk;
   - unless [`x_gen`](js-text.rofl.md#x_gen)(F).

<a id="rejects_of"></a>`rejects_of`(X, F) either:

1. if all of:
   - [`asked_way`](#asked_way)(X);
   - [`rejects_to`](#rejects_to)(X, F);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, F);
2. if [`asked_way`](#asked_way)(X) and [`rejects_to`](#rejects_to)(X, back(F)).

<a id="asked_way"></a>`asked_way`(X) either:

1. if [`runs_given`](#runs_given)(X, something, something);
2. if [`handed_along`](#handed_along)(X, something, something, something);
3. if [`run_at`](#run_at)(X, something, something, something).

<a id="passed_on"></a>`passed_on`(X, M, I, C, When, How) if [`out_of`](#out_of)(N, N, J, C, When, How) and [`along_to`](#along_to)(N, J, X, M, I).

<a id="along_to"></a>`along_to`(N, J, X, M, I) if all of:
  - [`given_to`](#given_to)(M, I);
  - [`handed_along`](#handed_along)(X, J, M, I);
  - [`enters`](js-walk.rofl.md#enters)(X, N).

> `hands_at(X, C, G, When, How)`: G was handed over at the call X, is run at C, and what it throws comes back at X

<a id="hands_at"></a>`hands_at`(X, C, G, When, How) if all of:
  - [`hands_fn`](js-taint.rofl.md#hands_fn)(X, M, I, G) in the walk;
  - [`out_of`](#out_of)(M, M, I, C, When, How);
  - [`run_when`](#run_when)(C, G, When).

`hands_at`(X, C, back(G), `later`, How) if all of:
  - [`hands_fn`](js-taint.rofl.md#hands_fn)(X, M, I, G) in the walk;
  - [`out_of`](#out_of)(M, M, I, C, `later`, How);
  - [`run_when`](#run_when)(C, back(G), `later`).

`hands_fn`(X, M, I, G), in the walk if all of:
  - [`hands_it`](#hands_it)(X, I, G);
  - [`enters`](js-walk.rofl.md#enters)(X, M);
  - [`is_param`](js-dataflow.rofl.md#is_param)(something, M, I) in the walk.

<a id="hands_it"></a>`hands_it`(X, I, G) if [`handed_fn`](js-callgraph.rofl.md#handed_fn)(X, I, G) in the walk.

> (`w(sdk.apps.fetch)`, `w(pick(k))`: what stands there, and what a function gives back there)

`hands_it`(X, I, G) either:

1. if all of:
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - Y [may be](js-api-effects.rofl.md#may_be) as `node` G;
   - G [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`handed_at`](js-fields.rofl.md#handed_at)(X, I, Y) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(Y, H) in the walk;
   - [`x_ret`](js-text.rofl.md#x_ret)(H, E);
   - a node E [may be](js-api-effects.rofl.md#may_be) as `node` G;
   - G [is a function](js-text.rofl.md#is_fn);
3. if all of:
   - [`handed_at`](js-fields.rofl.md#handed_at)(X, I, O) in the walk;
   - [`has`](js-jsx.rofl.md#has)(O, something, E);
   - a node E [may be](js-api-effects.rofl.md#may_be) as `node` G;
   - G [is a function](js-text.rofl.md#is_fn).

> (`it.each([['a', () => f()]])('%s', (_, read) => w(read))`: the row of the table gave it)

`hands_it`(X, I, G) either:

1. if all of:
   - [`handed_along`](#handed_along)(X, I, M, K);
   - [`hands`](js-text.rofl.md#hands)(M, K, G);
   - G [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`handed_along`](#handed_along)(X, I, M, K);
   - [`hands`](js-text.rofl.md#hands)(M, K, O);
   - [`has`](js-jsx.rofl.md#has)(O, something, G);
   - G [is a function](js-text.rofl.md#is_fn).

> `run(params) { return w(params.task) }`, `run({ task }) { return w(task) }`, `run(task) { return w({ task }) }`

<a id="handed_along"></a>`handed_along`(X, J, M, I) either:

1. if [`param_given`](js-walk-effects.rofl.md#param_given)(X, J, M, I);
2. if all of:
   - X [gets](js-jsx.rofl.md#arg) at J a node Y;
   - Y [reads the key](js-bundles.rofl.md#mem) of a node P some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(P, M, I) in the walk;
3. if all of:
   - X [gets](js-jsx.rofl.md#arg) at J a node Y;
   - Y [is the value of](js-bundles.rofl.md#takes) a node B;
   - B [reads the key](js-bundles.rofl.md#mem) of a node P some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(P, M, I) in the walk;
4. if all of:
   - X [gets](js-jsx.rofl.md#arg) at J a node O;
   - [`has`](js-jsx.rofl.md#has)(O, something, P);
   - [`is_param`](js-dataflow.rofl.md#is_param)(P, M, I) in the walk;
5. if all of:
   - X [gets](js-jsx.rofl.md#arg) at J a node O;
   - [`has`](js-jsx.rofl.md#has)(O, something, Y);
   - a node Y [reads the key](js-bundles.rofl.md#mem) of a node P some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(P, M, I) in the walk.

<a id="run_when"></a>`run_when`(C, G, `at_once`) if [`comes`](js-taint.rofl.md#comes)(C, G) in the walk.

`run_when`(C, G, `later`) if all of:
  - [`enters`](js-walk.rofl.md#enters)(C, G);
  - [`x_async`](js-text.rofl.md#x_async)(G);
  - unless [`x_gen`](js-text.rofl.md#x_gen)(G).

`run_when`(C, G, `later`) if [`hruns`](js-walk.rofl.md#hruns)(C, something, G) and [`x_then`](js-text.rofl.md#x_then)(C, something, something).

`run_when`(C, back(G), `later`) if [`brings_f`](#brings_f)(C, G) and [`backs`](#backs)(G).

<a id="by_hander"></a>`by_hander`(X, G, How) if [`hands_at`](#hands_at)(X, something, G, something, How).

<a id="givers_own"></a>`givers_own`(C, G) if [`hands_at`](#hands_at)(something, C, G, `at_once`, something).

<a id="givers_later"></a>`givers_later`(C, G) if [`hands_at`](#hands_at)(something, C, G, `later`, something).

> ...or a try, or a `.catch`, on the way takes it: `stops_at(M, I, C, When, T)`

<a id="stops_at"></a>`stops_at`(M, I, C, N, T) either:

1. if all of:
   - [`run_as_given`](#run_as_given)(C, M, I);
   - [`x_try`](js-text.rofl.md#x_try)(C, T);
   - N is `at_once`;
2. if all of:
   - [`cb_handed`](#cb_handed)(C, J, M, I);
   - [`x_cb`](js-libraries.rofl.md#x_cb)(C, J, `at_once`);
   - [`x_try`](js-text.rofl.md#x_try)(C, T);
   - N is `at_once`;
3. if all of:
   - [`run_as_given`](#run_as_given)(C, M, I);
   - [`rejects_to`](#rejects_to)(C, T);
   - [`is_try`](#is_try)(T);
   - N is `later`;
4. if [`passed_on`](#passed_on)(X, M, I, C, N, `throw`) and [`x_try`](js-text.rofl.md#x_try)(X, T);
5. if all of:
   - [`passed_on`](#passed_on)(X, M, I, C, N, `reject`);
   - [`rejects_to`](#rejects_to)(X, T);
   - [`is_try`](#is_try)(T);
6. if all of:
   - [`out_of`](#out_of)(H, M, I, C, N, By);
   - [`run_in`](#run_in)(M, X, H, By, `throw`);
   - [`x_try`](js-text.rofl.md#x_try)(X, T);
7. if all of:
   - [`out_of`](#out_of)(H, M, I, C, N, By);
   - [`run_in`](#run_in)(M, X, H, By, `reject`);
   - [`rejects_to`](#rejects_to)(X, T);
   - [`is_try`](#is_try)(T).

> (M hands that function on, and a try of one who runs it takes it: `iter(x, v => done(v))`, `(x, next) => { try { next(x) } catch .. }`)

`stops_at`(M, I, C, When, T) either:

1. if all of:
   - [`out_of`](#out_of)(H, M, I, C, When, `throw`);
   - [`stopped_by`](#stopped_by)(X, something, H, `at_once`, T);
   - [`inside`](#inside)(M, X);
2. if all of:
   - [`out_of`](#out_of)(H, M, I, C, When, `reject`);
   - [`stopped_by`](#stopped_by)(X, something, H, `later`, T);
   - [`inside`](#inside)(M, X).

> ...or it comes out of a function made there and given back, `return () => f()`, to whoever calls that one

`stops_at`(M, I, C, When, T) if all of:
  - [`out_of`](#out_of)(H, M, I, C, When, By);
  - H differs from M;
  - [`leaves_as`](#leaves_as)(H, By, T);
  - unless [`run_near`](#run_near)(M, H, By).

<a id="leaves_as"></a>`leaves_as`(H, N, E) either:

1. if H [is a function](js-text.rofl.md#is_fn), N is `throw`, and E is H;
2. if [`x_async`](js-text.rofl.md#x_async)(H), N is `reject`, and E is H;
3. if [`sync`](#sync)(H), N is `reject`, and E is back(H).

<a id="run_near"></a>`run_near`(M, H, By) if [`run_in`](#run_in)(M, something, H, By, something).

<a id="stopped"></a>`stopped`(C, G, When, T) if [`stopped_by`](#stopped_by)(something, C, G, When, T).

<a id="stopped_by"></a>`stopped_by`(X, C, G, When, T) if all of:
  - [`hands_fn`](js-taint.rofl.md#hands_fn)(X, M, I, G) in the walk;
  - [`stops_at`](#stops_at)(M, I, C, When, T);
  - [`run_when`](#run_when)(C, G, When).

`stopped`(C, back(G), `later`, T) if all of:
  - [`hands_fn`](js-taint.rofl.md#hands_fn)(something, M, I, G) in the walk;
  - [`stops_at`](#stops_at)(M, I, C, `later`, T);
  - [`run_when`](#run_when)(C, back(G), `later`).

`givers_own`(C, G) if [`stopped`](#stopped)(C, G, `at_once`, something).

`givers_later`(C, G) if [`stopped`](#stopped)(C, G, `later`, something).

`up`(T, G), in the walk either:

1. if [`stopped`](#stopped)(something, G, something, T);
2. if [`by_hander`](#by_hander)(X, G, `throw`) and [`x_try`](js-text.rofl.md#x_try)(X, T);
3. if all of:
   - [`by_hander`](#by_hander)(X, G, `throw`);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk.

<a id="starts"></a>`starts`(S, T) either:

1. if [`x_throw`](js-text.rofl.md#x_throw)(S, something) and [`x_try`](js-text.rofl.md#x_try)(S, T);
2. if all of:
   - [`x_throw`](js-text.rofl.md#x_throw)(S, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(S, T);
   - unless [`tried`](js-dataflow.rofl.md#tried)(S) in the walk.

> `reject(e)` in the executor of the promise born at C, and `Promise.reject(e)`, start at the promise

`starts`(R, C) either:

1. if [`settles`](js-taint-checks.rofl.md#settles)(R, C, 1) in the walk;
2. if [`x_refuse`](js-text.rofl.md#x_refuse)(R) and C is R.

<a id="refuses"></a>`refuses`(C) either:

1. if [`settles`](js-taint-checks.rofl.md#settles)(something, C, 1) in the walk;
2. if [`x_refuse`](js-text.rofl.md#x_refuse)(C).

> a promise nobody takes: the call stands alone as a statement

A node X is asked a job N either:

1. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - [`sync`](#sync)(F);
   - F [gives back](js-text.rofl.md#ret) some node;
   - N is wait(drop(X));
2. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`x_then`](js-text.rofl.md#x_then)(X, something, something);
   - N is wait(drop(X));
3. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`x_exec`](js-text.rofl.md#x_exec)(X, something);
   - N is wait(drop(X));
4. if all of:
   - [`dropped`](js-text.rofl.md#dropped)(X);
   - [`x_refuse`](js-text.rofl.md#x_refuse)(X);
   - N is wait(drop(X)).

`lands_at`(drop(X), drop(X)) if [`dropped`](js-text.rofl.md#dropped)(X).

> an async executor: `new Promise` takes no heed of the promise it returns

<a id="lost_in"></a>`lost_in`(C, F) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
  - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
  - [`x_async`](js-text.rofl.md#x_async)(F).

`rejects`(drop(C), F) if [`lost_in`](#lost_in)(C, F).

`lands_at`(drop(C), drop(C)) if [`lost_in`](#lost_in)(C, something).

<a id="is_try"></a>`is_try`(T) either:

1. if [`x_try`](js-text.rofl.md#x_try)(something, T);
2. if [`k_catch`](#k_catch)(T).

> the promise born at a call: of an async function, of `new Promise`, of `then` and of the host's `Promise.all`

<a id="waited"></a>`waited`(C, X) either:

1. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and wait(A);
3. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and [`x_exec`](js-text.rofl.md#x_exec)(C, something);
4. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and [`x_then`](js-text.rofl.md#x_then)(C, something, something);
5. if a node C [is asked](js-bundles.rofl.md#does) wait(A) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

`born_of`(F, X) if F [hands out](js-walk-objects.rofl.md#out) wait(X) and [`x_async`](js-text.rofl.md#x_async)(F).

> `return this.read(..)`: which function it is the call says, whatever the object

A node is asked wait(A) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) wait(A);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) it;
  - it [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`of_own`](js-walk-sources.rofl.md#of_own)(N).

`born_of`(F, X) either:

1. if all of:
   - [`waited`](#waited)(C, X);
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
   - [`x_then`](js-text.rofl.md#x_then)(C, something, something);
2. if all of:
   - [`waited`](#waited)(C, X);
   - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
   - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
3. if [`born_by_host`](js-libraries.rofl.md#born_by_host)(F, X).

`born_by_host`(F, X) if all of:
  - [`each_waited`](#each_waited)(C, X);
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, F);
  - [`x_async`](js-text.rofl.md#x_async)(F).

A node X is asked a job N either:

1. if all of:
   - [`waited`](#waited)(M, Y);
   - [`x_then`](js-text.rofl.md#x_then)(M, X, something);
   - N is wait(Y);
   - unless [`k_catch`](#k_catch)(M);
2. if all of:
   - [`waited`](#waited)(M, Y);
   - [`hruns`](js-walk.rofl.md#hruns)(M, something, H);
   - [`x_then`](js-text.rofl.md#x_then)(M, something, something);
   - [`x_ret`](js-text.rofl.md#x_ret)(H, X);
   - N is wait(Y).

<a id="k_catch"></a>`k_catch`(M) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, something, K) and K is "catch";
2. if all of:
   - [`x_nargs`](js-text.rofl.md#x_nargs)(M, 2);
   - [`x_then`](js-text.rofl.md#x_then)(M, something, K);
   - K is "then".

> `p.catch(h)` gives what p gives, and no rejection of p: whoever waits for it waits for h, not for p. `val(T)`: T without its waits

<a id="kept_value"></a>`kept_value`(M, R) if [`k_catch`](#k_catch)(M) and [`same`](js-libraries.rofl.md#same)(M, R).

A node R is asked a job N either:

1. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, run(C));
   - N is run(C);
2. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, at(K, J));
   - N is at(K, J);
3. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, back(J));
   - N is back(J);
4. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, put(K, V));
   - N is put(K, V);
5. if all of:
   - [`kept_value`](#kept_value)(M, R);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(M, what(A));
   - N is what(A);
6. if [`kept_value`](#kept_value)(M, R), [`kept_tok`](#kept_tok)(M, T), and N is val(T).

<a id="kept_tok"></a>`kept_tok`(M, T) if [`kept_value`](#kept_value)(M, something) and [`does_tok`](js-walk-questions.rofl.md#does_tok)(M, T).

<a id="val"></a>`val`(T) if [`kept_tok`](#kept_tok)(something, T).

`val`(U) if [`val`](#val)(T) and [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U).

Val(T) hands on val(U) if [`val`](#val)(T) and [`j_tok`](js-walk-questions.rofl.md#j_tok)(T, U).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `val` | `run` |
| `val` | `at` |
| `val` | `back` |
| `val` | `put` |
| `val` | `what` |

<a id="val_asks"></a>`val_asks`(T, J) if [`val`](#val)(T) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J).

Val(T) hands on a job J if all of:
  - [`val_asks`](#val_asks)(T, J);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`val`, Kind).

> all of a list

All(X) hands on wait(X) if [`waited`](#waited)(C, X) and [`x_comb`](js-text.rofl.md#x_comb)(C, something).

A node X is asked a job N either:

1. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K differs from "resolve";
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 X;
   - N is at(`each`, all(Y));
2. if all of:
   - [`waited`](#waited)(C, Y);
   - [`x_comb`](js-text.rofl.md#x_comb)(C, K);
   - K is "resolve";
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 X;
   - N is wait(Y).

> `fill(xs)`, `await Promise.all(xs)`, where `fill(into) { into.push(work()) }`: what lies in xs a function put there that xs was handed to

<a id="waits_all"></a>`waits_all`(T, X) if a job T [asks the key](js-walk-questions.rofl.md#j_at) `each` and all(X).

<a id="list_waits"></a>`list_waits`(L, X) if all of:
  - [`waits_all`](#waits_all)(T, X);
  - [`does_full`](js-walk-questions.rofl.md#does_full)(L, T);
  - [`array`](#array)(L).

<a id="pushed_in"></a>`pushed_in`(F, I, V) if [`put_in`](js-named-calls.rofl.md#put_in)(X, V) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

A node is asked wait(X) if all of:
  - [`list_waits`](#list_waits)(L, X);
  - a node L [is asked](js-bundles.rofl.md#does) as(F, I);
  - [`pushed_in`](#pushed_in)(F, I, it).

<a id="each_waited"></a>`each_waited`(C, X) either:

1. if a node C [is asked](js-bundles.rofl.md#does) at(`each`, all(A)) and C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and at(`each`, all(A)).

A node is asked wait(Y) if all of:
  - [`each_waited`](#each_waited)(C, Y);
  - [`hruns`](js-walk.rofl.md#hruns)(C, something, H);
  - [`x_ret`](js-text.rofl.md#x_ret)(H, it).

> `new Promise((resolve, reject) => ..)`: a use N of its parameter K, wherever it is run

<a id="settler"></a>`settler`(N, C, K) if all of:
  - [`x_exec`](js-text.rofl.md#x_exec)(C, something);
  - [`hruns`](js-walk.rofl.md#hruns)(C, 0, E);
  - [`param`](js-named-calls.rofl.md#param)(N, E, K).

`settles`(R, C, K), in the walk if [`settler`](#settler)(N, C, K) and [`does_few`](js-walk-questions.rofl.md#does_few)(N, run(R)).

A node is asked wait(Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`settles`](js-taint-checks.rofl.md#settles)(R, C, 0) in the walk;
  - an invocation R [gets](js-jsx.rofl.md#arg) at 0 it.

> what it is rejected with is what a handler or a catch was given

`says`(R, C, X), in the walk if [`settles`](js-taint-checks.rofl.md#settles)(R, C, 1) in the walk and an invocation R [gets](js-jsx.rofl.md#arg) at 0 a node X.

`says`(R, C, Y), in the walk if [`says`](js-taint-checks.rofl.md#says)(R, C, X) in the walk and a node X [is the value of](js-bundles.rofl.md#takes) a node Y.

<a id="passed"></a>`passed`(T, Y) if all of:
  - [`waited`](#waited)(C, Y);
  - [`says`](js-taint-checks.rofl.md#says)(something, C, X) in the walk;
  - [`x_use`](js-text.rofl.md#x_use)(X, P);
  - [`x_catch`](js-text.rofl.md#x_catch)(T, P).

<a id="on_reject"></a>`on_reject`(M, X, N) either:

1. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "catch", and N is 0;
2. if [`x_then`](js-text.rofl.md#x_then)(M, X, K), K is "then", and N is 1.

A node X is asked a job Y either:

1. if all of:
   - [`waited`](#waited)(C, Z);
   - [`says`](js-taint-checks.rofl.md#says)(something, C, E) in the walk;
   - [`param`](js-named-calls.rofl.md#param)(E, H, 0);
   - [`hruns`](js-walk.rofl.md#hruns)(M, I, H);
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z);
2. if all of:
   - [`waited`](#waited)(C, Z);
   - [`settler`](#settler)(N, C, 1);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(N, hrun(M, I));
   - [`on_reject`](#on_reject)(M, X, I);
   - Y is wait(Z).

> a wait that goes through a function asked once: `w(T)` stands for all who wait there

<a id="waits"></a>`waits`(T) if [`w_in`](#w_in)(T, something).

<a id="w_in"></a>`w_in`(T, wait(A)) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-libraries.rofl.md#jobs) wait(A).

`w_in`(T, U) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and [`wait_next`](#wait_next)(T, U).

`w_in`(rd(T, K), wait(A)) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X;
  - X [hands on](js-libraries.rofl.md#jobs) wait(A).

`w_in`(rd(T, K), U) if all of:
  - [`wait_at`](#wait_at)(T, K);
  - a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X;
  - [`wait_next`](#wait_next)(X, U).

`w_in`(rd(T, K), rd(U, K)) if [`wait_step`](#wait_step)(T, K, U).

<a id="wait_at"></a>`wait_at`(T, K) either:

1. if rd(T, K) [waits on a key](js-libraries.rofl.md#rd_t) and [`wait_k`](#wait_k)(T, K);
2. if [`wait_step`](#wait_step)(something, K, T).

<a id="wait_step"></a>`wait_step`(T, K, U) if all of:
  - a job T [holds the job](js-walk-questions.rofl.md#j_full) U;
  - [`wait_k`](#wait_k)(U, K);
  - [`wait_at`](#wait_at)(T, K).

`waits`(rd(T, K)) if [`wait_at`](#wait_at)(T, K).

<a id="wait_k"></a>`wait_k`(T, K) if a job T [asks the key](js-walk-questions.rofl.md#j_at) K and X, and [`wait_job`](#wait_job)(X).

<a id="wait_job"></a>`wait_job`(X) either:

1. if a job X [hands on](js-libraries.rofl.md#jobs) wait(something);
2. if [`wait_next`](#wait_next)(X, something).

<a id="wait_next"></a>`wait_next`(X, U) if a job X [hands on](js-libraries.rofl.md#jobs) a job U and [`waits`](#waits)(U).

`wait_k`(T, K) if a job T [holds the job](js-walk-questions.rofl.md#j_full) U and [`wait_k`](#wait_k)(U, K).

`waited`(C, w(T)) if [`does_wait`](#does_wait)(C, T) and an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="does_wait"></a>`does_wait`(C, T) if a node C [is asked](js-bundles.rofl.md#does) a job T and [`waits`](#waits)(T).

`waited`(C, N) either:

1. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and T;
   - [`waits`](#waits)(T);
   - N is w(T);
2. if [`does_wait`](#does_wait)(C, T), [`x_exec`](js-text.rofl.md#x_exec)(C, something), and N is w(T).

`born_of`(F, w(T)) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) a job T;
  - [`waits`](#waits)(T);
  - [`x_async`](js-text.rofl.md#x_async)(F).

> `read() { return this.get() }`: only the wait goes on by the class; the rest of what is done with the result goes by the object

A node is asked wait(w(a job T)) if all of:
  - F [hands out](js-walk-objects.rofl.md#out) T;
  - [`waits`](#waits)(T);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) it;
  - it [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`of_own`](js-walk-sources.rofl.md#of_own)(N).

`up`(N, E), in the walk either:

1. if [`w_in`](#w_in)(T, wait(X)), [`lands_at`](#lands_at)(X, N), and E is w(T);
2. if [`w_in`](#w_in)(T, U), [`waits`](#waits)(U), N is w(U), and E is w(T);
3. if [`w_in`](#w_in)(T, wait(w(U))), N is w(U), and E is w(T);
4. if [`rejects`](#rejects)(w(T), E) and N is w(T).

`born`(N) if [`settler`](#settler)(N, something, something).

