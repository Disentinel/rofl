---
world: js-prototypes
books: code, flow, main, value, walk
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
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [contract_call](js-dataflow.rofl.md#contract_call), [decl_value](js-dataflow.rofl.md#decl_value), [lit_key](js-dataflow.rofl.md#lit_key), [lit_of](js-dataflow.rofl.md#lit_of), [made_of](js-dataflow.rofl.md#made_of), [member_value](js-dataflow.rofl.md#member_value), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [new_fn](js-dataflow.rofl.md#new_fn), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign)
- from js-dataflow, in the main: [copies_argument](js-dataflow.rofl.md#copies_argument)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-named-calls: [at_obj](js-named-calls.rofl.md#at_obj), [born](js-named-calls.rofl.md#born), [callee](js-named-calls.rofl.md#callee), [does](js-named-calls.rofl.md#does), [full](js-named-calls.rofl.md#full), [jobs](js-named-calls.rofl.md#jobs), [need](js-named-calls.rofl.md#need), [new](js-named-calls.rofl.md#new), [new_at](js-named-calls.rofl.md#new_at), [outside_put](js-named-calls.rofl.md#outside_put), [param](js-named-calls.rofl.md#param), [rd_t](js-named-calls.rofl.md#rd_t), [result](js-named-calls.rofl.md#result), [takes](js-named-calls.rofl.md#takes), [twin_of](js-named-calls.rofl.md#twin_of)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [has](js-text.rofl.md#has), [literal_obj](js-text.rofl.md#literal_obj), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written)
- from js-walk: [asked](js-walk.rofl.md#asked), [asks_by](js-walk.rofl.md#asks_by), [filled_with](js-walk.rofl.md#filled_with), [from_call](js-walk.rofl.md#from_call), [in_literal](js-walk.rofl.md#in_literal), [need_any](js-walk.rofl.md#need_any), [obj_new](js-walk.rofl.md#obj_new), [of_this](js-walk.rofl.md#of_this), [out](js-walk.rofl.md#out), [src](js-walk.rofl.md#src)
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="member_expr"></a>`member_expr`
  - <a id="ref"></a>`ref`
  - <a id="spread_elems"></a>`spread_elems`
- from outside these files:
  - <a id="of_corpus"></a>`of_corpus`

<a id="fn_class"></a>`fn_class`(F) if all of:
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`object_of`](js-structure.rofl.md#object_of)(P, X);
  - [`prop_name`](js-structure.rofl.md#prop_name)(P, something, "prototype").

> ...or one that only fills what `new` made: `function Context(o) { this.server = o.server }`, `new Context(o)`

`fn_class`(F) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, X) in the value;
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - [`this_of`](js-text.rofl.md#this_of)(something, F).

<a id="cls"></a>`cls`(F) if [`fn_class`](#fn_class)(F).

<a id="ctor"></a>`ctor`(F, F) if [`fn_class`](#fn_class)(F).

<a id="in_class"></a>`in_class`(T, F) if [`this_of`](js-text.rofl.md#this_of)(T, F) and [`fn_class`](#fn_class)(F).

`new_seen`(E, F) if [`new_fn`](js-dataflow.rofl.md#new_fn)(E, F) in the walk.

<a id="new_said"></a>`new_said`(E) if [`new_fn`](js-dataflow.rofl.md#new_fn)(E, something) in the walk.

`new_fn`(E, F), in the walk if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-named-calls.rofl.md#callee)(E, X) in the value;
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`fn_class`](#fn_class)(F).

<a id="proto_read"></a>`proto_read`(P, X) if [`object_of`](js-structure.rofl.md#object_of)(P, X) and [`prop_name`](js-structure.rofl.md#prop_name)(P, something, "prototype").

<a id="stands_for"></a>`stands_for`(X, CD) either:

1. if all of:
   - [`proto_read`](#proto_read)(something, X);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, CD);
   - [`cls`](#cls)(CD);
2. if all of:
   - [`proto_read`](#proto_read)(something, X);
   - [`handed_class`](#handed_class)(X, Y);
   - [`node_of`](js-dataflow.rofl.md#node_of)(Y, CD);
   - [`cls`](#cls)(CD).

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
   - [`object_of`](js-structure.rofl.md#object_of)(L, P);
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, KN);
   - [`key_text_of`](#key_text_of)(KN, K);
   - [`assign`](#assign)(X, L, V);
   - X [is plain](js-dataflow.rofl.md#plain_assign).

> `A.prototype = { m() {} }`, `Object.assign(A.prototype, { m }, more)`, `Object.defineProperty(A.prototype, 'm', { value: f })`

`on_proto`(CD, K, V) either:

1. if all of:
   - [`proto`](#proto)(P, CD);
   - [`assign`](#assign)(X, P, O);
   - X [is plain](js-dataflow.rofl.md#plain_assign);
   - [`node_of`](js-dataflow.rofl.md#node_of)(O, L);
   - [the member](js-dataflow.rofl.md#member_value) K of a node L holds a node V;
2. if all of:
   - [`proto`](#proto)(P, CD);
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(P, C);
   - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(O, C);
   - [`node_of`](js-dataflow.rofl.md#node_of)(O, L);
   - [the member](js-dataflow.rofl.md#member_value) K of a node L holds a node V;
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

`getter`(F) if all of:
  - [`proto_got`](#proto_got)(V);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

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

<a id="field"></a>`field`(CD, K, F) either:

1. if [`on_proto`](#on_proto)(CD, K, V) and [`put_fn`](#put_fn)(V, F);
2. if [`on_proto`](#on_proto)(CD, K, F), unless [`fn_at`](#fn_at)(F).

<a id="put_fn"></a>`put_fn`(V, F) if all of:
  - [`on_proto`](#on_proto)(something, something, V);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

<a id="fn_at"></a>`fn_at`(V) if [`put_fn`](#put_fn)(V, something).

<a id="member_fn"></a>`member_fn`(F) if [`put_fn`](#put_fn)(something, F).

> ...and so is one that a maker of methods gave: `const children = matcher(f)`, matcher gives back `function (sel) { return this._make(..) }`

`field`(CD, K, G) if all of:
  - [`on_proto`](#on_proto)(CD, K, V);
  - [`fn_from`](#fn_from)(V, G);
  - [`this_of`](js-text.rofl.md#this_of)(something, G);
  - unless [`put_fn`](#put_fn)(V, G).

`member_fn`(G) if all of:
  - [`on_proto`](#on_proto)(something, something, V);
  - [`fn_from`](#fn_from)(V, G);
  - [`this_of`](js-text.rofl.md#this_of)(something, G).

<a id="fn_from"></a>`fn_from`(X, G) if all of:
  - [`from_text`](#from_text)(X, C);
  - [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value;
  - [`maker`](#maker)(N, F);
  - [`ret`](js-text.rofl.md#ret)(F, E);
  - [`node_of`](js-dataflow.rofl.md#node_of)(E, G);
  - [`fn_value`](js-surface.rofl.md#fn_value)(G).

<a id="maker"></a>`maker`(N, F) either:

1. if all of:
   - [`from_text`](#from_text)(something, C);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value;
   - [`node_of`](js-dataflow.rofl.md#node_of)(N, F);
   - [`fn_value`](js-surface.rofl.md#fn_value)(F);
2. if [`fn_from`](#fn_from)(N, F).

<a id="from_text"></a>`from_text`(V, V) if [`put_there`](#put_there)(V), unless [`fn_at`](#fn_at)(V).

<a id="put_there"></a>`put_there`(V) if [`on_proto`](#on_proto)(something, something, V).

`from_text`(N, E) either:

1. if all of:
   - [`from_text`](#from_text)(something, C);
   - [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value;
   - E is N;
2. if [`from_text`](#from_text)(N, Y) and [`takes`](js-named-calls.rofl.md#takes)(Y, E).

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
   - [`node_of`](js-dataflow.rofl.md#node_of)(Y, B);
   - [`cls`](#cls)(B);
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
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, CD);
   - [`cls`](#cls)(CD);
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 1;
   - [`node_of`](js-dataflow.rofl.md#node_of)(Y, B);
   - [`cls`](#cls)(B).

<a id="inherits_call"></a>`inherits_call`(C) either:

1. if [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value and [`prop_name`](js-structure.rofl.md#prop_name)(N, something, "inherits");
2. if [`callee`](js-named-calls.rofl.md#callee)(C, N) in the value and [`ref`](#ref)(N, "inherits").

> THE NAMES A COMPUTED KEY IS, by the text around it: a literal, or one name of a list that is walked right there
> (`for (const m of ['a', 'b'])`, `['a', 'b'].forEach((m) => ..)`, `Object.keys({ a, b })`)

<a id="key_text_of"></a>`key_text_of`(E, K) either:

1. if [`lit_key`](js-dataflow.rofl.md#lit_key)(E, K);
2. if [`wants_name`](#wants_name)(E) and [`lit_of`](js-dataflow.rofl.md#lit_of)(E, K);
3. if [`wants_name`](#wants_name)(E) and [`one_name`](#one_name)(E, K).

<a id="wants_name"></a>`wants_name`(E) either:

1. if [`computed_key`](js-dataflow.rofl.md#computed_key)(something, E);
2. if a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) E at 1.

<a id="one_name"></a>`one_name`(U, K) if [`names_in`](#names_in)(L, K), [`list_at`](#list_at)(X, L), and [`one_of`](#one_of)(U, X).

<a id="one_of"></a>`one_of`(U, X) either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, X);
2. if [`by_number`](#by_number)(U, X).

<a id="by_number"></a>`by_number`(N, X) if all of:
  - [`member_expr`](#member_expr)(N, X, something);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(N, I);
  - [`counted`](#counted)(I).

> a name the loop itself counts: `for (let i = 0; ...; i++) l[i]`, `while (++i < n) l[i]`

<a id="counted"></a>`counted`(I) if [`steps_by_one`](#steps_by_one)(D) and a node I [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="steps_by_one"></a>`steps_by_one`(D) if [`assign`](#assign)(S, J, S) and a node J [sees](js-dataflow.rofl.md#sees_binder) D.

`one_of`(U, X) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, W);
  - [`walks_all`](#walks_all)(W);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(Y, F);
  - [`param`](js-named-calls.rofl.md#param)(U, F, 0).

<a id="walks_all"></a>`walks_all` includes "forEach", "map", "some", "every", "filter", "find", "flatMap".

<a id="list_at"></a>`list_at`(X, L) either:

1. if [`walked`](js-answers.rofl.md#walked)(X) in the walk and [`node_of`](js-dataflow.rofl.md#node_of)(X, L);
2. if [`walked`](js-answers.rofl.md#walked)(X) in the walk and L is X.

`walked`(X), in the walk either:

1. if [`loop_decl`](js-text.rofl.md#loop_decl)(something, X);
2. if [`by_number`](#by_number)(something, X);
3. if [`member_call`](js-callgraph.rofl.md#member_call)(something, X, W) and [`walks_all`](#walks_all)(W).

<a id="names_in"></a>`names_in`(L, K) if all of:
  - [`array_elem`](js-dataflow.rofl.md#array_elem)(L, something, E);
  - [`array`](#array)(L);
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(E, K).

> `[...METHODS, 'all']`, METHODS a list of this file or of another

`names_in`(L, K) if all of:
  - [`spread_elems`](#spread_elems)(L, something, X);
  - [`array`](#array)(L);
  - [`names_of`](#names_of)(X, M);
  - [`names_in`](#names_in)(M, K).

<a id="names_of"></a>`names_of`(X, M) if [`names_from`](#names_from)(X, M) and [`array`](#array)(M).

<a id="names_from"></a>`names_from`(X, M) either:

1. if [`spread_elems`](#spread_elems)(something, something, X) and [`takes`](js-named-calls.rofl.md#takes)(X, M);
2. if [`walked`](js-answers.rofl.md#walked)(X) in the walk and [`takes`](js-named-calls.rofl.md#takes)(X, M);
3. if [`names_from`](#names_from)(X, Y) and [`takes`](js-named-calls.rofl.md#takes)(Y, M).

`list_at`(X, L) if [`walked`](js-answers.rofl.md#walked)(X) in the walk and [`names_of`](#names_of)(X, L).

`names_in`(C, K) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, O);
  - [the member](js-dataflow.rofl.md#member_value) K of a node O holds some node.

> a list made at the very call: `f(...steps) { for (const s of steps) s() }`

<a id="in_sight"></a>`in_sight`(X) if [`rest`](js-text.rofl.md#rest)(X, something, something).

> AN OBJECT AN OUTSIDE CALL MADE, WITH MEMBERS WRITTEN ON IT HERE: `const res = Object.create(base); res.send = f`, `const app = lib(); app.x = f`. What is asked of a
> member is asked of what was written there, and of `base` too

`lands`(V, J), in the walk if [`outside_put`](js-named-calls.rofl.md#outside_put)(C, K, V) and [`asked_outside`](#asked_outside)(C, K, J).

<a id="asked_outside"></a>`asked_outside`(C, K, J) if [`made_outside`](#made_outside)(C) and [`does`](js-named-calls.rofl.md#does)(C, at(K, J)).

`outside_put`(C, K, V) if [`made_outside`](#made_outside)(C) and [`does`](js-named-calls.rofl.md#does)(C, put(K, V)).

<a id="made_outside"></a>`made_outside`(C) if [`call`](#call)(C), unless [`of_corpus`](#of_corpus)(C).

> the same of what `new` made: `const hb = new Env(); hb.compile = f; return hb`

<a id="laid_on"></a>`laid_on`(E, K, V) if [`does`](js-named-calls.rofl.md#does)(E, put(K, V)) and [`new_at`](js-named-calls.rofl.md#new_at)(E).

`lands`(V, J), in the walk if [`laid_o`](#laid_o)(O, K, V) and [`need`](js-named-calls.rofl.md#need)(O, K, J).

<a id="laid_o"></a>`laid_o`(O, K, V) if [`laid_on`](#laid_on)(E, K, V) and [`obj_new`](js-walk.rofl.md#obj_new)(E, O).

> ...and one that a function of the program made: `const hb = create(); hb.compile = f; return hb`. It lies on what this very
> call gave back, and on no other thing `create` makes

`made_outside`(C) if [`filled_with`](js-walk.rofl.md#filled_with)(C, something, something) and [`call`](#call)(C).

`does`(C, J) if [`grown`](#grown)(C, F) and [`out`](js-walk.rofl.md#out)(F, J).

<a id="grown"></a>`grown`(C, F) if all of:
  - [`filled_with`](js-walk.rofl.md#filled_with)(C, something, something);
  - [`call`](#call)(C);
  - [`from_call`](js-walk.rofl.md#from_call)(ret(F), C).

`does`(P, at(K, J)) if [`created_from`](#created_from)(C, P) and [`does`](js-named-calls.rofl.md#does)(C, at(K, J)).

`born`(C) if [`created_from`](#created_from)(C, something).

<a id="created_from"></a>`created_from`(C, P) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
  - unless [`twin_of`](js-named-calls.rofl.md#twin_of)(C, something).

> a copy made by a package: where members are written on it, it is an object of its own that stands on what it is a copy of;
> where none are, it is read as the thing itself

`created_from`(C, P) if [`copy_made`](#copy_made)(C, P) and [`laid_over`](#laid_over)(C).

`takes`(C, P) if [`copy_made`](#copy_made)(C, P), unless [`laid_over`](#laid_over)(C).

<a id="copy_made"></a>`copy_made`(C, P) if all of:
  - [`contract_call`](js-dataflow.rofl.md#contract_call)(C, Pkg, Key);
  - [`copies_argument`](js-dataflow.rofl.md#copies_argument)(Pkg, Key, I);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node P at an index I.

<a id="laid_over"></a>`laid_over`(C) if all of:
  - [`copy_made`](#copy_made)(C, something);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, C);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - [`assign`](#assign)(something, L, something).

`does`(P, T) either:

1. if all of:
   - [`created_from`](#created_from)(C, P);
   - [`does`](js-named-calls.rofl.md#does)(C, T);
   - [`full`](js-named-calls.rofl.md#full)(T);
2. if all of:
   - [`created_from`](#created_from)(C, P);
   - [`does`](js-named-calls.rofl.md#does)(C, T);
   - [`rd_t`](js-named-calls.rofl.md#rd_t)(T).

> it is a thing, as a literal is: what is asked of the function that gives it back, or of the field that keeps it, is asked of it

`does`(C, J) either:

1. if all of:
   - [`created_from`](#created_from)(C, something);
   - [`from_call`](js-walk.rofl.md#from_call)(ret(F), C);
   - [`out`](js-walk.rofl.md#out)(F, J);
2. if all of:
   - [`created_from`](#created_from)(C, something);
   - [`result`](js-named-calls.rofl.md#result)(C, J);
   - [`from_call`](js-walk.rofl.md#from_call)(key(something, something), C).

> ...and a method of `base` finds on `this` what was written on the object made from it: `res.app = app`, then `this.app.set(..)`
> in a method of `base`. What was written goes down to the literal the methods stand in, as `made(K, V)`

`does`(P, N) either:

1. if all of:
   - [`created_from`](#created_from)(C, P);
   - [`outside_put`](js-named-calls.rofl.md#outside_put)(C, K, V);
   - N is made(K, V);
2. if all of:
   - [`created_from`](#created_from)(C, P);
   - [`does`](js-named-calls.rofl.md#does)(C, made(K, V));
   - N is made(K, V);
3. if all of:
   - [`does`](js-named-calls.rofl.md#does)(C, made(K, V));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`src`](js-walk.rofl.md#src)(ret(F), P);
   - N is made(K, V).

> `const st = Object.create(table[name])`: down to whatever lies in the table, through the askers of it; there it may be an
> object of a class, and `this` in the methods of that class is what was written on `st` too

`does`(E, made(K, V)) if all of:
  - [`born`](js-named-calls.rofl.md#born)(E);
  - [`does`](js-named-calls.rofl.md#does)(E, rs(C));
  - [`jobs`](js-named-calls.rofl.md#jobs)(rs(C), made(K, V)).

`lands`(V, J), in the walk if [`made_of`](js-dataflow.rofl.md#made_of)(CD, K, V) in the walk and [`need_any`](js-walk.rofl.md#need_any)(CD, K, J).

`made_of`(CD, K, V), in the walk if [`does`](js-named-calls.rofl.md#does)(E, made(K, V)) and [`new`](js-named-calls.rofl.md#new)(E, CD).

`does`(P, made(K, V)) if all of:
  - [`does`](js-named-calls.rofl.md#does)(P, made(`copied`, S));
  - [`node_of`](js-dataflow.rofl.md#node_of)(S, L);
  - [`has`](js-text.rofl.md#has)(L, K, V).

`lands`(V, J), in the walk if [`does`](js-named-calls.rofl.md#does)(O, made(K, V)) and [`this_asks`](#this_asks)(O, K, J).

<a id="this_asks"></a>`this_asks`(O, K, J) either:

1. if [`in_literal`](js-walk.rofl.md#in_literal)(T, O) and [`does`](js-named-calls.rofl.md#does)(T, at(K, J));
2. if [`in_literal`](js-walk.rofl.md#in_literal)(X, O) and [`of_this`](js-walk.rofl.md#of_this)(X, at(K, J));
3. if all of:
   - [`this_open`](#this_open)(O, T);
   - [`asks_by`](js-walk.rofl.md#asks_by)(T, K, J);
   - [`does`](js-named-calls.rofl.md#does)(O, made(K, something)).

<a id="this_open"></a>`this_open`(O, T) either:

1. if all of:
   - [`in_literal`](js-walk.rofl.md#in_literal)(X, O);
   - [`does`](js-named-calls.rofl.md#does)(X, T);
   - [`full`](js-named-calls.rofl.md#full)(T);
2. if all of:
   - [`does`](js-named-calls.rofl.md#does)(O, as(F, -1));
   - [`full`](js-named-calls.rofl.md#full)(as(F, -1));
   - T is as(F, -1).

`rd_t`(rd(T, K)) if [`this_asks`](#this_asks)(something, K, rd(T, K)).

> the same where the object is there and is stood on `base` after: `Object.setPrototypeOf(instance, base)`

`does`(X, on(P)) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 1;
  - unless [`proto`](#proto)(X, something).

<a id="stood_on"></a>`stood_on`(O, P) if [`does`](js-named-calls.rofl.md#does)(O, on(P)) and [`literal_obj`](js-text.rofl.md#literal_obj)(O).

`does`(P, N) either:

1. if [`stood_on`](#stood_on)(O, P), [`asked`](js-walk.rofl.md#asked)(O, K, J), and N is at(K, J);
2. if [`stood_on`](#stood_on)(O, P) and [`at_obj`](js-named-calls.rofl.md#at_obj)(O, N);
3. if all of:
   - [`stood_on`](#stood_on)(O, P);
   - [`does`](js-named-calls.rofl.md#does)(O, N);
   - [`rd_t`](js-named-calls.rofl.md#rd_t)(N);
4. if [`stood_on`](#stood_on)(O, P), [`has`](js-text.rofl.md#has)(O, K, V), and N is made(K, V);
5. if [`stood_on`](#stood_on)(O, P), [`written`](js-text.rofl.md#written)(O, K, V), and N is made(K, V).

