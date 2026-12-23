---
world: js-walk
books: code, flow, main, walk
default: walk
---

# js-walk

> A USE WALKS BACK TO WHERE THE VALUE IS BORN, AND A FIELD BELONGS TO ITS OBJECT. Jobs: `run(C)` (call C runs it),
> `at(K, J)` (J is done to what it holds under K), `put(K, V)` (V is written there), `on(C)` (call C is made on it),
> `back(J)` (it is run, and J is done to what it gives back). `does(E, J)`: J is done to what E gives.

Reads:

- from js-callgraph, in the code: [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [held](js-callgraph.rofl.md#held), [in_place](js-callgraph.rofl.md#in_place)
- from js-concurrency, in the task: [outside](js-concurrency.rofl.md#outside)
- from js-controlflow, in the code: [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [private_member](js-dataflow.rofl.md#private_member), [private_method](js-dataflow.rofl.md#private_method)
- from js-dataflow, in the flow: [elem_at](js-dataflow.rofl.md#elem_at), [is_param](js-dataflow.rofl.md#is_param), [lands](js-dataflow.rofl.md#lands), [own_key](js-dataflow.rofl.md#own_key), [returns](js-dataflow.rofl.md#returns), [super_of](js-dataflow.rofl.md#super_of)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-search, in the search: [does](js-search.rofl.md#does)
- from js-taint, in the taint: [carries](js-taint.rofl.md#carries)
- from js-text, in the main: [adds](js-text.rofl.md#adds), [gives_el](js-text.rofl.md#gives_el)
- from js-text: [arg](js-text.rofl.md#arg), [by_slot](js-text.rofl.md#by_slot), [by_type](js-text.rofl.md#by_type), [callee](js-text.rofl.md#callee), [cls](js-text.rofl.md#cls), [ctor](js-text.rofl.md#ctor), [ctorp](js-text.rofl.md#ctorp), [dead](js-text.rofl.md#dead), [each_of](js-text.rofl.md#each_of), [elem](js-text.rofl.md#elem), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [field](js-text.rofl.md#field), [getter](js-text.rofl.md#getter), [hands](js-text.rofl.md#hands), [has](js-text.rofl.md#has), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [literal_obj](js-text.rofl.md#literal_obj), [mem](js-text.rofl.md#mem), [modm](js-text.rofl.md#modm), [new](js-text.rofl.md#new), [param](js-text.rofl.md#param), [puts](js-text.rofl.md#puts), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [same](js-text.rofl.md#same), [setter](js-text.rofl.md#setter), [settled](js-text.rofl.md#settled), [slot_fn](js-text.rofl.md#slot_fn), [spread](js-text.rofl.md#spread), [stands_on](js-text.rofl.md#stands_on), [sup](js-text.rofl.md#sup), [supm](js-text.rofl.md#supm), [takes](js-text.rofl.md#takes), [tcls](js-text.rofl.md#tcls), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written), [x_cb](js-text.rofl.md#x_cb), [x_fn](js-text.rofl.md#x_fn), [x_pdef](js-text.rofl.md#x_pdef), [x_then](js-text.rofl.md#x_then)
- from js-types, in the typed: [given](js-types.rofl.md#given), [place](js-types.rofl.md#place)
- from js-walk-effects: [born](js-walk-effects.rofl.md#born), [known](js-walk-effects.rofl.md#known)
- from js-walk-throws: [jobs](js-walk-throws.rofl.md#jobs)
- from js-walk-values: [busy](js-walk-values.rofl.md#busy), [free](js-walk-values.rofl.md#free), [plain_t](js-walk-values.rofl.md#plain_t)

`does`(N, run(C)), in the walk if all of:
  - [`callee`](js-text.rofl.md#callee)(C, N);
  - unless [`typed_call`](#typed_call)(C);
  - unless [`dead`](js-text.rofl.md#dead)(C).

`does`(O, put(K, V)), in the walk if all of:
  - [`puts`](js-text.rofl.md#puts)(O, K, V);
  - [`known`](js-walk-effects.rofl.md#known)(K);
  - unless [`of_scope`](#of_scope)(O).

`does`(O, at(K, to(N))), in the walk if all of:
  - [`mem`](js-text.rofl.md#mem)(N, O, K);
  - [`known`](js-walk-effects.rofl.md#known)(K);
  - [`busy`](js-walk-values.rofl.md#busy)(N);
  - unless [`of_scope`](#of_scope)(O).

`busy`(N) if [`does`](js-search.rofl.md#does)(N, something) in the walk.

<a id="asker"></a>`asker`(N) either:

1. if [`mem`](js-text.rofl.md#mem)(N, something, something);
2. if [`elof`](js-text.rofl.md#elof)(N, something);
3. if [`hangs`](#hangs)(N, something, something).

`jobs`(E, J) either:

1. if [`does`](js-search.rofl.md#does)(N, J) in the walk, [`asker`](#asker)(N), and E is to(N);
2. if all of:
   - [`result`](#result)(C, J);
   - [`returns`](js-dataflow.rofl.md#returns)(C) in the walk;
   - E is rs(C).

`returns`(C), in the walk if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`returns_own`](#returns_own)(F).

`jobs`(N, J) either:

1. if [`inner`](#inner)(C, something, J), [`hangs`](#hangs)(C, something, something), and N is fr(C);
2. if [`framed`](#framed)(B, W, J), [`binds`](#binds)(B), and N is fm(B, W);
3. if [`loose`](#loose)(B, J), [`binds`](#binds)(B), and N is fm(B, `loose`).

<a id="binds"></a>`binds`(B) either:

1. if [`captures`](#captures)(B, something, something, something, something);
2. if [`captures_this`](#captures_this)(B, something, something).

`jobs`(ks(X, K), J) if [`lands_key`](#lands_key)(X, K, T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, J).

<a id="lands_key"></a>`lands_key`(X, K, T) if [`keyed`](#keyed)(key(X, K), T) and [`from_call`](#from_call)(key(X, K), something).

`jobs`(ob(O, P), back(T)) if [`of`](#of)(O, P, back(T)).

> what is done where the job came from is done to what it landed on

`does`(E, J), in the walk either:

1. if [`lands`](js-dataflow.rofl.md#lands)(E, T) in the walk and [`jobs`](js-walk-throws.rofl.md#jobs)(T, J);
2. if [`lands`](js-dataflow.rofl.md#lands)(E, back(T)) in the walk and J is back(T).

`jobs`(N, E) either:

1. if [`meets`](#meets)(something, something, back(T)), N is back(T), and E is back(T);
2. if [`keyed`](#keyed)(something, back(T)), N is back(T), and E is back(T).

`does`(R, on(C)), in the walk if all of:
  - [`from_param`](#from_param)(something, F, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`typed`](#typed)(C, R).

<a id="typed"></a>`typed`(C, R) if all of:
  - [`typed_call`](#typed_call)(C);
  - [`callee`](js-text.rofl.md#callee)(C, N);
  - [`mem`](js-text.rofl.md#mem)(N, R, something);
  - unless [`of_scope`](#of_scope)(R).

`known`(K) either:

1. if [`has`](js-text.rofl.md#has)(something, K, something);
2. if [`field`](js-text.rofl.md#field)(something, K, something);
3. if [`modm`](js-text.rofl.md#modm)(something, K, something);
4. if [`puts`](js-text.rofl.md#puts)(something, K, something);
5. if [`ctorp`](js-text.rofl.md#ctorp)(something, K, something).

`does`(X, at(`each`, to(U))), in the walk if all of:
  - [`elof`](js-text.rofl.md#elof)(U, X);
  - [`busy`](js-walk-values.rofl.md#busy)(U);
  - unless [`elof_at`](js-text.rofl.md#elof_at)(U, something).

> `xs[0]` is the first, not any

`does`(X, N), in the walk either:

1. if all of:
   - [`elof`](js-text.rofl.md#elof)(U, X);
   - [`busy`](js-walk-values.rofl.md#busy)(U);
   - [`elof_at`](js-text.rofl.md#elof_at)(U, K);
   - N is at(nth(K), to(U));
2. if all of:
   - [`each_of`](js-text.rofl.md#each_of)(U, F, I);
   - [`does`](js-search.rofl.md#does)(U, N) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-text.rofl.md#arg)(C, I, Y);
   - [`elem`](js-text.rofl.md#elem)(Y, X);
3. if [`takes`](js-text.rofl.md#takes)(E, X) and [`does`](js-search.rofl.md#does)(E, N) in the walk;
4. if [`brings`](#brings)(E, X) and [`does`](js-search.rofl.md#does)(E, N) in the walk.

<a id="brings"></a>`brings`(E, X) if [`imp`](js-text.rofl.md#imp)(E, X) and [`whole`](js-callgraph.rofl.md#whole)(X) in the walk.

`does`(R, J), in the walk if [`same`](js-text.rofl.md#same)(C, R) and [`does`](js-search.rofl.md#does)(C, J) in the walk.

`whole`(X), in the walk either:

1. if [`is_fn`](js-text.rofl.md#is_fn)(X);
2. if [`cls`](js-text.rofl.md#cls)(X);
3. if [`modm`](js-text.rofl.md#modm)(X, something, something);
4. if [`literal_obj`](js-text.rofl.md#literal_obj)(X);
5. if [`new`](js-text.rofl.md#new)(X, something).

> THE ARGUMENT

<a id="socket"></a>`socket`(F, I, J) either:

1. if all of:
   - [`param`](js-text.rofl.md#param)(E, F, I);
   - [`does`](js-search.rofl.md#does)(E, J) in the walk;
   - unless [`keeper_fn`](#keeper_fn)(F);
2. if [`at_keeper`](#at_keeper)(F, I, J) and [`outside`](js-concurrency.rofl.md#outside)(J) in the walk.

<a id="at_keeper"></a>`at_keeper`(F, I, J) if all of:
  - [`param`](js-text.rofl.md#param)(E, F, I);
  - [`does`](js-search.rofl.md#does)(E, J) in the walk;
  - [`keeper_fn`](#keeper_fn)(F).

`outside`(T), in the walk if [`at_keeper`](#at_keeper)(something, something, T) and [`tok`](#tok)(T).

`outside`(run(C)), in the walk if [`at_keeper`](#at_keeper)(something, something, run(C)).

`outside`(run_on(O, C)), in the walk if [`at_keeper`](#at_keeper)(something, something, run_on(O, C)).

`outside`(at(K, T)), in the walk if [`at_keeper`](#at_keeper)(something, something, at(K, T)).

`outside`(back(T)), in the walk if [`at_keeper`](#at_keeper)(something, something, back(T)).

`outside`(put(K, V)), in the walk if [`at_keeper`](#at_keeper)(something, something, put(K, V)).

`outside`(on(C)), in the walk if [`at_keeper`](#at_keeper)(something, something, on(C)).

`does`(X, N), in the walk either:

1. if all of:
   - [`tok`](#tok)(as(F, I));
   - [`handed_by`](#handed_by)(F, I, X);
   - N is as(F, I);
   - unless [`kept_fn`](#kept_fn)(F);
2. if all of:
   - [`passes`](js-fields.rofl.md#passes)(F, I, N) in the walk;
   - [`runs_plain`](#runs_plain)(C, F);
   - [`arg`](js-text.rofl.md#arg)(C, I, X).

`passes`(F, I, N), in the walk either:

1. if all of:
   - [`socket`](#socket)(F, I, run(C));
   - [`kept_fn`](#kept_fn)(F);
   - N is run(C);
   - unless [`own_run`](#own_run)(F, C);
2. if [`socket`](#socket)(F, I, run_on(O, C)), [`kept_fn`](#kept_fn)(F), and N is run_on(O, C);
3. if [`socket`](#socket)(F, I, at(K, T)), [`kept_fn`](#kept_fn)(F), and N is at(K, T);
4. if [`socket`](#socket)(F, I, back(T)), [`kept_fn`](#kept_fn)(F), and N is back(T);
5. if [`socket`](#socket)(F, I, put(K, V)), [`kept_fn`](#kept_fn)(F), and N is put(K, V);
6. if [`socket`](#socket)(F, I, on(C)), [`kept_fn`](#kept_fn)(F), and N is on(C).

> A FUNCTION HANDED TO AN OBJECT AND RUN BY ITS BODY. The class keeps a function of its own in a field (`this._event = cb => ..`).
> What is handed to that function on the object O is run, inside the body, by O: `run_on(O, C)`.

<a id="kept_in"></a>`kept_in`(X, F) if [`kept`](#kept)(X, something, F) and [`is_fn`](js-text.rofl.md#is_fn)(F).

<a id="kept_fn"></a>`kept_fn`(F) if [`kept_in`](#kept_in)(something, F).

<a id="in_own_body"></a>`in_own_body`(C, CD) either:

1. if all of:
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, something) in the walk;
   - [`field`](js-text.rofl.md#field)(CD, something, M);
2. if all of:
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, something);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, something) in the walk;
   - [`field`](js-text.rofl.md#field)(CD, something, M);
3. if all of:
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, something);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk;
4. if all of:
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`elof`](js-text.rofl.md#elof)(N, X);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk;
5. if all of:
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`takes`](js-text.rofl.md#takes)(N, X);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, something) in the walk.

<a id="own_run"></a>`own_run`(F, C) if [`kept_in`](#kept_in)(CD, F) and [`in_own_body`](#in_own_body)(C, CD).

<a id="ran"></a>`ran`(O, X, F) if all of:
  - [`of`](#of)(O, key(Y, K), T);
  - [`kept`](#kept)(Y, K, F);
  - [`kept_fn`](#kept_fn)(F);
  - [`jobs`](js-walk-throws.rofl.md#jobs)(T, run(X)).

`does`(Y, run_on(O, C)), in the walk if all of:
  - [`socket`](#socket)(F, I, run(C));
  - [`own_run`](#own_run)(F, C);
  - [`ran`](#ran)(O, X, F);
  - [`arg`](js-text.rofl.md#arg)(X, I, Y).

<a id="ran_on"></a>`ran_on`(O, C, B) either:

1. if [`does`](js-search.rofl.md#does)(B, run_on(O, C)) in the walk and [`is_fn`](js-text.rofl.md#is_fn)(B);
2. if all of:
   - [`met`](#met)(B, T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, run_on(O, C));
   - unless [`getter`](js-text.rofl.md#getter)(B).

`runs`(C, B), in the walk if [`ran_on`](#ran_on)(something, C, B).

> and what the body hands it comes from the calls made on O

<a id="enter"></a>`enter`(O, X, par(B, I)) if all of:
  - [`socket`](#socket)(B, I, something);
  - [`ran_on`](#ran_on)(O, C, B);
  - [`arg`](js-text.rofl.md#arg)(C, I, X).

`jobs`(par(B, I), J) if [`socket`](#socket)(B, I, J) and [`ran_on`](#ran_on)(something, something, B).

`plain_t`(par(B, I)) if [`enter`](#enter)(something, something, par(B, I)).

<a id="into"></a>`into`(O, M, I, T) if [`enter`](#enter)(O, X, T) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

`into`(O, N, L, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_inside`](#hands_inside)(M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

> inside the body the job stays with the object, `own(O, T)`, till it comes to a parameter of one of the object's methods

<a id="keeper_fn"></a>`keeper_fn`(M) either:

1. if all of:
   - [`kept_in`](#kept_in)(X, something);
   - [`field`](js-text.rofl.md#field)(X, something, M);
   - [`is_fn`](js-text.rofl.md#is_fn)(M);
2. if all of:
   - [`kept_in`](#kept_in)(X, something);
   - [`above_said`](#above_said)(B, X);
   - [`field`](js-text.rofl.md#field)(B, something, M);
   - [`is_fn`](js-text.rofl.md#is_fn)(M).

<a id="hands_super"></a>`hands_super`(M, I, X) if all of:
  - [`supm`](js-text.rofl.md#supm)(N, something);
  - [`callee`](js-text.rofl.md#callee)(C, N);
  - [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk;
  - [`keeper_fn`](#keeper_fn)(M);
  - [`arg`](js-text.rofl.md#arg)(C, I, X).

`into`(O, N, L, T) if all of:
  - [`into`](#into)(O, M, I, T);
  - [`hands_super`](#hands_super)(M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk.

`does`(X, N), in the walk either:

1. if all of:
   - [`into`](#into)(O, M, I, T);
   - [`hands_super`](#hands_super)(M, I, X);
   - N is own(O, T);
   - unless [`a_param`](#a_param)(X);
2. if [`enter`](#enter)(O, X, T) and N is own(O, T), unless [`a_param`](#a_param)(X);
3. if all of:
   - [`into`](#into)(O, M, I, T);
   - [`hands_inside`](#hands_inside)(M, I, X);
   - N is own(O, T);
   - unless [`a_param`](#a_param)(X).

`into`(O, M, I, T) if [`at_keeper`](#at_keeper)(M, I, own(O, T)).

<a id="owned"></a>`owned`(E, T) if [`does`](js-search.rofl.md#does)(E, own(something, T)) in the walk and [`born`](js-walk-effects.rofl.md#born)(E).

`does`(E, J), in the walk if [`owned`](#owned)(E, T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, J).

`born`(E) either:

1. if [`new`](js-text.rofl.md#new)(E, something);
2. if [`has`](js-text.rofl.md#has)(E, something, something);
3. if [`elem`](js-text.rofl.md#elem)(E, something);
4. if [`literal_obj`](js-text.rofl.md#literal_obj)(E);
5. if [`is_fn`](js-text.rofl.md#is_fn)(E);
6. if [`cls`](js-text.rofl.md#cls)(E);
7. if [`spread`](js-text.rofl.md#spread)(E, something).

<a id="a_param"></a>`a_param`(X) if [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk.

<a id="fed"></a>`fed`(o(X, W, E), M, I, T) if [`into`](#into)(o(X, W, E), M, I, T).

`carries`(M), in the walk if [`into`](#into)(something, M, something, something).

<a id="bound"></a>`bound`(M) if [`carries`](js-taint.rofl.md#carries)(M) in the walk.

`does`(R, N), in the walk either:

1. if all of:
   - [`carries`](js-taint.rofl.md#carries)(M) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk;
   - [`typed`](#typed)(C, R);
   - N is on(C);
2. if [`socket`](#socket)(F, I, N) and [`hands`](js-text.rofl.md#hands)(F, I, R).

`lands`(X, T), in the walk either:

1. if all of:
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`does`](js-search.rofl.md#does)(U, at(`each`, T)) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-text.rofl.md#arg)(C, I, X);
   - I >= P;
2. if all of:
   - [`rest`](js-text.rofl.md#rest)(U, F, P);
   - [`does`](js-search.rofl.md#does)(U, at(nth(K), T)) in the walk;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - I is P + K;
   - [`arg`](js-text.rofl.md#arg)(C, I, X).

> WHERE A PLACE TAKES ITS VALUE FROM, inside the class: a place is what a function gives back, or a key of a class

<a id="src"></a>`src`(ret(F), E) if [`ret`](js-text.rofl.md#ret)(F, E).

`src`(key(Y, K), V) if [`kept`](#kept)(Y, K, V).

`src`(P, X) if [`src`](#src)(P, E) and [`takes`](js-text.rofl.md#takes)(E, X).

`src`(P, Y) if [`src`](#src)(P, E) and [`back_to`](#back_to)(E, Y).

> a method called on `this`, or `super(..)`: its parameter is what that call hands

`src`(key(K, L), X) if all of:
  - [`src`](#src)(key(K, L), E);
  - [`param`](js-text.rofl.md#param)(E, M, I);
  - [`member_fn`](#member_fn)(M);
  - [`hands_inside`](#hands_inside)(M, I, X).

<a id="hands_inside"></a>`hands_inside`(M, I, X) if all of:
  - [`on_this`](#on_this)(S);
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - [`arg`](js-text.rofl.md#arg)(S, I, X).

<a id="on_this"></a>`on_this`(S) either:

1. if [`sup`](js-text.rofl.md#sup)(S);
2. if [`callee`](js-text.rofl.md#callee)(S, N) and [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

<a id="kept"></a>`kept`(X, K, V) either:

1. if [`in_class`](#in_class)(T, X) and [`puts`](js-text.rofl.md#puts)(T, K, V);
2. if [`field`](js-text.rofl.md#field)(X, K, V), unless [`is_fn`](js-text.rofl.md#is_fn)(V);
3. if all of:
   - [`field`](js-text.rofl.md#field)(X, K, V);
   - [`is_fn`](js-text.rofl.md#is_fn)(V);
   - unless [`member_fn`](#member_fn)(V).

<a id="member_fn"></a>`member_fn`(M) either:

1. if [`this_of`](js-text.rofl.md#this_of)(something, M) and [`field`](js-text.rofl.md#field)(something, something, M);
2. if [`ctor`](js-text.rofl.md#ctor)(something, M);
3. if [`class_method`](js-dataflow.rofl.md#class_method)(something, M).

<a id="back_to"></a>`back_to`(C, X) either:

1. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_back`](#gives_back)(F, I);
   - [`arg`](js-text.rofl.md#arg)(C, I, X);
2. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_self`](#gives_self)(F);
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, something).

<a id="gives_back"></a>`gives_back`(F, I) if [`src`](#src)(ret(F), E) and [`param`](js-text.rofl.md#param)(E, F, I).

<a id="gives_self"></a>`gives_self`(F) if [`src`](#src)(ret(F), T) and [`this_of`](js-text.rofl.md#this_of)(T, F).

> what such a source is: a field of `this`, a run of a field of `this`, a parameter, another call, or a thing by itself

<a id="from_field"></a>`from_field`(P, K) if [`src`](#src)(P, E) and [`own_key`](js-dataflow.rofl.md#own_key)(something, E, K) in the walk.

<a id="from_run"></a>`from_run`(P, K) if all of:
  - [`src`](#src)(P, E);
  - [`callee`](js-text.rofl.md#callee)(E, N);
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, K) in the walk.

<a id="from_param"></a>`from_param`(N, M, I) either:

1. if all of:
   - [`src`](#src)(key(A, K), E);
   - [`param`](js-text.rofl.md#param)(E, M, I);
   - [`member_fn`](#member_fn)(M);
   - N is key(A, K);
2. if all of:
   - [`ctorp`](js-text.rofl.md#ctorp)(X, K, I);
   - [`ctor`](js-text.rofl.md#ctor)(X, M);
   - N is key(X, K).

<a id="from_call"></a>`from_call`(X, E) either:

1. if all of:
   - [`src`](#src)(key(A, K), E);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - X is key(A, K);
   - unless [`of_own`](#of_own)(N);
2. if all of:
   - [`src`](#src)(ret(F), E);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - X is ret(F);
   - unless [`of_own`](#of_own)(N);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E);
3. if all of:
   - [`src`](#src)(ret(F), E);
   - [`by_param`](#by_param)(E, something);
   - [`by_type`](js-text.rofl.md#by_type)(E, something);
   - X is ret(F).

> what a function gives back may hang on its parameter: `return p.x`, `return p()`, `return p.k()`, straight or through a call

`is_param`(X, F, I), in the walk either:

1. if [`param`](js-text.rofl.md#param)(X, F, I);
2. if [`takes`](js-text.rofl.md#takes)(X, Y) and [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

<a id="by_param"></a>`by_param`(E, F) either:

1. if [`callee`](js-text.rofl.md#callee)(E, N) and [`is_param`](js-dataflow.rofl.md#is_param)(N, F, something) in the walk;
2. if all of:
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, something);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
3. if [`mem`](js-text.rofl.md#mem)(E, X, something) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

<a id="via"></a>`via`(F, I, Y) either:

1. if all of:
   - [`src`](#src)(ret(F), E);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
   - Y is `run`;
2. if all of:
   - [`src`](#src)(ret(F), E);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, K);
   - [`known`](js-walk-effects.rofl.md#known)(K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is call(K);
3. if all of:
   - [`src`](#src)(ret(F), E);
   - [`mem`](js-text.rofl.md#mem)(E, X, K);
   - [`known`](js-walk-effects.rofl.md#known)(K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is read(K);
4. if all of:
   - [`src`](#src)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`via`](#via)(G, L, Y);
   - [`arg`](js-text.rofl.md#arg)(E, L, X);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> the same where the method hands `this` on: `return reader.readObservable(this)`

<a id="own_via"></a>`own_via`(M, W) if all of:
  - [`src`](#src)(ret(M), E);
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
  - [`via`](#via)(G, L, W);
  - [`arg`](js-text.rofl.md#arg)(E, L, T);
  - [`this_of`](js-text.rofl.md#this_of)(T, M).

> the same where it is a method of what a field of `this` holds: `return this.inner.path()`, `return this.inner.size`

<a id="own_thru"></a>`own_thru`(M, K, Y) either:

1. if all of:
   - [`src`](#src)(ret(M), E);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, K2);
   - [`known`](js-walk-effects.rofl.md#known)(K2);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is call(K2);
2. if all of:
   - [`src`](#src)(ret(M), E);
   - [`mem`](js-text.rofl.md#mem)(E, X, K2);
   - [`known`](js-walk-effects.rofl.md#known)(K2);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is read(K2).

<a id="thru"></a>`thru`(E) either:

1. if [`mem`](js-text.rofl.md#mem)(E, X, something) and [`own_key`](js-dataflow.rofl.md#own_key)(something, X, something) in the walk;
2. if [`callee`](js-text.rofl.md#callee)(E, N) and [`thru`](#thru)(N).

<a id="from_new"></a>`from_new`(P, E) if [`src`](#src)(P, E) and [`new`](js-text.rofl.md#new)(E, something).

<a id="from_else"></a>`from_else`(N, E) either:

1. if all of:
   - [`src`](#src)(key(A, K), E);
   - N is key(A, K);
   - unless [`goes_on`](#goes_on)(E);
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
2. if all of:
   - [`src`](#src)(ret(F), E);
   - N is ret(F);
   - unless [`goes_on`](#goes_on)(E);
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E);
3. if all of:
   - [`src`](#src)(ret(F), E);
   - [`param`](js-text.rofl.md#param)(E, G, something);
   - G differs from F;
   - N is ret(F);
4. if all of:
   - [`src`](#src)(key(A, K), E);
   - [`param`](js-text.rofl.md#param)(E, G, something);
   - N is key(A, K);
   - unless [`member_fn`](#member_fn)(G).

<a id="of_param"></a>`of_param`(E) if [`param`](js-text.rofl.md#param)(E, something, something).

<a id="of_own"></a>`of_own`(N) if [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

<a id="goes_on"></a>`goes_on`(E) either:

1. if [`takes`](js-text.rofl.md#takes)(E, something);
2. if [`callee`](js-text.rofl.md#callee)(E, something);
3. if [`new`](js-text.rofl.md#new)(E, something);
4. if [`this_of`](js-text.rofl.md#this_of)(E, something).

> a function whose result or whose writes depend on the object it is run on

`bound`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`from_param`](#from_param)(something, F, something);
4. if [`own_via`](#own_via)(F, something);
5. if [`own_thru`](#own_thru)(F, something, something).

> THE RESULT: what does not depend on the object goes to the source at once

<a id="result"></a>`result`(C, J) either:

1. if [`does`](js-search.rofl.md#does)(C, J) in the walk and [`callee`](js-text.rofl.md#callee)(C, something);
2. if [`does`](js-search.rofl.md#does)(C, J) in the walk and [`reads`](#reads)(C).

<a id="reads"></a>`reads`(N) if all of:
  - [`settled`](js-text.rofl.md#settled)(N, F);
  - [`getter`](js-text.rofl.md#getter)(F);
  - [`a_mem`](#a_mem)(N).

<a id="a_mem"></a>`a_mem`(N) if [`mem`](js-text.rofl.md#mem)(N, something, something).

`does`(X, J), in the walk if [`does`](js-search.rofl.md#does)(C, J) in the walk and [`back_to`](#back_to)(C, X).

`jobs`(N, J) either:

1. if all of:
   - [`result`](#result)(C, J);
   - [`free`](js-walk-values.rofl.md#free)(J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is rt(F);
2. if [`loose`](#loose)(F, J), [`free`](js-walk-values.rofl.md#free)(J), and N is rt(F).

<a id="out"></a>`out`(F, rt(F)) if [`jobs`](js-walk-throws.rofl.md#jobs)(rt(F), something).

`does`(E, J), in the walk if [`out`](#out)(F, J) and [`from_else`](#from_else)(ret(F), E).

> a method run on an object may make a new one: `createView() { return new View() }`

`does`(E, J), in the walk if [`loose`](#loose)(F, J) and [`from_new`](#from_new)(ret(F), E).

> a call whose result a function gives back, and the call that function was run by: the frame
> the frame matters only to a function handed on by that call: it may take things from the function around it

<a id="framy"></a>`framy`(E) if [`arg`](js-text.rofl.md#arg)(E, something, B) and [`is_fn`](js-text.rofl.md#is_fn)(B).

<a id="inner"></a>`inner`(E, C, J) either:

1. if all of:
   - [`framy`](#framy)(E);
   - [`from_call`](#from_call)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`result`](#result)(C, J);
2. if all of:
   - [`framy`](#framy)(E);
   - [`from_call`](#from_call)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`inner`](#inner)(C, something, J).

<a id="tail"></a>`tail`(F, E) if [`from_call`](#from_call)(ret(F), E), unless [`framy`](#framy)(E).

<a id="handed"></a>`handed`(F, rt(F)) if [`tail`](#tail)(F, something) and [`jobs`](js-walk-throws.rofl.md#jobs)(rt(F), something).

`inner`(E, N, J) either:

1. if [`handed`](#handed)(F, J), [`tail`](#tail)(F, E), and N is `none`;
2. if all of:
   - [`loose`](#loose)(F, J);
   - [`from_call`](#from_call)(ret(F), E);
   - [`framy`](#framy)(E);
   - N is `none`;
3. if [`framed`](#framed)(F, something, J), [`from_call`](#from_call)(ret(F), E), and N is `none`.

`jobs`(rt(F), J) if all of:
  - [`inner`](#inner)(C, something, J);
  - [`free`](js-walk-values.rofl.md#free)(J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk.

`out`(F, J) if [`framed`](#framed)(F, something, J).

`does`(E, J), in the walk if [`framed`](#framed)(F, something, J) and [`from_new`](#from_new)(ret(F), E).

> THE SCOPE OF A FUNCTION BORN IN ANOTHER: what it gives back may hang on a parameter or on `this` of the function
> around it. Born for the call C (its frame), it takes them from C; with no frame, from every call.

<a id="captures"></a>`captures`(B, F, I, `run`, N) if all of:
  - [`src`](#src)(ret(B), E);
  - [`callee`](js-text.rofl.md#callee)(E, N);
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, call(K), X) if all of:
  - [`src`](#src)(ret(B), E);
  - [`callee`](js-text.rofl.md#callee)(E, N);
  - [`mem`](js-text.rofl.md#mem)(N, X, K);
  - [`known`](js-walk-effects.rofl.md#known)(K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, read(K), X) if all of:
  - [`src`](#src)(ret(B), E);
  - [`mem`](js-text.rofl.md#mem)(E, X, K);
  - [`known`](js-walk-effects.rofl.md#known)(K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - F differs from B.

`captures`(B, F, I, `it`, E) if [`src`](#src)(ret(B), E), [`param`](js-text.rofl.md#param)(E, F, I), and F differs from B.

<a id="captures_this"></a>`captures_this`(B, CD, X) either:

1. if all of:
   - [`src`](#src)(ret(B), E);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - X is call(K);
   - unless [`member_fn`](#member_fn)(B);
2. if all of:
   - [`src`](#src)(ret(B), E);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, E, K) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - X is read(K);
   - unless [`member_fn`](#member_fn)(B).

<a id="onward"></a>`onward`(Y, W, E) either:

1. if all of:
   - [`framed`](#framed)(B, C, something);
   - [`captures`](#captures)(B, F, I, W, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`arg`](js-text.rofl.md#arg)(C, I, Y);
   - E is fm(B, C);
   - unless [`of_scope`](#of_scope)(Y);
2. if all of:
   - [`framed`](#framed)(B, `none`, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `none`);
3. if all of:
   - [`framed`](#framed)(B, `top`, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `top`);
4. if all of:
   - [`loose`](#loose)(B, something);
   - [`captures`](#captures)(B, something, something, W, Y);
   - E is fm(B, `loose`);
5. if all of:
   - [`framed`](#framed)(B, C, something);
   - [`captures_this`](#captures_this)(B, something, W);
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`mem`](js-text.rofl.md#mem)(N, Y, something);
   - E is fm(B, C);
   - unless [`of_scope`](#of_scope)(Y).

<a id="free_this"></a>`free_this`(CD, W, E) either:

1. if all of:
   - [`framed`](#framed)(B, C, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`mem`](js-text.rofl.md#mem)(N, R, something);
   - [`of_scope`](#of_scope)(R);
   - E is fm(B, C);
2. if all of:
   - [`framed`](#framed)(B, `none`, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `none`);
3. if all of:
   - [`framed`](#framed)(B, `top`, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `top`);
4. if all of:
   - [`loose`](#loose)(B, something);
   - [`captures_this`](#captures_this)(B, CD, W);
   - E is fm(B, `loose`).

<a id="need"></a>`need`(N, K, E) either:

1. if [`free_this`](#free_this)(CD, call(K), J), N is any(CD), and E is back(J);
2. if [`free_this`](#free_this)(CD, read(K), E) and N is any(CD).

`lands`(X, T), in the walk if [`onward`](#onward)(X, `it`, T).

> so what is done with the result is done to the argument of the same call

<a id="hangs"></a>`hangs`(C, X, W) if all of:
  - [`via`](#via)(F, I, W);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`arg`](js-text.rofl.md#arg)(C, I, X).

`onward`(X, W, N) either:

1. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - [`busy`](js-walk-values.rofl.md#busy)(C);
   - N is to(C);
   - unless [`of_scope`](#of_scope)(X);
2. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - [`from_call`](#from_call)(key(X, K), C);
   - [`keyed`](#keyed)(key(X, K), something);
   - N is ks(X, K);
   - unless [`of_scope`](#of_scope)(X);
3. if all of:
   - [`hangs`](#hangs)(C, X, W);
   - [`from_call`](#from_call)(ret(F), C);
   - [`inner`](#inner)(C, something, something);
   - N is fr(C);
   - unless [`of_scope`](#of_scope)(X);
   - unless [`in_param`](#in_param)(X, F).

<a id="in_param"></a>`in_param`(X, F) if [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

`does`(X, N), in the walk either:

1. if [`onward`](#onward)(X, `run`, J) and N is back(J);
2. if [`onward`](#onward)(X, call(K), J) and N is at(K, back(J));
3. if [`onward`](#onward)(X, read(K), J) and N is at(K, J).

<a id="loose"></a>`loose`(F, J) either:

1. if all of:
   - [`does`](js-search.rofl.md#does)(F, back(T)) in the walk;
   - [`is_fn`](js-text.rofl.md#is_fn)(F);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, J);
2. if [`does`](js-search.rofl.md#does)(F, J) in the walk and [`getter`](js-text.rofl.md#getter)(F).

> THE OBJECT: `o(C, E)` is what `new` at E made for the call C of the function that gave it back

<a id="inst"></a>`inst`(N, J) either:

1. if all of:
   - [`result`](#result)(C, J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](#from_new)(ret(F), E);
   - N is o(C, `top`, E);
2. if all of:
   - [`inner`](#inner)(C, W, J);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`from_new`](#from_new)(ret(F), E);
   - N is o(C, W, E);
3. if all of:
   - [`does`](js-search.rofl.md#does)(E, at(KK, TT)) in the walk;
   - [`new`](js-text.rofl.md#new)(E, something);
   - N is o(`top`, `top`, E);
   - J is at(KK, TT);
4. if all of:
   - [`does`](js-search.rofl.md#does)(E, put(KK, TT)) in the walk;
   - [`new`](js-text.rofl.md#new)(E, something);
   - N is o(`top`, `top`, E);
   - J is put(KK, TT);
5. if all of:
   - [`does`](js-search.rofl.md#does)(E, on(CC)) in the walk;
   - [`new`](js-text.rofl.md#new)(E, something);
   - N is o(`top`, `top`, E);
   - J is on(CC);
6. if all of:
   - [`does`](js-search.rofl.md#does)(CD, at(KK, TT)) in the walk;
   - [`cls`](js-text.rofl.md#cls)(CD);
   - N is s(CD);
   - J is at(KK, TT);
7. if all of:
   - [`does`](js-search.rofl.md#does)(CD, put(KK, TT)) in the walk;
   - [`cls`](js-text.rofl.md#cls)(CD);
   - N is s(CD);
   - J is put(KK, TT);
8. if all of:
   - [`does`](js-search.rofl.md#does)(CD, on(CC)) in the walk;
   - [`cls`](js-text.rofl.md#cls)(CD);
   - N is s(CD);
   - J is on(CC).

<a id="class_of"></a>`class_of`(N, CD) either:

1. if [`inst`](#inst)(o(C, W, E), something), [`new`](js-text.rofl.md#new)(E, CD), and N is o(C, W, E);
2. if [`cls`](js-text.rofl.md#cls)(CD) and N is s(CD);
3. if [`cls`](js-text.rofl.md#cls)(CD) and N is any(CD).

<a id="above"></a>`above`(CD, CD) if [`cls`](js-text.rofl.md#cls)(CD).

<a id="above_said"></a>`above_said`(CD, N) either:

1. if [`cls`](js-text.rofl.md#cls)(CD) and N is CD;
2. if [the super](js-dataflow.rofl.md#super_of) of CD is a class S and [`above_said`](#above_said)(S, N).

`above`(CD, X) if [`stands_on`](js-text.rofl.md#stands_on)(CD, S) and [`above`](#above)(S, X).

<a id="of_scope"></a>`of_scope`(T) if [`in_class`](#in_class)(T, something).

<a id="in_class"></a>`in_class`(T, CD) either:

1. if [`this_of`](js-text.rofl.md#this_of)(T, M) and [`field`](js-text.rofl.md#field)(CD, something, M);
2. if all of:
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - [`private_method`](js-dataflow.rofl.md#private_method)(M);
   - CD [has the private member](js-dataflow.rofl.md#private_member) some name at a node M;
3. if [`tcls`](js-text.rofl.md#tcls)(T, CD).

`own_key`(CD, N, K), in the walk if [`mem`](js-text.rofl.md#mem)(N, T, K) and [`in_class`](#in_class)(T, CD).

> what a body does with `this` is done to any object of the class

`inst`(any(CD), J) if [`in_class`](#in_class)(T, CD) and [`does`](js-search.rofl.md#does)(T, J) in the walk.

`need`(E, K, X) either:

1. if all of:
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, K) in the walk;
   - [`busy`](js-walk-values.rofl.md#busy)(N);
   - E is any(CD);
   - X is to(N);
2. if [`inst`](#inst)(E, at(K, X)).

<a id="called"></a>`called`(O, C) either:

1. if [`inst`](#inst)(O, on(C));
2. if [`inst`](#inst)(O, at(something, to(N))) and [`callee`](js-text.rofl.md#callee)(C, N);
3. if all of:
   - [`reads`](#reads)(C);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, C, something) in the walk;
   - O is any(CD);
4. if all of:
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`own_key`](js-dataflow.rofl.md#own_key)(CD, N, something) in the walk;
   - O is any(CD).

> a key: a method is run, a getter or a run method gives back, a field is a place of the object

<a id="may_hold"></a>`may_hold`(O, X) either:

1. if [`class_of`](#class_of)(O, CD) and [`above`](#above)(CD, X);
2. if [`above`](#above)(X, CD) and O is any(CD).

<a id="meets"></a>`meets`(O, M, J) either:

1. if all of:
   - [`need`](#need)(O, K, J);
   - [`class_of`](#class_of)(O, CD);
   - [`look`](#look)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
2. if all of:
   - [`need_any`](#need_any)(CD, K, J);
   - [`look_below`](#look_below)(CD, K, M);
   - [`member_or_fn`](#member_or_fn)(M);
   - O is any(CD).

> the nearest one: a class's own hides the one above

<a id="look"></a>`look`(CD, K, M) either:

1. if [`field`](js-text.rofl.md#field)(CD, K, M);
2. if all of:
   - [`stands_on`](js-text.rofl.md#stands_on)(CD, S);
   - [`look`](#look)(S, K, M);
   - unless [`own_m`](#own_m)(CD, K).

<a id="own_m"></a>`own_m`(CD, K) if [`field`](js-text.rofl.md#field)(CD, K, something).

<a id="look_below"></a>`look_below`(CD, K, M) if [`above`](#above)(B, CD) and [`field`](js-text.rofl.md#field)(B, K, M).

<a id="member_or_fn"></a>`member_or_fn`(M) if [`field`](js-text.rofl.md#field)(something, something, M) and [`is_fn`](js-text.rofl.md#is_fn)(M).

<a id="runs_plain"></a>`runs_plain`(C, M) if all of:
  - [`met`](#met)(M, T);
  - [`jobs`](js-walk-throws.rofl.md#jobs)(T, run(C));
  - unless [`getter`](js-text.rofl.md#getter)(M).

<a id="met"></a>`met`(M, T) if [`meets`](#meets)(something, M, T).

<a id="gives"></a>`gives`(O, M, J) either:

1. if [`meets`](#meets)(O, M, J) and [`getter`](js-text.rofl.md#getter)(M);
2. if [`meets`](#meets)(O, M, back(J)), unless [`getter`](js-text.rofl.md#getter)(M);
3. if all of:
   - [`meets`](#meets)(O, M, T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, back(J));
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - unless [`getter`](js-text.rofl.md#getter)(M).

`plain_t`(E) either:

1. if [`busy`](js-walk-values.rofl.md#busy)(N) and E is to(N);
2. if [`result`](#result)(C, something) and E is rs(C);
3. if [`inner`](#inner)(C, something, something) and E is fr(C);
4. if [`framed`](#framed)(B, W, something) and E is fm(B, W);
5. if [`loose`](#loose)(B, something) and E is fm(B, `loose`);
6. if [`lands_key`](#lands_key)(X, K, something) and E is ks(X, K);
7. if [`of`](#of)(O, P, back(something)) and E is ob(O, P).

`loose`(M, J) if [`given`](js-types.rofl.md#given)(M, T) in the walk and [`jobs`](js-walk-throws.rofl.md#jobs)(T, J).

`given`(M, T), in the walk if [`gives`](#gives)(something, M, T).

<a id="of"></a>`of`(O, N, J) either:

1. if [`gives`](#gives)(O, M, J) and N is ret(M);
2. if all of:
   - [`runs_on`](#runs_on)(any(CD), C, F);
   - [`result`](#result)(C, something);
   - [`returns_own`](#returns_own)(F);
   - O is any(CD);
   - N is ret(F);
   - J is rs(C).

> the object is found from the result: what is done with `x.k()` is done to x, at k, to what it gives back

`hangs`(C, R, E) either:

1. if all of:
   - [`returns_own`](#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`callee`](js-text.rofl.md#callee)(C, N);
   - [`mem`](js-text.rofl.md#mem)(N, R, K);
   - E is call(K);
2. if all of:
   - [`returns_own`](#returns_own)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`reads`](#reads)(C);
   - [`mem`](js-text.rofl.md#mem)(C, R, K);
   - E is read(K).

> a call by an interface runs many functions; on this object only the one its class holds

<a id="runs_on"></a>`runs_on`(O, C, F) either:

1. if all of:
   - [`called`](#called)(O, C);
   - [`call_key`](#call_key)(C, K);
   - [`class_of`](#class_of)(O, CD);
   - [`look`](#look)(CD, K, F);
   - [`bound`](#bound)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if all of:
   - [`called`](#called)(any(CD), C);
   - [`call_key`](#call_key)(C, K);
   - [`look_below`](#look_below)(CD, K, F);
   - [`bound`](#bound)(F);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - O is any(CD).

<a id="call_key"></a>`call_key`(C, K) either:

1. if [`callee`](js-text.rofl.md#callee)(C, N) and [`mem`](js-text.rofl.md#mem)(N, something, K);
2. if [`reads`](#reads)(C) and [`mem`](js-text.rofl.md#mem)(C, something, K).

<a id="returns_own"></a>`returns_own`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`own_via`](#own_via)(F, something);
4. if [`own_thru`](#own_thru)(F, something, something).

`of`(O, key(X, K), J) if all of:
  - [`need`](#need)(O, K, J);
  - [`may_hold`](#may_hold)(O, X);
  - [`place`](js-types.rofl.md#place)(X, K) in the walk.

`place`(X, K), in the walk either:

1. if [`kept`](#kept)(X, K, something);
2. if [`ctorp`](js-text.rofl.md#ctorp)(X, K, something).

> from a place of the object to the next one

`need`(O, K, J) either:

1. if [`of`](#of)(O, P, J) and [`from_field`](#from_field)(P, K);
2. if all of:
   - [`of`](#of)(O, P, T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`from_run`](#from_run)(P, K);
   - J is back(T);
3. if [`of`](#of)(O, P, back(something)), [`from_run`](#from_run)(P, K), and J is back(ob(O, P));
4. if all of:
   - [`of`](#of)(O, ret(M), T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`own_via`](#own_via)(M, call(K));
   - J is back(T);
5. if all of:
   - [`of`](#of)(O, ret(M), back(something));
   - [`own_via`](#own_via)(M, call(K));
   - J is back(ob(O, ret(M)));
6. if [`of`](#of)(O, ret(M), J) and [`own_via`](#own_via)(M, read(K));
7. if all of:
   - [`of`](#of)(O, ret(M), T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`own_thru`](#own_thru)(M, K, W);
   - J is th(W, T).

<a id="th"></a>`th`(W, T) if [`need`](#need)(something, something, th(W, T)).

`jobs`(N, E) either:

1. if [`th`](#th)(call(K), T), N is th(call(K), T), and E is at(K, back(T));
2. if [`th`](#th)(read(K), T), N is th(read(K), T), and E is at(K, T).

`free`(J) if [`th`](#th)(W, T) and [`jobs`](js-walk-throws.rofl.md#jobs)(th(W, T), J).

<a id="keyed"></a>`keyed`(key(A, K), J) if [`of`](#of)(something, key(A, K), J).

<a id="asks_f"></a>`asks_f`(E, P) either:

1. if [`keyed`](#keyed)(P, something) and [`from_else`](#from_else)(P, E);
2. if [`keyed`](#keyed)(P, something) and [`from_new`](#from_new)(P, E).

<a id="place_f"></a>`place_f`(P, T) if [`keyed`](#keyed)(P, T).

> A FIELD IS ASKED ONCE too: `fd(P)` is all that is asked of the place P of a class

`does`(E, fd(P)), in the walk if [`asks_f`](#asks_f)(E, P) and [`tok`](#tok)(fd(P)).

<a id="tok"></a>`tok`(fd(P)) if [`jobs`](js-walk-throws.rofl.md#jobs)(fd(P), something).

`jobs`(N, J) either:

1. if all of:
   - [`place_f`](#place_f)(P, T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, J);
   - [`free`](js-walk-values.rofl.md#free)(J);
   - N is fd(P);
2. if [`place_f`](#place_f)(P, back(T)), N is fd(P), and J is back(T).

<a id="run_f"></a>`run_f`(P, C) if [`place_f`](#place_f)(P, T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, run(C)).

`does`(E, N), in the walk either:

1. if [`run_f`](#run_f)(P, C), [`asks_f`](#asks_f)(E, P), and N is run(C);
2. if all of:
   - [`place_f`](#place_f)(P, T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, run_on(O, C));
   - [`asks_f`](#asks_f)(E, P);
   - N is run_on(O, C);
3. if all of:
   - [`place_f`](#place_f)(P, T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, own(O, J));
   - [`asks_f`](#asks_f)(E, P);
   - N is own(O, J).

`result`(E, J) if [`from_call`](#from_call)(key(A, K), E) and [`jobs`](js-walk-throws.rofl.md#jobs)(ks(A, K), J).

<a id="put_on"></a>`put_on`(O, K, V) if [`inst`](#inst)(O, put(K, V)).

`lands`(V, T), in the walk if [`need`](#need)(O, K, T) and [`put_on`](#put_on)(O, K, V).

<a id="need_any"></a>`need_any`(CD, K, T) if [`need`](#need)(any(CD), K, T).

<a id="put_below"></a>`put_below`(CD, K, V) if [`put_on`](#put_on)(O, K, V), [`class_of`](#class_of)(O, B), and [`above`](#above)(B, CD).

`asks_f`(V, fk(CD, K)) if [`put_below`](#put_below)(CD, K, V) and [`need_any`](#need_any)(CD, K, something).

`place_f`(fk(CD, K), T) if [`need_any`](#need_any)(CD, K, T).

> a parameter kept in a field: only what the calls on this object hand in

`fed`(O, M, I, J) if [`of`](#of)(O, P, J) and [`from_param`](#from_param)(P, M, I).

`lands`(X, J), in the walk if all of:
  - [`fed`](#fed)(o(X, W, E), M, I, J);
  - [`runs_on`](#runs_on)(o(X, W, E), C, M);
  - [`arg`](js-text.rofl.md#arg)(C, I, X).

<a id="fed_new"></a>`fed_new`(X, W, E, I, J) if [`fed`](#fed)(o(X, W, E), M, I, J) and [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk.

`lands`(Y, J), in the walk either:

1. if all of:
   - [`fed_new`](#fed_new)(X, something, E, I, J);
   - [`arg`](js-text.rofl.md#arg)(E, I, Y);
   - unless [`outer`](#outer)(E, I);
2. if all of:
   - [`fed_new`](#fed_new)(`top`, something, E, I, J);
   - [`arg`](js-text.rofl.md#arg)(E, I, Y);
   - [`outer`](#outer)(E, I).

<a id="brought"></a>`brought`(X, W, B, J) if all of:
  - [`fed_new`](#fed_new)(X, W, E, I, J);
  - [`outer_arg`](#outer_arg)(E, I, F, N);
  - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
  - [`arg`](js-text.rofl.md#arg)(X, N, B).

`lands`(B, T), in the walk if [`brought`](#brought)(something, something, B, T), unless [`is_fn`](js-text.rofl.md#is_fn)(B).

`does`(B, run(C)), in the walk if all of:
  - [`brought`](#brought)(something, something, B, T);
  - [`jobs`](js-walk-throws.rofl.md#jobs)(T, run(C));
  - [`is_fn`](js-text.rofl.md#is_fn)(B).

<a id="framed"></a>`framed`(B, W, J) either:

1. if all of:
   - [`brought`](#brought)(something, W, B, back(T));
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, J);
2. if all of:
   - [`brought`](#brought)(something, W, B, T);
   - [`plain_t`](js-walk-values.rofl.md#plain_t)(T);
   - [`is_fn`](js-text.rofl.md#is_fn)(B);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, back(S));
   - [`jobs`](js-walk-throws.rofl.md#jobs)(S, J).

`socket`(M, I, J) if [`fed`](#fed)(any(CD) or s(CD), M, I, T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, J).

> an argument of `new` inside a function that is that function's own parameter

<a id="hand"></a>`hand`(E, I, Y) if [`new`](js-text.rofl.md#new)(E, something) and [`arg`](js-text.rofl.md#arg)(E, I, Y).

`hand`(E, I, X) if [`hand`](#hand)(E, I, Y) and [`takes`](js-text.rofl.md#takes)(Y, X).

<a id="outer_arg"></a>`outer_arg`(E, I, F, N) if [`hand`](#hand)(E, I, X) and [`param`](js-text.rofl.md#param)(X, F, N).

<a id="outer"></a>`outer`(E, I) if [`outer_arg`](#outer_arg)(E, I, something, something).

> AN OBJECT WRITTEN AS A LITERAL, OR A MODULE

<a id="holds"></a>`holds`(O, J) if [`in_literal`](#in_literal)(T, O) and [`does`](js-search.rofl.md#does)(T, J) in the walk.

<a id="in_literal"></a>`in_literal`(T, O) if [`this_of`](js-text.rofl.md#this_of)(T, M) and [`has`](js-text.rofl.md#has)(O, something, M).

`holds`(O, N) either:

1. if all of:
   - [`does`](js-search.rofl.md#does)(O, at(KK, TT)) in the walk;
   - [`thing`](#thing)(O);
   - N is at(KK, TT);
2. if all of:
   - [`does`](js-search.rofl.md#does)(O, put(KK, TT)) in the walk;
   - [`thing`](#thing)(O);
   - N is put(KK, TT).

<a id="asked"></a>`asked`(O, K, J) if [`holds`](#holds)(O, at(K, J)).

`written`(O, K, V) if [`holds`](#holds)(O, put(K, V)).

<a id="thing"></a>`thing`(O) either:

1. if [`has`](js-text.rofl.md#has)(O, something, something);
2. if [`modm`](js-text.rofl.md#modm)(O, something, something);
3. if [`spread`](js-text.rofl.md#spread)(O, something);
4. if [`elem`](js-text.rofl.md#elem)(O, something);
5. if [`literal_obj`](js-text.rofl.md#literal_obj)(O).

`lands`(V, J), in the walk either:

1. if [`asked`](#asked)(O, `each`, J) and [`elem`](js-text.rofl.md#elem)(O, V);
2. if [`asked`](#asked)(O, nth(K), J) and [`elem_at`](js-dataflow.rofl.md#elem_at)(O, K, V) in the walk;
3. if [`asked`](#asked)(O, K, J) and [`has`](js-text.rofl.md#has)(O, K, V);
4. if [`asked`](#asked)(O, K, J) and [`modm`](js-text.rofl.md#modm)(O, K, V);
5. if [`asked`](#asked)(O, K, J) and [`written`](js-text.rofl.md#written)(O, K, V).

`does`(X, at(K, J)), in the walk if [`holds`](#holds)(O, at(K, J)) and [`spread`](js-text.rofl.md#spread)(O, X).

> AN OBJECT A FUNCTION WRITES FOR EACH CALL (`function opts(p) { return { port: p } }`, `const o = {}; o.port = p; return o`):
> it holds under the key what that call hands, not what any call does

<a id="ret_lit"></a>`ret_lit`(F, E) if [`ret`](js-text.rofl.md#ret)(F, E).

`ret_lit`(F, X) if [`ret_lit`](#ret_lit)(F, E) and [`takes`](js-text.rofl.md#takes)(E, X).

<a id="keeps_param"></a>`keeps_param`(O, K, F, I) either:

1. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`has`](js-text.rofl.md#has)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk;
2. if all of:
   - [`ret_lit`](#ret_lit)(F, O);
   - [`literal_obj`](js-text.rofl.md#literal_obj)(O);
   - [`filled_with`](#filled_with)(O, K, V);
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, I) in the walk.

<a id="made_with"></a>`made_with`(F, I, K) either:

1. if [`keeps_param`](#keeps_param)(something, K, F, I);
2. if all of:
   - [`src`](#src)(ret(F), E);
   - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
   - [`made_with`](#made_with)(G, L, K);
   - [`arg`](js-text.rofl.md#arg)(E, L, X);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="filled_with"></a>`filled_with`(O, K, V) if [`puts`](js-text.rofl.md#puts)(X, K, V) and [`comes_to`](#comes_to)(X, O).

<a id="comes_to"></a>`comes_to`(X, O) either:

1. if [`puts`](js-text.rofl.md#puts)(X, something, something) and [`takes`](js-text.rofl.md#takes)(X, O);
2. if [`comes_to`](#comes_to)(X, Y) and [`takes`](js-text.rofl.md#takes)(Y, O).

<a id="by_call"></a>`by_call`(C, I, K) if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk and [`made_with`](#made_with)(F, I, K).

<a id="from_out"></a>`from_out`(C, T) if all of:
  - [`by_call`](#by_call)(C, something, something);
  - [`result`](#result)(C, T);
  - [`not_back`](#not_back)(T);
  - [`full`](#full)(T).

`from_out`(C, U) if [`from_out`](#from_out)(C, T) and [`j_full`](#j_full)(T, U).

`lands`(X, T), in the walk either:

1. if all of:
   - [`by_call`](#by_call)(C, I, K);
   - [`result`](#result)(C, at(K, T));
   - [`arg`](js-text.rofl.md#arg)(C, I, X);
2. if all of:
   - [`from_out`](#from_out)(C, U);
   - [`by_call`](#by_call)(C, I, K);
   - [`j_at`](#j_at)(U, K, T);
   - [`arg`](js-text.rofl.md#arg)(C, I, X).

> where C is itself what its function gives back, a parameter of that function is said by `made_with` at the outer call

<a id="from_up"></a>`from_up`(C, N) either:

1. if all of:
   - [`by_call`](#by_call)(C, something, something);
   - [`result`](#result)(C, rt(F));
   - [`full`](#full)(rt(F));
   - N is rt(F);
2. if all of:
   - [`by_call`](#by_call)(C, something, something);
   - [`inner`](#inner)(C, something, rt(F));
   - [`full`](#full)(rt(F));
   - N is rt(F);
3. if [`from_up`](#from_up)(C, T) and [`j_full`](#j_full)(T, N).

`lands`(X, J), in the walk if all of:
  - [`from_up`](#from_up)(C, U);
  - [`by_call`](#by_call)(C, I, K);
  - [`j_at`](#j_at)(U, K, J);
  - [`arg`](js-text.rofl.md#arg)(C, I, X);
  - unless [`a_param`](#a_param)(X).

> so at the literal itself only what is asked of it in place is asked of every call

<a id="per_call"></a>`per_call`(O, K) if [`keeps_param`](#keeps_param)(O, K, something, something) and [`literal_obj`](js-text.rofl.md#literal_obj)(O).

`in_place`(O, T), in the walk if all of:
  - [`per_call`](#per_call)(O, something);
  - [`does`](js-search.rofl.md#does)(O, T) in the walk;
  - [`not_back`](#not_back)(T);
  - [`full`](#full)(T).

`in_place`(O, U), in the walk if [`in_place`](js-callgraph.rofl.md#in_place)(O, T) in the walk and [`j_full`](#j_full)(T, U).

<a id="not_back"></a>`not_back`(N) either:

1. if [`tok`](#tok)(as(F, I)) and N is as(F, I);
2. if [`tok`](#tok)(sl(S)) and N is sl(S);
3. if [`tok`](#tok)(fd(P)) and N is fd(P);
4. if [`tok`](#tok)(cp(F, I)) and N is cp(F, I).

`does`(O, at(K, J)), in the walk if all of:
  - [`per_call`](#per_call)(O, K);
  - [`in_place`](js-callgraph.rofl.md#in_place)(O, T) in the walk;
  - [`j_at`](#j_at)(T, K, J).

`runs_plain`(C, F) if all of:
  - [`does`](js-search.rofl.md#does)(F, run(C)) in the walk;
  - [`is_fn`](js-text.rofl.md#is_fn)(F);
  - unless [`getter`](js-text.rofl.md#getter)(F).

`runs`(C, F), in the walk if [`runs_plain`](#runs_plain)(C, F).

`runs_plain`(C, F) either:

1. if [`by_type`](js-text.rofl.md#by_type)(C, F);
2. if [`settled`](js-text.rofl.md#settled)(C, F), unless [`plain`](#plain)(C).

<a id="plain"></a>`plain`(C) if [`callee`](js-text.rofl.md#callee)(C, something), unless [`sup`](js-text.rofl.md#sup)(C).

> `new Uri(..)` of a class with no constructor of its own runs the nearest one above it

<a id="no_ctor"></a>`no_ctor`(CD) if [`cls`](js-text.rofl.md#cls)(CD), unless [`has_ctor`](#has_ctor)(CD).

<a id="has_ctor"></a>`has_ctor`(CD) if [`ctor`](js-text.rofl.md#ctor)(CD, something).

<a id="made_by"></a>`made_by`(CD, M) either:

1. if [`ctor`](js-text.rofl.md#ctor)(CD, M);
2. if all of:
   - [`no_ctor`](#no_ctor)(CD);
   - [`stands_on`](js-text.rofl.md#stands_on)(CD, S);
   - [`made_by`](#made_by)(S, M).

`runs_plain`(E, M) if [`new`](js-text.rofl.md#new)(E, CD), [`no_ctor`](#no_ctor)(CD), and [`made_by`](#made_by)(CD, M).

> A CALL THAT FITS MANY FUNCTIONS BY ITS TYPE (`x.dispose()` of an IDisposable) names their slot, and the slot names them:
> what is asked of the call is asked of the slot once

<a id="typed_call"></a>`typed_call`(C) either:

1. if [`by_type`](js-text.rofl.md#by_type)(C, something);
2. if [`by_slot`](js-text.rofl.md#by_slot)(C, something).

> A FUNCTION IS ASKED ONCE. All that is asked of its result is one job, `rt(F)`; of its parameter I, `as(F, I)`; of a slot,
> `sl(S)` and `as(S, I)`. The job travels as one and is opened only where a value is born, and there only the keys the value
> has are taken: so the askers of a function are not multiplied by the places on the way.

`tok`(N) either:

1. if [`jobs`](js-walk-throws.rofl.md#jobs)(rt(F), something) and N is rt(F);
2. if [`slot_fn`](js-text.rofl.md#slot_fn)(S, something) and N is sl(S);
3. if [`socket`](#socket)(F, I, something) and N is as(F, I), unless [`kept_fn`](#kept_fn)(F);
4. if all of:
   - [`slot_fn`](js-text.rofl.md#slot_fn)(S, F);
   - [`socket`](#socket)(F, I, something);
   - N is as(S, I).

`jobs`(as(F, I), J) if all of:
  - [`socket`](#socket)(F, I, J);
  - [`free`](js-walk-values.rofl.md#free)(J);
  - unless [`kept_fn`](#kept_fn)(F).

> a job that belongs to one object, `own(O, T)`, and a run travel by themselves: they are few

`does`(X, N), in the walk either:

1. if all of:
   - [`socket`](#socket)(F, I, run(C));
   - [`handed_by`](#handed_by)(F, I, X);
   - N is run(C);
   - unless [`kept_fn`](#kept_fn)(F);
2. if all of:
   - [`socket`](#socket)(F, I, run_on(O, C));
   - [`handed_by`](#handed_by)(F, I, X);
   - N is run_on(O, C);
   - unless [`kept_fn`](#kept_fn)(F).

<a id="slot_run"></a>`slot_run`(S, I, C) if [`socket`](#socket)(F, I, run(C)) and [`slot_fn`](js-text.rofl.md#slot_fn)(S, F).

`does`(Y, run(C)), in the walk if all of:
  - [`slot_run`](#slot_run)(S, I, C);
  - [`by_slot`](js-text.rofl.md#by_slot)(X, S);
  - [`arg`](js-text.rofl.md#arg)(X, I, Y).

<a id="slot_back"></a>`slot_back`(S, C) either:

1. if [`result`](#result)(X, run(C)) and [`by_slot`](js-text.rofl.md#by_slot)(X, S);
2. if [`inner`](#inner)(X, something, run(C)) and [`by_slot`](js-text.rofl.md#by_slot)(X, S).

`out`(F, N) either:

1. if [`slot_back`](#slot_back)(S, C), [`slot_fn`](js-text.rofl.md#slot_fn)(S, F), and N is run(C);
2. if all of:
   - [`result`](#result)(X, run(C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
3. if all of:
   - [`inner`](#inner)(X, something, run(C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run(C);
4. if [`loose`](#loose)(F, run(C)) and N is run(C);
5. if all of:
   - [`result`](#result)(X, run_on(O, C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
6. if all of:
   - [`inner`](#inner)(X, something, run_on(O, C));
   - [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk;
   - N is run_on(O, C);
7. if [`loose`](#loose)(F, run_on(O, C)) and N is run_on(O, C).

`inner`(E, N, X) either:

1. if [`tail`](#tail)(F, E), [`out`](#out)(F, run(C)), N is `none`, and X is run(C);
2. if [`tail`](#tail)(F, E), [`out`](#out)(F, run_on(O, C)), N is `none`, and X is run_on(O, C).

`does`(X, own(O, T)), in the walk if all of:
  - [`socket`](#socket)(F, I, own(O, T));
  - [`handed_by`](#handed_by)(F, I, X);
  - unless [`kept_fn`](#kept_fn)(F).

`out`(F, N) either:

1. if all of:
   - [`result`](#result)(C, own(O, T));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T);
2. if all of:
   - [`inner`](#inner)(C, something, own(O, T));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is own(O, T).

`free`(T) if [`tok`](#tok)(T).

`free`(at(K, T)) if [`does`](js-search.rofl.md#does)(something, at(K, T)) in the walk.

`free`(back(T)) if [`does`](js-search.rofl.md#does)(something, back(T)) in the walk.

`free`(put(K, V)) if [`does`](js-search.rofl.md#does)(something, put(K, V)) in the walk.

`free`(on(C)) if [`does`](js-search.rofl.md#does)(something, on(C)) in the walk.

`free`(hrun(M, I)) if [`does`](js-search.rofl.md#does)(something, hrun(M, I)) in the walk.

`free`(wait(A)) if [`does`](js-search.rofl.md#does)(something, wait(A)) in the walk.

`jobs`(as(S, I), as(F, I)) if [`tok`](#tok)(as(F, I)) and [`slot_fn`](js-text.rofl.md#slot_fn)(S, F).

`does`(X, as(S, I)), in the walk if all of:
  - [`tok`](#tok)(as(S, I));
  - [`by_slot`](js-text.rofl.md#by_slot)(C, S);
  - [`arg`](js-text.rofl.md#arg)(C, I, X).

`jobs`(N, J) either:

1. if all of:
   - [`result`](#result)(C, J);
   - [`free`](js-walk-values.rofl.md#free)(J);
   - [`by_slot`](js-text.rofl.md#by_slot)(C, S);
   - N is sl(S);
2. if all of:
   - [`inner`](#inner)(C, something, J);
   - [`free`](js-walk-values.rofl.md#free)(J);
   - [`by_slot`](js-text.rofl.md#by_slot)(C, S);
   - N is sl(S);
3. if all of:
   - [`jobs`](js-walk-throws.rofl.md#jobs)(sl(S), something);
   - [`slot_fn`](js-text.rofl.md#slot_fn)(S, F);
   - N is rt(F);
   - J is sl(S).

> opened at X: the jobs inside, one within another

<a id="open"></a>`open`(E, T) if all of:
  - [`does`](js-search.rofl.md#does)(E, T) in the walk;
  - [`full`](#full)(T);
  - [`born`](js-walk-effects.rofl.md#born)(E);
  - unless [`is_fn`](js-text.rofl.md#is_fn)(E).

`open`(E, U) if [`open`](#open)(E, T) and [`j_full`](#j_full)(T, U), unless [`is_fn`](js-text.rofl.md#is_fn)(E).

`open`(E, U) if [`open`](#open)(E, T), [`j_fn`](#j_fn)(T, U), and [`is_fn`](js-text.rofl.md#is_fn)(E).

> a job that holds nothing to do with a thing is not opened

<a id="full"></a>`full`(T) either:

1. if [`j_at`](#j_at)(T, something, something);
2. if [`j_put`](#j_put)(T, something, something);
3. if [`j_on`](#j_on)(T, something);
4. if [`j_back`](#j_back)(T, something);
5. if [`j_hrun`](#j_hrun)(T, something, something);
6. if [`j_tok`](#j_tok)(T, U) and [`full`](#full)(U).

<a id="j_full"></a>`j_full`(T, U) if [`j_tok`](#j_tok)(T, U) and [`full`](#full)(U).

<a id="j_fn"></a>`j_fn`(T, U) if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U).

> a function is only run or given back from: few jobs hold that

`open`(E, T) if all of:
  - [`does`](js-search.rofl.md#does)(E, T) in the walk;
  - [`fn_tok`](#fn_tok)(T);
  - [`is_fn`](js-text.rofl.md#is_fn)(E).

<a id="fn_tok"></a>`fn_tok`(T) either:

1. if [`j_back`](#j_back)(T, something);
2. if [`j_hrun`](#j_hrun)(T, something, something);
3. if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U).

`does`(E, run(C)), in the walk if [`open`](#open)(E, T) and [`j_run`](#j_run)(T, C).

`does`(E, run_on(O, C)), in the walk if [`open`](#open)(E, T) and [`j_run_on`](#j_run_on)(T, O, C).

`does`(E, back(J)), in the walk if [`open`](#open)(E, T) and [`j_back`](#j_back)(T, J).

`does`(E, hrun(M, I)), in the walk if [`open`](#open)(E, T) and [`j_hrun`](#j_hrun)(T, M, I).

`does`(E, on(C)), in the walk if [`open`](#open)(E, T), [`j_on`](#j_on)(T, C), and [`new`](js-text.rofl.md#new)(E, something).

`does`(E, on(C)), in the walk if [`open`](#open)(E, T), [`j_on`](#j_on)(T, C), and [`cls`](js-text.rofl.md#cls)(E).

`does`(E, put(K, V)), in the walk if [`open`](#open)(E, T) and [`j_put`](#j_put)(T, K, V).

`does`(E, at(K, J)), in the walk if all of:
  - [`open`](#open)(E, T);
  - [`has_k`](#has_k)(E, K);
  - [`j_at`](#j_at)(T, K, J);
  - unless [`per_call`](#per_call)(E, K).

`does`(X, T), in the walk if [`open`](#open)(E, T) and [`spread`](js-text.rofl.md#spread)(E, X).

<a id="has_k"></a>`has_k`(E, K) if [`has`/`modm`](js-text.rofl.md#has)(E, K, something).

`has_k`(E, `each`) if [`elem`](js-text.rofl.md#elem)(E, something).

`has_k`(E, nth(K)) if [`elem_at`](js-dataflow.rofl.md#elem_at)(E, K, something) in the walk.

`has_k`(E, K) if [`does`](js-search.rofl.md#does)(E, put(K, something)) in the walk.

`has_k`(E, K) if [`new`](js-text.rofl.md#new)(E, CD) and [`class_k`](#class_k)(CD, K).

`has_k`(E, K) if [`cls`](js-text.rofl.md#cls)(E) and [`class_k`](#class_k)(E, K).

<a id="class_k"></a>`class_k`(CD, K) either:

1. if [`above`](#above)(CD, X) and [`field`](js-text.rofl.md#field)(X, K, something);
2. if [`above`](#above)(CD, X) and [`place`](js-types.rofl.md#place)(X, K) in the walk;
3. if [`put_on`](#put_on)(O, K, something) and [`class_of`](#class_of)(O, CD).

<a id="below_k"></a>`below_k`(CD, K) if [`above`](#above)(B, CD) and [`class_k`](#class_k)(B, K).

<a id="obj_k"></a>`obj_k`(O, K) either:

1. if [`class_of`](#class_of)(O, CD) and [`class_k`](#class_k)(CD, K);
2. if [`below_k`](#below_k)(CD, K) and O is any(CD).

<a id="open_o"></a>`open_o`(O, T) if [`inst`](#inst)(O, T) and [`full`](#full)(T).

`open_o`(O, U) if [`open_o`](#open_o)(O, T) and [`j_full`](#j_full)(T, U).

`inst`(O, N) either:

1. if [`open_o`](#open_o)(O, T), [`obj_k`](#obj_k)(O, K), [`j_at`](#j_at)(T, K, J), and N is at(K, J);
2. if [`open_o`](#open_o)(O, T), [`j_on`](#j_on)(T, C), and N is on(C);
3. if [`open_o`](#open_o)(O, T), [`j_put`](#j_put)(T, K, V), and N is put(K, V).

<a id="open_h"></a>`open_h`(O, T) if all of:
  - [`does`](js-search.rofl.md#does)(O, T) in the walk;
  - [`tok`](#tok)(T);
  - [`modm`](js-text.rofl.md#modm)(O, something, something).

`open_h`(O, T) if all of:
  - [`in_literal`](#in_literal)(X, O);
  - [`does`](js-search.rofl.md#does)(X, T) in the walk;
  - [`tok`](#tok)(T).

`open_h`(O, U) if [`open_h`](#open_h)(O, T) and [`j_tok`](#j_tok)(T, U).

`holds`(O, at(K, J)) if [`open_h`](#open_h)(O, T), [`has_k`](#has_k)(O, K), and [`j_at`](#j_at)(T, K, J).

`does`(X, T), in the walk if [`open_h`](#open_h)(O, T) and [`spread`](js-text.rofl.md#spread)(O, X).

`holds`(O, put(K, V)) if [`open_h`](#open_h)(O, T) and [`j_put`](#j_put)(T, K, V).

`passes`(F, I, T), in the walk if [`socket`](#socket)(F, I, T), [`tok`](#tok)(T), and [`kept_fn`](#kept_fn)(F).

<a id="in_job"></a>`in_job`(T, U) if [`looked`](#looked)(T), [`jobs`](js-walk-throws.rofl.md#jobs)(T, U), and [`tok`](#tok)(U).

`in_job`(T, V) if [`in_job`](#in_job)(T, U) and [`j_tok`](#j_tok)(U, V).

`jobs`(T, N) either:

1. if [`in_job`](#in_job)(T, U), [`j_run`](#j_run)(U, C), and N is run(C);
2. if [`in_job`](#in_job)(T, U), [`j_run_on`](#j_run_on)(U, O, C), and N is run_on(O, C);
3. if [`in_job`](#in_job)(T, U), [`j_back`](#j_back)(U, J), and N is back(J);
4. if [`in_job`](#in_job)(T, U), [`j_hrun`](#j_hrun)(U, M, I), and N is hrun(M, I).

<a id="looked"></a>`looked`(T) either:

1. if [`met`](#met)(something, T);
2. if [`brought`](#brought)(something, something, something, T).

> a job inside a job, by its kind and key

<a id="j_at"></a>`j_at`(T, K, J) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, at(K, J)).

<a id="j_run"></a>`j_run`(T, C) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, run(C)).

<a id="j_run_on"></a>`j_run_on`(T, O, C) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, run_on(O, C)).

<a id="j_back"></a>`j_back`(T, J) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, back(J)).

<a id="j_hrun"></a>`j_hrun`(T, M, I) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, hrun(M, I)).

<a id="j_on"></a>`j_on`(T, C) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, on(C)).

<a id="j_put"></a>`j_put`(T, K, V) if [`tok`](#tok)(T) and [`jobs`](js-walk-throws.rofl.md#jobs)(T, put(K, V)).

<a id="j_tok"></a>`j_tok`(T, U) if [`jobs`](js-walk-throws.rofl.md#jobs)(T, U), [`tok`](#tok)(U), and [`tok`](#tok)(T).

> THE OTHER HALF OF A CLOSURE: what it hands on. `map(fn) { return derived(() => fn(this.get())) }`: the function that `fn`
> is was handed at a call X of `map`, so the argument beside it is worked out for the same X: `this` is what X is made on,
> a parameter of `map` is X's argument. `cp(F, I)`: all that is asked of the parameter I of F.

<a id="inner_call"></a>`inner_call`(C, M) if all of:
  - [`callee`](js-text.rofl.md#callee)(C, N);
  - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, something) in the walk;
  - [`x_fn`](js-text.rofl.md#x_fn)(C, B);
  - B differs from M.

<a id="hung"></a>`hung`(C, I, E) if [`inner_call`](#inner_call)(C, something) and [`arg`](js-text.rofl.md#arg)(C, I, E).

`hung`(C, I, X) if [`hung`](#hung)(C, I, E) and [`takes`](js-text.rofl.md#takes)(E, X).

<a id="hangs_on"></a>`hangs_on`(C, I, M, L, Y, E) either:

1. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M);
   - [`param`](js-text.rofl.md#param)(E, M, L);
   - Y is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, M, L) in the walk;
   - Y is `run`;
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`mem`](js-text.rofl.md#mem)(N, X, K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is call(K);
4. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M);
   - [`mem`](js-text.rofl.md#mem)(E, X, K);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, L) in the walk;
   - Y is read(K).

<a id="hangs_this"></a>`hangs_this`(C, I, M, X) either:

1. if all of:
   - [`hung`](#hung)(C, I, T);
   - [`inner_call`](#inner_call)(C, M);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is `it`;
2. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M);
   - [`callee`](js-text.rofl.md#callee)(E, N);
   - [`mem`](js-text.rofl.md#mem)(N, T, K);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is call(K);
3. if all of:
   - [`hung`](#hung)(C, I, E);
   - [`inner_call`](#inner_call)(C, M);
   - [`mem`](js-text.rofl.md#mem)(E, T, K);
   - [`this_of`](js-text.rofl.md#this_of)(T, M);
   - X is read(K).

<a id="framed_arg"></a>`framed_arg`(C, I) either:

1. if [`hangs_on`](#hangs_on)(C, I, something, something, something, something);
2. if [`hangs_this`](#hangs_this)(C, I, something, something).

<a id="handed_at"></a>`handed_at`(F, X) if [`arg`](js-text.rofl.md#arg)(X, something, F) and [`is_fn`](js-text.rofl.md#is_fn)(F).

<a id="one_site"></a>`one_site`(F) if [`handed_at`](#handed_at)(F, something).

<a id="runs_any"></a>`runs_any`(X, G) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(X, G) in the walk;
2. if [`by_slot`](js-text.rofl.md#by_slot)(X, S) and [`slot_fn`](js-text.rofl.md#slot_fn)(S, G).

<a id="for_call"></a>`for_call`(C, F, X) if all of:
  - [`inner_call`](#inner_call)(C, M);
  - [`runs_plain`](#runs_plain)(C, F);
  - [`handed_at`](#handed_at)(F, X);
  - [`runs_any`](#runs_any)(X, M).

<a id="handed_by"></a>`handed_by`(F, I, Y) either:

1. if all of:
   - [`runs_plain`](#runs_plain)(C, F);
   - [`arg`](js-text.rofl.md#arg)(C, I, Y);
   - unless [`framed_arg`](#framed_arg)(C, I);
2. if all of:
   - [`runs_plain`](#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - [`arg`](js-text.rofl.md#arg)(C, I, Y);
   - unless [`one_site`](#one_site)(F);
3. if all of:
   - [`runs_plain`](#runs_plain)(C, F);
   - [`framed_arg`](#framed_arg)(C, I);
   - [`arg`](js-text.rofl.md#arg)(C, I, Y);
   - [`inner_call`](#inner_call)(C, M);
   - [`handed_at`](#handed_at)(F, X);
   - [`runs_any`](#runs_any)(X, G);
   - G differs from M.

`onward`(Y, W, E) either:

1. if all of:
   - [`for_call`](#for_call)(C, F, X);
   - [`hangs_on`](#hangs_on)(C, I, something, L, W, something);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(cp(F, I), something);
   - [`arg`](js-text.rofl.md#arg)(X, L, Y);
   - E is cp(F, I);
   - unless [`of_scope`](#of_scope)(Y);
2. if all of:
   - [`for_call`](#for_call)(C, F, X);
   - [`hangs_this`](#hangs_this)(C, I, something, W);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(cp(F, I), something);
   - [`callee`](js-text.rofl.md#callee)(X, N);
   - [`mem`](js-text.rofl.md#mem)(N, Y, something);
   - E is cp(F, I);
   - unless [`of_scope`](#of_scope)(Y).

`free_this`(CD, W, cp(F, I)) if all of:
  - [`for_call`](#for_call)(C, F, X);
  - [`hangs_this`](#hangs_this)(C, I, something, W);
  - [`jobs`](js-walk-throws.rofl.md#jobs)(cp(F, I), something);
  - [`callee`](js-text.rofl.md#callee)(X, N);
  - [`mem`](js-text.rofl.md#mem)(N, R, something);
  - [`in_class`](#in_class)(R, CD).

`jobs`(cp(F, I), J) if [`socket`](#socket)(F, I, J) and [`one_site`](#one_site)(F).

`plain_t`(cp(F, I)) if [`jobs`](js-walk-throws.rofl.md#jobs)(cp(F, I), something).

> A LIST OR A MAP KEPT IN A FIELD: `this.queue.push(v)` writes v to the field `queue` of this object, `this.queue.shift()`
> and `for (const v of this.queue)` read it there. So what one object holds stays with that object.

<a id="pushes"></a>`pushes`(O, K, V) if all of:
  - [`adds`](js-text.rofl.md#adds)(P, I);
  - [`mem`](js-text.rofl.md#mem)(N, X, P);
  - [`callee`](js-text.rofl.md#callee)(C, N);
  - [`arg`](js-text.rofl.md#arg)(C, I, V);
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
  - [`mem`](js-text.rofl.md#mem)(X, O, K);
  - unless [`of_corpus`](#of_corpus)(C).

<a id="of_corpus"></a>`of_corpus`(C) either:

1. if [`typed_call`](#typed_call)(C);
2. if [`settled`](js-text.rofl.md#settled)(C, something).

`puts`(O, K, V) if [`pushes`](#pushes)(O, K, V).

<a id="filled"></a>`filled`(CD, K) if [`pushes`](#pushes)(O, K, something) and [`in_class`](#in_class)(O, CD).

<a id="boxed"></a>`boxed`(X) either:

1. if [`filled`](#filled)(CD, K) and [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, K) in the walk;
2. if [`draws`](#draws)(X, something).

<a id="draws"></a>`draws`(C, X) if all of:
  - [`boxed`](#boxed)(X);
  - [`mem`](js-text.rofl.md#mem)(N, X, G);
  - [`gives_el`](js-text.rofl.md#gives_el)(G);
  - [`callee`](js-text.rofl.md#callee)(C, N);
  - unless [`of_corpus`](#of_corpus)(C).

> what is asked of an element is asked of the field; where a typed call stands (`on(C)`) is not: every observer meets every
> observable there, and the call is known by its type already

<a id="inside_of"></a>`inside_of`(C, X) either:

1. if [`draws`](#draws)(C, X);
2. if [`boxed`](#boxed)(X) and [`elof`](js-text.rofl.md#elof)(C, X).

`does`(X, run(C)), in the walk if [`inside_of`](#inside_of)(E, X) and [`does`](js-search.rofl.md#does)(E, run(C)) in the walk.

> a key only where an element written there has it: `queue.push({ factory, c, e })`

<a id="part_key"></a>`part_key`(X, K) if all of:
  - [`boxed`](#boxed)(X);
  - [`own_key`](js-dataflow.rofl.md#own_key)(CD, X, F) in the walk;
  - [`pushes`](#pushes)(O, F, V);
  - [`in_class`](#in_class)(O, CD);
  - [`has`](js-text.rofl.md#has)(V, K, something).

<a id="box_at"></a>`box_at`(X, K, T) if [`inside_of`](#inside_of)(E, X) and [`does`](js-search.rofl.md#does)(E, at(K, T)) in the walk.

`does`(X, N), in the walk either:

1. if [`box_at`](#box_at)(X, K, T), [`part_key`](#part_key)(X, K), and N is at(K, T);
2. if all of:
   - [`inside_of`](#inside_of)(E, X);
   - [`does`](js-search.rofl.md#does)(E, back(T)) in the walk;
   - N is back(T);
3. if all of:
   - [`inside_of`](#inside_of)(E, X);
   - [`does`](js-search.rofl.md#does)(E, hrun(M, I)) in the walk;
   - N is hrun(M, I);
4. if all of:
   - [`inside_of`](#inside_of)(E, X);
   - [`does`](js-search.rofl.md#does)(E, wait(A)) in the walk;
   - N is wait(A).

`born`(E) if [`inside_of`](#inside_of)(E, something).

`has_k`(E, K) if [`inside_of`](#inside_of)(E, X) and [`part_key`](#part_key)(X, K).

> WHAT A PLACE RUNS, over the calls the walk found: `enters(X, F)`, X a call, a `new`, a read of a getter. A class stands
> for the first values of its fields, which every `new` of it or of a class below it works out.

<a id="enters"></a>`enters`(C, F) either:

1. if [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if [`new`](js-text.rofl.md#new)(C, CD) and [`above`](#above)(CD, F);
3. if [`by_type`](js-text.rofl.md#by_type)(C, F) and [`getter`](js-text.rofl.md#getter)(F);
4. if [`by_slot`](js-text.rofl.md#by_slot)(C, F);
5. if [`settled`](js-text.rofl.md#settled)(C, F) and [`getter`](js-text.rofl.md#getter)(F).

> a getter found through the object: `rd(N)` asks only which one it is, nothing more is done with it

<a id="getkey"></a>`getkey`(K) either:

1. if [`field`](js-text.rofl.md#field)(something, K, G) and [`getter`](js-text.rofl.md#getter)(G);
2. if [`has`](js-text.rofl.md#has)(something, K, G) and [`getter`](js-text.rofl.md#getter)(G).

<a id="sure"></a>`sure`(N) either:

1. if [`typed_call`](#typed_call)(N);
2. if [`settled`](js-text.rofl.md#settled)(N, something).

`busy`(N) if all of:
  - [`mem`](js-text.rofl.md#mem)(N, something, K);
  - [`getkey`](#getkey)(K);
  - unless [`sure`](#sure)(N).

`enters`(N, G) if [`gives`](#gives)(something, G, to(N)), unless a member N [is only written](js-controlflow.rofl.md#only_written).

> `o.k = v` where k is a setter runs it, and v is its argument

<a id="setkey"></a>`setkey`(K) if [`field`](js-text.rofl.md#field)(something, K, S) and [`setter`](js-text.rofl.md#setter)(S).

`busy`(N) if all of:
  - [`written`](js-text.rofl.md#written)(N);
  - [`mem`](js-text.rofl.md#mem)(N, something, K);
  - [`setkey`](#setkey)(K).

<a id="sets"></a>`sets`(N, S) either:

1. if all of:
   - [`meets`](#meets)(something, S, to(N));
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-text.rofl.md#written)(N);
2. if all of:
   - [`settled`](js-text.rofl.md#settled)(N, S);
   - [`setter`](js-text.rofl.md#setter)(S);
   - [`written`](js-text.rofl.md#written)(N).

`runs_plain`(N, S) if [`sets`](#sets)(N, S).

> a function handed to the host

`does`(X, N), in the walk either:

1. if all of:
   - [`x_cb`](js-text.rofl.md#x_cb)(M, I, something);
   - [`arg`](js-text.rofl.md#arg)(M, I, X);
   - N is hrun(M, I);
2. if all of:
   - [`x_then`](js-text.rofl.md#x_then)(M, something, something);
   - [`arg`](js-text.rofl.md#arg)(M, I, X);
   - N is hrun(M, I).

<a id="hruns"></a>`hruns`(M, I, F) either:

1. if [`does`](js-search.rofl.md#does)(F, hrun(M, I)) in the walk and [`is_fn`](js-text.rofl.md#is_fn)(F);
2. if all of:
   - [`met`](#met)(F, T);
   - [`jobs`](js-walk-throws.rofl.md#jobs)(T, hrun(M, I));
   - unless [`getter`](js-text.rofl.md#getter)(F).

> a parameter kept in a field may come from its default

`lands`(D, J), in the walk if [`fed`](#fed)(something, M, I, J) and [`x_pdef`](js-text.rofl.md#x_pdef)(M, I, D).

`fed`(any(CD), M, I, J) if [`of`](#of)(any(CD), P, J) and [`from_param`](#from_param)(P, M, I).

> what a slot runs through a value a member holds

`does`(V, run(S)), in the walk if [`held`](js-callgraph.rofl.md#held)(S, V) in the walk.

`slot_fn`(S, F) if all of:
  - [`held`](js-callgraph.rofl.md#held)(S, something) in the walk;
  - [`does`](js-search.rofl.md#does)(F, run(S)) in the walk;
  - [`is_fn`](js-text.rofl.md#is_fn)(F).

