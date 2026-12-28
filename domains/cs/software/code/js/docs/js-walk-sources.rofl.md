---
world: js-walk-sources
books: ast_oxc, code, flow, main, tree, type, value, walk
default: walk
---

# js-walk-sources

> js-walk-sources.rofl — WHAT A PLACE IS GIVEN: a parameter, a result, a field, each from the calls and the writes of the program, and the frame of the call. A part of the walk (js-walk.rofl says what a job is).

> WHERE A PLACE TAKES ITS VALUE FROM, inside the class: a place is what a function gives back, or a key of a class

Reads:

- from js-api-effects, in the effect: [own_new](js-api-effects.rofl.md#own_new)
- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [cast](js-callgraph.rofl.md#cast), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [new_of](js-callgraph.rofl.md#new_of), [runs](js-callgraph.rofl.md#runs), [type_decl](js-callgraph.rofl.md#type_decl)
- from js-callgraph, in the flow: [declared](js-callgraph.rofl.md#declared), [names_type](js-callgraph.rofl.md#names_type)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [imports_name](js-dataflow.rofl.md#imports_name), [rest_at](js-dataflow.rofl.md#rest_at)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [is_param](js-dataflow.rofl.md#is_param), [own_key](js-dataflow.rofl.md#own_key), [selects](js-dataflow.rofl.md#selects)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [known](js-jsx.rofl.md#known), [new](js-jsx.rofl.md#new), [new_at](js-jsx.rofl.md#new_at), [result](js-jsx.rofl.md#result), [settled](js-jsx.rofl.md#settled)
- from js-named-calls: [at_obj](js-named-calls.rofl.md#at_obj), [by_a_name](js-named-calls.rofl.md#by_a_name), [by_key](js-named-calls.rofl.md#by_key), [fn_by_kind](js-named-calls.rofl.md#fn_by_kind), [free](js-named-calls.rofl.md#free), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [gives_self](js-named-calls.rofl.md#gives_self), [invokes](js-named-calls.rofl.md#invokes), [jobs](js-named-calls.rofl.md#jobs), [other_way](js-named-calls.rofl.md#other_way), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [member_fn](js-prototypes.rofl.md#member_fn), [new_said](js-prototypes.rofl.md#new_said)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-taint-checks, in the taint: [put_back](js-taint-checks.rofl.md#put_back)
- from js-text: [ctorp](js-text.rofl.md#ctorp), [elof](js-text.rofl.md#elof), [elof_at](js-text.rofl.md#elof_at), [is_fn](js-text.rofl.md#is_fn), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [sup](js-text.rofl.md#sup), [this_of](js-text.rofl.md#this_of), [under_key](js-text.rofl.md#under_key)
- from js-walk: [binds](js-walk.rofl.md#binds), [host_class](js-walk.rofl.md#host_class), [no_object](js-walk.rofl.md#no_object), [prim_at](js-walk.rofl.md#prim_at)
- from js-walk-closures: [hung](js-walk-closures.rofl.md#hung), [inner_call](js-walk-closures.rofl.md#inner_call), [loose](js-walk-closures.rofl.md#loose)
- from js-walk-copies: [copy_call](js-walk-copies.rofl.md#copy_call), [gives_back](js-walk-copies.rofl.md#gives_back), [of_tree](js-walk-copies.rofl.md#of_tree)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said), [class_by_call](js-walk-derived.rofl.md#class_by_call), [named_call](js-walk-derived.rofl.md#named_call)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-language: [framed](js-walk-language.rofl.md#framed), [kept](js-walk-language.rofl.md#kept), [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [from_else](js-walk-lists.rofl.md#from_else), [from_keeper](js-walk-lists.rofl.md#from_keeper), [own_in](js-walk-lists.rofl.md#own_in)
- from js-walk-literals: [by_fn_kind](js-walk-literals.rofl.md#by_fn_kind)
- from js-walk-made: [laid_there](js-walk-made.rofl.md#laid_there)
- from js-walk-objects: [above](js-walk-objects.rofl.md#above), [out](js-walk-objects.rofl.md#out)
- from js-walk-paths: [by_path](js-walk-paths.rofl.md#by_path)
- from js-walk-promises: [brought_by](js-walk-promises.rofl.md#brought_by)
- from js-walk-questions: [class_at](js-walk-questions.rofl.md#class_at), [doors_in](js-walk-questions.rofl.md#doors_in), [fn_came](js-walk-questions.rofl.md#fn_came), [open_h](js-walk-questions.rofl.md#open_h)
- from js-walk-values: [asks_what](js-walk-values.rofl.md#asks_what)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the main:
  - <a id="host_type_member"></a>`host_type_member`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="implements"></a>`implements`
  - <a id="ref"></a>`ref`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A job holds the door U if [`at_door`](#at_door)(it, U, something).

Ret(F) is filled from a node E if F [gives back](js-text.rofl.md#ret) E.

Key(a class Y, a key K) is filled from a node V if Y [keeps](js-walk-language.rofl.md#kept) K and V.

A place

- is filled from a node X if it [is filled from](js-walk-language.rofl.md#src) a node E and E [is the value of](js-bundles.rofl.md#takes) X.
- is filled from a node Y if it [is filled from](js-walk-language.rofl.md#src) a node E and [`back_to`](#back_to)(E, Y).

> a method called on `this`, or `super(..)`: its parameter is what that call hands
> What a class below hands up, `super(new Keyed())`, is in the field of its own objects, and not of every object of the class

A place N is filled from a node X either:

1. if all of:
   - [`filled_in`](#filled_in)(K, L, M, I);
   - [`hands_inside`](#hands_inside)(B, M, I, X);
   - a class K [stands on](js-walk-objects.rofl.md#above) a class B;
   - N is key(K, L);
2. if [`heir_fills`](#heir_fills)(B, L, X) and N is key(B, L).

`place`(B, L), in the walk if [`heir_fills`](#heir_fills)(B, L, something).

<a id="heir_fills"></a>`heir_fills`(B, L, X) if all of:
  - [`filled_in`](#filled_in)(K, L, M, I);
  - [`hands_inside`](#hands_inside)(B, M, I, X);
  - a class B [stands on](js-walk-objects.rofl.md#above) a class K.

<a id="filled_in"></a>`filled_in`(K, L, M, I) if all of:
  - key(K, L) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - M [is a member of a class](js-prototypes.rofl.md#member_fn).

<a id="hands_inside"></a>`hands_inside`(B, M, I, X) if all of:
  - [`on_this`](#on_this)(S, B);
  - [`runs`](js-callgraph.rofl.md#runs)(S, M) in the walk;
  - an invocation S [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="on_this"></a>`on_this`(S, B) either:

1. if all of:
   - [`sup`](js-text.rofl.md#sup)(S);
   - G [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node S;
   - a class B [is built by](js-prototypes.rofl.md#ctor) G;
2. if an invocation S [calls what is at](js-jsx.rofl.md#callee) a node N and [`own_key`](js-dataflow.rofl.md#own_key)(B, N, something) in the walk.

A class X keeps K and V either:

1. if all of:
   - a node T [is the this of the class](js-prototypes.rofl.md#in_class) X;
   - [`puts`](js-bundles.rofl.md#puts)(T, K, V);
   - unless [`laid_there`](js-walk-made.rofl.md#laid_there)(V);
2. if X [holds for its objects](js-prototypes.rofl.md#field) K and V, unless V [is a function](js-text.rofl.md#is_fn);
3. if all of:
   - X [holds for its objects](js-prototypes.rofl.md#field) K and V;
   - V [is a function](js-text.rofl.md#is_fn);
   - unless V [is a member of a class](js-prototypes.rofl.md#member_fn).

A node M is a member of a class either:

1. if some node [is the this of](js-text.rofl.md#this_of) M, and some class [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if [`a_ctor`](#a_ctor)(M).

<a id="a_ctor"></a>`a_ctor`(M) if some class [is built by](js-prototypes.rofl.md#ctor) M.

M is a member of a class if some class [has the open method](js-dataflow.rofl.md#class_method) M.

<a id="back_to"></a>`back_to`(C, X) either:

1. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_back`](js-walk-copies.rofl.md#gives_back)(F, I);
   - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
   - unless a node F [is a plain value](js-walk.rofl.md#prim_at);
2. if all of:
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - unless C [runs through](js-named-calls.rofl.md#invokes) some node by some name.

> `f.call(o)` gives back o where f gives back its `this`

`back_to`(C, R) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`gives_self`](js-named-calls.rofl.md#gives_self)(F);
  - an invocation C [runs through](js-named-calls.rofl.md#invokes) some node by some name;
  - C [passes](js-dataflow.rofl.md#arg_at) a node R at 0.

`gives_back`(F, I) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - unless E [is no object](js-walk.rofl.md#no_object);
  - unless [`by_fn_kind`](js-walk-literals.rofl.md#by_fn_kind)(E);
  - unless [`by_list`](#by_list)(E).

> `isAsync(f) ? asyncify(f) : f`: the argument comes back only where it is of that kind, so each call has a door of its own to it

<a id="some_back"></a>`some_back`(F, I, How) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`guard`](js-concurrency.rofl.md#guard)(E, How, `async_fn`) in the walk.

<a id="back_door"></a>`back_door`(X, bk(C, How), C, How) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`some_back`](#some_back)(F, I, How);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

> `Array.isArray(v) ? v[0] : v`: a list does not come back, and any other thing does

<a id="by_list"></a>`by_list`(U) if [`guard`](js-concurrency.rofl.md#guard)(U, something, `list`) in the walk.

<a id="back_but"></a>`back_but`(F, I, How) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, F, I);
  - [`guard`](js-concurrency.rofl.md#guard)(E, How, `list`) in the walk;
  - unless E [is no object](js-walk.rofl.md#no_object).

`back_door`(X, bl(C, How), C, How) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`back_but`](#back_but)(F, I, How);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

<a id="list_door"></a>`list_door`(bl(C, How), How) if [`back_door`](#back_door)(something, bl(C, How), C, How).

Gd(U) holds work if [`list_door`](#list_door)(U, something) and gu(U) [holds work](js-named-calls.rofl.md#full).

`j_lit`(gd(U), gu(U)) if [`list_door`](#list_door)(U, `falsy`) and gu(U) [holds work](js-named-calls.rofl.md#full).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`list_door`](#list_door)(U, `falsy`);
   - N is gu(U);
   - unless [`array`](#array)(E);
2. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`list_door`](#list_door)(U, `truthy`);
   - [`array`](#array)(E);
   - N is gu(U);
3. if all of:
   - [`fn_came`](js-walk-questions.rofl.md#fn_came)(E, T);
   - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`list_door`](#list_door)(U, `falsy`);
   - N is gu(U).

`class_door`(CD, T, U) if all of:
  - [`class_at`](js-walk-questions.rofl.md#class_at)(CD, T);
  - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
  - [`list_door`](#list_door)(U, `falsy`).

`open_h`(O, gu(U)) if all of:
  - [`open_h`](js-walk-questions.rofl.md#open_h)(O, T);
  - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
  - [`list_door`](#list_door)(U, `falsy`).

A node is asked gd(U) if [`back_door`](#back_door)(it, U, C, something) and a node C [is asked something](js-walk-effects.rofl.md#busy).

<a id="at_door"></a>`at_door`(gd(U), U, C) if [`back_door`](#back_door)(something, U, C, something) and a node C [is asked something](js-walk-effects.rofl.md#busy).

A job T is a door either:

1. if [`at_door`](#at_door)(T, something, something);
2. if [`at_door`](#at_door)(something, U, something) and T is gu(U).

Gu(U) hands on a job J if [`at_door`](#at_door)(something, U, C) and a node C [is asked](js-bundles.rofl.md#does) J.

> `request(..): Response | Promise<Response>`: what a function declared so gives back is a thing of the host, and no object of a class
> of the program: what is asked of the result stands behind a door, `gd(ty(F))`, that such an object does not pass. A class that stands
> on one of the host, that says `implements`, or an object of which is cast to another type, does pass: there the text says otherwise.

<a id="ret_tok"></a>`ret_tok`(F, N) either:

1. if F [is a function](js-text.rofl.md#is_fn) and N is rt(F), unless [`host_ret`](#host_ret)(F);
2. if [`host_ret`](#host_ret)(F) and N is gu(ty(F)).

A job N hands on a job E either:

1. if [`typed_door`](#typed_door)(ty(F)), [`host_ret`](#host_ret)(F), N is rt(F), and E is gd(ty(F));
2. if all of:
   - F [is asked in its frame](js-walk-language.rofl.md#framed) W and some job;
   - [`binds`](js-walk.rofl.md#binds)(F);
   - [`typed_door`](#typed_door)(ty(F));
   - N is fm(F, W);
   - E is gd(ty(F));
3. if all of:
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) some job;
   - [`binds`](js-walk.rofl.md#binds)(F);
   - [`typed_door`](#typed_door)(ty(F));
   - N is fm(F, `loose`);
   - E is gd(ty(F));
4. if all of:
   - F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and E;
   - [`free`](js-named-calls.rofl.md#free)(E);
   - [`host_ret`](#host_ret)(F);
   - N is gu(ty(F)).

<a id="inner"></a>A node is asked within `none` and gd(ty(F)) if all of:
  - [`framy`](#framy)(it);
  - ret(F) [comes from the call](#from_call) it;
  - [`typed_door`](#typed_door)(ty(F)).

<a id="typed_door"></a>`typed_door`(ty(F)) if [`host_ret`](#host_ret)(F) and gu(ty(F)) [hands on](js-named-calls.rofl.md#jobs) some job.

`at_door`(gd(U), U, U) if [`typed_door`](#typed_door)(U).

Gd(U) holds work if [`typed_door`](#typed_door)(U) and gu(U) [holds work](js-named-calls.rofl.md#full).

`j_lit`(gd(U), gu(U)) if [`typed_door`](#typed_door)(U) and gu(U) [holds work](js-named-calls.rofl.md#full).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`typed_door`](#typed_door)(U);
   - N is gu(U);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless E [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - E [makes an object of](js-jsx.rofl.md#new) a class CD;
   - T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`typed_door`](#typed_door)(U);
   - [`host_like`](#host_like)(CD);
   - N is gu(U);
3. if all of:
   - [`fn_came`](js-walk-questions.rofl.md#fn_came)(E, T);
   - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
   - [`typed_door`](#typed_door)(U);
   - N is gu(U).

`class_door`(CD, T, U) if all of:
  - [`class_at`](js-walk-questions.rofl.md#class_at)(CD, T);
  - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
  - [`typed_door`](#typed_door)(U);
  - [`host_like`](#host_like)(CD).

`open_h`(O, gu(U)) if all of:
  - [`open_h`](js-walk-questions.rofl.md#open_h)(O, T);
  - a job T [holds the door](js-walk-questions.rofl.md#doors_in) U;
  - [`typed_door`](#typed_door)(U).

<a id="new_back"></a>`new_back`(F, E) either:

1. if [`from_new`](#from_new)(ret(F), E), unless [`host_ret`](#host_ret)(F);
2. if all of:
   - [`from_new`](#from_new)(ret(F), E);
   - [`host_ret`](#host_ret)(F);
   - unless [`own_new`](js-api-effects.rofl.md#own_new)(E) in the walk.

`own_new`(E), in the walk if [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow, unless [`host_like`](#host_like)(CD).

<a id="host_like"></a>`host_like`(CD) either:

1. if [`host_class`](js-walk.rofl.md#host_class)(CD);
2. if CD [is said to stand on](js-walk-derived.rofl.md#above_said) a class X and [`implements`](#implements)(X, something);
3. if all of:
   - a class B [is said to stand on](js-walk-derived.rofl.md#above_said) CD;
   - [`new_of`](js-callgraph.rofl.md#new_of)(N, B) in the flow;
   - [`cast_of`](#cast_of)(N).

<a id="cast_of"></a>`cast_of`(N) either:

1. if [`cast`](js-callgraph.rofl.md#cast)(E) and [`passes`](js-fields.rofl.md#passes)(E, N) in the value;
2. if [`cast_of`](#cast_of)(E) and [`passes`](js-fields.rofl.md#passes)(E, N) in the value.

<a id="host_ret"></a>`host_ret`(F) if all of:
  - [`names_type`](js-callgraph.rofl.md#names_type)(F, Name) in the walk;
  - [`of_dom`](#of_dom)(Name);
  - F [is a function](js-text.rofl.md#is_fn);
  - unless [`says_else`](#says_else)(F).

<a id="says_else"></a>`says_else`(F) either:

1. if all of:
   - [`in_ret_type`](#in_ret_type)(F, N);
   - [`oxc_k`](#oxc_k)(N, K);
   - unless [`host_word`](#host_word)(K);
2. if all of:
   - [`names_type`](js-callgraph.rofl.md#names_type)(F, Name) in the walk;
   - Name differs from "Promise";
   - unless [`of_dom`](#of_dom)(Name);
3. if all of:
   - [`names_type`](js-callgraph.rofl.md#names_type)(F, Name) in the walk;
   - [`at`](#at)(F, File, something);
   - some node [declares the type](js-callgraph.rofl.md#type_decl) Name in File;
4. if all of:
   - [`names_type`](js-callgraph.rofl.md#names_type)(F, Name) in the walk;
   - [`at`](#at)(F, File, something);
   - Name [imports](js-dataflow.rofl.md#imports_name) some name at some site in File.

`names_type`(F, Name), in the walk if all of:
  - [`in_ret_type`](#in_ret_type)(F, N);
  - [`ref`](#ref)(N, Name) in the type;
  - [`oxc_k`](#oxc_k)(N, `identifier_reference`).

<a id="in_ret_type"></a>`in_ret_type`(F, T) if F [is a function](js-text.rofl.md#is_fn) and [`declared`](js-callgraph.rofl.md#declared)(F, T) in the value.

`in_ret_type`(F, N) if [`in_ret_type`](#in_ret_type)(F, T) and [`oxc_c`](#oxc_c)(T, something, something, N).

<a id="of_dom"></a>`of_dom`(Name) if [`host_type_member`](#host_type_member)(something, Name, something).

`host_word` includes `tsunion_type`, `tstype_reference`, `tstype_parameter_instantiation`, `identifier_reference`, `tsnull_keyword`, `tsundefined_keyword`, `tsvoid_keyword`.

Declared as facts:

- <a id="host_word"></a>`host_word` — rows in this file

> `append(parent, ...children)` that gives back `children[0]`: each call its own argument

`gives_back`(F, I) if ret(F) [is filled from](js-walk-language.rofl.md#src) a node E and [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, I) in the walk.

`rest_at`(E, F, I), in the walk if all of:
  - [`elof_at`](js-text.rofl.md#elof_at)(E, K);
  - a node E [reads a key of](js-structure.rofl.md#object_of) a node U;
  - [`rest`](js-text.rofl.md#rest)(U, F, P);
  - I is P + K.

`gives_self`(F) if ret(F) [is filled from](js-walk-language.rofl.md#src) a node T and T [is the this of](js-text.rofl.md#this_of) F.

> what such a source is: a field of `this`, a run of a field of `this`, a parameter, another call, or a thing by itself

<a id="from_field"></a>`from_field`(P, K) if a place P [is filled from](js-walk-language.rofl.md#src) a node E and [`own_key`](js-dataflow.rofl.md#own_key)(something, E, K) in the walk.

<a id="from_run"></a>`from_run`(P, K) if all of:
  - a place P [is filled from](js-walk-language.rofl.md#src) a node E;
  - E [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, K) in the walk.

<a id="from_param"></a>`from_param`(N, M, I) either:

1. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, M, I);
   - M [is a member of a class](js-prototypes.rofl.md#member_fn);
   - N is key(A, K);
   - unless E [is no object](js-walk.rofl.md#no_object);
2. if all of:
   - [`ctorp`](js-text.rofl.md#ctorp)(X, K, I);
   - a class X [is built by](js-prototypes.rofl.md#ctor) M;
   - N is key(X, K).

> `constructor(name: string) { this.name = name }`: of each object its own argument, and only which string it is

<a id="text_param"></a>`text_param`(key(A, K), M, I) if all of:
  - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`param`](js-named-calls.rofl.md#param)(E, M, I);
  - M [is a member of a class](js-prototypes.rofl.md#member_fn);
  - E [is no object](js-walk.rofl.md#no_object).

<a id="from_call"></a>A place X comes from the call E either:

1. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - X is key(A, K);
   - unless [`of_own`](#of_own)(N);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - X is ret(F);
   - unless [`of_own`](#of_own)(N);
   - unless [`of_own`](#of_own)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E).

> (`return xs.reduce((a, f) => f(a), v)`: the parameter is that of a function written inside)

Ret(F) comes from the call E if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) E;
  - [`by_param`](#by_param)(E, G);
  - [`inside`](#inside)(F, G);
  - unless [`by_param`](#by_param)(E, F).

> what a function gives back may hang on its parameter: `return p.x`, `return p()`, `return p.k()`, straight or through a call

`is_param`(X, F, I), in the walk either:

1. if [`param`](js-named-calls.rofl.md#param)(X, F, I);
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

<a id="by_param"></a>`by_param`(E, F) either:

1. if an invocation E [runs the parameter](js-walk-closures.rofl.md#inner_call) of F at some index;
2. if all of:
   - an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk;
3. if a node E [reads the key](js-bundles.rofl.md#mem) of a node X some key and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

<a id="via"></a>`via`(F, I, Y) either:

1. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`is_param`](js-dataflow.rofl.md#is_param)(N, F, I) in the walk;
   - Y is `run`;
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
   - K [is asked for](js-jsx.rofl.md#known);
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - Y is call(K);
3. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`of_param_k`](#of_param_k)(E, something, K, F, I);
   - Y is read(K).

<a id="of_param_k"></a>`of_param_k`(E, X, K, F, I) if all of:
  - a node E [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - K [is asked for](js-jsx.rofl.md#known);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> `pick(xs) { return xs[Math.floor(rnd() * xs.length)] }`: one of the list this very call was handed

`via`(F, I, N) either:

1. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`drawn_from`](#drawn_from)(E, F, I);
   - N is read(`each`);
   - unless [`elof_at`](js-text.rofl.md#elof_at)(E, something);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`drawn_from`](#drawn_from)(E, F, I);
   - [`elof_at`](js-text.rofl.md#elof_at)(E, K);
   - N is read(nth(K)).

> `return fs[0]()`: one of the list is run

`via`(F, I, X) either:

1. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`drawn_from`](#drawn_from)(N, F, I);
   - [`elof_at`](js-text.rofl.md#elof_at)(N, K);
   - X is call(nth(K));
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`drawn_from`](#drawn_from)(N, F, I);
   - X is call(`each`);
   - unless [`elof_at`](js-text.rofl.md#elof_at)(N, something).

<a id="drawn_from"></a>`drawn_from`(E, F, I) if all of:
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - a node E [is an element of](js-text.rofl.md#elof) a node X;
  - unless [`by_a_name`](js-named-calls.rofl.md#by_a_name)(E);
  - unless [`has_name`](#has_name)(E).

> (`o[Flags.RAW]` is a member by its name, however the name is written)

<a id="has_name"></a>`has_name`(E) if all of:
  - a node E [is an element of](js-text.rofl.md#elof) some node;
  - E [selects](js-dataflow.rofl.md#selects) K;
  - `string` is type_of(K).

`via`(F, I, W) if all of:
  - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
  - [`via`](#via)(G, L, W);
  - E [gets](js-jsx.rofl.md#arg) at an index L a node X;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> the same where the method hands `this` on: `return reader.readObservable(this)`

<a id="own_via"></a>`own_via`(M, W) if all of:
  - ret(M) [is filled from](js-walk-language.rofl.md#src) a node E;
  - [`runs`](js-callgraph.rofl.md#runs)(E, G) in the walk;
  - [`via`](#via)(G, L, W);
  - E [gets](js-jsx.rofl.md#arg) at an index L a node T;
  - T [is the this of](js-text.rofl.md#this_of) M.

> the same where it is a method of what a field of `this` holds: `return this.inner.path()`, `return this.inner.size`

<a id="own_thru"></a>`own_thru`(M, K, Y) either:

1. if all of:
   - ret(M) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - K2 [is asked for](js-jsx.rofl.md#known);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is call(K2);
   - unless [`from_keeper`](js-walk-lists.rofl.md#from_keeper)(E, something, something, something);
2. if all of:
   - ret(M) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [reads the key](js-bundles.rofl.md#mem) of a node X a key K2;
   - K2 [is asked for](js-jsx.rofl.md#known);
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, X, K) in the walk;
   - Y is read(K2);
   - unless [`own_in`](js-walk-lists.rofl.md#own_in)(something, E, something, something).

<a id="thru"></a>`thru`(E) either:

1. if a node E [reads the key](js-bundles.rofl.md#mem) of a node X some key and [`own_key`](js-dataflow.rofl.md#own_key)(something, X, something) in the walk;
2. if an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N and [`thru`](#thru)(N).

<a id="from_new"></a>`from_new`(P, E) if a place P [is filled from](js-walk-language.rofl.md#src) a node E and [`new_at`](js-jsx.rofl.md#new_at)(E).

`from_else`(N, E) either:

1. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - N is key(A, K);
   - unless E [is the value of](js-bundles.rofl.md#takes) some node;
   - unless E [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`new_at`](js-jsx.rofl.md#new_at)(E);
   - unless E [is the this of](js-text.rofl.md#this_of) some function;
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - N is ret(F);
   - unless E [is the value of](js-bundles.rofl.md#takes) some node;
   - unless E [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`new_at`](js-jsx.rofl.md#new_at)(E);
   - unless E [is the this of](js-text.rofl.md#this_of) some function;
   - unless [`of_own`](#of_own)(E);
   - unless [`of_param`](#of_param)(E);
   - unless [`by_param`](#by_param)(E, something);
   - unless [`thru`](#thru)(E);
   - unless [`rest_at`](js-dataflow.rofl.md#rest_at)(E, F, something) in the walk;
   - unless [`by_key`](js-named-calls.rofl.md#by_key)(E);
   - unless [`drawn_from`](#drawn_from)(E, F, something);
3. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - G differs from F;
   - N is ret(F);
   - unless [`brought_by`](js-walk-promises.rofl.md#brought_by)(E);
4. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, G, something);
   - N is key(A, K);
   - unless G [is a member of a class](js-prototypes.rofl.md#member_fn);
5. if all of:
   - key(A, K) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [is no object](js-walk.rofl.md#no_object);
   - N is key(A, K);
   - unless [`of_param`](#of_param)(E);
6. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - E [is no object](js-walk.rofl.md#no_object);
   - N is ret(F);
   - unless [`param`](js-named-calls.rofl.md#param)(E, F, something).

<a id="of_param"></a>`of_param`(E) if [`param`](js-named-calls.rofl.md#param)(E, something, something).

<a id="of_own"></a>`of_own`(N) if [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk.

> a function whose result or whose writes depend on the object it is run on

`bound`(F) either:

1. if [`from_field`](#from_field)(ret(F), something);
2. if [`from_run`](#from_run)(ret(F), something);
3. if [`from_param`](#from_param)(something, F, something);
4. if [`text_param`](#text_param)(something, F, something);
5. if [`own_via`](#own_via)(F, something);
6. if [`own_thru`](#own_thru)(F, something, something).

> THE RESULT: what does not depend on the object goes to the source at once

An invocation C is asked of its result J either:

1. if all of:
   - C [is asked](js-bundles.rofl.md#does) J;
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`under_key`](js-text.rofl.md#under_key)(C, something);
   - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(C);
   - unless [`of_tree`](js-walk-copies.rofl.md#of_tree)(C);
2. if C [is asked](js-bundles.rofl.md#does) J and [`reads`](#reads)(C).

<a id="reads"></a>`reads`(N) if all of:
  - [`settled`](js-jsx.rofl.md#settled)(N, F);
  - F [is a getter](js-named-calls.rofl.md#getter);
  - [`a_mem`](#a_mem)(N).

<a id="a_mem"></a>`a_mem`(N) if a node N [reads the key](js-bundles.rofl.md#mem) of some node some key.

A node is asked a job J if all of:
  - a node C [is asked](js-bundles.rofl.md#does) J;
  - [`back_to`](#back_to)(C, it);
  - unless [`put_back`](js-taint-checks.rofl.md#put_back)(C, it) in the walk;
  - unless [`class_by_call`](js-walk-derived.rofl.md#class_by_call)(C).

> (of a string only which one it is, and each call its own argument too)
> (which job wants the text is one row, whatever is asked of it)

A node is asked what(X) if [`text_for`](#text_for)(it, T) and [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X).

<a id="text_for"></a>`text_for`(X, T) if all of:
  - [`gives_text`](#gives_text)(F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - C [is asked](js-bundles.rofl.md#does) a job T.

<a id="gives_text"></a>`gives_text`(F, I) either:

1. if [`gives_back`](js-walk-copies.rofl.md#gives_back)(F, I) and a node F [is a plain value](js-walk.rofl.md#prim_at);
2. if all of:
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
   - [`param`](js-named-calls.rofl.md#param)(E, F, I);
   - E [is no object](js-walk.rofl.md#no_object).

> `o[k] = revive(o[k])`: what revive hands back of its argument lay there already, so it is not asked of every object revive is given

`put_back`(C, Z), in the walk if all of:
  - [`assign`](#assign)(S, L, C);
  - an invocation C [gets](js-jsx.rofl.md#arg) at some index a node Z;
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - Z [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - Z [reads a key of](js-structure.rofl.md#object_of) a node Y;
  - X [is the value of](js-bundles.rofl.md#takes) a node D;
  - Y [is the value of](js-bundles.rofl.md#takes) D.

A job hands on a job J if all of:
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`ret_tok`](#ret_tok)(F, it);
  - unless a node F [is a plain value](js-walk.rofl.md#prim_at);
  - unless [`copy_call`](js-walk-copies.rofl.md#copy_call)(C, F);
  - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C);
  - unless [`named_call`](js-walk-derived.rofl.md#named_call)(C, F, something).

Rt(F) hands on what(X) if [`prim_from`](#prim_from)(F, T) and [`asks_what`](js-walk-values.rofl.md#asks_what)(T, X).

<a id="prim_from"></a>`prim_from`(F, T) either:

1. if all of:
   - a node F [is a plain value](js-walk.rofl.md#prim_at);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - an invocation C [is asked of its result](js-jsx.rofl.md#result) T;
2. if all of:
   - a node F [is a plain value](js-walk.rofl.md#prim_at);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - a node C [is asked within](#inner) some frame and T;
3. if a node F [is a plain value](js-walk.rofl.md#prim_at) and F [is asked with no call at hand](js-walk-closures.rofl.md#loose) T.

A job hands on a job J if all of:
  - a node F [is asked with no call at hand](js-walk-closures.rofl.md#loose) J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - [`ret_tok`](#ret_tok)(F, it);
  - unless F [is a plain value](js-walk.rofl.md#prim_at).

F hands out rt(F) if rt(F) [hands on](js-named-calls.rofl.md#jobs) some job.

A node is asked a job J if all of:
  - F [hands out](js-walk-objects.rofl.md#out) J;
  - [`from_else`](js-walk-lists.rofl.md#from_else)(ret(F), it);
  - unless [`fn_by_kind`](js-named-calls.rofl.md#fn_by_kind)(it).

> a method run on an object may make a new one: `createView() { return new View() }`
> it keeps one job, `lo(F)`: what is asked of whatever F gives back with no call at hand

<a id="made_loose"></a>A node is made with no call at hand by F if [`new_back`](#new_back)(F, it) and F [is asked with no call at hand](js-walk-closures.rofl.md#loose) some job.

A node E is asked a job N either:

1. if E [is made with no call at hand by](#made_loose) F and N is lo(F);
2. if all of:
   - E [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) N;
   - [`hung`](js-walk-closures.rofl.md#hung)(N).

`hung`(N) either:

1. if some function [is asked with no call at hand](js-walk-closures.rofl.md#loose) run_on(O, C) and N is run_on(O, C);
2. if some function [is asked with no call at hand](js-walk-closures.rofl.md#loose) own(O, C) and N is own(O, C).

Lo(F) hands on a job J if all of:
  - some node [is made with no call at hand by](#made_loose) F;
  - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) J;
  - [`free`](js-named-calls.rofl.md#free)(J).

Lo(F) is a door if some node [is made with no call at hand by](#made_loose) F.

`free`(N) either:

1. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) at(K, T);
   - N is at(K, T);
2. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) back(T);
   - N is back(T);
3. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) put(K, V);
   - N is put(K, V);
4. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) hrun(M, I);
   - N is hrun(M, I);
5. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) wait(A);
   - N is wait(A);
6. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) run(C);
   - N is run(C);
7. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) what(A);
   - N is what(A);
8. if all of:
   - some node [is made with no call at hand by](#made_loose) F;
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) els(T);
   - N is els(T).

> a call whose result a function gives back, and the call that function was run by: the frame
> the frame matters only to a function handed on by that call: it may take things from the function around it

<a id="framy"></a>`framy`(E) if an invocation E [gets](js-jsx.rofl.md#arg) at some index a node B and B [is a function](js-text.rofl.md#is_fn).

A node E is asked within a frame C and J either:

1. if all of:
   - [`framy`](#framy)(E);
   - ret(F) [comes from the call](#from_call) E;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - C [is asked of its result](js-jsx.rofl.md#result) J;
   - unless [`host_ret`](#host_ret)(F);
   - unless [`other_way`](js-named-calls.rofl.md#other_way)(C, E);
2. if all of:
   - [`framy`](#framy)(E);
   - ret(F) [comes from the call](#from_call) E;
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - C [is asked within](#inner) some frame and J;
   - unless [`host_ret`](#host_ret)(F);
   - unless [`other_way`](js-named-calls.rofl.md#other_way)(C, E).

<a id="tail"></a>`tail`(F, E) if ret(F) [comes from the call](#from_call) E, unless [`framy`](#framy)(E).

<a id="handed"></a>`handed`(F, rt(F)) if [`tail`](#tail)(F, something) and rt(F) [hands on](js-named-calls.rofl.md#jobs) some job.

A node E is asked within a frame N and J either:

1. if [`handed`](#handed)(F, J), [`tail`](#tail)(F, E), and N is `none`;
2. if all of:
   - F [is asked with no call at hand](js-walk-closures.rofl.md#loose) J;
   - ret(F) [comes from the call](#from_call) E;
   - [`framy`](#framy)(E);
   - N is `none`;
   - unless [`host_ret`](#host_ret)(F);
3. if all of:
   - F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and J;
   - ret(F) [comes from the call](#from_call) E;
   - N is `none`;
   - unless [`host_ret`](#host_ret)(F).

A job hands on a job J if all of:
  - a node C [is asked within](#inner) some frame and J;
  - [`free`](js-named-calls.rofl.md#free)(J);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`ret_tok`](#ret_tok)(F, it);
  - unless a node F [is a plain value](js-walk.rofl.md#prim_at);
  - unless [`copy_call`](js-walk-copies.rofl.md#copy_call)(C, F);
  - unless [`by_path`](js-walk-paths.rofl.md#by_path)(C);
  - unless [`named_call`](js-walk-derived.rofl.md#named_call)(C, F, something).

F hands out a job J if F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and J, unless [`host_ret`](#host_ret)(F).

A node is asked a job J if F [is asked in its frame](js-walk-language.rofl.md#framed) some frame and J, and [`new_back`](#new_back)(F, it).

