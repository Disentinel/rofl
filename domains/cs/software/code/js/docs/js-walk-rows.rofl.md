---
world: js-walk-rows
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-rows

> js-walk-rows.rofl — A ROW KEPT IN A LIST OF AN OBJECT IS THAT OBJECT'S. `add(path, handler) { this.routes.push({ path, handler }) }`, and later
> `app.routes.map(r => r.handler())`: what is run there was handed to `app.add` and to no other object of the class. A part of the walk (js-walk.rofl
> says what a job is).
>   row_param[walk](E, K, M, I)      the row E holds under K the parameter I of M, the method that puts it there
>   row_kept[walk](P, E)             E lies in the list of the place P, `key(CD, el(routes))`
>   row_comes[walk](O, M, I, R)      the question R, asked of the rows of O, is of what M was handed at I when it ran on O

Reads:

- from js-bundles: [literal_obj](js-bundles.rofl.md#literal_obj), [puts](js-bundles.rofl.md#puts)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [private_binds](js-dataflow.rofl.md#private_binds), [private_method](js-dataflow.rofl.md#private_method), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [decl_value](js-dataflow.rofl.md#decl_value), [is_param](js-dataflow.rofl.md#is_param), [member_key](js-dataflow.rofl.md#member_key), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-dataflow, in the main: [kind_at](js-dataflow.rofl.md#kind_at)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [written](js-guards.rofl.md#written)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-libraries: [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [apart](js-named-calls.rofl.md#apart), [free](js-named-calls.rofl.md#free), [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in)
- from js-prototypes: [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [laid_o](js-prototypes.rofl.md#laid_o)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [call_returns](js-surface.rofl.md#call_returns), [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [is_fn](js-text.rofl.md#is_fn), [rest](js-text.rofl.md#rest), [sets_this](js-text.rofl.md#sets_this)
- from js-walk: [no_object](js-walk.rofl.md#no_object)
- from js-walk-arms: [in_arm](js-walk-arms.rofl.md#in_arm)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-language: [kept](js-walk-language.rofl.md#kept), [of](js-walk-language.rofl.md#of)
- from js-walk-lists: [lent_list](js-walk-lists.rofl.md#lent_list), [listed](js-walk-lists.rofl.md#listed)
- from js-walk-literals: [per_call](js-walk-literals.rofl.md#per_call)
- from js-walk-objects: [called](js-walk-objects.rofl.md#called), [obj_new](js-walk-objects.rofl.md#obj_new), [of_scope](js-walk-objects.rofl.md#of_scope), [own_mem](js-walk-objects.rofl.md#own_mem), [put_on](js-walk-objects.rofl.md#put_on), [ran](js-walk-objects.rofl.md#ran), [runs_on](js-walk-objects.rofl.md#runs_on)
- from js-walk-questions: [asks_by](js-walk-questions.rofl.md#asks_by), [does_few](js-walk-questions.rofl.md#does_few), [jobs_few](js-walk-questions.rofl.md#jobs_few), [jobs_in](js-walk-questions.rofl.md#jobs_in), [rd_at](js-walk-questions.rofl.md#rd_at), [rd_un](js-walk-questions.rofl.md#rd_un), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [a_ctor](js-walk-sources.rofl.md#a_ctor), [hands_inside](js-walk-sources.rofl.md#hands_inside)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="ref"></a>`ref`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="unary"></a>`unary`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- Rd(T, K) waits on a key if [`row_asked`](#row_asked)(something, something, K, rd(T, K)).

<a id="row_kept"></a>`row_kept`(key(X, el(K)), E) if all of:
  - a class X [keeps](js-walk-language.rofl.md#kept) el(K) and V;
  - [`row_laid`](#row_laid)(V, E);
  - [`one_list`](#one_list)(X, K).

<a id="row_laid"></a>`row_laid`(V, N) either:

1. if all of:
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(V);
   - some class [keeps](js-walk-language.rofl.md#kept) el(something) and V;
   - N is V;
2. if all of:
   - some class [keeps](js-walk-language.rofl.md#kept) el(something) and V;
   - V [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`decl`](#decl)(D, `const`);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) N;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(N).

> (a list that came from elsewhere, `this.routes = given ?? []`, holds the rows of others too)

<a id="one_list"></a>`one_list`(X, K) if [`listed`](js-walk-lists.rofl.md#listed)(X, K), unless [`list_from`](#list_from)(X, K).

<a id="list_from"></a>`list_from`(X, K) if [`sets_this`](js-text.rofl.md#sets_this)(X, K, V), unless [`fresh_list`](#fresh_list)(V).

<a id="fresh_list"></a>`fresh_list`(V) either:

1. if [`array`](#array)(V);
2. if V [is an instance](js-globals.rofl.md#es_instance) of some name from some release, unless [`made_of_list`](#made_of_list)(V).

<a id="made_of_list"></a>`made_of_list`(V) if all of:
  - an invocation V [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
  - V [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - unless [`array`](#array)(X).

<a id="row_param"></a>`row_param`(E, K, M, I) if all of:
  - [`row_kept`](#row_kept)(something, E);
  - [`has`](js-jsx.rofl.md#has)(E, K, V);
  - [`param`](js-named-calls.rofl.md#param)(V, M, I);
  - [`inside`](#inside)(M, E);
  - [`run_on_object`](#run_on_object)(M);
  - unless a node V [is no object](js-walk.rofl.md#no_object);
  - unless [`in_arm`](js-walk-arms.rofl.md#in_arm)(V).

<a id="row_key"></a>`row_key`(P, E, K) if [`row_kept`](#row_kept)(P, E) and [`row_param`](#row_param)(E, K, something, something).

<a id="row_k"></a>`row_k`(P, K) if [`row_key`](#row_key)(P, something, K).

> what is run on an object: a method, and a function the class puts on `this`, `this.on = (path, handler) => ..`

<a id="run_on_object"></a>`run_on_object`(M) either:

1. if some class [has the open method](js-dataflow.rofl.md#class_method) M, unless [`a_ctor`](js-walk-sources.rofl.md#a_ctor)(M);
2. if [`private_method`](js-dataflow.rofl.md#private_method)(M);
3. if [`laid_on_this`](#laid_on_this)(M).

<a id="laid_on_this"></a>`laid_on_this`(F) if all of:
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) some class;
  - [`puts`](js-bundles.rofl.md#puts)(T, something, F);
  - F [is a function value](js-surface.rofl.md#fn_value).

> the row does not hand the question on by itself (js-walk-questions.rofl, `row_apart`): it goes by the object

<a id="row_apart"></a>`row_apart`(E, K, fd(P)) if [`row_key`](#row_key)(P, E, K).

<a id="k_apart"></a>`k_apart`(E, K) either:

1. if [`row_key`](#row_key)(something, E, K);
2. if [`per_call`](js-walk-literals.rofl.md#per_call)(E, K).

<a id="row_comes"></a>`row_comes`(O, M, I, R) if all of:
  - [`row_asked`](#row_asked)(O, P, K, R);
  - [`row_key`](#row_key)(P, E, K);
  - [`row_param`](#row_param)(E, K, M, I).

> (what is written on the row later, `item.part = item.make()`, answers for it too)

`lands`(V, R), in the walk if all of:
  - [`row_asked`](#row_asked)(something, P, K, R);
  - [`row_key`](#row_key)(P, E, K);
  - [`written`](js-guards.rofl.md#written)(E, K, V) in the walk.

<a id="row_open"></a>`row_open`(O, P, T) if an object O [is asked of the object](js-walk-language.rofl.md#of) P and T, and [`row_kept`](#row_kept)(P, something).

> (told once for each question T that a place of rows stands for, whatever the number of objects: T, and what is behind it)

<a id="row_asked"></a>`row_asked`(O, P, K, R) if [`row_open`](#row_open)(O, P, T) and [`row_t_asks`](#row_t_asks)(T, P, K, R).

<a id="row_t"></a>`row_t`(T, P) if [`row_open`](#row_open)(something, P, T).

<a id="row_t_asks"></a>`row_t_asks`(T, P, K, R) either:

1. if all of:
   - [`row_t`](#row_t)(T, P);
   - [`row_k`](#row_k)(P, K);
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, R);
2. if all of:
   - [`row_t`](#row_t)(T, P);
   - [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, at(K, R));
   - [`row_k`](#row_k)(P, K);
3. if all of:
   - [`row_end`](#row_end)(T, U);
   - [`row_t`](#row_t)(T, P);
   - [`row_k`](#row_k)(P, K);
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(U, K, R).

<a id="row_end"></a>`row_end`(T, U) if [`row_t`](#row_t)(T, something) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, U).

> (what stands behind a question asked once, `rd(T, K)`)

<a id="row_behind"></a>`row_behind`(T, U) if [`row_end`](#row_end)(T, U) and a job U [waits on a key](js-libraries.rofl.md#rd_t).

`read_open`(U) if [`row_behind`](#row_behind)(something, U).

`row_t_asks`(T, P, K, R) if all of:
  - [`row_behind`](#row_behind)(T, U);
  - [`rd_at`](js-walk-questions.rofl.md#rd_at)(U, K, R);
  - [`row_t`](#row_t)(T, P);
  - [`row_k`](#row_k)(P, K).

`row_end`(T, W) if [`row_behind`](#row_behind)(T, U) and [`rd_un`](js-walk-questions.rofl.md#rd_un)(U, W).

> ...up to the method that called it on `this`

`row_comes`(O, N, L, R) if all of:
  - [`row_comes`](#row_comes)(O, M, I, R);
  - [`on_this_hands`](#on_this_hands)(M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk;
  - [`run_on_object`](#run_on_object)(N).

<a id="row_lands"></a>`row_lands`(X, O, M, I) if all of:
  - [`row_comes`](#row_comes)(O, M, I, something);
  - [`on_this_hands`](#on_this_hands)(M, I, X);
  - unless [`of_method`](#of_method)(X).

<a id="of_method"></a>`of_method`(X) either:

1. if [`is_param`](js-dataflow.rofl.md#is_param)(X, N, something) in the walk and [`run_on_object`](#run_on_object)(N);
2. if [`rest_el`](#rest_el)(X, N, something).

> (`parts.forEach(part => this.#add(path, part))`: what is asked of the row is asked of the element handed there)

`used_here`(X) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(X, something);
  - [`row_into`](#row_into)(M, I);
  - [`on_this_hands`](#on_this_hands)(M, I, X).

> `on(path, ...handlers) { handlers.forEach(h => this.#add(path, h)) }`: one of all that `on` was handed from there on, and of what it puts in itself

<a id="rest_el"></a>`rest_el`(Y, N, P) if all of:
  - [`far_el`](js-walk-forms.rofl.md#far_el)(Y, X);
  - [`rest`](js-text.rofl.md#rest)(X, N, P);
  - [`run_on_object`](#run_on_object)(N).

`row_comes`(O, N, `rest`, R) if all of:
  - [`row_comes`](#row_comes)(O, M, I, R);
  - [`on_this_hands`](#on_this_hands)(M, I, X);
  - [`rest_el`](#rest_el)(X, N, something).

<a id="rest_put"></a>`rest_put`(N, V) if all of:
  - [`rest_el`](#rest_el)(something, N, P);
  - [`rest`](js-text.rofl.md#rest)(X, N, P);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V).

`row_comes`(O, N, L, R) if all of:
  - [`row_comes`](#row_comes)(O, N, `rest`, R);
  - [`rest_put`](#rest_put)(N, V);
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, N, L) in the walk.

`row_lands`(V, O, N, E) either:

1. if all of:
   - [`row_comes`](#row_comes)(O, N, `rest`, something);
   - [`rest_put`](#rest_put)(N, V);
   - E is `rest`;
   - unless [`of_method`](#of_method)(V);
2. if all of:
   - [`rows_ask`](#rows_ask)(O, N, `rest`);
   - [`rest_el`](#rest_el)(something, N, P);
   - [`runs_for`](#runs_for)(O, C, N);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I V;
   - I >= P;
   - E is `rest`.

> WHAT LANDED THERE IS ASKED ONCE: `rw(O, M, I)`, all that the rows of O ask of what M was handed at I

A node is asked rw(O, M, I) if [`row_lands`](#row_lands)(it, O, M, I).

<a id="rows_ask"></a>`rows_ask`(O, M, I) if [`row_comes`](#row_comes)(O, M, I, something).

Rw(O, M, I) is a door if [`rows_ask`](#rows_ask)(O, M, I).

`base_t`(rw(O, M, I)) if [`rows_ask`](#rows_ask)(O, M, I).

Rw(O, M, I) hands on a job R if [`row_comes`](#row_comes)(O, M, I, R) and R [waits on a key](js-libraries.rofl.md#rd_t).

<a id="row_says"></a>`row_says`(O, M, I, J) if [`row_comes`](#row_comes)(O, M, I, R) and [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(R, J).

A job N hands on a job J either:

1. if all of:
   - [`row_says`](#row_says)(O, M, I, J);
   - [`free`](js-named-calls.rofl.md#free)(J);
   - N is rw(O, M, I);
2. if [`row_comes`](#row_comes)(O, M, I, back(T)), N is rw(O, M, I), and J is back(T);
3. if [`row_says`](#row_says)(O, M, I, back(T)), N is rw(O, M, I), and J is back(T).

`kind_at` lists:

| arg 1 | arg 2 |
|---|---|
| `row_does` | `run` |
| `row_does` | `run_on` |
| `row_does` | `own` |

A node is asked a job J if all of:
  - [`row_lands`](#row_lands)(it, O, M, I);
  - [`row_says`](#row_says)(O, M, I, J);
  - Kind is functor_of(J);
  - [`kind_at`](js-dataflow.rofl.md#kind_at)(`row_does`, Kind).

<a id="on_this_hands"></a>`on_this_hands`(M, I, X) either:

1. if [`hands_inside`](js-walk-sources.rofl.md#hands_inside)(something, M, I, X);
2. if all of:
   - [`called_private`](#called_private)(S, M, T);
   - a node T [is the this of some class](js-walk-objects.rofl.md#of_scope);
   - an invocation S [gets](js-jsx.rofl.md#arg) at I X.

<a id="called_private"></a>`called_private`(S, M, T) if all of:
  - an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [binds privately to](js-dataflow.rofl.md#private_binds) a node M;
  - [`private_method`](js-dataflow.rofl.md#private_method)(M);
  - N [reads a key of](js-structure.rofl.md#object_of) a node T.

> (which object a call of such a method is made on is worked out for these methods alone)

`bound`(M) if [`row_into`](#row_into)(M, something).

<a id="row_into"></a>`row_into`(M, I) if [`row_param`](#row_param)(something, something, M, I).

`row_into`(N, L) if all of:
  - [`row_into`](#row_into)(M, I);
  - [`on_this_hands`](#on_this_hands)(M, I, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, N, L) in the walk;
  - [`run_on_object`](#run_on_object)(N).

`row_into`(N, `rest`) if all of:
  - [`row_into`](#row_into)(M, I);
  - [`on_this_hands`](#on_this_hands)(M, I, X);
  - [`rest_el`](#rest_el)(X, N, something).

`row_into`(N, L) if all of:
  - [`row_into`](#row_into)(N, `rest`);
  - [`rest_put`](#rest_put)(N, V);
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, N, L) in the walk.

> the methods whose hands lead into the place P

<a id="puts_to"></a>`puts_to`(P, M) if [`row_key`](#row_key)(P, E, K) and [`row_param`](#row_param)(E, K, M, something).

`puts_to`(P, N) if all of:
  - [`puts_to`](#puts_to)(P, M);
  - [`on_this_hands`](#on_this_hands)(M, something, X);
  - [`of_params`](#of_params)(X, N).

<a id="rows_told"></a>`rows_told`(O, M) if [`row_asked`](#row_asked)(O, P, something, something) and [`puts_to`](#puts_to)(P, M).

<a id="of_params"></a>`of_params`(X, N) either:

1. if [`is_param`](js-dataflow.rofl.md#is_param)(X, N, something) in the walk and [`run_on_object`](#run_on_object)(N);
2. if [`rest_el`](#rest_el)(X, N, something).

> the calls C of M on the object O, `app.add(path, handler)`..

`row_lands`(X, O, M, I) if all of:
  - [`rows_ask`](#rows_ask)(O, M, I);
  - [`runs_for`](#runs_for)(O, C, M);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="runs_for"></a>`runs_for`(O, C, M) either:

1. if [`row_into`](#row_into)(M, something) and [`runs_on`](js-walk-objects.rofl.md#runs_on)(O, C, M);
2. if [`row_into`](#row_into)(M, something) and [`ran`](js-walk-objects.rofl.md#ran)(O, C, M).

> (what the class asks of its own list, `for (const r of this.routes) r.handler()`, is asked of every object of it)

`runs_for`(any(CD), C, M) if [`rows_told`](#rows_told)(any(CD), M) and [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk.

> (`sub.#add(path, handler)` on another object of the class: which one is not told)

`runs_for`(O, S, M) if all of:
  - [`rows_told`](#rows_told)(O, M);
  - [`called_private`](#called_private)(S, M, T);
  - unless a node T [is the this of some class](js-walk-objects.rofl.md#of_scope).

> `clone.routes = this.routes`: one list under two objects, and what is put in by the one lies in the other

`runs_for`(O, C, M) if [`rows_told`](#rows_told)(O, M) and [`runs_shared`](#runs_shared)(C, M).

<a id="runs_shared"></a>`runs_shared`(C, M) if [`shares_list`](#shares_list)(U) and [`runs_for`](#runs_for)(U, C, M).

<a id="shares_list"></a>`shares_list`(U) if [`lent_new`](#lent_new)(E) and [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, U).

<a id="lent_new"></a>`lent_new`(E) if [`lent_list`](js-walk-lists.rofl.md#lent_list)(O) and [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, O).

`lent_list`(O) either:

1. if all of:
   - [`put_on`](js-walk-objects.rofl.md#put_on)(O, K, V);
   - [`listed`](js-walk-lists.rofl.md#listed)(something, K);
   - unless [`fresh_list`](#fresh_list)(V);
2. if all of:
   - [`laid_o`](js-prototypes.rofl.md#laid_o)(O, K, V);
   - [`listed`](js-walk-lists.rofl.md#listed)(something, K);
   - unless [`fresh_list`](#fresh_list)(V).

> WHOSE LIST IS LENT. `clone() { const c = new App(); c.routes = this.routes; return c }`, `base(p) { const s = this.clone(); s.p = p; return s }`: what is
> asked of the list of such a copy is asked of the objects it was made from, `app.base('/x')`, and not of every object of the class.
>   lender[walk](M, V)     the method M gives back a copy that was given V, a list of its own object
>   lent_well[walk](V)    V goes to such copies alone, and each of them is given back or used where it was made

<a id="lent_at"></a>`lent_at`(V, M, X) if all of:
  - [`assign`](#assign)(Y, L, V);
  - a node Y [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node R;
  - R [sees](js-dataflow.rofl.md#sees_binder) X;
  - [`decl`](#decl)(X, `const`);
  - X [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
  - [`construct`](#construct)(E);
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) V and K;
  - [`listed`](js-walk-lists.rofl.md#listed)(CD, K);
  - M [is nearest to](#nearest_v) Y.

<a id="lender"></a>`lender`(M, V) if [`lent_at`](#lent_at)(V, M, X) and [`copy_out`](#copy_out)(M, X).

`lender`(N, V) if all of:
  - [`lender`](#lender)(M, V);
  - [`calls_own`](#calls_own)(S, N, M);
  - N [returns to its call](js-surface.rofl.md#call_returns) S.

`lender`(N, V) if all of:
  - [`lender`](#lender)(M, V);
  - [`calls_own`](#calls_own)(S, N, M);
  - X [takes its value from](js-dataflow.rofl.md#decl_value) a node S;
  - [`copy_out`](#copy_out)(N, X).

<a id="copy_out"></a>`copy_out`(M, X) if all of:
  - [`copy_name`](#copy_name)(X);
  - a node U [sees](js-dataflow.rofl.md#sees_binder) X;
  - M [returns to its call](js-surface.rofl.md#call_returns) U.

<a id="copy_name"></a>`copy_name`(X) either:

1. if [`lent_at`](#lent_at)(something, something, X);
2. if all of:
   - [`lender`](#lender)(M, something);
   - [`calls_own`](#calls_own)(S, something, M);
   - X [takes its value from](js-dataflow.rofl.md#decl_value) a node S.

<a id="calls_own"></a>`calls_own`(S, N, M) either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(S, Q) in the value;
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) Q and K;
   - CD [holds for its objects](js-prototypes.rofl.md#field) K and M;
   - M [is a function](js-text.rofl.md#is_fn);
   - N [is nearest to](#nearest_v) a node S;
2. if all of:
   - [`called_private`](#called_private)(S, M, T);
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) some class;
   - N [is nearest to](#nearest_v) a node S.

<a id="lent_well"></a>`lent_well`(V) if [`lender`](#lender)(something, V), unless [`lent_odd`](#lent_odd)(V).

<a id="lent_odd"></a>`lent_odd`(V) either:

1. if [`lent_at`](#lent_at)(V, something, X) and [`copy_strays`](#copy_strays)(X);
2. if all of:
   - [`lender`](#lender)(M, V);
   - [`calls_own`](#calls_own)(S, something, M);
   - X [takes its value from](js-dataflow.rofl.md#decl_value) a node S;
   - [`copy_strays`](#copy_strays)(X);
3. if all of:
   - [`lender`](#lender)(M, V);
   - [`calls_own`](#calls_own)(S, something, M);
   - unless some declarator [takes its value from](js-dataflow.rofl.md#decl_value) a node S or some function [returns to its call](js-surface.rofl.md#call_returns) S.

<a id="copy_strays"></a>`copy_strays`(X) if all of:
  - [`copy_name`](#copy_name)(X);
  - a node U [sees](js-dataflow.rofl.md#sees_binder) X;
  - [`ref`](#ref)(U, something);
  - unless some function [returns to its call](js-surface.rofl.md#call_returns) U or some node [reads a key of](js-structure.rofl.md#object_of) U.

`need`(U, K, T) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, K, T);
  - [`copy_holds`](#copy_holds)(O, K, V);
  - [`lent_by`](#lent_by)(U, V).

<a id="copy_holds"></a>`copy_holds`(O, K, V) either:

1. if [`lent_well`](#lent_well)(V) and [`put_on`](js-walk-objects.rofl.md#put_on)(O, K, V);
2. if [`lent_well`](#lent_well)(V) and [`laid_o`](js-prototypes.rofl.md#laid_o)(O, K, V).

<a id="lent_by"></a>`lent_by`(U, V) if [`lend_call`](#lend_call)(C, V) and [`called`](js-walk-objects.rofl.md#called)(U, C).

<a id="lend_call"></a>`lend_call`(C, V) if all of:
  - [`lender`](#lender)(M, V);
  - [`runs`](js-callgraph.rofl.md#runs)(C, M) in the walk;
  - unless [`calls_own`](#calls_own)(C, something, M).

> A PLACE TAKEN IN TURN IS OF THIS CALL. `const useCallback = (f, deps) => { const i = node.n++; if (changed(kept[i]?.[1], deps)) kept[i] = [f, deps]; else f = kept[i][0];
> return f }`: the counter starts again only where the same calls come in the same order (a hook at each render), so what lies at `kept[i]` was put
> there by this very call, and not by whoever else puts into the list. Who reads the list another way still meets all of it.
>   turn_no[walk](D, F)      D is the number F took, `const i = o.n++`       turn_at[walk](S, L, D)   S is the place D of the list L, `kept[i]`
>   turn_is[walk](U, L, D)   U is what lies there, also by a name            turn_val[walk](L, D, N, V)  V is put there at N

<a id="turn_no"></a>`turn_no`(D, F) if all of:
  - [`decl`](#decl)(D, `const`);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
  - [`unary`](#unary)(E, "++", X);
  - [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
  - [`turn_count`](#turn_count)(X);
  - F [is nearest to](#nearest_v) E.

<a id="turn_count"></a>`turn_count`(X) either:

1. if [`unary`](#unary)(something, "++", X) and a node X [reads a key of](js-structure.rofl.md#object_of) some node;
2. if all of:
   - [`unary`](#unary)(something, "++", X);
   - [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
   - a node Y [reads a key of](js-structure.rofl.md#object_of) some node.

<a id="turn_at"></a>`turn_at`(S, L, D) if all of:
  - [`turn_by`](#turn_by)(S, D);
  - a node S [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`turn_list`](#turn_list)(O, L).

<a id="turn_by"></a>`turn_by`(S, D) if all of:
  - [`turn_no`](#turn_no)(D, something);
  - a node P [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node S [has the computed key](js-dataflow.rofl.md#computed_key) P.

<a id="turn_list"></a>`turn_list`(O, N) either:

1. if all of:
   - [`turn_by`](#turn_by)(S, something);
   - a node S [reads a key of](js-structure.rofl.md#object_of) a node O;
   - O [sees](js-dataflow.rofl.md#sees_binder) B;
   - [`decl`](#decl)(B, `const`);
   - N is at(B);
2. if all of:
   - [`turn_by`](#turn_by)(S, something);
   - a node S [reads a key of](js-structure.rofl.md#object_of) a node O;
   - [`member_key`](js-dataflow.rofl.md#member_key)(O, X, K);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) B;
   - [`decl`](#decl)(B, `const`);
   - N is at(B, K).

<a id="turn_put"></a>`turn_put`(L, D, W) if [`turn_at`](#turn_at)(S, L, D) and [`assign`](#assign)(something, S, W).

<a id="turn_is"></a>`turn_is`(S, L, D) if [`turn_at`](#turn_at)(S, L, D).

`turn_is`(Y, L, D) if [`turn_at`](#turn_at)(S, L, D) and [`assign`](#assign)(Y, S, something).

`turn_is`(E, L, D) if [`turn_is`](#turn_is)(X, L, D) and [`passes`](js-fields.rofl.md#passes)(E, X) in the value.

`turn_is`(U, L, D) if all of:
  - [`turn_is`](#turn_is)(E, L, D);
  - B [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
  - [`decl`](#decl)(B, `const`);
  - a node U [sees](js-dataflow.rofl.md#sees_binder) B.

<a id="turn_part"></a>`turn_part`(X, L, D, N) if all of:
  - [`turn_is`](#turn_is)(U, L, D);
  - [`member_key`](js-dataflow.rofl.md#member_key)(X, U, N);
  - `int` is type_of(N);
  - unless [`turn_odd`](#turn_odd)(L, D).

<a id="turn_odd"></a>`turn_odd`(L, D) either:

1. if [`turn_put`](#turn_put)(L, D, W), unless [`array`](#array)(W);
2. if [`turn_put`](#turn_put)(L, D, W) and [`spread_elems`](#spread_elems)(W, something, something).

<a id="turn_val"></a>`turn_val`(L, D, N, V) either:

1. if [`turn_put`](#turn_put)(L, D, W) and a node W [has the element](js-dataflow.rofl.md#array_elem) at an index N a node V;
2. if [`turn_part`](#turn_part)(X, L, D, N) and [`assign`](#assign)(something, X, V).

<a id="turn_known"></a>`turn_known`(X) if all of:
  - [`turn_part`](#turn_part)(X, L, D, N);
  - [`turn_val`](#turn_val)(L, D, N, something);
  - unless [`set_whole`](#set_whole)(X);
  - unless [`turn_later`](#turn_later)(L, D, N).

<a id="set_whole"></a>`set_whole`(X) if all of:
  - [`assign`](#assign)(Y, X, something);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`turn_part`](#turn_part)(X, something, something, something).

`turn_known`(S) if [`turn_at`](#turn_at)(S, L, D) and [`turn_put`](#turn_put)(L, D, something).

A node is the value of a node V if all of:
  - [`turn_part`](#turn_part)(it, L, D, N);
  - [`turn_val`](#turn_val)(L, D, N, V);
  - unless [`turn_later`](#turn_later)(L, D, N).

> (`(next) => { kept[i][0] = next }`: put there by whoever calls that function, later)

<a id="turn_later"></a>`turn_later`(L, D, N) if all of:
  - [`turn_part`](#turn_part)(X, L, D, N);
  - [`assign`](#assign)(something, X, something);
  - [`turn_no`](#turn_no)(D, F);
  - G [is nearest to](#nearest_v) a node X;
  - F differs from G.

A node is the value of a node W if [`turn_at`](#turn_at)(it, L, D) and [`turn_put`](#turn_put)(L, D, W).

> A PAIR GIVEN BACK IS OF ITS CALL. `const [v, set] = useState(0)`, where useState ends in `return (kept[i] ||= [init, (next) => { .. kept[i][0] = next }])`:
> what `v` is, and what `f` of `set(f)` is handed, is what this very call was handed or what this very `set` was, and no other call's.
>   hook_laid[walk](F, W)      W is a pair that F gives back
>   hook_seen[walk](F, G, V)   V comes to its first place in G: F itself, or the function G laid beside it
>   hook_own[walk](D, C, F)    D takes apart what the call C of F gives
>   hook_hand[walk](D, U)      at U its `set` is not called but handed on, `props.give(set)`, `outer = set`, `{ set }`
>   hook_run[walk](D, U, C)    the call C runs the `set` handed on at U
>   hook_gets[walk](D, A)      A was handed to C, or to `set`: it, or what it gives when run, is `v`

<a id="hook_back"></a>`hook_back`(F, W, N) either:

1. if F [returns](js-dataflow.rofl.md#returns) a node W, [`array`](#array)(W), and N is W;
2. if all of:
   - F [returns](js-dataflow.rofl.md#returns) N;
   - [`turn_is`](#turn_is)(N, L, D);
   - [`turn_put`](#turn_put)(L, D, W);
   - [`array`](#array)(W).

<a id="hook_laid"></a>`hook_laid`(F, W) if all of:
  - [`hook_back`](#hook_back)(F, W, something);
  - a node W [has the element](js-dataflow.rofl.md#array_elem) at 1 a node B;
  - B [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is a function value](js-surface.rofl.md#fn_value).

<a id="hook_sets"></a>`hook_sets`(F, G) if all of:
  - [`hook_laid`](#hook_laid)(F, W);
  - a node W [has the element](js-dataflow.rofl.md#array_elem) at 1 a node B;
  - B [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is a function value](js-surface.rofl.md#fn_value).

<a id="hook_odd"></a>`hook_odd`(F) if all of:
  - [`hook_laid`](#hook_laid)(F, something);
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - unless [`hook_fits`](#hook_fits)(F, E).

<a id="hook_fits"></a>`hook_fits`(F, E) if [`hook_back`](#hook_back)(F, W, E) and [`hook_laid`](#hook_laid)(F, W).

<a id="hook_row"></a>`hook_row`(F, L, D) if all of:
  - [`hook_laid`](#hook_laid)(F, something);
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`turn_is`](#turn_is)(E, L, D).

<a id="hook_seen"></a>`hook_seen`(F, N, V) either:

1. if all of:
   - [`hook_laid`](#hook_laid)(F, W);
   - a node W [has the element](js-dataflow.rofl.md#array_elem) at 0 a node V;
   - N is F;
2. if [`hook_write`](#hook_write)(F, N, V).

<a id="hook_write"></a>`hook_write`(F, G, V) if all of:
  - [`hook_row`](#hook_row)(F, L, D);
  - [`turn_part`](#turn_part)(X, L, D, 0);
  - [`assign`](#assign)(something, X, V);
  - G [is nearest to](#nearest_v) a node X.

`hook_odd`(F) if all of:
  - [`hook_write`](#hook_write)(F, G, something);
  - G differs from F;
  - unless [`hook_sets`](#hook_sets)(F, G).

> (`init`, `init()`, `typeof init === 'function' ? init() : init`, `next = next(old)`, and a helper of F's own that gives such a thing)

`hook_seen`(F, G, X) either:

1. if [`hook_seen`](#hook_seen)(F, G, V) and [`passes`](js-fields.rofl.md#passes)(V, X) in the value;
2. if [`hook_seen`](#hook_seen)(F, G, V) and [`gives`](js-walk-effects.rofl.md#gives)(V, X) in the value;
3. if all of:
   - [`hook_seen`](#hook_seen)(F, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - [`hook_bare`](#hook_bare)(G, X).

<a id="hook_bare"></a>`hook_bare`(G, X) either:

1. if all of:
   - [`hook_seen`](#hook_seen)(something, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - G [uses](js-dataflow.rofl.md#param_use) some name at a node X;
2. if all of:
   - [`hook_seen`](#hook_seen)(something, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
   - G [uses](js-dataflow.rofl.md#param_use) some name at a node Y;
3. if all of:
   - [`hook_seen`](#hook_seen)(something, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
   - [`passes`](js-fields.rofl.md#passes)(Y, Z) in the value;
   - G [uses](js-dataflow.rofl.md#param_use) some name at a node Z.

`hook_seen`(F, G, X) either:

1. if all of:
   - [`hook_seen`](#hook_seen)(F, G, V);
   - a call V [resolves to](js-callgraph.rofl.md#resolves) a node H;
   - F [is nearest to](#nearest_v) H;
   - H [returns](js-dataflow.rofl.md#returns) a node X;
   - unless H [takes](js-dataflow.rofl.md#param_of) some name at some index;
2. if all of:
   - [`hook_seen`](#hook_seen)(F, G, V);
   - G [uses](js-dataflow.rofl.md#param_use) P at a node V;
   - G [uses](js-dataflow.rofl.md#param_use) P at a node L;
   - [`assign`](#assign)(something, L, X).

<a id="hook_hands"></a>`hook_hands`(F, G, I) if all of:
  - [`hook_seen`](#hook_seen)(F, G, V);
  - G [uses](js-dataflow.rofl.md#param_use) P at a node V;
  - G [takes](js-dataflow.rofl.md#param_of) P at an index I.

<a id="hook_on"></a>`hook_on`(V) either:

1. if [`hook_seen`](#hook_seen)(something, G, V) and G [uses](js-dataflow.rofl.md#param_use) some name at a node V;
2. if all of:
   - [`hook_seen`](#hook_seen)(F, something, V);
   - [`hook_seen`](#hook_seen)(F, something, X);
   - [`passes`](js-fields.rofl.md#passes)(V, X) in the value;
3. if all of:
   - [`hook_seen`](#hook_seen)(F, something, V);
   - [`hook_seen`](#hook_seen)(F, something, X);
   - [`gives`](js-walk-effects.rofl.md#gives)(V, X) in the value;
4. if all of:
   - [`hook_seen`](#hook_seen)(F, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - [`hook_bare`](#hook_bare)(G, X).

`hook_bare`(G, X) either:

1. if all of:
   - [`hook_seen`](#hook_seen)(something, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - G [uses](js-dataflow.rofl.md#param_use) some name at a node X;
2. if all of:
   - [`hook_seen`](#hook_seen)(something, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
   - G [uses](js-dataflow.rofl.md#param_use) some name at a node Y;
3. if all of:
   - [`hook_seen`](#hook_seen)(something, G, V);
   - [`callee`](js-jsx.rofl.md#callee)(V, X) in the value;
   - [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
   - [`passes`](js-fields.rofl.md#passes)(Y, Z) in the value;
   - G [uses](js-dataflow.rofl.md#param_use) some name at a node Z.

`hook_on`(V) if all of:
  - [`hook_seen`](#hook_seen)(F, something, V);
  - a call V [resolves to](js-callgraph.rofl.md#resolves) a node H;
  - F [is nearest to](#nearest_v) H.

<a id="hook_call"></a>`hook_call`(D, C, F) if all of:
  - [`apart`](js-named-calls.rofl.md#apart)(D, C);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`hook_laid`](#hook_laid)(F, something);
  - some function [is nearest to](#nearest_v) C;
  - unless [`hook_odd`](#hook_odd)(F);
  - unless [`spread_args`](#spread_args)(C, something, something).

<a id="hook_set"></a>`hook_set`(D, U) if all of:
  - [`hook_call`](#hook_call)(D, something, something);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 1 in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node U;
  - unless [`inside`](#inside)(D, U).

<a id="hook_strays"></a>`hook_strays`(D) either:

1. if all of:
   - [`hook_call`](#hook_call)(D, C, something);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - unless [`hook_laid`](#hook_laid)(F, something);
2. if all of:
   - [`hook_call`](#hook_call)(D, C, something);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`hook_odd`](#hook_odd)(F).

<a id="hook_own"></a>`hook_own`(D, C, F) if [`hook_call`](#hook_call)(D, C, F), unless [`hook_strays`](#hook_strays)(D).

<a id="hook_gets"></a>`hook_gets`(D, X) either:

1. if all of:
   - [`hook_own`](#hook_own)(D, C, F);
   - [`hook_hands`](#hook_hands)(F, F, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
2. if all of:
   - [`hook_own`](#hook_own)(D, something, F);
   - [`hook_set`](#hook_set)(D, U);
   - [`callee`](js-jsx.rofl.md#callee)(S, U) in the value;
   - [`hook_hands`](#hook_hands)(F, G, I);
   - G differs from F;
   - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

> (a `set` handed on is followed as any function is, and each call that runs it lays its argument in this very pair)

<a id="hook_hand"></a>`hook_hand`(D, U) if all of:
  - [`hook_own`](#hook_own)(D, something, something);
  - [`hook_set`](#hook_set)(D, U);
  - unless [`callee`](js-jsx.rofl.md#callee)(something, U) in the value.

<a id="hook_run"></a>`hook_run`(D, U, C) either:

1. if all of:
   - [`hook_hand`](#hook_hand)(D, U);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(U, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - [`hook_hand`](#hook_hand)(D, U);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(U, run_on(something, C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
3. if all of:
   - [`hook_asks`](#hook_asks)(D, U, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
4. if all of:
   - [`hook_asks`](#hook_asks)(D, U, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run_on(something, C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="hook_asks"></a>`hook_asks`(D, U, T) if all of:
  - [`hook_hand`](#hook_hand)(D, U);
  - [`does_few`](js-walk-questions.rofl.md#does_few)(U, T);
  - a job T [is a job of its own](js-walk-questions.rofl.md#tok).

`looked`(T) if [`hook_asks`](#hook_asks)(something, something, T).

`hook_gets`(D, X) if all of:
  - [`hook_run`](#hook_run)(D, something, C);
  - [`hook_own`](#hook_own)(D, something, F);
  - [`hook_hands`](#hook_hands)(F, G, I);
  - G differs from F;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

`few_e`(U) if [`hook_hand`](#hook_hand)(something, U).

> (where no call is seen to run it, or the host runs it, what is in the pair is not all said)

<a id="hook_open"></a>`hook_open`(D) either:

1. if [`hook_hand`](#hook_hand)(D, U), unless [`hook_ran`](#hook_ran)(U);
2. if [`hook_hand`](#hook_hand)(D, U) and [`does_few`](js-walk-questions.rofl.md#does_few)(U, hrun(something, something));
3. if [`hook_asks`](#hook_asks)(D, something, T) and [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, hrun(something, something)).

<a id="hook_ran"></a>`hook_ran`(U) if [`hook_run`](#hook_run)(something, U, something).

`unsure`(hk(D)), in the walk if [`hook_open`](#hook_open)(D).

<a id="hook_reads"></a>`hook_reads`(D, U) if all of:
  - [`hook_own`](#hook_own)(D, something, something);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at a node U.

`by_path`(U) if [`hook_reads`](#hook_reads)(something, U).

`few_e`(U) if [`hook_reads`](#hook_reads)(something, U).

<a id="hook_asked"></a>`hook_asked`(D, J) if [`hook_reads`](#hook_reads)(D, U) and [`does_few`](js-walk-questions.rofl.md#does_few)(U, J).

Hk(D) is a door if [`hook_own`](#hook_own)(D, something, something).

Hk(D) hands on a job J if [`hook_asked`](#hook_asked)(D, J).

A node X is asked a job N either:

1. if [`hook_gets`](#hook_gets)(D, X) and N is hk(D);
2. if [`hook_gets`](#hook_gets)(D, X) and N is back(hk(D));
3. if all of:
   - [`hook_own`](#hook_own)(D, something, F);
   - [`hook_seen`](#hook_seen)(F, something, X);
   - N is hk(D);
   - unless [`hook_on`](#hook_on)(X).

> `set((was) => was + 1)`: `was` is what `v` is

<a id="hook_was"></a>`hook_was`(H, D) if all of:
  - [`hook_own`](#hook_own)(D, something, F);
  - [`hook_set`](#hook_set)(D, U);
  - [`callee`](js-jsx.rofl.md#callee)(S, U) in the value;
  - [`hook_hands`](#hook_hands)(F, G, 0);
  - G differs from F;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node H at 0;
  - H [is a function value](js-surface.rofl.md#fn_value);
  - [`hook_old`](#hook_old)(F, G).

<a id="hook_old"></a>`hook_old`(F, G) if all of:
  - [`hook_seen`](#hook_seen)(F, G, V);
  - G differs from F;
  - [`callee`](js-jsx.rofl.md#callee)(V, N) in the value;
  - [`hook_bare`](#hook_bare)(G, N);
  - an invocation V [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`hook_row`](#hook_row)(F, L, D);
  - [`turn_part`](#turn_part)(X, L, D, 0).

<a id="told_was"></a>`told_was`(H, 0) if [`hook_was`](#hook_was)(H, something).

A job N hands on a job E either:

1. if all of:
   - [`hook_was`](#hook_was)(H, D);
   - as(H, 0) [is a job of its own](js-walk-questions.rofl.md#tok);
   - N is hk(D);
   - E is as(H, 0);
2. if all of:
   - [`hook_was`](#hook_was)(H, D);
   - [`passes`](js-fields.rofl.md#passes)(H, 0, E) in the walk;
   - N is hk(D).

