---
world: js-walk-objects
books: code, flow, tree, walk
default: walk
---

# js-walk-objects

> js-walk-objects.rofl — WHAT IS ASKED OF ONE OBJECT AND OF ITS CLASS: `o(C, E)` made at one `new` for one call, `any(CD)` any object of the class, the
> function handed to it and run by its body, the member found by the class, the place of a field. A part of the walk (js-walk.rofl says what a job is).

> A FUNCTION HANDED TO AN OBJECT AND RUN BY ITS BODY. The class keeps a function of its own in a field (`this._event = cb => ..`).
> What is handed to that function on the object O is run, inside the body, by O: `run_on(O, C)`.

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-dataflow, in the code: [private_member](js-dataflow.rofl.md#private_member), [private_method](js-dataflow.rofl.md#private_method)
- from js-dataflow, in the flow: [class_method_of](js-dataflow.rofl.md#class_method_of), [is_param](js-dataflow.rofl.md#is_param), [own_key](js-dataflow.rofl.md#own_key), [super_of](js-dataflow.rofl.md#super_of), [super_read](js-dataflow.rofl.md#super_read)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result), [settled](js-jsx.rofl.md#settled), [spread](js-jsx.rofl.md#spread)
- from js-named-calls: [born](js-named-calls.rofl.md#born), [bound](js-named-calls.rofl.md#bound), [class_of](js-named-calls.rofl.md#class_of), [fed](js-named-calls.rofl.md#fed), [free](js-named-calls.rofl.md#free), [getter](js-named-calls.rofl.md#getter), [inst](js-named-calls.rofl.md#inst), [jobs](js-named-calls.rofl.md#jobs), [kept_in](js-named-calls.rofl.md#kept_in), [need](js-named-calls.rofl.md#need), [new_seen](js-named-calls.rofl.md#new_seen), [param](js-named-calls.rofl.md#param), [th](js-named-calls.rofl.md#th)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn), [stands_on](js-prototypes.rofl.md#stands_on)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-taint, in the taint: [carries](js-taint.rofl.md#carries)
- from js-taint-checks, in the taint: [place](js-taint-checks.rofl.md#place)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [elof](js-text.rofl.md#elof), [hands](js-text.rofl.md#hands), [is_fn](js-text.rofl.md#is_fn), [keyed](js-text.rofl.md#keyed), [own_body_call](js-text.rofl.md#own_body_call), [rest](js-text.rofl.md#rest), [setter](js-text.rofl.md#setter), [sup](js-text.rofl.md#sup), [supm](js-text.rofl.md#supm), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of)
- from js-types, in the typed: [given](js-types.rofl.md#given)
- from js-walk: [at_keeper](js-walk.rofl.md#at_keeper), [jobs_to](js-walk.rofl.md#jobs_to), [lands_key](js-walk.rofl.md#lands_key), [prim_field](js-walk.rofl.md#prim_field), [prim_place](js-walk.rofl.md#prim_place)
- from js-walk-arms: [enter](js-walk-arms.rofl.md#enter), [into](js-walk-arms.rofl.md#into), [list_in_arm](js-walk-arms.rofl.md#list_in_arm), [socket](js-walk-arms.rofl.md#socket)
- from js-walk-closures: [beside](js-walk-closures.rofl.md#beside), [far_arg](js-walk-closures.rofl.md#far_arg), [framed_arg](js-walk-closures.rofl.md#framed_arg), [loose](js-walk-closures.rofl.md#loose), [plain_t](js-walk-closures.rofl.md#plain_t)
- from js-walk-container: [in_box](js-walk-container.rofl.md#in_box)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said), [class_by_call](js-walk-derived.rofl.md#class_by_call), [named_call](js-walk-derived.rofl.md#named_call)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy), [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language: [direct](js-walk-language.rofl.md#direct), [framed](js-walk-language.rofl.md#framed), [kept](js-walk-language.rofl.md#kept), [of](js-walk-language.rofl.md#of), [returns_own](js-walk-language.rofl.md#returns_own), [super_call](js-walk-language.rofl.md#super_call)
- from js-walk-lists: [el_mem](js-walk-lists.rofl.md#el_mem), [from_else](js-walk-lists.rofl.md#from_else), [from_keeper](js-walk-lists.rofl.md#from_keeper)
- from js-walk-literals: [asked](js-walk-literals.rofl.md#asked), [builds](js-walk-literals.rofl.md#builds)
- from js-walk-made: [look_below](js-walk-made.rofl.md#look_below)
- from js-walk-questions: [jobs_in](js-walk-questions.rofl.md#jobs_in), [reader](js-walk-questions.rofl.md#reader), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [a_ctor](js-walk-sources.rofl.md#a_ctor), [from_call](js-walk-sources.rofl.md#from_call), [from_field](js-walk-sources.rofl.md#from_field), [from_new](js-walk-sources.rofl.md#from_new), [from_param](js-walk-sources.rofl.md#from_param), [from_run](js-walk-sources.rofl.md#from_run), [hands_inside](js-walk-sources.rofl.md#hands_inside), [inner](js-walk-sources.rofl.md#inner), [of_own](js-walk-sources.rofl.md#of_own), [own_thru](js-walk-sources.rofl.md#own_thru), [own_via](js-walk-sources.rofl.md#own_via), [reads](js-walk-sources.rofl.md#reads), [text_param](js-walk-sources.rofl.md#text_param)
- from js-walk-values: [asks_what](js-walk-values.rofl.md#asks_what)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="kept_fn"></a>F is kept if [`kept_in`](js-named-calls.rofl.md#kept_in)(something, F).
- `runs`(C, B), in the walk if [`ran_on`](#ran_on)(something, C, B).
- <a id="of_scope"></a>A node is the this of some class if it [is the this of the class](js-prototypes.rofl.md#in_class) some class.
- Fd(P) is a door if fd(P) [hands on](js-named-calls.rofl.md#jobs) some job.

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

`own_run`(F, C) if [`own_run_in`](#own_run_in)(F, C, something).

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
  - unless [`to_own`](#to_own)(it).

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
   - [`asked`](js-walk-literals.rofl.md#asked)(U, `each`, T);
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - I >= P;
   - unless [`list_in_arm`](js-walk-arms.rofl.md#list_in_arm)(U);
2. if all of:
   - [`asked`](js-walk-literals.rofl.md#asked)(U, nth(K), T);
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
   - [`from_new`](js-walk-sources.rofl.md#from_new)(ret(F), E);
   - N is o(C, `top`, E);
2. if all of:
   - a node C [is asked within](js-walk-sources.rofl.md#inner) a frame W and J;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](js-walk-sources.rofl.md#from_new)(ret(F), E);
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

An object is made of a class CD if [`obj_new`](#obj_new)(E, it) and [`new_seen`](js-named-calls.rofl.md#new_seen)(E, CD).

<a id="obj_new"></a>`obj_new`(E, o(C, W, E)) if o(C, W, E) [asks of the object](js-named-calls.rofl.md#inst) some job.

An object N is made of a class CD either:

1. if all of:
   - CD [stands as a class](js-prototypes.rofl.md#cls);
   - N is s(CD);
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(CD);
2. if CD [stands as a class](js-prototypes.rofl.md#cls) and N is any(CD).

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

<a id="own_mem"></a>A class reads its own key N and K if N [reads the key](js-bundles.rofl.md#mem) of a node T K and T [is the this of the class](js-prototypes.rofl.md#in_class) it.

`own_key`(CD, N, K), in the walk either:

1. if a class CD [reads its own key](#own_mem) N and K;
2. if [`el_mem`](js-walk-lists.rofl.md#el_mem)(N, T, K) and a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

> what a body does with `this` is done to any object of the class

Any(a class CD) asks of the object J if a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD and T [is asked](js-bundles.rofl.md#does) J.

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

1. if an object O [is made of](js-named-calls.rofl.md#class_of) a class CD and CD [stands on](#above) a class X;
2. if a class X [stands on](#above) a class CD and O is any(CD).

<a id="meets"></a>`meets`(O, M, J) either:

1. if all of:
   - an object O [is made of](js-named-calls.rofl.md#class_of) a class CD;
   - [`need`](js-named-calls.rofl.md#need)(O, K, J);
   - K differs from "constructor";
   - [`look`](#look)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
2. if all of:
   - [`need_any`](#need_any)(CD, K, J);
   - K differs from "constructor";
   - [`look_below`](js-walk-made.rofl.md#look_below)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
   - O is any(CD).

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
  - [`met`](#met)(M, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
  - unless M [is a getter](js-named-calls.rofl.md#getter);
  - unless [`setter`](js-text.rofl.md#setter)(M);
  - unless [`in_box`](js-walk-container.rofl.md#in_box)(C, M).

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

1. if [`direct`](js-walk-language.rofl.md#direct)(J);
2. if B [is asked in its frame](js-walk-language.rofl.md#framed) W and some job, and J is fm(B, W);
3. if B [is asked with no call at hand](js-walk-closures.rofl.md#loose) some job and J is fm(B, `loose`);
4. if [`lands_key`](js-walk.rofl.md#lands_key)(X, K, something) and J is ks(X, K);
5. if an object O [is asked of the object](js-walk-language.rofl.md#of) P and back(something), and J is ob(O, P).

M is asked with no call at hand J if [`given`](js-types.rofl.md#given)(M, T) in the walk and a job T [hands on](js-named-calls.rofl.md#jobs) J.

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
  - an object O [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`runs_of`](#runs_of)(C, CD, F).

<a id="runs_of"></a>`runs_of`(C, CD, F) if all of:
  - [`called_key`](#called_key)(C, K, CD);
  - [`key_run`](#key_run)(C, K, F);
  - [`look`](#look)(CD, K, F).

<a id="called_key"></a>`called_key`(C, K, CD) if all of:
  - [`called`](#called)(O, C);
  - [`call_key`](#call_key)(C, K);
  - an object O [is made of](js-named-calls.rofl.md#class_of) a class CD.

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
  - unless [`prim_place`](js-walk.rofl.md#prim_place)(key(Y, K)).
- is asked of the object key(Y, K) and what(X) if [`prim_need`](#prim_need)(it, Y, K, J) and [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X).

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

`free`(J) if [`th`](js-named-calls.rofl.md#th)(W, T) and th(W, T) [hands on](js-named-calls.rofl.md#jobs) a job J.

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
   - a job T [hands on](js-named-calls.rofl.md#jobs) J;
   - [`free`](js-named-calls.rofl.md#free)(J);
   - N is fd(P);
2. if [`place_f`](#place_f)(P, back(T)), N is fd(P), and J is back(T).

<a id="run_f"></a>`run_f`(P, C) if [`place_f`](#place_f)(P, T) and a job T [hands on](js-named-calls.rofl.md#jobs) run(C).

A node E is asked a job N either:

1. if [`run_f`](#run_f)(P, C), [`asks_f`](#asks_f)(E, P), and N is run(C);
2. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) run_on(O, C);
   - [`asks_f`](#asks_f)(E, P);
   - N is run_on(O, C);
3. if all of:
   - [`place_f`](#place_f)(P, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) own(O, J);
   - [`asks_f`](#asks_f)(E, P);
   - N is own(O, J).

An invocation is asked of its result J if key(A, K) [comes from the call](js-walk-sources.rofl.md#from_call) it and ks(A, K) [hands on](js-named-calls.rofl.md#jobs) J.

<a id="put_on"></a>`put_on`(O, K, V) if an object O [asks of the object](js-named-calls.rofl.md#inst) put(K, V).

`lands`(V, T), in the walk if [`need`](js-named-calls.rofl.md#need)(O, K, T) and [`put_on`](#put_on)(O, K, V).

<a id="need_any"></a>`need_any`(CD, K, T) if [`need`](js-named-calls.rofl.md#need)(any(CD), K, T).

<a id="put_below"></a>`put_below`(CD, K, V) if all of:
  - [`put_on`](#put_on)(O, K, V);
  - an object O [is made of](js-named-calls.rofl.md#class_of) a class B;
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
  - O [is made of](js-named-calls.rofl.md#class_of) a class CD;
  - [`makes`](#makes)(CD, M).

`fed`(O, M, I, what(X)) if all of:
  - an object O [is asked of the object](js-walk-language.rofl.md#of) P and J;
  - [`text_param`](js-walk-sources.rofl.md#text_param)(P, M, I);
  - [`asks_what`](js-walk-values.rofl.md#asks_what)(J, X);
  - O [is made of](js-named-calls.rofl.md#class_of) a class CD;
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

1. if all of:
   - [`fed_new`](#fed_new)(X, something, E, I, J);
   - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - unless [`outer`](#outer)(E, I);
2. if all of:
   - [`fed_new`](#fed_new)(`top`, something, E, I, J);
   - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node Y;
   - [`outer`](#outer)(E, I).

<a id="brought"></a>`brought`(X, W, B, J) if all of:
  - [`fed_new`](#fed_new)(X, W, E, I, J);
  - [`outer_arg`](#outer_arg)(E, I, F, N);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - an invocation X [gets](js-jsx.rofl.md#arg) at an index N a node B.

`lands`(B, T), in the walk if [`brought`](#brought)(something, something, B, T), unless B [is a function](js-text.rofl.md#is_fn).

A node is asked run(C) if all of:
  - [`brought`](#brought)(something, something, it, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
  - it [is a function](js-text.rofl.md#is_fn).

B is asked in its frame W and J either:

1. if all of:
   - [`brought`](#brought)(something, W, B, back(T));
   - B [is a function](js-text.rofl.md#is_fn);
   - a job T [hands on](js-named-calls.rofl.md#jobs) J;
2. if all of:
   - [`brought`](#brought)(something, W, B, T);
   - [`plain_t`](js-walk-closures.rofl.md#plain_t)(T);
   - B [is a function](js-text.rofl.md#is_fn);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, back(S));
   - a job S [hands on](js-named-calls.rofl.md#jobs) J.

M is asked of its argument at an index I a job J either:

1. if all of:
   - [`fed`](js-named-calls.rofl.md#fed)(any(CD), M, I, T);
   - a job T [hands on](js-named-calls.rofl.md#jobs) J;
   - unless [`own_key_fn`](#own_key_fn)(M, I, J);
2. if [`fed`](js-named-calls.rofl.md#fed)(s(CD), M, I, T) and a job T [hands on](js-named-calls.rofl.md#jobs) J.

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

<a id="handed_new"></a>`handed_new`(made(E), M, I, V) if all of:
  - [`new_at`](js-jsx.rofl.md#new_at)(E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
  - an invocation E [gets](js-jsx.rofl.md#arg) at an index I a node V.

`fed`(O, M, I, T) if [`into`](js-walk-arms.rofl.md#into)(Z, M, I, T) and [`made_there`](#made_there)(Z, O).

<a id="made_there"></a>`made_there`(made(E), O) if [`obj_new`](#obj_new)(E, O).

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

