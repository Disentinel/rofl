---
world: js-prototypes
books: code, flow, value, walk
default: walk
---

# js-prototypes

> js-prototypes.rofl — WHAT A CLASS HOLDS THAT IS NOT WRITTEN IN ITS BODY, for the walk of values: members put on its
> prototype after it, by a function that is handed the class, or a row of them under names from a list; and a function
> that is a class (`function A() {}`, `A.prototype.m = f`, `new A()`).
>   stands_for[walk](E, CD)   E is written for the class CD      proto[walk](P, CD)   for the prototype of CD
>   on_proto[walk](CD, K, V)  the prototype holds V under K      key_text_of[walk](E, K)   the names E is, by the text around it

Reads:

- from js-answers, in the code: [walked](js-answers.rofl.md#walked)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [decl_value](js-dataflow.rofl.md#decl_value), [lit_key](js-dataflow.rofl.md#lit_key), [lit_of](js-dataflow.rofl.md#lit_of), [member_value](js-dataflow.rofl.md#member_value), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [new_fn](js-dataflow.rofl.md#new_fn), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-named-calls: [callee](js-named-calls.rofl.md#callee), [does](js-named-calls.rofl.md#does), [param](js-named-calls.rofl.md#param)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [has](js-text.rofl.md#has), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [rest](js-text.rofl.md#rest), [this_of](js-text.rofl.md#this_of)
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="member_expr"></a>`member_expr`
  - <a id="ref"></a>`ref`
- from outside these files:
  - <a id="of_corpus"></a>`of_corpus`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="cls"></a>A class stands as a class if [`fn_class`](#fn_class)(it).
- <a id="ctor"></a>A class is built by it if [`fn_class`](#fn_class)(it).
- A node makes an object of a class F if [`new_fn`](js-dataflow.rofl.md#new_fn)(it, F) in the walk.
- <a id="member_fn"></a>F is a member of a class if [`put_fn`](#put_fn)(something, F).

<a id="fn_class"></a>`fn_class`(F) if all of:
  - a node F [is a function value](js-surface.rofl.md#fn_value);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - a node P [reads a key of](js-structure.rofl.md#object_of) X;
  - P [names the key](js-structure.rofl.md#prop_name) of some node "prototype".

> ...or one that only fills what `new` made: `function Context(o) { this.server = o.server }`, `new Context(o)`

`fn_class`(F) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, X) in the value;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - some node [is the this of](js-text.rofl.md#this_of) F.

<a id="in_class"></a>A node is the this of the class F if it [is the this of](js-text.rofl.md#this_of) F and [`fn_class`](#fn_class)(F).

<a id="new_said"></a>`new_said`(E) if [`new_fn`](js-dataflow.rofl.md#new_fn)(E, something) in the walk.

`new_fn`(E, F), in the walk if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, X) in the value;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`fn_class`](#fn_class)(F).

<a id="proto_read"></a>`proto_read`(P, X) if a node P [reads a key of](js-structure.rofl.md#object_of) a node X and P [names the key](js-structure.rofl.md#prop_name) of some node "prototype".

<a id="stands_for"></a>`stands_for`(X, CD) either:

1. if all of:
   - [`proto_read`](#proto_read)(something, X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) CD;
   - CD [stands as a class](#cls);
2. if all of:
   - [`proto_read`](#proto_read)(something, X);
   - [`handed_class`](#handed_class)(X, Y);
   - a node Y [holds the node](js-dataflow.rofl.md#node_of) CD;
   - CD [stands as a class](#cls).

<a id="handed_class"></a>`handed_class`(X, Z) either:

1. if all of:
   - [`proto_read`](#proto_read)(something, X);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) a node Z at an index I;
2. if all of:
   - [`handed_class`](#handed_class)(X, Y);
   - [`param`](js-named-calls.rofl.md#param)(Y, F, I);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) a node Z at an index I.

<a id="proto"></a>`proto`(P, CD) if [`proto_read`](#proto_read)(P, X) and [`stands_for`](#stands_for)(X, CD).

`proto`(E, CD) if all of:
  - [`proto`](#proto)(P, CD);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node P;
  - a node E [sees](js-dataflow.rofl.md#sees_binder) D.

`proto`(U, CD) if all of:
  - [`proto`](#proto)(P, CD);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node P at an index I;
  - C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`param`](js-named-calls.rofl.md#param)(U, F, I).

<a id="on_proto"></a>`on_proto`(CD, K, V) either:

1. if [`proto`](#proto)(P, CD) and [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(P, K, V);
2. if all of:
   - [`proto`](#proto)(P, CD);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node P;
   - L [has the computed key](js-dataflow.rofl.md#computed_key) KN;
   - [`key_text_of`](#key_text_of)(KN, K);
   - [`assign`](#assign)(X, L, V);
   - X [is plain](js-dataflow.rofl.md#plain_assign).

> `A.prototype = { m() {} }`, `Object.assign(A.prototype, { m }, more)`, `Object.defineProperty(A.prototype, 'm', { value: f })`

`on_proto`(CD, K, V) either:

1. if all of:
   - [`proto`](#proto)(P, CD);
   - [`assign`](#assign)(X, P, O);
   - X [is plain](js-dataflow.rofl.md#plain_assign);
   - a node O [holds the node](js-dataflow.rofl.md#node_of) L;
   - [the member](js-dataflow.rofl.md#member_value) K of L holds a node V;
2. if all of:
   - [`proto`](#proto)(P, CD);
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(P, C);
   - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(O, C);
   - a node O [holds the node](js-dataflow.rofl.md#node_of) L;
   - [the member](js-dataflow.rofl.md#member_value) K of L holds a node V;
3. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
   - [`proto`](#proto)(P, CD);
   - C [passes](js-dataflow.rofl.md#arg_at) a node KN at 1;
   - [`key_text_of`](#key_text_of)(KN, K);
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - [`described`](#described)(D, V);
4. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
   - [`proto`](#proto)(P, CD);
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 1;
   - [the member](js-dataflow.rofl.md#member_value) K of O holds a node D;
   - [`described`](#described)(D, V).

<a id="described"></a>`described`(D, V) if [`has`](js-text.rofl.md#has)(D, "value" or "get", V).

A node is a getter if all of:
  - [`proto_got`](#proto_got)(V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) it;
  - it [is a function value](js-surface.rofl.md#fn_value).

<a id="proto_got"></a>`proto_got`(V) if all of:
  - [`has`](js-text.rofl.md#has)(D, "get", V);
  - [`on_proto`](#on_proto)(something, something, V);
  - [`is_descriptor`](#is_descriptor)(D).

<a id="is_descriptor"></a>`is_descriptor`(D) either:

1. if a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
2. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 1;
   - [`has`](js-text.rofl.md#has)(O, something, D).

> a function put there is a method of the class: its `this` is the object it is run on

<a id="field"></a>A class CD holds for its objects K and F either:

1. if [`on_proto`](#on_proto)(CD, K, V) and [`put_fn`](#put_fn)(V, F);
2. if [`on_proto`](#on_proto)(CD, K, F), unless [`fn_at`](#fn_at)(F).

<a id="put_fn"></a>`put_fn`(V, F) if all of:
  - [`on_proto`](#on_proto)(something, something, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="fn_at"></a>`fn_at`(V) if [`put_fn`](#put_fn)(V, something).

> what a class written as a function stands on: `A.prototype = Object.create(B.prototype)`, `= new B()`, `inherits(A, B)`,
> `Object.setPrototypeOf(A.prototype, B.prototype)`, `A.prototype.__proto__ = B.prototype`

<a id="stands_on"></a>`stands_on`(CD, B) either:

1. if all of:
   - [`proto`](#proto)(P, CD);
   - [`assign`](#assign)(something, P, X);
   - a call X [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
   - X [passes](js-dataflow.rofl.md#arg_at) a node Q at 0;
   - [`proto`](#proto)(Q, B);
2. if all of:
   - [`proto`](#proto)(P, CD);
   - [`assign`](#assign)(something, P, X);
   - [`construct`](#construct)(X);
   - [`callee`](js-named-calls.rofl.md#callee)(X, Y) in the value;
   - a node Y [holds the node](js-dataflow.rofl.md#node_of) B;
   - B [stands as a class](#cls);
3. if all of:
   - a call X [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
   - X [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
   - [`proto`](#proto)(P, CD);
   - X [passes](js-dataflow.rofl.md#arg_at) a node Q at 1;
   - [`proto`](#proto)(Q, B);
   - CD differs from B;
4. if all of:
   - [`proto`](#proto)(P, CD);
   - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(P, "__proto__", Q);
   - [`proto`](#proto)(Q, B);
5. if all of:
   - [`inherits_call`](#inherits_call)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [holds the node](js-dataflow.rofl.md#node_of) CD;
   - CD [stands as a class](#cls);
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 1;
   - Y [holds the node](js-dataflow.rofl.md#node_of) B;
   - B [stands as a class](#cls).

<a id="inherits_call"></a>`inherits_call`(C) either:

1. if [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value and a node N [names the key](js-structure.rofl.md#prop_name) of some node "inherits";
2. if [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value and [`ref`](#ref)(N, "inherits").

> THE NAMES A COMPUTED KEY IS, by the text around it: a literal, or one name of a list that is walked right there
> (`for (const m of ['a', 'b'])`, `['a', 'b'].forEach((m) => ..)`, `Object.keys({ a, b })`)

<a id="key_text_of"></a>`key_text_of`(E, K) either:

1. if [`lit_key`](js-dataflow.rofl.md#lit_key)(E, K);
2. if [`wants_name`](#wants_name)(E) and E [holds the literal](js-dataflow.rofl.md#lit_of) K;
3. if [`wants_name`](#wants_name)(E) and [`one_name`](#one_name)(E, K).

<a id="wants_name"></a>`wants_name`(E) either:

1. if some node [has the computed key](js-dataflow.rofl.md#computed_key) E;
2. if a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node E at 1.

<a id="one_name"></a>`one_name`(U, K) if [`names_in`](#names_in)(L, K), [`list_at`](#list_at)(X, L), and [`one_of`](#one_of)(U, X).

<a id="one_of"></a>`one_of`(U, X) either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, X);
2. if [`by_number`](#by_number)(U, X).

<a id="by_number"></a>`by_number`(N, X) if all of:
  - [`member_expr`](#member_expr)(N, X, something);
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) I;
  - [`counted`](#counted)(I).

> a name the loop itself counts: `for (let i = 0; ...; i++) l[i]`, `while (++i < n) l[i]`

<a id="counted"></a>`counted`(I) if [`steps_by_one`](#steps_by_one)(D) and a node I [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="steps_by_one"></a>`steps_by_one`(D) if [`assign`](#assign)(S, J, S) and a node J [sees](js-dataflow.rofl.md#sees_binder) D.

`one_of`(U, X) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key W;
  - [`walks_all`](#walks_all)(W);
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - Y [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`param`](js-named-calls.rofl.md#param)(U, F, 0).

<a id="walks_all"></a>`walks_all` includes "forEach", "map", "some", "every", "filter", "find", "flatMap".

<a id="list_at"></a>`list_at`(X, L) either:

1. if [`walked`](js-answers.rofl.md#walked)(X) in the walk and a node X [holds the node](js-dataflow.rofl.md#node_of) L;
2. if [`walked`](js-answers.rofl.md#walked)(X) in the walk and L is X.

`walked`(X), in the walk either:

1. if [`loop_decl`](js-text.rofl.md#loop_decl)(something, X);
2. if [`by_number`](#by_number)(something, X);
3. if some invocation [calls a member](js-callgraph.rofl.md#member_call) of X a key W and [`walks_all`](#walks_all)(W).

<a id="names_in"></a>`names_in`(L, K) either:

1. if all of:
   - a node L [has the element](js-dataflow.rofl.md#array_elem) at some index a node E;
   - [`array`](#array)(L);
   - E [holds the literal](js-dataflow.rofl.md#lit_of) K;
2. if all of:
   - a call L [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release;
   - L [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [holds the node](js-dataflow.rofl.md#node_of) O;
   - [the member](js-dataflow.rofl.md#member_value) K of O holds some node.

> a list made at the very call: `f(...steps) { for (const s of steps) s() }`

<a id="in_sight"></a>`in_sight`(X) if [`rest`](js-text.rofl.md#rest)(X, something, something).

> AN OBJECT AN OUTSIDE CALL MADE, WITH MEMBERS WRITTEN ON IT HERE: `const res = Object.create(base); res.send = f`, `const app = lib(); app.x = f`. What is asked of a
> member is asked of what was written there, and of `base` too

`lands`(V, J), in the walk if [`outside_put`](#outside_put)(C, K, V) and [`outside_at`](#outside_at)(C, K, J).

<a id="outside_put"></a>`outside_put`(C, K, V) if [`made_outside`](#made_outside)(C) and a node C [is asked](js-named-calls.rofl.md#does) put(K, V).

<a id="outside_at"></a>`outside_at`(C, K, J) if [`made_outside`](#made_outside)(C) and a node C [is asked](js-named-calls.rofl.md#does) at(K, J).

<a id="made_outside"></a>`made_outside`(C) if [`call`](#call)(C), unless [`of_corpus`](#of_corpus)(C).

A node is asked at(K, J) if [`created_from`](#created_from)(C, it) and a node C [is asked](js-named-calls.rofl.md#does) at(K, J).

`born`(C) if [`created_from`](#created_from)(C, something).

<a id="created_from"></a>`created_from`(C, P) if a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node P at 0.

