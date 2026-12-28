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
- from js-api-effects, in the effect: [one_of](js-api-effects.rofl.md#one_of)
- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [fixed_read](js-dataflow.rofl.md#fixed_read), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [contract_call](js-dataflow.rofl.md#contract_call), [decl_value](js-dataflow.rofl.md#decl_value), [lit_key](js-dataflow.rofl.md#lit_key), [lit_of](js-dataflow.rofl.md#lit_of), [made_of](js-dataflow.rofl.md#made_of), [member_value](js-dataflow.rofl.md#member_value), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [new_fn](js-dataflow.rofl.md#new_fn), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign), [selects](js-dataflow.rofl.md#selects)
- from js-dataflow, in the main: [copies_argument](js-dataflow.rofl.md#copies_argument)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [stands_for](js-guards.rofl.md#stands_for), [written](js-guards.rofl.md#written)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [new](js-jsx.rofl.md#new), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result)
- from js-libraries, in the main: [lib_lays](js-libraries.rofl.md#lib_lays)
- from js-libraries: [lib_here](js-libraries.rofl.md#lib_here), [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [at_obj](js-named-calls.rofl.md#at_obj), [born](js-named-calls.rofl.md#born), [fills](js-named-calls.rofl.md#fills), [full](js-named-calls.rofl.md#full), [got_proto](js-named-calls.rofl.md#got_proto), [jobs](js-named-calls.rofl.md#jobs), [need](js-named-calls.rofl.md#need), [outside_put](js-named-calls.rofl.md#outside_put), [param](js-named-calls.rofl.md#param), [twin_of](js-named-calls.rofl.md#twin_of)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [a_piece](js-walk-lists.rofl.md#a_piece)
- from js-walk-literals: [filled_with](js-walk-literals.rofl.md#filled_with), [in_literal](js-walk-literals.rofl.md#in_literal)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param), [need_any](js-walk-objects.rofl.md#need_any), [obj_new](js-walk-objects.rofl.md#obj_new), [out](js-walk-objects.rofl.md#out)
- from js-walk-questions: [asks_by](js-walk-questions.rofl.md#asks_by), [lit_full](js-walk-questions.rofl.md#lit_full), [of_this](js-walk-questions.rofl.md#of_this)
- from js-walk-rows: [lent_well](js-walk-rows.rofl.md#lent_well)
- from js-walk-sources: [from_call](js-walk-sources.rofl.md#from_call)
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="member_expr"></a>`member_expr`
  - <a id="ref"></a>`ref`
  - <a id="spread_elems"></a>`spread_elems`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="cls"></a>A class stands as a class if [`fn_class`](#fn_class)(it).
- <a id="ctor"></a>A class is built by it if [`fn_class`](#fn_class)(it).
- Rd(T, K) waits on a key if [`this_asks`](#this_asks)(something, K, rd(T, K)).

<a id="fn_class"></a>`fn_class`(F) if all of:
  - a node F [is a function value](js-surface.rofl.md#fn_value);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - a node P [reads a key of](js-structure.rofl.md#object_of) X;
  - P [names the key](js-structure.rofl.md#prop_name) of some node "prototype".

> ...or one that only fills what `new` made: `function Context(o) { this.server = o.server }`, `new Context(o)`

`fn_class`(F) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - some node [is the this of](js-text.rofl.md#this_of) F.

<a id="in_class"></a>A node is the this of the class F if it [is the this of](js-text.rofl.md#this_of) F and [`fn_class`](#fn_class)(F).

`new_seen`(E, F) if [`new_fn`](js-dataflow.rofl.md#new_fn)(E, F) in the walk.

<a id="new_said"></a>`new_said`(E) if [`new_fn`](js-dataflow.rofl.md#new_fn)(E, something) in the walk.

`new_fn`(E, F), in the walk if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`fn_class`](#fn_class)(F).

<a id="proto_read"></a>`proto_read`(P, X) if a node P [reads a key of](js-structure.rofl.md#object_of) a node X and P [names the key](js-structure.rofl.md#prop_name) of some node "prototype".

`stands_for`(X, CD), in the walk either:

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

<a id="proto"></a>`proto`(P, CD) if [`proto_read`](#proto_read)(P, X) and [`stands_for`](js-guards.rofl.md#stands_for)(X, CD) in the walk.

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

> ...where the function is handed the class, the name and what goes under it, all three of one call: `register(P, 'run', f)`

`fills`(F, I, J, V) if all of:
  - [`proto_read`](#proto_read)(P, X);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node P;
  - L [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - [`param`](js-named-calls.rofl.md#param)(KN, F, J);
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign).

<a id="filled_at"></a>`filled_at`(C, CD, K, V) if all of:
  - [`fills`](js-named-calls.rofl.md#fills)(F, I, J, V);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node Q at an index I;
  - Q [holds the node](js-dataflow.rofl.md#node_of) CD;
  - CD [stands as a class](#cls);
  - C [passes](js-dataflow.rofl.md#arg_at) a node S at an index J;
  - S [holds the literal](js-dataflow.rofl.md#lit_of) K.

`on_proto`(CD, K, V) if [`filled_at`](#filled_at)(something, CD, K, V), unless [`a_param`](js-walk-objects.rofl.md#a_param)(V).

`on_proto`(CD, K, X) if all of:
  - [`filled_at`](#filled_at)(C, CD, K, V);
  - [`param`](js-named-calls.rofl.md#param)(V, something, M);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index M.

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

> `Object.assign(this, AlterMethods)`, `extend(this, AlterMethods)` in a method of the class: `this` in what is put there is that object

`on_proto`(CD, K, V) if [`mixes_in`](#mixes_in)(CD, K, V, something).

<a id="mixes_in"></a>`mixes_in`(CD, K, V, F) if all of:
  - [`mixed_in`](#mixed_in)(CD, L);
  - [the member](js-dataflow.rofl.md#member_value) K of a node L holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> ...also where such a method names it, `const self = this; return { add() { self.list.push(x) } }`

A node is the this of the class CD if all of:
  - [`mixes_in`](#mixes_in)(CD, something, something, F);
  - a node T [is the this of](js-text.rofl.md#this_of) F;
  - [`fixed_read`](js-dataflow.rofl.md#fixed_read)(it, T).

<a id="mixed_in"></a>`mixed_in`(CD, L) if all of:
  - [`lays_on`](#lays_on)(something, T, S);
  - a node T [is the this of](js-text.rofl.md#this_of) M;
  - a class CD [has the open method](js-dataflow.rofl.md#class_method) M;
  - a node S [holds the node](js-dataflow.rofl.md#node_of) L;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(L).

<a id="lays_on"></a>`lays_on`(C, T, S) either:

1. if [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, C) and [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C);
2. if [`lib_puts`](#lib_puts)(C, T, S).

<a id="lib_puts"></a>`lib_puts`(C, T, S) if all of:
  - [`lib_here`](js-libraries.rofl.md#lib_here)(C, P, F);
  - [`lib_lays`](js-libraries.rofl.md#lib_lays)(P, F);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node S at an index I;
  - I > 0.

`copies`(C, T, S) if [`lib_puts`](#lib_puts)(C, T, S).

A node is the value of a node T if [`lib_puts`](#lib_puts)(it, T, something).

<a id="described"></a>`described`(D, V) if [`has`](js-jsx.rofl.md#has)(D, "value" or "get", V).

A node is a getter if all of:
  - [`proto_got`](#proto_got)(V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) it;
  - it [is a function value](js-surface.rofl.md#fn_value).

<a id="proto_got"></a>`proto_got`(V) if all of:
  - [`has`](js-jsx.rofl.md#has)(D, "get", V);
  - [`on_proto`](#on_proto)(something, something, V);
  - [`is_descriptor`](#is_descriptor)(D).

<a id="is_descriptor"></a>`is_descriptor`(D) either:

1. if a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
2. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 1;
   - [`has`](js-jsx.rofl.md#has)(O, something, D).

> a function put there is a method of the class: its `this` is the object it is run on

<a id="field"></a>A class CD holds for its objects K and F either:

1. if [`on_proto`](#on_proto)(CD, K, V) and [`put_fn`](#put_fn)(V, F);
2. if [`on_proto`](#on_proto)(CD, K, F), unless [`fn_at`](#fn_at)(F).

<a id="put_fn"></a>`put_fn`(V, F) if all of:
  - [`on_proto`](#on_proto)(something, something, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="fn_at"></a>`fn_at`(V) if [`put_fn`](#put_fn)(V, something).

<a id="member_fn"></a>F is a member of a class if [`put_fn`](#put_fn)(something, F).

> ...and so is one that a maker of methods gave: `const children = matcher(f)`, matcher gives back `function (sel) { return this._make(..) }`

A class holds for its objects K and G if all of:
  - [`on_proto`](#on_proto)(it, K, V);
  - [`fn_from`](#fn_from)(V, G);
  - some node [is the this of](js-text.rofl.md#this_of) G;
  - unless [`put_fn`](#put_fn)(V, G).

G is a member of a class if all of:
  - [`on_proto`](#on_proto)(something, something, V);
  - [`fn_from`](#fn_from)(V, G);
  - some node [is the this of](js-text.rofl.md#this_of) G.

<a id="fn_from"></a>`fn_from`(X, G) if all of:
  - [`from_text`](#from_text)(X, C);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`maker`](#maker)(N, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - E [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is a function value](js-surface.rofl.md#fn_value).

<a id="maker"></a>`maker`(N, F) either:

1. if all of:
   - [`from_text`](#from_text)(something, C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value);
2. if [`fn_from`](#fn_from)(N, F).

<a id="from_text"></a>`from_text`(V, V) if [`put_there`](#put_there)(V), unless [`fn_at`](#fn_at)(V).

<a id="put_there"></a>`put_there`(V) if [`on_proto`](#on_proto)(something, something, V).

`from_text`(N, E) either:

1. if all of:
   - [`from_text`](#from_text)(something, C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - E is N;
2. if [`from_text`](#from_text)(N, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) E.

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
   - [`callee`](js-jsx.rofl.md#callee)(X, Y) in the value;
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

1. if [`callee`](js-jsx.rofl.md#callee)(C, N) in the value and a node N [names the key](js-structure.rofl.md#prop_name) of some node "inherits";
2. if [`callee`](js-jsx.rofl.md#callee)(C, N) in the value and [`ref`](#ref)(N, "inherits").

> THE NAMES A COMPUTED KEY IS, by the text around it: a literal, or one name of a list that is walked right there
> (`for (const m of ['a', 'b'])`, `['a', 'b'].forEach((m) => ..)`, `Object.keys({ a, b })`)

<a id="key_text_of"></a>`key_text_of`(E, K) either:

1. if [`lit_key`](js-dataflow.rofl.md#lit_key)(E, K);
2. if [`wants_name`](#wants_name)(E) and E [holds the literal](js-dataflow.rofl.md#lit_of) K;
3. if [`wants_name`](#wants_name)(E) and [`one_name`](#one_name)(E, K).

> ...or what a table of names holds under them: `aliases[alias]`, `for (const alias of Object.keys(aliases))`

`key_text_of`(E, W) if all of:
  - [`wants_name`](#wants_name)(E);
  - [`name_kept`](#name_kept)(E, Y);
  - a node Y [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`one_name`](#one_name)(N, K);
  - [`names_kept`](#names_kept)(Y, O);
  - [`has`](js-jsx.rofl.md#has)(O, K, T);
  - a node T [holds the literal](js-dataflow.rofl.md#lit_of) W.

<a id="name_kept"></a>`name_kept`(E, Y) either:

1. if all of:
   - [`wants_name`](#wants_name)(E);
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node Y;
2. if [`wants_name`](#wants_name)(E) and Y is E.

<a id="names_kept"></a>`names_kept`(Y, O) either:

1. if all of:
   - [`name_kept`](#name_kept)(something, Y);
   - a node Y [reads a key of](js-structure.rofl.md#object_of) a node X;
   - X [holds the node](js-dataflow.rofl.md#node_of) O;
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
2. if all of:
   - [`name_kept`](#name_kept)(something, Y);
   - a node Y [reads a key of](js-structure.rofl.md#object_of) a node X;
   - X [names the key](js-structure.rofl.md#prop_name) of a node R a key P;
   - [`names_lit`](#names_lit)(R, L);
   - [`has`](js-jsx.rofl.md#has)(L, P, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) O.

<a id="wants_name"></a>`wants_name`(E) either:

1. if some node [has the computed key](js-dataflow.rofl.md#computed_key) E;
2. if a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and C [passes](js-dataflow.rofl.md#arg_at) a node E at 1.

<a id="one_name"></a>`one_name`(U, K) if all of:
  - [`names_in`](#names_in)(L, K);
  - [`list_at`](#list_at)(X, L);
  - [`one_of`](js-api-effects.rofl.md#one_of)(U, X) in the walk.

`one_of`(U, X), in the walk either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, X);
2. if [`by_number`](#by_number)(U, X).

<a id="by_number"></a>`by_number`(N, X) if all of:
  - [`member_expr`](#member_expr)(N, X, something);
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) I;
  - [`counted`](#counted)(I).

> a name the loop itself counts: `for (let i = 0; ...; i++) l[i]`, `while (++i < n) l[i]`

<a id="counted"></a>`counted`(I) if [`steps_by_one`](#steps_by_one)(D) and a node I [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="steps_by_one"></a>`steps_by_one`(D) if [`assign`](#assign)(S, J, S) and a node J [sees](js-dataflow.rofl.md#sees_binder) D.

`one_of`(U, X), in the walk if all of:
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
   - an invocation L [is past a spread](js-dataflow.rofl.md#after_spread) at an index E;
   - [`array`](#array)(L);
   - E [holds the literal](js-dataflow.rofl.md#lit_of) K.

> `[...METHODS, 'all']`, METHODS a list of this file or of another

`names_in`(L, K) if all of:
  - [`spread_elems`](#spread_elems)(L, something, X);
  - [`array`](#array)(L);
  - [`names_of`](#names_of)(X, M);
  - [`names_in`](#names_in)(M, K).

<a id="names_of"></a>`names_of`(X, M) if [`names_from`](#names_from)(X, M) and [`array`](#array)(M).

<a id="names_from"></a>`names_from`(X, M) either:

1. if [`spread_elems`](#spread_elems)(something, something, X) and a node X [is the value of](js-bundles.rofl.md#takes) a node M;
2. if [`walked`](js-answers.rofl.md#walked)(X) in the walk and a node X [is the value of](js-bundles.rofl.md#takes) a node M;
3. if [`names_from`](#names_from)(X, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node M.

`list_at`(X, L) if [`walked`](js-answers.rofl.md#walked)(X) in the walk and [`names_of`](#names_of)(X, L).

`names_in`(C, K) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - X [holds the node](js-dataflow.rofl.md#node_of) O;
  - [the member](js-dataflow.rofl.md#member_value) K of O holds some node.

> ...the names of a table an object of this text keeps, `Object.keys(internals.types)`, with those written on it beside: `internals.types.binary = ..`

`names_in`(C, K) either:

1. if all of:
   - [`keys_table`](#keys_table)(C, L, P);
   - [`has`](js-jsx.rofl.md#has)(L, P, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) O;
   - [the member](js-dataflow.rofl.md#member_value) K of O holds some node;
2. if all of:
   - [`keys_table`](#keys_table)(C, L, P);
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node R a key P;
   - [`names_lit`](#names_lit)(R, L);
   - a node M [names the key](js-structure.rofl.md#prop_name) of X a key K;
   - [`assign`](#assign)(something, M, something).

<a id="keys_table"></a>`keys_table`(C, L, P) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - X [reads the key](js-bundles.rofl.md#mem) of a node R a key P;
  - [`names_lit`](#names_lit)(R, L).

<a id="names_lit"></a>`names_lit`(R, L) if all of:
  - a node R [sees](js-dataflow.rofl.md#sees_binder) D;
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node L;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(L).

> ...and where the list was put by first: `const root = { _types: new Set(Object.keys(..)) }`, `for (const type of root._types)`

`names_from`(X, V) if all of:
  - [`walked`](js-answers.rofl.md#walked)(X) in the walk;
  - a node X [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
  - [`names_lit`](#names_lit)(R, L);
  - [`has`](js-jsx.rofl.md#has)(L, K, V).

> ...in a method laid on it, of the object it is called on or of its copy: `const joi = Object.assign({}, this)`, `for (const type of joi._types)`

`names_from`(X, V) either:

1. if all of:
   - [`walked`](js-answers.rofl.md#walked)(X) in the walk;
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node R a key K;
   - R [holds the node](js-dataflow.rofl.md#node_of) L;
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(L, C);
   - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C);
   - [`of_table`](#of_table)(S, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
2. if all of:
   - [`walked`](js-answers.rofl.md#walked)(X) in the walk;
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - [`of_table`](#of_table)(T, O);
   - [`has`](js-jsx.rofl.md#has)(O, K, V).

<a id="of_table"></a>`of_table`(T, O) if all of:
  - a node T [is the this of](js-text.rofl.md#this_of) F;
  - [`has`](js-jsx.rofl.md#has)(M, something, F);
  - a node S [holds the node](js-dataflow.rofl.md#node_of) M;
  - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C);
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(B, C);
  - a node B [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

`names_from`(X, Y) if all of:
  - [`names_from`](#names_from)(X, S);
  - an invocation S [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
  - S [passes](js-dataflow.rofl.md#arg_at) a node Y at 0.

`list_at`(X, C) if [`names_from`](#names_from)(X, C) and a call C [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release.

> a list made at the very call: `f(...steps) { for (const s of steps) s() }`

<a id="in_sight"></a>`in_sight`(X) if [`rest`](js-text.rofl.md#rest)(X, something, something).

> AN OBJECT AN OUTSIDE CALL MADE, WITH MEMBERS WRITTEN ON IT HERE: `const res = Object.create(base); res.send = f`, `const app = lib(); app.x = f`. What is asked of a
> member is asked of what was written there, and of `base` too

`lands`(V, J), in the walk if [`outside_put`](js-named-calls.rofl.md#outside_put)(C, K, V) and [`asked_outside`](#asked_outside)(C, K, J).

<a id="asked_outside"></a>`asked_outside`(C, K, J) if [`call`](#call)(C) and a node C [is asked](js-bundles.rofl.md#does) at(K, J).

> (nothing lies on a text: `value = path.slice(1)`)

`outside_put`(C, K, V) if all of:
  - [`call`](#call)(C);
  - a node C [is asked](js-bundles.rofl.md#does) put(K, V);
  - unless [`a_piece`](js-walk-lists.rofl.md#a_piece)(C).

> the same of what `new` made: `const hb = new Env(); hb.compile = f; return hb`

<a id="laid_on"></a>`laid_on`(E, K, V) if a node E [is asked](js-bundles.rofl.md#does) put(K, V) and [`new_at`](js-jsx.rofl.md#new_at)(E).

`lands`(V, J), in the walk if all of:
  - [`laid_o`](#laid_o)(O, K, V);
  - [`need`](js-named-calls.rofl.md#need)(O, K, J);
  - unless [`lent_well`](js-walk-rows.rofl.md#lent_well)(V).

<a id="laid_o"></a>`laid_o`(O, K, V) if [`laid_on`](#laid_on)(E, K, V) and [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, O).

> ...and one that a function of the program made: `const hb = create(); hb.compile = f; return hb`. It lies on what this very
> call gave back, and on no other thing `create` makes

A node is asked a job J if [`grown`](#grown)(it, F) and F [hands out](js-walk-objects.rofl.md#out) J.

<a id="grown"></a>`grown`(C, F) if all of:
  - [`filled_with`](js-walk-literals.rofl.md#filled_with)(C, something, something);
  - [`call`](#call)(C);
  - ret(F) [comes from the call](js-walk-sources.rofl.md#from_call) C.

A node is asked at(K, J) if [`created_from`](#created_from)(C, it) and a node C [is asked](js-bundles.rofl.md#does) at(K, J).

`born`(C) if [`created_from`](#created_from)(C, something).

<a id="created_from"></a>`created_from`(C, P) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
  - unless [`twin_of`](js-named-calls.rofl.md#twin_of)(C, something).

> a copy made by a package: where members are written on it, it is an object of its own that stands on what it is a copy of;
> where none are, it is read as the thing itself. (A copy of a prototype, `clone(Object.getPrototypeOf(from))`, is a class made
> while the program runs, js-walk-derived.rofl)

`created_from`(C, P) if all of:
  - [`copy_made`](#copy_made)(C, P);
  - [`laid_over`](#laid_over)(C);
  - unless [`got_proto`](js-named-calls.rofl.md#got_proto)(P, something).

A node is the value of a node P if [`copy_made`](#copy_made)(it, P), unless [`laid_over`](#laid_over)(it).

<a id="copy_made"></a>`copy_made`(C, P) if all of:
  - [`contract_call`](js-dataflow.rofl.md#contract_call)(C, Pkg, Key);
  - [`copies_argument`](js-dataflow.rofl.md#copies_argument)(Pkg, Key, I);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node P at an index I.

<a id="laid_over"></a>`laid_over`(C) if all of:
  - [`copy_made`](#copy_made)(C, something);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) C;
  - a node L [reads a key of](js-structure.rofl.md#object_of) X;
  - [`assign`](#assign)(something, L, something).

A node P is asked a job T either:

1. if all of:
   - [`created_from`](#created_from)(C, P);
   - a node C [is asked](js-bundles.rofl.md#does) T;
   - T [holds work](js-named-calls.rofl.md#full);
2. if all of:
   - [`created_from`](#created_from)(C, P);
   - a node C [is asked](js-bundles.rofl.md#does) T;
   - T [waits on a key](js-libraries.rofl.md#rd_t).

> it is a thing, as a literal is: what is asked of the function that gives it back, or of the field that keeps it, is asked of it

A node C is asked a job J either:

1. if all of:
   - [`created_from`](#created_from)(C, something);
   - ret(F) [comes from the call](js-walk-sources.rofl.md#from_call) C;
   - F [hands out](js-walk-objects.rofl.md#out) J;
2. if all of:
   - [`created_from`](#created_from)(C, something);
   - C [is asked of its result](js-jsx.rofl.md#result) J;
   - key(something, something) [comes from the call](js-walk-sources.rofl.md#from_call) C.

> ...and a method of `base` finds on `this` what was written on the object made from it: `res.app = app`, then `this.app.set(..)`
> in a method of `base`. What was written goes down to the literal the methods stand in, as `made(K, V)`

A node P is asked a job N either:

1. if all of:
   - [`created_from`](#created_from)(C, P);
   - [`outside_put`](js-named-calls.rofl.md#outside_put)(C, K, V);
   - N is made(K, V);
2. if all of:
   - [`created_from`](#created_from)(C, P);
   - a node C [is asked](js-bundles.rofl.md#does) made(K, V);
   - N is made(K, V);
3. if all of:
   - a node C [is asked](js-bundles.rofl.md#does) made(K, V);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - ret(F) [is filled from](js-walk-language.rofl.md#src) P;
   - N is made(K, V).

> `const st = Object.create(table[name])`: down to whatever lies in the table, through the askers of it; there it may be an
> object of a class, and `this` in the methods of that class is what was written on `st` too

A node is asked made(K, V) if all of:
  - [`born`](js-named-calls.rofl.md#born)(it);
  - it [is asked](js-bundles.rofl.md#does) rs(C);
  - rs(C) [hands on](js-named-calls.rofl.md#jobs) made(K, V).

`lands`(V, J), in the walk if [`made_of`](js-dataflow.rofl.md#made_of)(CD, K, V) in the walk and [`need_any`](js-walk-objects.rofl.md#need_any)(CD, K, J).

`made_of`(CD, K, V), in the walk if a node E [is asked](js-bundles.rofl.md#does) made(K, V) and E [makes an object of](js-jsx.rofl.md#new) a class CD.

A node is asked made(K, V) if all of:
  - it [is asked](js-bundles.rofl.md#does) made(`copied`, a node S);
  - S [holds the node](js-dataflow.rofl.md#node_of) L;
  - [`has`](js-jsx.rofl.md#has)(L, K, V).

`lands`(V, J), in the walk if a node O [is asked](js-bundles.rofl.md#does) made(K, V) and [`this_asks`](#this_asks)(O, K, J).

<a id="this_asks"></a>`this_asks`(O, K, J) either:

1. if [`in_literal`](js-walk-literals.rofl.md#in_literal)(T, O) and a node T [is asked](js-bundles.rofl.md#does) at(K, J);
2. if [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O) and [`of_this`](js-walk-questions.rofl.md#of_this)(X, at(K, J));
3. if all of:
   - [`lit_full`](js-walk-questions.rofl.md#lit_full)(O, T);
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, J);
   - O [is asked](js-bundles.rofl.md#does) made(K, something);
4. if all of:
   - O [is asked](js-bundles.rofl.md#does) as(F, -1);
   - O [is asked](js-bundles.rofl.md#does) made(K, something);
   - as(F, -1) [holds work](js-named-calls.rofl.md#full);
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(as(F, -1), K, J).

> the same where the object is there and is stood on `base` after: `Object.setPrototypeOf(instance, base)`

A node is asked on(a node P) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) it at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) P at 1;
  - unless [`proto`](#proto)(it, something);
  - unless [`own_layer`](#own_layer)(it, P).

> (a layer put between an object and its own prototype, `t = Object.create(Object.getPrototypeOf(o)); Object.setPrototypeOf(o, t)`,
> gives o nothing it did not have: read as another object like o, t would stand under o and o under t, and every question go round)

<a id="own_layer"></a>`own_layer`(X, P) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 1;
  - [`said_alike`](#said_alike)(X, something).

<a id="said_alike"></a>`said_alike`(X, T) either:

1. if all of:
   - [`layered`](#layered)(X, T);
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - a node T [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - [`layered`](#layered)(X, T);
   - a node X [reads a key of](js-structure.rofl.md#object_of) a node Y;
   - X [selects](js-dataflow.rofl.md#selects) K;
   - a node T [reads a key of](js-structure.rofl.md#object_of) a node B;
   - T [selects](js-dataflow.rofl.md#selects) K;
   - Y [sees](js-dataflow.rofl.md#sees_binder) D;
   - B [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="layered"></a>`layered`(X, T) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "setPrototypeOf" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 1;
  - P [holds the node](js-dataflow.rofl.md#node_of) W;
  - [`twin_of`](js-named-calls.rofl.md#twin_of)(W, T).

<a id="stood_on"></a>`stood_on`(O, P) if a node O [is asked](js-bundles.rofl.md#does) on(P) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

A node P is asked a job N either:

1. if all of:
   - [`stood_on`](#stood_on)(O, P);
   - [`asked`](js-concurrency.rofl.md#asked)(O, K, J) in the walk;
   - N is at(K, J);
2. if [`stood_on`](#stood_on)(O, P) and a node O [meets](js-named-calls.rofl.md#at_obj) N;
3. if all of:
   - [`stood_on`](#stood_on)(O, P);
   - a node O [is asked](js-bundles.rofl.md#does) N;
   - N [waits on a key](js-libraries.rofl.md#rd_t);
4. if [`stood_on`](#stood_on)(O, P), [`has`](js-jsx.rofl.md#has)(O, K, V), and N is made(K, V);
5. if all of:
   - [`stood_on`](#stood_on)(O, P);
   - [`written`](js-guards.rofl.md#written)(O, K, V) in the walk;
   - N is made(K, V).

