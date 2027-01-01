---
world: js-walk-objects
books: code, flow, tree, value, walk
default: walk
---

# js-walk-objects

> js-walk-objects.rofl — WHAT IS ASKED OF ONE OBJECT AND OF ITS CLASS: `o(C, E)` made at one `new` for one call, `any(CD)` any object of the class, the
> function handed to it and run by its body, the member found by the class, the place of a field. A part of the walk (js-walk.rofl says what a job is).

> A FUNCTION HANDED TO AN OBJECT AND RUN BY ITS BODY. The class keeps a function of its own in a field (`this._event = cb => ..`).
> What is handed to that function on the object O is run, inside the body, by O: `run_on(O, C)`.

Reads:

- from js-answers, in the effect: [by_class](js-answers.rofl.md#by_class)
- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node), [new_of](js-callgraph.rofl.md#new_of), [runs](js-callgraph.rofl.md#runs)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [private_member](js-dataflow.rofl.md#private_member), [private_method](js-dataflow.rofl.md#private_method), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [class_method_of](js-dataflow.rofl.md#class_method_of), [decl_value](js-dataflow.rofl.md#decl_value), [field_of](js-dataflow.rofl.md#field_of), [is_param](js-dataflow.rofl.md#is_param), [node_of](js-dataflow.rofl.md#node_of), [own_key](js-dataflow.rofl.md#own_key), [plain_assign](js-dataflow.rofl.md#plain_assign), [super_of](js-dataflow.rofl.md#super_of), [super_read](js-dataflow.rofl.md#super_read)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-guards, in the gate: [direct](js-guards.rofl.md#direct)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result), [runs_plain](js-jsx.rofl.md#runs_plain), [settled](js-jsx.rofl.md#settled), [spread](js-jsx.rofl.md#spread)
- from js-libraries: [jobs](js-libraries.rofl.md#jobs)
- from js-named-calls: [born](js-named-calls.rofl.md#born), [bound](js-named-calls.rofl.md#bound), [class_else](js-named-calls.rofl.md#class_else), [fed](js-named-calls.rofl.md#fed), [free](js-named-calls.rofl.md#free), [getter](js-named-calls.rofl.md#getter), [inst](js-named-calls.rofl.md#inst), [invokes](js-named-calls.rofl.md#invokes), [kept_in](js-named-calls.rofl.md#kept_in), [need](js-named-calls.rofl.md#need), [new_seen](js-named-calls.rofl.md#new_seen), [param](js-named-calls.rofl.md#param), [part_read](js-named-calls.rofl.md#part_read), [put_on_self](js-named-calls.rofl.md#put_on_self), [th](js-named-calls.rofl.md#th), [value_end](js-named-calls.rofl.md#value_end)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [call_returns](js-surface.rofl.md#call_returns), [fn_value](js-surface.rofl.md#fn_value)
- from js-taint, in the taint: [carries](js-taint.rofl.md#carries), [given](js-taint.rofl.md#given), [own_this](js-taint.rofl.md#own_this)
- from js-taint-checks, in the taint: [place](js-taint-checks.rofl.md#place)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [elof](js-text.rofl.md#elof), [hands](js-text.rofl.md#hands), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [own_body_call](js-text.rofl.md#own_body_call), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [setter](js-text.rofl.md#setter), [sup](js-text.rofl.md#sup), [supm](js-text.rofl.md#supm), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of), [x_pdef](js-text.rofl.md#x_pdef)
- from js-walk: [at_keeper](js-walk.rofl.md#at_keeper), [jobs_to](js-walk.rofl.md#jobs_to), [lands_key](js-walk.rofl.md#lands_key), [prim_field](js-walk.rofl.md#prim_field), [prim_place](js-walk.rofl.md#prim_place), [setkey](js-walk.rofl.md#setkey)
- from js-walk-arms: [enter](js-walk-arms.rofl.md#enter), [into](js-walk-arms.rofl.md#into), [list_in_arm](js-walk-arms.rofl.md#list_in_arm), [socket](js-walk-arms.rofl.md#socket)
- from js-walk-closures: [beside](js-walk-closures.rofl.md#beside), [far_arg](js-walk-closures.rofl.md#far_arg), [framed_arg](js-walk-closures.rofl.md#framed_arg), [loose](js-walk-closures.rofl.md#loose), [loose_t](js-walk-closures.rofl.md#loose_t), [plain_t](js-walk-closures.rofl.md#plain_t)
- from js-walk-container: [in_box](js-walk-container.rofl.md#in_box)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said), [class_by_call](js-walk-derived.rofl.md#class_by_call), [named_call](js-walk-derived.rofl.md#named_call)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy), [gives](js-walk-effects.rofl.md#gives), [of_class](js-walk-effects.rofl.md#of_class)
- from js-walk-language: [framed](js-walk-language.rofl.md#framed), [kept](js-walk-language.rofl.md#kept), [of](js-walk-language.rofl.md#of), [returns_own](js-walk-language.rofl.md#returns_own), [src](js-walk-language.rofl.md#src), [super_call](js-walk-language.rofl.md#super_call)
- from js-walk-lists: [el_mem](js-walk-lists.rofl.md#el_mem), [from_else](js-walk-lists.rofl.md#from_else), [from_keeper](js-walk-lists.rofl.md#from_keeper)
- from js-walk-literals: [builds](js-walk-literals.rofl.md#builds)
- from js-walk-made: [look_below](js-walk-made.rofl.md#look_below), [of_any](js-walk-made.rofl.md#of_any)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [jobs_few](js-walk-questions.rofl.md#jobs_few), [jobs_in](js-walk-questions.rofl.md#jobs_in), [reader](js-walk-questions.rofl.md#reader), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-rows: [called_private](js-walk-rows.rofl.md#called_private), [lent_well](js-walk-rows.rofl.md#lent_well)
- from js-walk-sources: [a_ctor](js-walk-sources.rofl.md#a_ctor), [by_param](js-walk-sources.rofl.md#by_param), [from_call](js-walk-sources.rofl.md#from_call), [from_field](js-walk-sources.rofl.md#from_field), [from_new](js-walk-sources.rofl.md#from_new), [from_param](js-walk-sources.rofl.md#from_param), [from_run](js-walk-sources.rofl.md#from_run), [hands_inside](js-walk-sources.rofl.md#hands_inside), [inner](js-walk-sources.rofl.md#inner), [new_back](js-walk-sources.rofl.md#new_back), [of_own](js-walk-sources.rofl.md#of_own), [own_thru](js-walk-sources.rofl.md#own_thru), [own_via](js-walk-sources.rofl.md#own_via), [reads](js-walk-sources.rofl.md#reads), [text_param](js-walk-sources.rofl.md#text_param), [thru](js-walk-sources.rofl.md#thru)
- from js-walk-tables: [apart_this](js-walk-tables.rofl.md#apart_this), [hands_object](js-walk-tables.rofl.md#hands_object), [has_heir](js-walk-tables.rofl.md#has_heir), [held_by_test](js-walk-tables.rofl.md#held_by_test), [hides_from](js-walk-tables.rofl.md#hides_from), [in_a_test](js-walk-tables.rofl.md#in_a_test), [met_by_test](js-walk-tables.rofl.md#met_by_test), [met_free](js-walk-tables.rofl.md#met_free), [self_else](js-walk-tables.rofl.md#self_else)
- from js-walk-values: [asks_what](js-walk-values.rofl.md#asks_what), [lit_tok](js-walk-values.rofl.md#lit_tok)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="logical"></a>`logical`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="kept_fn"></a>F is kept if [`kept_in`](js-named-calls.rofl.md#kept_in)(something, F).
- `runs`(C, B), in the walk if [`ran_on`](#ran_on)(something, C, B).
- <a id="of_scope"></a>A node is the this of some class if it [is the this of the class](js-prototypes.rofl.md#in_class) some class.
- Fd(P) is a door if fd(P) [hands on](js-libraries.rofl.md#jobs) some job.
- <a id="out"></a>F hands out own(O, T) if [`own_out`](#own_out)(F, O, T).

`kept_in`(X, F) if a class X [keeps](js-walk-language.rofl.md#kept) some key and F, and F [is a function](js-text.rofl.md#is_fn).

<a id="in_own_body"></a>`in_own_body`(C, CD) either:

1. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, something) in the walk;
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, something) in the walk;
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
3. if [`own_body_call`](js-text.rofl.md#own_body_call)(C, CD);
4. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [is an element of](js-text.rofl.md#elof) a node X;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk;
5. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [is the value of](js-bundles.rofl.md#takes) a node X;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk.

`own_run`(F, C), in the walk if [`own_run_in`](#own_run_in)(F, C, something).

<a id="own_run_in"></a>`own_run_in`(F, C, CD) if all of:
  - [`kept_in`](js-named-calls.rofl.md#kept_in)(X, F);
  - a class CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
  - [`in_own_body`](#in_own_body)(C, CD).

<a id="ran"></a>`ran`(O, X, F) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) key(a class Y, a key K) and T;
  - Y [keeps](js-walk-language.rofl.md#kept) K and F;
  - F [is kept](#kept_fn);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(X)).

A node is asked run_on(O, C) if all of:
  - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(C);
  - [`own_run_in`](#own_run_in)(F, C, CD);
  - [`ran`](#ran)(O, X, F);
  - [`may_hold`](#may_hold)(O, CD);
  - an invocation X [gets](js-jsx.rofl.md#arg) at I it.

<a id="ran_on"></a>`ran_on`(O, C, B) either:

1. if a node B [is asked](js-bundles.rofl.md#does) run_on(O, C) and B [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`met`](#met)(B, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run_on(O, C));
   - unless B [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(B).

> and what the body hands it comes from the calls made on O

`enter`(O, X, par(B, I)) if all of:
  - B [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I some job;
  - [`ran_on`](#ran_on)(O, C, B);
  - an invocation C [gets](js-jsx.rofl.md#arg) at I a node X;
  - unless [`framed_arg`](js-walk-closures.rofl.md#framed_arg)(C, I).

> (`prod(base, recipe) { return recipe(base) }`: what hangs on the call that handed the function is worked out for that call, `cp(F, I)`)

`enter`(O, X, par(B, I)) if all of:
  - [`ran_on`](#ran_on)(O, C, B);
  - [`far_arg`](js-walk-closures.rofl.md#far_arg)(C, B, I, X);
  - B [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I some job.

A job N hands on a job J either:

1. if all of:
   - B [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I J;
   - [`run_by_object`](#run_by_object)(B);
   - B [is kept](#kept_fn);
   - N is par(B, I);
2. if all of:
   - [`asked_param`](#asked_param)(B, I);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is as(B, I);
3. if all of:
   - B [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(C);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is run(C);
   - unless B [is kept](#kept_fn);
4. if all of:
   - B [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run_on(O, C);
   - [`run_by_object`](#run_by_object)(B);
   - N is par(B, I);
   - J is run_on(O, C);
   - unless B [is kept](#kept_fn).

<a id="run_by_object"></a>`run_by_object`(B) if [`ran_on`](#ran_on)(something, something, B).

<a id="asked_param"></a>`asked_param`(B, I) if B [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I some job, unless B [is kept](#kept_fn).

`plain_t`(par(B, I)) if [`enter`](js-walk-arms.rofl.md#enter)(something, something, par(B, I)).

`into`(O, M, I, T) if [`enter`](js-walk-arms.rofl.md#enter)(O, X, T) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

`into`(O, N, L, T) if all of:
  - [`into`](js-walk-arms.rofl.md#into)(O, M, I, T);
  - [`hands_inside`](js-walk-sources.rofl.md#hands_inside)(something, M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

> inside the body the job stays with the object, `own(O, T)`, till it comes to a parameter of one of the object's methods

<a id="keeper_fn"></a>`keeper_fn`(M) either:

1. if all of:
   - [`kept_in`](js-named-calls.rofl.md#kept_in)(X, something);
   - a class X [holds for its objects](js-prototypes.rofl.md#field) some key and M;
   - M [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`kept_in`](js-named-calls.rofl.md#kept_in)(X, something);
   - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) a class X;
   - B [holds for its objects](js-prototypes.rofl.md#field) some key and M;
   - M [is a function](js-text.rofl.md#is_fn).

> (`super.fire(e)` of one class below is not what another class below, or the base itself, was handed: the object is of the
> class the call stands in)

<a id="hands_super"></a>`hands_super`(M, I, X, CD) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk;
  - [`keeper_fn`](#keeper_fn)(M);
  - C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - [`super_in`](#super_in)(N, CD).

<a id="super_in"></a>`super_in`(N, CD) if [`super_stands`](#super_stands)(something, N, something, CD).

<a id="super_stands"></a>`super_stands`(M, N, S, CD) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node S;
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M.

`into`(O, N, L, T) if all of:
  - [`into`](js-walk-arms.rofl.md#into)(O, M, I, T);
  - [`hands_super`](#hands_super)(M, I, X, CD);
  - [`may_hold`](#may_hold)(O, CD);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

<a id="given_own"></a>`given_own`(O, Y, T) if all of:
  - [`into`](js-walk-arms.rofl.md#into)(O, M, I, T);
  - [`hands_super`](#hands_super)(M, I, Y, CD);
  - [`may_hold`](#may_hold)(O, CD);
  - unless [`a_param`](#a_param)(Y).

`given_own`(O, Y, T) if [`enter`](js-walk-arms.rofl.md#enter)(O, Y, T), unless [`a_param`](#a_param)(Y).

`given_own`(O, Y, T) if all of:
  - [`into`](js-walk-arms.rofl.md#into)(O, M, I, T);
  - [`hands_inside`](js-walk-sources.rofl.md#hands_inside)(something, M, I, Y);
  - unless [`a_param`](#a_param)(Y).

`given_own`(O, X, T) if all of:
  - [`given_own`](#given_own)(O, Y, T);
  - [`to_own`](#to_own)(Y);
  - a node Y [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="to_own"></a>`to_own`(Y) either:

1. if a node Y [is the value of](js-bundles.rofl.md#takes) a node X and [`of_own`](js-walk-sources.rofl.md#of_own)(X);
2. if a node Y [is the value of](js-bundles.rofl.md#takes) a node X and [`to_own`](#to_own)(X).

A node is asked own(O, T) if all of:
  - [`given_own`](#given_own)(O, it, T);
  - unless [`of_own`](js-walk-sources.rofl.md#of_own)(it);
  - unless [`to_own`](#to_own)(it);
  - unless [`of_row`](#of_row)(it).

> (`super.fire(this.waiting.shift())`: what waits in this very object, not in every object of the class)

`need`(O, K, T) if all of:
  - [`given_own`](#given_own)(O, X, T);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, K) in the walk;
  - [`may_hold`](#may_hold)(O, CD).

`into`(O, M, I, T) if [`at_keeper`](js-walk.rofl.md#at_keeper)(M, I, own(O, T)).

<a id="owned"></a>`owned`(E, T) if a node E [is asked](js-bundles.rofl.md#does) own(something, T) and [`born`](js-named-calls.rofl.md#born)(E).

A node is asked a job J if [`owned`](#owned)(it, T) and [`jobs_to`](js-walk.rofl.md#jobs_to)(T, J).

`born`(E) either:

1. if [`new_at`](js-jsx.rofl.md#new_at)(E);
2. if [`has`](js-jsx.rofl.md#has)(E, something, something);
3. if [`elem`](js-jsx.rofl.md#elem)(E, something);
4. if [`literal_obj`](js-bundles.rofl.md#literal_obj)(E);
5. if E [is a function](js-text.rofl.md#is_fn);
6. if E [stands as a class](js-prototypes.rofl.md#cls);
7. if [`spread`](js-jsx.rofl.md#spread)(E, something).

<a id="a_param"></a>`a_param`(X) if [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk.

`fed`(o(X, W, E), M, I, T) if [`into`](js-walk-arms.rofl.md#into)(o(X, W, E), M, I, T).

`carries`(M), in the walk if [`into`](js-walk-arms.rofl.md#into)(something, M, something, something).

`bound`(M) if [`carries`](js-taint.rofl.md#carries)(M) in the walk.

A node is asked a job J if F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I J and [`hands`](js-text.rofl.md#hands)(F, I, it).

> `(...xs) => all(xs)`: the list of the rest is a list like any other, and holds what each call hands from there on

`born`(U) if [`rest`](js-text.rofl.md#rest)(U, something, something).

`thing`(U) if [`rest`](js-text.rofl.md#rest)(U, something, something).

`has_k`(U, `each`) if [`rest`](js-text.rofl.md#rest)(U, something, something).

`lands`(X, T), in the walk either:

1. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(U, `each`, T) in the walk;
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - I >= P;
   - unless [`list_in_arm`](js-walk-arms.rofl.md#list_in_arm)(U);
2. if all of:
   - [`asked`](js-concurrency.rofl.md#asked)(U, nth(K), T) in the walk;
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an index I is P + K;
   - an invocation C [gets](js-jsx.rofl.md#arg) at I a node X;
   - unless [`list_in_arm`](js-walk-arms.rofl.md#list_in_arm)(U).

> THE OBJECT: `o(C, E)` is what `new` at E made for the call C of the function that gave it back

An object N asks of the object J either:

1. if all of:
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`new_back`](js-walk-sources.rofl.md#new_back)(F, E);
   - N is o(C, `top`, E);
2. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) a frame W and J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`new_back`](js-walk-sources.rofl.md#new_back)(F, E);
   - N is o(C, W, E);
3. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) at(KK, TT);
   - [`new_at`](js-jsx.rofl.md#new_at)(E);
   - N is o(`top`, `top`, E);
   - J is at(KK, TT);
4. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) put(KK, TT);
   - [`new_at`](js-jsx.rofl.md#new_at)(E);
   - N is o(`top`, `top`, E);
   - J is put(KK, TT);
5. if all of:
   - a node CD [is asked](js-bundles.rofl.md#does) at(KK, TT);
   - CD [stands as a class](js-prototypes.rofl.md#cls);
   - N is s(CD);
   - J is at(KK, TT);
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(CD);
6. if all of:
   - a node CD [is asked](js-bundles.rofl.md#does) put(KK, TT);
   - CD [stands as a class](js-prototypes.rofl.md#cls);
   - N is s(CD);
   - J is put(KK, TT);
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(CD).

<a id="class_of"></a>An object is made of a class CD if [`obj_new`](#obj_new)(E, it) and [`new_seen`](js-named-calls.rofl.md#new_seen)(E, CD).

<a id="obj_new"></a>`obj_new`(E, o(C, W, E)) if o(C, W, E) [asks of the object](js-named-calls.rofl.md#inst) some job.

An object is made of a class CD if [`class_else`](js-named-calls.rofl.md#class_else)(it, CD).

`class_else`(N, CD) either:

1. if all of:
   - a class CD [stands as a class](js-prototypes.rofl.md#cls);
   - N is s(CD);
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(CD);
2. if a class CD [stands as a class](js-prototypes.rofl.md#cls) and N is any(CD).

<a id="above"></a>A class stands on it if it [stands as a class](js-prototypes.rofl.md#cls).

A class CD is said to stand on a class N either:

1. if CD [stands as a class](js-prototypes.rofl.md#cls) and N is CD;
2. if [the super](js-dataflow.rofl.md#super_of) of CD [is said to stand on](js-walk-derived.rofl.md#above_said) N.

A class stands on a class X if [`stands_on`](js-prototypes.rofl.md#stands_on)(it, S) and a class S [stands on](#above) X.

A node T is the this of the class CD either:

1. if T [is the this of](js-text.rofl.md#this_of) a node M, and CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if all of:
   - T [is the this of](js-text.rofl.md#this_of) a node M;
   - [`private_method`](js-dataflow.rofl.md#private_method)(M);
   - CD [has the private member](js-dataflow.rofl.md#private_member) some name at M;
3. if [`tcls`](js-text.rofl.md#tcls)(T, CD).

> (`build.call(this, b)`, where `function build(b) { this.sequence.push(..) }` stands beside the class: `this` there is of the class too)

A node is the this of the class CD if all of:
  - it [is the this of](js-text.rofl.md#this_of) F;
  - [`lent_this`](#lent_this)(F, X);
  - a node X [is the this of the class](js-prototypes.rofl.md#in_class) CD.

<a id="lent_this"></a>`lent_this`(a [function](js-callgraph.rofl.md#fn_node) F, X) if all of:
  - an invocation C [runs through](js-named-calls.rofl.md#invokes) a node N by some name;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - X [is the this of](js-text.rofl.md#this_of) some function;
  - N [holds the node](js-dataflow.rofl.md#node_of) F.

<a id="own_mem"></a>A class reads its own key N and K if N [reads the key](js-bundles.rofl.md#mem) of a node T K and T [is the this of the class](js-prototypes.rofl.md#in_class) it.

`own_key`(CD, N, K), in the walk either:

1. if a class CD [reads its own key](#own_mem) N and K;
2. if [`el_mem`](js-walk-lists.rofl.md#el_mem)(N, T, K) and a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

> what a body does with `this` is done to any object of the class
> (`onError(h) { this.h = h; return this }`: what is asked of the result of `app.onError(h)` is asked of app, `back_to`, and of no other object)

An object N asks of the object J either:

1. if all of:
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
   - [`does_few`](js-walk-questions.rofl.md#does_few)(T, J);
   - N is any(CD);
   - unless [`back_self`](#back_self)(T, J);
   - unless [`apart_this`](js-walk-tables.rofl.md#apart_this)(T);
2. if all of:
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
   - [`back_self`](#back_self)(T, rt(F));
   - T [is asked](js-bundles.rofl.md#does) rt(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is any(CD);
   - J is rt(F);
   - unless [`on_member`](#on_member)(C).

<a id="back_self"></a>`back_self`(T, rt(F)) if [`self_given`](#self_given)(F, T).

<a id="self_given"></a>`self_given`(F, T) either:

1. if F [returns to its call](js-surface.rofl.md#call_returns) T and [`own_this`](js-taint.rofl.md#own_this)(F, T) in the walk;
2. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`passes`](js-fields.rofl.md#passes)(E, T) in the value;
   - [`own_this`](js-taint.rofl.md#own_this)(F, T) in the walk.

> the `this` of F is the object F is a member of: a method, `this.on = () => this` of the constructor, a field `on = () => this`

`own_this`(F, T), in the walk either:

1. if a node T [is the this of](js-text.rofl.md#this_of) F;
2. if [`put_on_self`](js-named-calls.rofl.md#put_on_self)(F, M) and a node T [is the this of](js-text.rofl.md#this_of) M;
3. if all of:
   - [`field_arrow`](#field_arrow)(CD, F);
   - [`tcls`](js-text.rofl.md#tcls)(T, CD);
   - [`inside`](#inside)(F, T).

<a id="field_arrow"></a>`field_arrow`(CD, F) if a class CD [has the field](js-dataflow.rofl.md#field_of) some key at some node holding a node F and F [is a function value](js-surface.rofl.md#fn_value).

`gives_self`(F) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node T;
  - [`field_arrow`](#field_arrow)(CD, F);
  - [`tcls`](js-text.rofl.md#tcls)(T, CD).

<a id="on_member"></a>`on_member`(C) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [reads a key of](js-structure.rofl.md#object_of) some node;
  - [`call`](#call)(C).

`need`(E, K, X) either:

1. if all of:
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - a node N [is asked something](js-walk-effects.rofl.md#busy);
   - E is any(CD);
   - X is to(N);
2. if E [asks of the object](js-named-calls.rofl.md#inst) at(K, X).

<a id="called"></a>`called`(O, C) either:

1. if an object O [asks of the object](js-named-calls.rofl.md#inst) at(something, to(a node N)) and an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
2. if all of:
   - [`need`](js-named-calls.rofl.md#need)(O, something, R);
   - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
3. if all of:
   - [`reads`](js-walk-sources.rofl.md#reads)(C);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, C, something) in the walk;
   - O is any(CD);
4. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, something) in the walk;
   - O is any(CD).

> a key: a method is run, a getter or a run method gives back, a field is a place of the object

<a id="may_hold"></a>`may_hold`(O, X) either:

1. if an object O [is made of](#class_of) a class CD and CD [stands on](#above) a class X;
2. if a class X [stands on](#above) a class CD and O is any(CD).

<a id="meets"></a>`meets`(O, M, J) if all of:
  - an object O [is made of](#class_of) a class CD;
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - K differs from "constructor";
  - [`look`](#look)(CD, K, M);
  - [`member_or_fn`](#member_or_fn)(M);
  - unless [`over_name`](#over_name)(K).

> `const im = new Immer(); im.produce = (...args) => ..; return im`: whoever was given `im` meets what was put there and no more the
> method of the class; in the function that made it both are met, `const { produce } = im` before it and what comes after

`meets`(O, M, J) if all of:
  - [`still_of`](#still_of)(O, K, CD);
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - [`look`](#look)(CD, K, M);
  - [`member_or_fn`](#member_or_fn)(M).

<a id="over_asked"></a>`over_asked`(O, K) if [`need`](js-named-calls.rofl.md#need)(O, K, something) and [`over_name`](#over_name)(K).

<a id="still_of"></a>`still_of`(O, K, CD) either:

1. if [`over_asked`](#over_asked)(O, K) and [`class_else`](js-named-calls.rofl.md#class_else)(O, CD);
2. if all of:
   - [`over_asked`](#over_asked)(O, K);
   - [`obj_new`](#obj_new)(E, O);
   - [`new_seen`](js-named-calls.rofl.md#new_seen)(E, CD);
   - unless [`put_over`](#put_over)(E, K);
3. if all of:
   - [`over_asked`](#over_asked)(o(`top`, W, E), K);
   - [`put_over`](#put_over)(E, K);
   - [`obj_new`](#obj_new)(E, o(`top`, W, E));
   - [`new_seen`](js-named-calls.rofl.md#new_seen)(E, CD);
   - O is o(`top`, W, E).

<a id="over_name"></a>`over_name`(K) if [`put_over`](#put_over)(something, K).

> (`el.children = []` where the class says `set children(v)` runs that setter: nothing is put over it)

<a id="put_over"></a>`put_over`(E, K) if all of:
  - [`put_after`](#put_after)(E, K, F, P, I);
  - unless [`back_before`](#back_before)(F, P, I);
  - unless [`setkey`](js-walk.rofl.md#setkey)(K).

<a id="put_after"></a>`put_after`(E, K, F, P, I) if all of:
  - [`construct`](#construct)(E);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
  - [`decl`](#decl)(D, `const`);
  - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node L [reads the key](js-bundles.rofl.md#mem) of X a key K;
  - [`assign`](#assign)(Y, L, something);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`nth`](#nth)(P, I, Y);
  - [`body`](#body)(F, P);
  - F [is nearest to](#nearest_v) E.

<a id="back_before"></a>`back_before`(F, P, I) if all of:
  - [`put_after`](#put_after)(something, something, F, P, I);
  - F [gives back](js-text.rofl.md#ret) a node R;
  - unless [`back_late`](#back_late)(F, P, I, R).

<a id="back_late"></a>`back_late`(F, P, I, R) if all of:
  - [`put_after`](#put_after)(something, something, F, P, I);
  - F [gives back](js-text.rofl.md#ret) a node R;
  - [`nth`](#nth)(P, J, S);
  - J > I;
  - [`inside`](#inside)(S, R).

`meets`(any(CD), M, J) if all of:
  - [`need_any`](#need_any)(CD, K, J);
  - K differs from "constructor";
  - [`look_below`](js-walk-made.rofl.md#look_below)(CD, K, M);
  - [`member_or_fn`](#member_or_fn)(M).

> `super.m()`: the class is written, the one the method's class stands on, whatever object `this` is

A node is asked run(an invocation C) if all of:
  - C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`super_read`](js-dataflow.rofl.md#super_read)(N, B, K);
  - [`look`](#look)(B, K, it);
  - it [is a function](js-text.rofl.md#is_fn).

> the nearest one: a class's own hides the one above

<a id="look"></a>`look`(CD, K, M) either:

1. if a class CD [holds for its objects](js-prototypes.rofl.md#field) K and M;
2. if all of:
   - [`stands_on`](js-prototypes.rofl.md#stands_on)(CD, S);
   - [`look`](#look)(S, K, M);
   - unless [`own_m`](#own_m)(CD, K).

<a id="own_m"></a>`own_m`(CD, K) if a class CD [holds for its objects](js-prototypes.rofl.md#field) K and some node.

`look_below`(CD, K, M) if a class B [stands on](#above) a class CD, and B [holds for its objects](js-prototypes.rofl.md#field) K and M.

<a id="member_or_fn"></a>`member_or_fn`(M) if some class [holds for its objects](js-prototypes.rofl.md#field) some key and M, and M [is a function](js-text.rofl.md#is_fn).

> (`o.k` with a `set k` of the class is no read of the function that sets it: only a write of `o.k` runs that)

`runs_plain`(C, M) if all of:
  - [`met_for`](#met_for)(C, M);
  - unless M [is a getter](js-named-calls.rofl.md#getter);
  - unless [`setter`](js-text.rofl.md#setter)(M);
  - unless [`in_box`](js-walk-container.rofl.md#in_box)(C, M).

<a id="met_for"></a>`met_for`(C, M) if all of:
  - [`met`](#met)(M, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
  - unless [`in_a_test`](js-walk-tables.rofl.md#in_a_test)(C).

> (a call written in a test runs no method of what another test made, js-walk-tables.rofl)

`met_for`(C, M) either:

1. if all of:
   - [`met_free`](js-walk-tables.rofl.md#met_free)(M, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - [`in_a_test`](js-walk-tables.rofl.md#in_a_test)(C);
2. if all of:
   - [`met_by_test`](js-walk-tables.rofl.md#met_by_test)(M, T, G);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - [`held_by_test`](js-walk-tables.rofl.md#held_by_test)(C, G);
3. if all of:
   - [`meets`](#meets)(else_this(E), M, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - [`held_by_test`](js-walk-tables.rofl.md#held_by_test)(C, something);
   - unless [`hides_from`](js-walk-tables.rofl.md#hides_from)(E, C).

<a id="met"></a>`met`(M, T) if [`meets`](#meets)(something, M, T).

`gives`(O, M, J) either:

1. if [`meets`](#meets)(O, M, J) and M [is a getter](js-named-calls.rofl.md#getter);
2. if all of:
   - [`meets`](#meets)(O, M, back(J));
   - unless M [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(M);
3. if all of:
   - [`meets`](#meets)(O, M, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, back(J));
   - [`plain_t`](js-walk-closures.rofl.md#plain_t)(T);
   - unless M [is a getter](js-named-calls.rofl.md#getter);
   - unless [`setter`](js-text.rofl.md#setter)(M).

`plain_t`(J) either:

1. if [`direct`](js-guards.rofl.md#direct)(J) in the walk;
2. if B [is asked in its frame](js-walk-language.rofl.md#framed) W and some job, and J is fm(B, W);
3. if B [is asked with no call at hand](js-walk-closures.rofl.md#loose) some job and J is fm(B, `loose`);
4. if [`lands_key`](js-walk.rofl.md#lands_key)(X, K, something) and J is ks(X, K);
5. if an object O [is asked of the object](js-walk-language.rofl.md#of) P and back(something), and J is ob(O, P).

M is asked with no call at hand J if [`loose_t`](js-walk-closures.rofl.md#loose_t)(M, T) and a job T [hands on](js-libraries.rofl.md#jobs) J.

`loose_t`(M, T) if [`given`](js-taint.rofl.md#given)(M, T) in the walk.

`given`(M, T), in the walk if [`gives`](js-walk-effects.rofl.md#gives)(something, M, T).

An object O is asked of the object N and J either:

1. if [`gives`](js-walk-effects.rofl.md#gives)(O, M, J) and N is ret(M);
2. if all of:
   - [`runs_on`](#runs_on)(any(CD), C, F);
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) some job;
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - O is any(CD);
   - N is ret(F);
   - J is rs(C).

> (`this.#pick(url)`: a private method is met by no key, and what it gives back of its object is asked the same)

Any(a class CD) is asked of the object ret(a node M) and rs(an invocation C) if all of:
  - [`called_private`](js-walk-rows.rofl.md#called_private)(C, M, something);
  - CD [has the private member](js-dataflow.rofl.md#private_member) some name at M;
  - C [is asked of its result](js-jsx.rofl.md#result) some job;
  - [`returns_own`](js-walk-language.rofl.md#returns_own)(M).

> the object is found from the result: what is done with `x.k()` is done to x, at k, to what it gives back

`hangs`(C, R, E) either:

1. if all of:
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
   - E is call(K);
   - unless [`from_keeper`](js-walk-lists.rofl.md#from_keeper)(C, something, something, something);
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(C);
   - unless [`named_call`](js-walk-derived.rofl.md#named_call)(C, F, something);
2. if all of:
   - [`returns_own`](js-walk-language.rofl.md#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`reads`](js-walk-sources.rofl.md#reads)(C);
   - a node C [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
   - E is read(K).

> a call by an interface runs many functions; on this object only the one its class holds
> (asked of the classes the call is made on, never of every class that holds the key)

<a id="runs_on"></a>`runs_on`(O, C, F) if all of:
  - [`called`](#called)(O, C);
  - an object O [is made of](#class_of) a class CD;
  - [`runs_of`](#runs_of)(C, CD, F).

<a id="runs_of"></a>`runs_of`(C, CD, F) if all of:
  - [`called_key`](#called_key)(C, K, CD);
  - [`key_run`](#key_run)(C, K, F);
  - [`look`](#look)(CD, K, F).

<a id="called_key"></a>`called_key`(C, K, CD) if all of:
  - [`called`](#called)(O, C);
  - [`call_key`](#call_key)(C, K);
  - an object O [is made of](#class_of) a class CD.

<a id="key_run"></a>`key_run`(C, K, F) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`bound`](js-named-calls.rofl.md#bound)(F);
  - [`call_key`](#call_key)(C, K).

`runs_on`(any(CD), C, F) if all of:
  - [`called`](#called)(any(CD), C);
  - [`key_run`](#key_run)(C, K, F);
  - [`look_below`](js-walk-made.rofl.md#look_below)(CD, K, F).

<a id="call_key"></a>`call_key`(C, K) either:

1. if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N and N [reads the key](js-bundles.rofl.md#mem) of some node a key K;
2. if [`reads`](js-walk-sources.rofl.md#reads)(C) and a node C [reads the key](js-bundles.rofl.md#mem) of some node a key K.

`returns_own`(F) either:

1. if [`from_field`](js-walk-sources.rofl.md#from_field)(ret(F), something);
2. if [`from_run`](js-walk-sources.rofl.md#from_run)(ret(F), something);
3. if [`own_via`](js-walk-sources.rofl.md#own_via)(F, something);
4. if [`own_thru`](js-walk-sources.rofl.md#own_thru)(F, something, something).

An object

- is asked of the object key(Y, K) and J if all of:
  - [`need`](js-named-calls.rofl.md#need)(it, K, J);
  - [`may_hold`](#may_hold)(it, Y);
  - [`place`](js-taint-checks.rofl.md#place)(Y, K) in the walk;
  - unless [`over_name`](#over_name)(K);
  - unless [`prim_place`](js-walk.rofl.md#prim_place)(key(Y, K)).
- is asked of the object key(a class Y, K) and J if all of:
  - [`still_of`](#still_of)(it, K, CD);
  - [`need`](js-named-calls.rofl.md#need)(it, K, J);
  - a class CD [stands on](#above) Y;
  - [`place`](js-taint-checks.rofl.md#place)(Y, K) in the walk;
  - unless [`prim_place`](js-walk.rofl.md#prim_place)(key(Y, K)).

Any(a class CD) is asked of the object key(a class B, K) and J if all of:
  - [`over_name`](#over_name)(K);
  - [`need`](js-named-calls.rofl.md#need)(any(CD), K, J);
  - B [stands on](#above) CD;
  - [`place`](js-taint-checks.rofl.md#place)(B, K) in the walk;
  - unless [`prim_place`](js-walk.rofl.md#prim_place)(key(B, K)).

An object is asked of the object key(Y, K) and what(X) if [`prim_need`](#prim_need)(it, Y, K, J) and [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X).

<a id="prim_need"></a>`prim_need`(O, X, K, J) if all of:
  - [`prim_key`](#prim_key)(K);
  - [`may_hold`](#may_hold)(O, X);
  - [`prim_field`](js-walk.rofl.md#prim_field)(X, K);
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - [`place`](js-taint-checks.rofl.md#place)(X, K) in the walk.

<a id="prim_key"></a>`prim_key`(K) if [`prim_field`](js-walk.rofl.md#prim_field)(something, K).

`place`(X, K), in the walk either:

1. if a class X [keeps](js-walk-language.rofl.md#kept) K and some node;
2. if [`ctorp`](js-text.rofl.md#ctorp)(X, K, something).

> from a place of the object to the next one

`need`(O, K, J) either:

1. if an object O [is asked of the object](js-walk-language.rofl.md#of) P and J, and [`from_field`](js-walk-sources.rofl.md#from_field)(P, K);
2. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) P and T;
   - [`plain_t`](js-walk-closures.rofl.md#plain_t)(T);
   - [`from_run`](js-walk-sources.rofl.md#from_run)(P, K);
   - J is back(T);
3. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) P and back(something);
   - [`from_run`](js-walk-sources.rofl.md#from_run)(P, K);
   - J is back(ob(O, P));
4. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and T;
   - [`plain_t`](js-walk-closures.rofl.md#plain_t)(T);
   - [`own_via`](js-walk-sources.rofl.md#own_via)(M, call(K));
   - J is back(T);
5. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and back(something);
   - [`own_via`](js-walk-sources.rofl.md#own_via)(M, call(K));
   - J is back(ob(O, ret(M)));
6. if an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and J, and [`own_via`](js-walk-sources.rofl.md#own_via)(M, read(K));
7. if all of:
   - an object O [is asked of the object](js-walk-language.rofl.md#of) ret(M) and T;
   - [`plain_t`](js-walk-closures.rofl.md#plain_t)(T);
   - [`own_thru`](js-walk-sources.rofl.md#own_thru)(M, K, W);
   - J is th(W, T).

`th`(W, T) if [`need`](js-named-calls.rofl.md#need)(something, something, th(W, T)).

A job N hands on a job E either:

1. if [`th`](js-named-calls.rofl.md#th)(call(K), T), N is th(call(K), T), and E is at(K, back(T));
2. if [`th`](js-named-calls.rofl.md#th)(read(K), T), N is th(read(K), T), and E is at(K, T).

`free`(J) if [`th`](js-named-calls.rofl.md#th)(W, T) and th(W, T) [hands on](js-libraries.rofl.md#jobs) a job J.

> (`this.root = root || this`: what is asked of the field is asked of the object that holds it)

<a id="self_asked"></a>`self_asked`(O, J) either:

1. if all of:
   - [`from_self`](#from_self)(P, T);
   - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
   - unless [`apart_this`](js-walk-tables.rofl.md#apart_this)(T);
2. if all of:
   - [`apart_this`](js-walk-tables.rofl.md#apart_this)(T);
   - [`from_self`](#from_self)(P, T);
   - any(CD) [is asked of the object](js-walk-language.rofl.md#of) P and J;
   - [`of_any`](js-walk-made.rofl.md#of_any)(any(CD));
   - O is else_this(T);
3. if all of:
   - [`self_else`](js-walk-tables.rofl.md#self_else)(T, something, I);
   - [`from_self`](#from_self)(P, T);
   - o(C, W, E) [is asked of the object](js-walk-language.rofl.md#of) P and J;
   - O is o(C, W, E);
   - unless [`hands_object`](js-walk-tables.rofl.md#hands_object)(C, I).

An object

- asks of the object J if [`self_asked`](#self_asked)(it, J).
- asks of the object at(K, J) if [`self_asked`](#self_asked)(it, cp(F, I)) and cp(F, I) [hands on](js-libraries.rofl.md#jobs) at(K, J).

<a id="from_self"></a>`from_self`(key(X, K), T) if all of:
  - key(a class X, K) [is filled from](js-walk-language.rofl.md#src) a node T;
  - T [is the this of](js-text.rofl.md#this_of) some function;
  - T [is the this of the class](js-prototypes.rofl.md#in_class) X;
  - unless [`told_by_heir`](#told_by_heir)(T).

> (`this.context = context || this` of a class with heirs: whether an object holds itself is said in the `super(..)` of each heir, not followed)

<a id="told_by_heir"></a>`told_by_heir`(T) if all of:
  - [`logical`](#logical)(something, something, P, T);
  - [`param`](js-named-calls.rofl.md#param)(P, F, something);
  - a node T [is the this of](js-text.rofl.md#this_of) F;
  - T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - [`has_heir`](js-walk-tables.rofl.md#has_heir)(CD).

`keyed`(key(A, K), J) if some object [is asked of the object](js-walk-language.rofl.md#of) key(A, K) and J.

<a id="asks_f"></a>`asks_f`(E, P) either:

1. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_else`](js-walk-lists.rofl.md#from_else)(P, E);
2. if [`keyed`](js-text.rofl.md#keyed)(P, something) and [`from_new`](js-walk-sources.rofl.md#from_new)(P, E).

<a id="place_f"></a>`place_f`(P, T) if [`keyed`](js-text.rofl.md#keyed)(P, T), unless [`prim_place`](js-walk.rofl.md#prim_place)(P).

A job N hands on a job E either:

1. if all of:
   - [`prim_place`](js-walk.rofl.md#prim_place)(P);
   - [`keyed`](js-text.rofl.md#keyed)(P, T);
   - [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X);
   - N is fd(P);
   - E is what(X);
2. if some node [is asked](js-bundles.rofl.md#does) what(A), N is what(A), and E is what(A).

> A FIELD IS ASKED ONCE too: `fd(P)` is all that is asked of the place P of a class

A node is asked fd(P) if [`asks_f`](#asks_f)(it, P) and fd(P) [is a job of its own](js-walk-questions.rofl.md#tok).

A job N hands on a job J either:

1. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) J;
   - [`free`](js-named-calls.rofl.md#free)(J);
   - N is fd(P);
2. if [`place_f`](#place_f)(P, back(T)), N is fd(P), and J is back(T).

<a id="run_f"></a>`run_f`(P, C) if [`place_f`](#place_f)(P, T) and a job T [hands on](js-libraries.rofl.md#jobs) run(C).

A node E is asked a job N either:

1. if [`run_f`](#run_f)(P, C), [`asks_f`](#asks_f)(E, P), and N is run(C);
2. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) run_on(O, C);
   - [`asks_f`](#asks_f)(E, P);
   - N is run_on(O, C);
3. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) own(O, J);
   - [`asks_f`](#asks_f)(E, P);
   - N is own(O, J).

An invocation is asked of its result J if key(A, K) [comes from the call](js-walk-sources.rofl.md#from_call) it and ks(A, K) [hands on](js-libraries.rofl.md#jobs) J.

<a id="put_on"></a>`put_on`(O, K, V) if an object O [asks of the object](js-named-calls.rofl.md#inst) put(K, V).

`lands`(V, T), in the walk if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, T);
  - [`put_on`](#put_on)(O, K, V);
  - unless [`lent_well`](js-walk-rows.rofl.md#lent_well)(V).

<a id="need_any"></a>`need_any`(CD, K, T) if [`need`](js-named-calls.rofl.md#need)(any(CD), K, T).

<a id="put_below"></a>`put_below`(CD, K, V) if all of:
  - [`put_on`](#put_on)(O, K, V);
  - an object O [is made of](#class_of) a class B;
  - B [stands on](#above) a class CD.

`asks_f`(V, fk(CD, K)) if [`put_below`](#put_below)(CD, K, V) and [`need_any`](#need_any)(CD, K, something).

`place_f`(fk(CD, K), T) if [`need_any`](#need_any)(CD, K, T), unless [`prim_place`](js-walk.rofl.md#prim_place)(fk(CD, K)).

Fd(fk(CD, K)) hands on what(X) if all of:
  - [`prim_place`](js-walk.rofl.md#prim_place)(fk(CD, K));
  - [`need_any`](#need_any)(CD, K, T);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X).

> a parameter kept in a field: only what the calls on this object hand in

`fed`(O, M, I, J) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`from_param`](js-walk-sources.rofl.md#from_param)(P, M, I);
  - unless [`a_ctor`](js-walk-sources.rofl.md#a_ctor)(M).

`fed`(O, M, I, what(X)) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`text_param`](js-walk-sources.rofl.md#text_param)(P, M, I);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X);
  - unless [`a_ctor`](js-walk-sources.rofl.md#a_ctor)(M).

> a field of the base class is filled by the constructor of every class that stands on it; an object of one of them is made by
> its own constructor, by the nearest above, or by one of a class below, and by no brother's

`fed`(O, M, I, J) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`from_param`](js-walk-sources.rofl.md#from_param)(P, M, I);
  - O [is made of](#class_of) a class CD;
  - [`makes`](#makes)(CD, M).

`fed`(O, M, I, what(X)) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`text_param`](js-walk-sources.rofl.md#text_param)(P, M, I);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X);
  - O [is made of](#class_of) a class CD;
  - [`makes`](#makes)(CD, M).

<a id="makes"></a>`makes`(CD, M) either:

1. if [`builds`](js-walk-literals.rofl.md#builds)(CD, M);
2. if a class B [stands on](#above) CD and [`builds`](js-walk-literals.rofl.md#builds)(B, M).

`lands`(X, J), in the walk if all of:
  - [`fed`](js-named-calls.rofl.md#fed)(o(X, W, E), M, I, J);
  - [`runs_on`](#runs_on)(o(X, W, E), C, M);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="fed_new"></a>`fed_new`(X, W, E, I, J) if [`fed`](js-named-calls.rofl.md#fed)(o(X, W, E), M, I, J) and [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk.

`lands`(Y, J), in the walk either:

1. if [`fed_new`](#fed_new)(X, something, E, I, J) and [`own_side`](#own_side)(E, I, Y);
2. if all of:
   - [`fed_new`](#fed_new)(`top`, something, E, I, J);
   - an invocation E [gets](js-jsx.rofl.md#arg) at an index I Y;
   - [`outer`](#outer)(E, I).

<a id="brought"></a>`brought`(X, W, B, J) if all of:
  - [`fed_new`](#fed_new)(X, W, E, I, J);
  - [`outer_arg`](#outer_arg)(E, I, F, N);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - an invocation X [gets](js-jsx.rofl.md#arg) at an index N a node B.

`lands`(B, T), in the walk if [`brought`](#brought)(something, something, B, T), unless B [is a function](js-text.rofl.md#is_fn).

<a id="brought_fn"></a>`brought_fn`(W, B, J) if [`brought`](#brought)(something, W, B, J) and B [is a function](js-text.rofl.md#is_fn).

A node is asked run(C) if [`brought_fn`](#brought_fn)(something, it, T) and [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C)).

B is asked in its frame W and J if [`brought_back`](#brought_back)(B, W, T) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J).

<a id="brought_back"></a>`brought_back`(B, W, T) if [`brought_fn`](#brought_fn)(W, B, back(T)).

`brought_back`(B, W, S) if all of:
  - [`brought_fn`](#brought_fn)(W, B, T);
  - [`plain_t`](js-walk-closures.rofl.md#plain_t)(T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, back(S)).

M is asked of its argument at an index I a job J either:

1. if all of:
   - [`fed`](js-named-calls.rofl.md#fed)(any(CD), M, I, T);
   - [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J);
   - unless [`own_key_fn`](#own_key_fn)(M, I, J);
2. if [`fed`](js-named-calls.rofl.md#fed)(s(CD), M, I, T) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, J).

> A FUNCTION HANDED TO `new` AND RUN BY A METHOD ON WHAT THE METHOD IS HANDED: `new Keyed(k => ..)`, `get(k) { .. this.toKey(k) .. }`.
> `run_on(made(E), C)`: C runs it for the objects made at E, so what it is handed comes from the calls on those and on no others.

<a id="filled_by"></a>`filled_by`(CD, K, M, I) either:

1. if all of:
   - a class CD [keeps](js-walk-language.rofl.md#kept) K and V;
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, M, I) in the walk;
   - [`a_ctor`](js-walk-sources.rofl.md#a_ctor)(M);
2. if [`ctorp`](js-text.rofl.md#ctorp)(CD, K, I) and a class CD [is built by](js-prototypes.rofl.md#ctor) M;
3. if all of:
   - [`super_call`](js-walk-language.rofl.md#super_call)(S, G);
   - an invocation S [gets](js-jsx.rofl.md#arg) at an index L a node X;
   - [`filled_by`](#filled_by)(CD, K, G, L);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk;
   - [`a_ctor`](js-walk-sources.rofl.md#a_ctor)(M).

`super_call`(S, G) if [`sup`](js-text.rofl.md#sup)(S) and [`settled`](js-jsx.rofl.md#settled)(S, G).

<a id="passes_own"></a>`passes_own`(C, CD, K) either:

1. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - a class CD [reads its own key](#own_mem) N and K;
   - C [gets](js-jsx.rofl.md#arg) at some index a node X;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
   - F [is a member of a class](js-prototypes.rofl.md#member_fn);
2. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - a class CD [reads its own key](#own_mem) N and K;
   - C [gets](js-jsx.rofl.md#arg) at some index a node X;
   - CD [reads its own key](#own_mem) X and some key.

<a id="made_run"></a>`made_run`(M, I, C) if [`passes_own`](#passes_own)(C, CD, K) and [`filled_by`](#filled_by)(CD, K, M, I).

<a id="own_key_fn"></a>`own_key_fn`(M, I, run(C)) if [`made_run`](#made_run)(M, I, C).

A node is asked run_on(Z, C) if [`made_run`](#made_run)(M, I, C) and [`handed_new`](#handed_new)(Z, M, I, it).

> (only of a parameter that is run so, or asked beside: of all of them it is every caller of every maker by all it hands)

<a id="new_asked"></a>`new_asked`(M, I) either:

1. if [`made_run`](#made_run)(M, I, something);
2. if [`beside`](js-walk-closures.rofl.md#beside)(something, M, I, something).

<a id="handed_new"></a>`handed_new`(made(E), M, I, V) if all of:
  - [`new_asked`](#new_asked)(M, I);
  - [`new_at`](js-jsx.rofl.md#new_at)(E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
  - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node V;
  - unless [`maker_new`](#maker_new)(E).

> `const el = (tag, props) => new Drawn(tag, props)`: what each call X of `el` had made is a thing of its own, `made(X, E)`

<a id="maker_new"></a>`maker_new`(E) if [`new_of`](js-callgraph.rofl.md#new_of)(E, something) in the walk.

`new_of`(E, F), in the walk if [`outer_arg`](#outer_arg)(E, something, F, something).

`handed_new`(Y, M, I, V) either:

1. if all of:
   - [`new_asked`](#new_asked)(M, I);
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, F) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
   - [`outer_arg`](#outer_arg)(E, I, F, N);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index N a node V;
   - Y is made(X, E);
2. if all of:
   - [`new_asked`](#new_asked)(M, I);
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, F) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
   - [`own_side`](#own_side)(E, I, V);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - Y is made(X, E).

> (`constructor(h, key = t => t) { this.set = new Keyed(h, key) }`: the default where X hands nothing there; `made(top, E)` where no X is seen)

`handed_new`(Y, M, I, V) either:

1. if all of:
   - [`new_asked`](#new_asked)(M, I);
   - [`default_there`](#default_there)(E, M, I, F, N, V);
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - Y is made(X, E);
   - unless an invocation X [passes](js-dataflow.rofl.md#arg_at) some node at an index N;
2. if all of:
   - [`new_asked`](#new_asked)(M, I);
   - [`default_there`](#default_there)(E, M, I, something, something, V);
   - Y is made(`top`, E);
3. if all of:
   - [`new_asked`](#new_asked)(M, I);
   - [`maker_new`](#maker_new)(E);
   - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
   - [`own_side`](#own_side)(E, I, V);
   - Y is made(`top`, E).

<a id="default_there"></a>`default_there`(E, M, I, F, N, V) if all of:
  - [`outer_arg`](#outer_arg)(E, I, F, N);
  - [`x_pdef`](js-text.rofl.md#x_pdef)(F, N, V);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk.

<a id="made_there"></a>`made_there`(N, Y) either:

1. if all of:
   - [`obj_new`](#obj_new)(E, o(`top`, `top`, E));
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, something) in the walk;
   - N is made(`top`, E);
   - Y is o(`top`, `top`, E);
2. if all of:
   - [`obj_new`](#obj_new)(E, o(X, W, E));
   - [`maker_new`](#maker_new)(E);
   - N is made(X, E);
   - Y is o(X, W, E);
3. if all of:
   - [`obj_new`](#obj_new)(E, o(`top`, `top`, E));
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, F) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is made(X, E);
   - Y is o(`top`, `top`, E).

`fed`(O, M, I, T) if [`into`](js-walk-arms.rofl.md#into)(Z, M, I, T) and [`made_there`](#made_there)(Z, O).

`made_there`(made(E), O) if [`obj_new`](#obj_new)(E, O).

> `this.eq(this.value, v)`: what lies in another field of the very object that keeps the function

`need`(O, K, T) if all of:
  - [`given_own`](#given_own)(Z, X, T);
  - [`made_there`](#made_there)(Z, O);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, K) in the walk;
  - [`may_hold`](#may_hold)(O, CD).

> (and where that field was handed to the constructor, what this `new` handed: `constructor(public tag, public props)`, `this.tag(this.props)`)

`lands`(V, T), in the walk if [`beside`](js-walk-closures.rofl.md#beside)(Z, M, I, T) and [`handed_new`](#handed_new)(Z, M, I, V).

`beside`(Z, M, I, T) if all of:
  - [`given_own`](#given_own)(Z, X, T);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, K) in the walk;
  - [`filled_by`](#filled_by)(CD, K, M, I).

> an argument of `new` inside a function that is that function's own parameter

<a id="hand"></a>`hand`(E, I, Y) if [`new_at`](js-jsx.rofl.md#new_at)(E) and an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node Y.

`hand`(E, I, X) if [`hand`](#hand)(E, I, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="outer_arg"></a>`outer_arg`(E, I, F, N) if [`hand`](#hand)(E, I, X) and [`param`](js-named-calls.rofl.md#param)(X, F, N).

<a id="outer"></a>`outer`(E, I) if [`outer_arg`](#outer_arg)(E, I, something, something).

> ...and what is of `new` itself, whoever called: `new Paths(at ?? (k => join(k)))`, the second

<a id="own_side"></a>`own_side`(E, I, X) either:

1. if all of:
   - [`hand`](#hand)(E, I, something);
   - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - unless [`outer`](#outer)(E, I);
2. if all of:
   - [`outer`](#outer)(E, I);
   - [`hand`](#hand)(E, I, X);
   - unless [`a_param`](#a_param)(X);
   - unless a node X [is the value of](js-bundles.rofl.md#takes) some node.

> A METHOD THE CLASSES BELOW FILL IN. `drop(k, o) { .. this.kill(k, o) .. }` where `make` and `kill` are written by each class below: what
> the `kill` of U is handed was made by the `make` of U. What it asks of its parameter goes up with its class, `own(any(U), as(M, I))`,
> and a call on `this` it comes to is of the method U has.
>   filled_below[walk](C, K, B)  C calls `this.K(..)` in the class B, and two classes below B write K, each its own
>   below_fills[walk](B, K, U, M)  the class U below B writes K, the method M

<a id="own_called"></a>`own_called`(C, K, B) if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N, and a class B [reads its own key](#own_mem) N and K.

<a id="key_called_on"></a>`key_called_on`(B, K) if [`own_called`](#own_called)(something, K, B).

<a id="below_fills"></a>`below_fills`(B, K, U, a [function](js-callgraph.rofl.md#fn_node) M) if all of:
  - [`key_called_on`](#key_called_on)(B, K);
  - a class U [holds for its objects](js-prototypes.rofl.md#field) K and M;
  - U [is said to stand on](js-walk-derived.rofl.md#above_said) a class B;
  - U differs from B.

<a id="filled_often"></a>`filled_often`(B, K) if all of:
  - [`below_fills`](#below_fills)(B, K, U, something);
  - [`below_fills`](#below_fills)(B, K, V, something);
  - U differs from V.

<a id="filled_below"></a>`filled_below`(C, K, B) if [`own_called`](#own_called)(C, K, B) and [`filled_often`](#filled_often)(B, K).

<a id="filled_call"></a>`filled_call`(C) if [`filled_below`](#filled_below)(C, something, something).

<a id="goes_down"></a>`goes_down`(C, M, U) if [`filled_below`](#filled_below)(C, K, B) and [`below_fills`](#below_fills)(B, K, U, M).

>   down_arg[walk](C, I, A)  what C hands as its argument I is of the class itself: a field of `this`, what such a method gave back, a part
>     of a row of such (below). `this.run(accessor, editor)` of what came from elsewhere is asked as any other argument is

`by_class`(C, M, I), in the walk if [`goes_down`](#goes_down)(C, M, something) and [`down_arg`](#down_arg)(C, I, something).

<a id="down_arg"></a>`down_arg`(C, I, X) if all of:
  - [`filled_call`](#filled_call)(C);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - unless [`framed_arg`](js-walk-closures.rofl.md#framed_arg)(C, I);
  - unless [`from_afar`](#from_afar)(X).

<a id="down_from"></a>`down_from`(Z, N) either:

1. if all of:
   - [`filled_call`](#filled_call)(C);
   - an invocation C [gets](js-jsx.rofl.md#arg) at some index a node Z;
   - N is Z;
2. if [`down_from`](#down_from)(Z, X) and a node X [is the value of](js-bundles.rofl.md#takes) N.

<a id="from_afar"></a>`from_afar`(Y) if all of:
  - [`down_from`](#down_from)(Y, X);
  - unless a node X [is the value of](js-bundles.rofl.md#takes) some node;
  - unless [`of_class`](js-walk-effects.rofl.md#of_class)(X).

`of_class`(X) either:

1. if [`filled_call`](#filled_call)(X);
2. if [`of_row`](#of_row)(X);
3. if [`own_key`](js-dataflow.rofl.md#own_key)(something, X, something) in the walk.

`given_own`(any(U), X, as(M, I)) if all of:
  - [`asked_down`](#asked_down)(M, I);
  - [`goes_down`](#goes_down)(C, M, U);
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, M);
  - [`down_arg`](#down_arg)(C, I, X).

`plain_t`(as(M, I)) if [`asked_down`](#asked_down)(M, I).

<a id="asked_down"></a>`asked_down`(M, I) if as(M, I) [is a job of its own](js-walk-questions.rofl.md#tok) and [`by_class`](js-answers.rofl.md#by_class)(something, M, I) in the walk.

> (`this.request(this.process)`, and `request(callback) { callback(x) }` of a class below: the method of this very class is run there)

`given_own`(any(U), Y, run(X)) if all of:
  - [`class_runs`](#class_runs)(M, I, X);
  - [`goes_down`](#goes_down)(C, M, U);
  - [`runs_plain`](js-jsx.rofl.md#runs_plain)(C, M);
  - [`down_arg`](#down_arg)(C, I, Y).

<a id="class_runs"></a>`class_runs`(M, I, X) if [`by_class`](js-answers.rofl.md#by_class)(something, M, I) in the walk and M [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(X).

Run(X) hands on run(X) if [`class_runs`](#class_runs)(something, something, X).

<a id="own_asked"></a>`own_asked`(C, O, T) either:

1. if [`filled_call`](#filled_call)(C) and an invocation C [is asked of its result](js-jsx.rofl.md#result) own(O, T);
2. if [`filled_call`](#filled_call)(C), and a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and own(O, T).

<a id="own_from"></a>`own_from`(C, O, U) if [`own_asked`](#own_asked)(C, O, something) and an object O [is made of](#class_of) a class U.

<a id="own_out"></a>`own_out`(F, O, T) if all of:
  - [`own_asked`](#own_asked)(C, O, T);
  - [`of_this_class`](#of_this_class)(C, O, F);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

> (`make(k) { return this.factory(k) }`, `return this.kept`, `return this.kept.of(k)`, `return k.copy()`: what such a return leads to)

A node is asked own(O, T) if all of:
  - [`own_out`](#own_out)(F, O, T);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) it;
  - [`leads_far`](#leads_far)(it).

`need`(O, K, T) if all of:
  - [`own_out`](#own_out)(F, O, T);
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk;
  - [`may_hold`](#may_hold)(O, CD).

<a id="leads_far"></a>`leads_far`(E) either:

1. if an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N and [`of_own`](js-walk-sources.rofl.md#of_own)(N);
2. if [`thru`](js-walk-sources.rofl.md#thru)(E);
3. if [`by_param`](js-walk-sources.rofl.md#by_param)(E, something).

<a id="of_this_class"></a>`of_this_class`(C, O, F) either:

1. if all of:
   - [`own_from`](#own_from)(C, O, U);
   - [`filled_below`](#filled_below)(C, K, B);
   - a class U [is said to stand on](js-walk-derived.rofl.md#above_said) a class B;
   - [`look`](#look)(U, K, F);
2. if all of:
   - [`own_from`](#own_from)(C, O, U);
   - [`goes_down`](#goes_down)(C, F, V);
   - a class V [is said to stand on](js-walk-derived.rofl.md#above_said) a class U;
3. if all of:
   - [`own_from`](#own_from)(C, O, U);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - unless [`on_line`](#on_line)(C, U).

<a id="on_line"></a>`on_line`(C, U) if [`filled_below`](#filled_below)(C, something, B) and a class U [is said to stand on](js-walk-derived.rofl.md#above_said) a class B.

<a id="asked_lit"></a>`asked_lit`(E, T) if [`own_does`](#own_does)(E, T) and [`lit_tok`](js-walk-values.rofl.md#lit_tok)(T).

<a id="own_does"></a>`own_does`(E, T) if a node E [is asked](js-bundles.rofl.md#does) own(something, T) and [`value_end`](js-named-calls.rofl.md#value_end)(E).

> (what comes back so to a call may be an object the function made: the question is opened at that object)

O(C, W, E) asks of the object J if [`own_inst`](#own_inst)(C, W, E, T) and [`jobs_to`](js-walk.rofl.md#jobs_to)(T, J).

<a id="own_inst"></a>`own_inst`(C, W, E, T) if o(C, W, E) [asks of the object](js-named-calls.rofl.md#inst) own(something, T).

<a id="asked_again"></a>`asked_again`(T) if [`own_inst`](#own_inst)(something, something, something, T).

> `r = { n: 0, o: this.make(k) }; this.m.set(k, r)`, and later `this.kill(k, r.o)`: where all that lies in the field are such rows, the
> part of the row is what the same class made
>   row_part[walk](A, B, K, P)   A reads the part P of what lies in the place K of the objects of B

`given_own`(O, W, T) if all of:
  - [`given_own`](#given_own)(O, X, T);
  - [`row_part`](#row_part)(X, B, K, P);
  - [`may_hold`](#may_hold)(O, B);
  - [`row_here`](#row_here)(B, K, E);
  - [`has`](js-jsx.rofl.md#has)(E, P, W).

<a id="of_row"></a>`of_row`(X) if [`row_part`](#row_part)(X, something, something, something).

<a id="row_part"></a>`row_part`(X, B, K, P) if all of:
  - [`part_read`](js-named-calls.rofl.md#part_read)(X, B, K, P);
  - [`row_here`](#row_here)(B, K, something);
  - unless [`odd_row`](#odd_row)(B, K, P).

`part_read`(Y, B, K, P) if all of:
  - [`filled_below`](#filled_below)(C, something, something);
  - an invocation C [gets](js-jsx.rofl.md#arg) at some index a node Y;
  - Y [reads the key](js-bundles.rofl.md#mem) of a node X a key P;
  - [`lies_in`](#lies_in)(X, B, K);
  - [`key_called_on`](#key_called_on)(B, something).

<a id="lies_in"></a>`lies_in`(X, B, K) either:

1. if [`own_key`](js-dataflow.rofl.md#own_key)(B, X, K) in the walk;
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`lies_in`](#lies_in)(Y, B, K).

<a id="row_from"></a>`row_from`(B, K, V) if [`part_read`](js-named-calls.rofl.md#part_read)(something, B, K, something), and a class B [keeps](js-walk-language.rofl.md#kept) K and V.

`row_from`(B, K, Y) if [`row_from`](#row_from)(B, K, V) and a node V [is the value of](js-bundles.rofl.md#takes) a node Y.

<a id="row_here"></a>`row_here`(B, K, E) if [`row_from`](#row_from)(B, K, E) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(E).

<a id="odd_row"></a>`odd_row`(B, K, P) if all of:
  - [`part_read`](js-named-calls.rofl.md#part_read)(something, B, K, P);
  - [`row_here`](#row_here)(B, K, E);
  - unless [`row_has`](#row_has)(E, P).

<a id="row_has"></a>`row_has`(E, P) if [`row_here`](#row_here)(something, something, E) and [`has`](js-jsx.rofl.md#has)(E, P, something).

`odd_row`(B, K, P) if all of:
  - [`part_read`](js-named-calls.rofl.md#part_read)(something, B, K, P);
  - [`row_from`](#row_from)(B, K, V);
  - unless [`literal_obj`](js-bundles.rofl.md#literal_obj)(V);
  - unless a node V [is the value of](js-bundles.rofl.md#takes) some node;
  - unless [`own_key`](js-dataflow.rofl.md#own_key)(B, V, K) in the walk.

