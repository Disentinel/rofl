---
world: js-types
books: ast_oxc, code, flow, main, tree, type, typed, value, walk
default: typed
---

# js-types

> js-types.rofl — WHICH METHODS A RECEIVER'S TYPE ALLOWS. TypeScript's declaration says what a receiver may be, and
> a call on it may run that member of every class the type stands for: the class itself and every class below it, an
> interface's implementations and theirs, each by its own method or the nearest one it inherits. The declared type
> of a place is `declared[flow]` of js-callgraph.rofl (section 9); this file carries its type arguments
> (`Box<Store>`, `Map<string, Base>`, `Sub[]`) to what hands one back (a method whose return is a type parameter of
> its class, `Map.get`, an element of a `for ... of`), reads a union part by part and narrows it by `instanceof`
> and by a guard that says `x is T`. A call TypeScript allows on anything (`any`) is said unknown, not guessed.
> 
>   below[typed](T, K)          K is the type T or a class or interface below it (extends, implements)
>   impl[typed](K, Key, M)      the method M a value of class K runs for Key: its own or the nearest inherited
>   targ[typed](E, I, T)        the I-th type argument of what E is declared as names the corpus type T
>   place[typed](E, Y)          E is of the type written at Y, its arguments with it
>   dispatch[typed](C, M)       the type of its receiver lets the call C run M. It is no answer to what C runs:
>                               that goes by the objects the walk finds, and where none came C is unknown_call[code]
>   owner_call[typed](C, Q)     the call C may run the method Q, said "Type.method" (also callers[code](Q, C, _))
>   unknown_call[typed](C, any) the receiver of C is declared `any`: no type says what runs

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global_prototype"></a>A name Name has the prototype P (`lib_global_prototype(Name, P)`)
- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-bundles, in the walk: [mem](js-bundles.rofl.md#mem)
- from js-callgraph, in the code: [alias_body](js-callgraph.rofl.md#alias_body), [alias_other](js-callgraph.rofl.md#alias_other), [arg_type](js-callgraph.rofl.md#arg_type), [cast](js-callgraph.rofl.md#cast), [export_fn_ret](js-callgraph.rofl.md#export_fn_ret), [fn_node](js-callgraph.rofl.md#fn_node), [fn_ret_at](js-callgraph.rofl.md#fn_ret_at), [imported_call](js-callgraph.rofl.md#imported_call), [inferred_init](js-callgraph.rofl.md#inferred_init), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [peel](js-callgraph.rofl.md#peel), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call), [type_at](js-callgraph.rofl.md#type_at), [type_decl](js-callgraph.rofl.md#type_decl), [type_name_at](js-callgraph.rofl.md#type_name_at), [type_word_at](js-callgraph.rofl.md#type_word_at), [union_parts](js-callgraph.rofl.md#union_parts)
- from js-callgraph, in the flow: [any_key](js-callgraph.rofl.md#any_key), [declared](js-callgraph.rofl.md#declared), [declared_call](js-callgraph.rofl.md#declared_call), [declared_lib](js-callgraph.rofl.md#declared_lib), [field_init](js-callgraph.rofl.md#field_init), [member_call](js-callgraph.rofl.md#member_call), [member_type_at](js-callgraph.rofl.md#member_type_at), [method_ret_at](js-callgraph.rofl.md#method_ret_at), [names_lib](js-callgraph.rofl.md#names_lib), [names_type](js-callgraph.rofl.md#names_type), [type_base](js-callgraph.rofl.md#type_base), [type_owner](js-callgraph.rofl.md#type_owner)
- from js-concurrency, in the task: [own_method](js-concurrency.rofl.md#own_method)
- from js-dataflow, in the code: [binder_at_top](js-dataflow.rofl.md#binder_at_top), [binder_read](js-dataflow.rofl.md#binder_read), [binds_name](js-dataflow.rofl.md#binds_name), [computed_key](js-dataflow.rofl.md#computed_key), [declarator_id](js-dataflow.rofl.md#declarator_id), [ident_in](js-dataflow.rofl.md#ident_in), [imports_name](js-dataflow.rofl.md#imports_name), [obj_lit](js-dataflow.rofl.md#obj_lit), [obj_method](js-dataflow.rofl.md#obj_method), [pat_local](js-dataflow.rofl.md#pat_local), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl), [top_read](js-dataflow.rofl.md#top_read), [var_decl](js-dataflow.rofl.md#var_decl)
- from js-dataflow, in the flow: [any_value](js-dataflow.rofl.md#any_value), [arg_at](js-dataflow.rofl.md#arg_at), [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [field_of](js-dataflow.rofl.md#field_of), [member_node_v](js-dataflow.rofl.md#member_node_v), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [super_of](js-dataflow.rofl.md#super_of)
- from js-errors, in the error: [written_in](js-errors.rofl.md#written_in)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [new](js-jsx.rofl.md#new)
- from js-libraries, in the walk: [jobs](js-libraries.rofl.md#jobs)
- from js-modules, in the code: [module_target](js-modules.rofl.md#module_target)
- from js-named-calls, in the walk: [bound](js-named-calls.rofl.md#bound), [param](js-named-calls.rofl.md#param), [part_at](js-named-calls.rofl.md#part_at)
- from js-structure, in the code: [arg_node](js-structure.rofl.md#arg_node), [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint-checks, in the taint: [place](js-taint-checks.rofl.md#place)
- from js-text, in the walk: [ret](js-text.rofl.md#ret)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds), [getkey](js-walk.rofl.md#getkey), [prim_at](js-walk.rofl.md#prim_at)
- from js-walk-language, in the walk: [kept](js-walk-language.rofl.md#kept)
- from js-walk-objects, in the walk: [above](js-walk-objects.rofl.md#above), [class_of](js-walk-objects.rofl.md#class_of), [meets](js-walk-objects.rofl.md#meets)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the main:
  - <a id="lib_callback_arg"></a>`lib_callback_arg`
  - <a id="lib_returns_arg"></a>`lib_returns_arg`
  - <a id="lib_returns_same"></a>`lib_returns_same`
  - <a id="ox_fn_node"></a>`ox_fn_node`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="ambient"></a>`ambient`
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="executes_if"></a>`executes_if`
  - <a id="implements"></a>`implements`
  - <a id="iterates"></a>`iterates`
  - <a id="key"></a>`key`
  - <a id="private"></a>`private`
  - <a id="ref"></a>`ref`
  - <a id="static"></a>`static`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |
| a member access | a node [`member_node_v`](js-dataflow.rofl.md#member_node_v) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- A node stands on the type T if [`alias_part`](#alias_part)(it, T).

`imports` lists:

| book | book |
|---|---|
| `typed` | `flow` |
| `typed` | `code` |
| `typed` | `value` |
| `typed` | `type` |
| `typed` | `tree` |
| `typed` | `main` |
| `typed` | `execution` |
| `typed` | `ast_oxc` |
| `code` | `typed` |
| `flow` | `typed` |
| `main` | `typed` |

> WHAT A TYPE STANDS FOR: itself and every type below it; a class's `implements` names its interfaces

In the code:

`type_at`(H, H) if [`implements`](#implements)(something, H).

In the typed:

<a id="sub_type"></a>`sub_type`(K, T) either:

1. if a node K [stands on the type](js-callgraph.rofl.md#type_base) T, unless [`alias_other`](js-callgraph.rofl.md#alias_other)(K);
2. if [`implements`](#implements)(K, H) and a node H [names the type](js-callgraph.rofl.md#names_type) T.

<a id="below"></a>`below`(T, N) either:

1. if a type T [owns members declared as types](js-callgraph.rofl.md#type_owner) and N is T;
2. if [`below`](#below)(T, B) and [`sub_type`](#sub_type)(N, B).

> the method a value of class K runs for Key: its own, or the nearest a base class has

`own_method`(K, Key, M), in the typed if all of:
  - a class K [has the method](js-dataflow.rofl.md#class_method_of) M;
  - [`key`](#key)(M, Key);
  - unless [`static`](#static)(M);
  - unless [`private`](#private)(M);
  - unless [`ambient`](#ambient)(M).

<a id="impl"></a>`impl`(K, Key, M) either:

1. if [`own_method`](js-concurrency.rofl.md#own_method)(K, Key, M) in the typed;
2. if all of:
   - K [is a class](js-dataflow.rofl.md#class_like);
   - [the super](js-dataflow.rofl.md#super_of) of K is a class B;
   - [`impl`](#impl)(B, Key, M);
   - unless [`owns_key`](#owns_key)(K, Key).

<a id="owns_key"></a>`owns_key`(K, Key) if [`own_method`](js-concurrency.rofl.md#own_method)(K, Key, something) in the typed.

> what a guard says and what bounds a type parameter are written types too

In the code:

`type_word_at`(Y) if [`guard_type`](#guard_type)(something, Y).

> a union by a name, `type Expr = Key | Not`: each part is one of the types it stands for, and what a part has may be read

In the typed:

<a id="alias_part"></a>`alias_part`(X, T) if all of:
  - [`alias_other`](js-callgraph.rofl.md#alias_other)(X);
  - [`assign`](#assign)(X, X, U) in the type;
  - [`union_parts`](js-callgraph.rofl.md#union_parts)(U);
  - [`peel`](js-callgraph.rofl.md#peel)(U, Y);
  - a node Y [names the type](js-callgraph.rofl.md#names_type) T.

`sub_type`(T, X) if [`alias_part`](#alias_part)(X, T).

In the flow:

> a type parameter is what bounds it (`T extends IDisposable`), in the declaration that writes the parameter

A node names the type T if all of:
  - it [names a type](js-callgraph.rofl.md#type_name_at) Name in File;
  - [`bounded`](#bounded)(Name, File, S, U);
  - [`inside`](#inside)(S, it);
  - [`peel`](js-callgraph.rofl.md#peel)(U, B);
  - a node B [names the type](js-callgraph.rofl.md#names_type) T.

In the typed:

<a id="bounded"></a>`bounded`(Name, File, S, U) if all of:
  - [`bound`](js-named-calls.rofl.md#bound)(P, U) in the type;
  - [`parent`](#parent)(P, I);
  - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
  - [`at`](#at)(P, File, something);
  - [`oxc_c`](#oxc_c)(D, `params`, something, P);
  - [`oxc_c`](#oxc_c)(S, `type_parameters`, 0, D).

In the code:

`type_word_at`(U) if [`bound`](js-named-calls.rofl.md#bound)(something, U) in the type.

> `A & B` is both

In the flow:

A node names the type T if all of:
  - [`type_at`](js-callgraph.rofl.md#type_at)(it, X);
  - [`oxc_k`](#oxc_k)(X, `tsintersection_type`);
  - [`nth`](#nth)(X, something, Y);
  - a node Y [names the type](js-callgraph.rofl.md#names_type) T.

In the code:

`type_word_at`(Y) if all of:
  - [`type_word_at`](js-callgraph.rofl.md#type_word_at)(X);
  - [`oxc_k`](#oxc_k)(X, `tsintersection_type`);
  - [`nth`](#nth)(X, something, Y).

> WHERE THE TYPE OF A VALUE IS WRITTEN: the place of the annotation, so that its arguments (`Box<Store>`,
> `Map<string, Base[]>`) go with it to what hands one back

In the typed:

`place`(U, Y), in the typed either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`param`](js-named-calls.rofl.md#param)(F, J, X) in the value;
   - [`type_at`](js-callgraph.rofl.md#type_at)(X, Y);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) X;
   - [`type_at`](js-callgraph.rofl.md#type_at)(X, Y);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D.

> a name another module exports, by its annotation or its initialiser

`place`(E, Y), in the typed either:

1. if all of:
   - [`imported_const`](#imported_const)(E, D);
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) X;
   - [`type_at`](js-callgraph.rofl.md#type_at)(X, Y);
2. if all of:
   - [`imported_const`](#imported_const)(E, D);
   - [`inferred_init`](js-callgraph.rofl.md#inferred_init)(D, X);
   - [`place`](js-taint-checks.rofl.md#place)(X, Y) in the typed.

In the flow:

A node is declared of the type T if all of:
  - [`imported_const`](#imported_const)(it, D);
  - [`inferred_init`](js-callgraph.rofl.md#inferred_init)(D, X);
  - a node X [is declared of the type](js-callgraph.rofl.md#declared) T.

In the typed:

<a id="imported_const"></a>`imported_const`(E, D) if all of:
  - a node E [is read at the top of](js-dataflow.rofl.md#top_read) Name and File;
  - Name [imports](js-dataflow.rofl.md#imports_name) Orig at a site I in File;
  - I [means the file](js-modules.rofl.md#module_target) Target;
  - D [introduces](js-dataflow.rofl.md#binds_name) Orig in Target;
  - D [is at the top](js-dataflow.rofl.md#binder_at_top);
  - D [is a variable](js-dataflow.rofl.md#var_decl).

`place`(E, Y), in the typed either:

1. if all of:
   - [`inferred_init`](js-callgraph.rofl.md#inferred_init)(D, X);
   - [`place`](js-taint-checks.rofl.md#place)(X, Y) in the typed;
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
2. if [`cast`](js-callgraph.rofl.md#cast)(E) and [`type_at`](js-callgraph.rofl.md#type_at)(E, Y);
3. if all of:
   - [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
   - [`place`](js-taint-checks.rofl.md#place)(X, Y) in the typed;
   - unless [`cast`](js-callgraph.rofl.md#cast)(E);
4. if all of:
   - [`construct`](#construct)(E);
   - a node E [has the type argument](js-callgraph.rofl.md#arg_type) at some index some node;
   - Y is E;
5. if [`reads_at`](#reads_at)(E, something, S) and [`stated`](#stated)(S, Y);
6. if [`calls_at`](#calls_at)(E, something, S) and [`stated`](#stated)(S, Y);
7. if [`fn_ret_at`](js-callgraph.rofl.md#fn_ret_at)(E, F) and [`type_at`](js-callgraph.rofl.md#type_at)(F, Y);
8. if all of:
   - [`imported_call`](js-callgraph.rofl.md#imported_call)(E, Orig, Target);
   - [`export_fn_ret`](js-callgraph.rofl.md#export_fn_ret)(Target, Orig, F);
   - [`type_at`](js-callgraph.rofl.md#type_at)(F, Y);
9. if all of:
   - [`place`](js-taint-checks.rofl.md#place)(E, X) in the typed;
   - a node X [names the type](js-callgraph.rofl.md#names_type) Z;
   - [`alias_body`](js-callgraph.rofl.md#alias_body)(Z, Y).

<a id="stated"></a>`stated`(S, Y) either:

1. if [`declared`](js-callgraph.rofl.md#declared)(S, U) in the value and [`peel`](js-callgraph.rofl.md#peel)(U, Y);
2. if [`declared`](js-callgraph.rofl.md#declared)(S, U) in the type and [`peel`](js-callgraph.rofl.md#peel)(U, Y).

> the member of a type, its own or a base's, where it is declared: read (`c.items`) and called (`c.get()`)

<a id="up"></a>`up`(T, N) either:

1. if a type T [owns members declared as types](js-callgraph.rofl.md#type_owner) and N is T;
2. if [`up`](#up)(T, B) and a node B [stands on the type](js-callgraph.rofl.md#type_base) N.

<a id="reads_at"></a>`reads_at`(a [member access](js-dataflow.rofl.md#member_node_v) N, H, S) if all of:
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is declared of the type](js-callgraph.rofl.md#declared) T;
  - N [selects](js-dataflow.rofl.md#selects) Key;
  - [`up`](#up)(T, H);
  - [`member_type_at`](js-callgraph.rofl.md#member_type_at)(H, Key, S).

<a id="calls_at"></a>`calls_at`(C, H, S) if all of:
  - an invocation C [calls a declared member](js-callgraph.rofl.md#declared_call) of a node T Key;
  - [`up`](#up)(T, H);
  - [`method_ret_at`](js-callgraph.rofl.md#method_ret_at)(H, Key, S).

> a field declared by its initialiser alone

`place`(N, Y), in the typed if [`reads_field`](#reads_field)(N, V) and [`place`](js-taint-checks.rofl.md#place)(V, Y) in the typed.

<a id="reads_field"></a>`reads_field`(a [member access](js-dataflow.rofl.md#member_node_v) N, V) if all of:
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is declared of the type](js-callgraph.rofl.md#declared) T;
  - [`up`](#up)(T, H);
  - N [selects](js-dataflow.rofl.md#selects) Key;
  - [`field_init`](js-callgraph.rofl.md#field_init)(H, Key, V).

> WHAT HANDS AN ARGUMENT BACK: a member whose type is a type parameter of its class (`get(): T` of `Box<T>`), a
> library member that returns one (lib_returns_arg: `Map.get`, `Array.pop`), an element (`xs[0]`, `for ... of`), what
> is awaited, and the parameter of a function the library hands one to (`xs.map((x) => ..)`)

<a id="param_named"></a>`param_named`(H, S, I) if all of:
  - [`stated`](#stated)(S, Y);
  - [`passes`](js-fields.rofl.md#passes)(Y, N) in the type;
  - [`ref`](#ref)(N, Name) in the type;
  - [`in_type`](#in_type)(H, S);
  - [`param`](js-named-calls.rofl.md#param)(H, I, P) in the type;
  - [`parent`](#parent)(P, PI);
  - [`binds`](js-walk.rofl.md#binds)(PI, Name) in the type.

<a id="in_type"></a>`in_type`(H, S) either:

1. if [`method_ret_at`](js-callgraph.rofl.md#method_ret_at)(H, something, S);
2. if [`member_type_at`](js-callgraph.rofl.md#member_type_at)(H, something, S).

<a id="arg_of"></a>`arg_of`(E, I, Z) if all of:
  - [`place`](js-taint-checks.rofl.md#place)(E, Y) in the typed;
  - a node Y [has the type argument](js-callgraph.rofl.md#arg_type) at an index I a node X;
  - [`peel`](js-callgraph.rofl.md#peel)(X, Z).

`place`(C, Z), in the typed either:

1. if all of:
   - [`calls_at`](#calls_at)(C, H, S);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R some key;
   - [`param_named`](#param_named)(H, S, I);
   - [`arg_of`](#arg_of)(R, I, Z);
2. if all of:
   - [`reads_at`](#reads_at)(C, H, S);
   - a node C [reads a key of](js-structure.rofl.md#object_of) a node R;
   - [`param_named`](#param_named)(H, S, I);
   - [`arg_of`](#arg_of)(R, I, Z).

<a id="lib_typed"></a>`lib_typed`(C, R, P, Key) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R Key and R [is declared of the library](js-callgraph.rofl.md#declared_lib) P.

<a id="lib_proto_arg"></a>`lib_proto_arg`(P, Key, I) if [`lib_returns_arg`](#lib_returns_arg)(G, Key, I) and a name G [has the prototype](#lib_global_prototype) P.

<a id="lib_proto_callback"></a>`lib_proto_callback`(P, Key, I, J, K) if [`lib_callback_arg`](#lib_callback_arg)(G, Key, I, J, K) and a name G [has the prototype](#lib_global_prototype) P.

<a id="lib_proto_same"></a>`lib_proto_same`(P, Key) if [`lib_returns_same`](#lib_returns_same)(G, Key) and a name G [has the prototype](#lib_global_prototype) P.

`place`(C, Z), in the typed if all of:
  - [`lib_typed`](#lib_typed)(C, R, P, Key);
  - [`lib_proto_arg`](#lib_proto_arg)(P, Key, I);
  - [`arg_of`](#arg_of)(R, I, Z).

`place`(C, Y), in the typed if all of:
  - [`lib_typed`](#lib_typed)(C, R, P, Key);
  - [`lib_proto_same`](#lib_proto_same)(P, Key);
  - [`place`](js-taint-checks.rofl.md#place)(R, Y) in the typed.

`place`(U, Z), in the typed if all of:
  - [`lib_typed`](#lib_typed)(C, R, P, Key);
  - [`lib_proto_callback`](#lib_proto_callback)(P, Key, I, J, K);
  - an invocation C [is handed](js-structure.rofl.md#arg_node) at an index I a node F;
  - [`bare_param`](#bare_param)(F, J, Name);
  - [`arg_of`](#arg_of)(R, K, Z);
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

<a id="bare_param"></a>`bare_param`(a [function](js-callgraph.rofl.md#fn_node) F, J, Name) if all of:
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
  - [`param`](js-named-calls.rofl.md#param)(F, J, X) in the value;
  - unless [`declared`](js-callgraph.rofl.md#declared)(X, something) in the value.

`place`(E, Z), in the typed either:

1. if all of:
   - [`iterates`](#iterates)(something, Left, X);
   - [`nth`](#nth)(Left, 0, D);
   - a node X [is declared of the library](js-callgraph.rofl.md#declared_lib) P;
   - [`lib_proto_arg`](#lib_proto_arg)(P, "", I);
   - [`arg_of`](#arg_of)(X, I, Z);
   - a node E [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - a node E [has the computed key](js-dataflow.rofl.md#computed_key) some node;
   - E [reads a key of](js-structure.rofl.md#object_of) a node O;
   - O [is declared of the library](js-callgraph.rofl.md#declared_lib) `array`;
   - [`arg_of`](#arg_of)(O, 0, Z);
3. if all of:
   - [`awaits`](#awaits)(E, X);
   - a node X [is declared of the library](js-callgraph.rofl.md#declared_lib) `promise`;
   - [`arg_of`](#arg_of)(X, 0, Z).

> an entry of a map, `for (const [k, v] of map)`

`place`(E, Z), in the typed if all of:
  - [`entry_read`](#entry_read)(X, I, E);
  - a node X [is declared of the library](js-callgraph.rofl.md#declared_lib) `map`;
  - [`arg_of`](#arg_of)(X, I, Z).

<a id="entry_read"></a>`entry_read`(X, I, E) if all of:
  - [`iterates`](#iterates)(something, Left, X);
  - [`nth`](#nth)(Left, 0, D);
  - a node D [binds the pattern](js-dataflow.rofl.md#declarator_id) P;
  - [`oxc_c`](#oxc_c)(P, `elements`, I, B);
  - D [binds in its pattern](js-dataflow.rofl.md#pat_local) Local at a node B in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) Local in File at a node E.

> a key the code computes, of a type that takes any key (`{ [k: string]: X }`, `Record<string, X>`)

`reads_at`(N, H, S) if all of:
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is declared of the type](js-callgraph.rofl.md#declared) T;
  - [`up`](#up)(T, H);
  - [`any_key`](js-callgraph.rofl.md#any_key)(H, S).

`in_type`(H, S) if [`any_key`](js-callgraph.rofl.md#any_key)(H, S).

`place`(N, Z), in the typed if all of:
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`place`](js-taint-checks.rofl.md#place)(O, Y) in the typed;
  - [`record_of`](#record_of)(Y, X);
  - [`peel`](js-callgraph.rofl.md#peel)(X, Z).

<a id="record_of"></a>`record_of`(Y, X) either:

1. if all of:
   - [`type_word_at`](js-callgraph.rofl.md#type_word_at)(Y);
   - [`callee`](js-jsx.rofl.md#callee)(Y, W) in the type;
   - [`ref`](#ref)(W, "Record") in the type;
   - a node Y [has the type argument](js-callgraph.rofl.md#arg_type) at 1 a node X;
2. if all of:
   - a node Y [names the type](js-callgraph.rofl.md#names_type) Z;
   - [`alias_body`](js-callgraph.rofl.md#alias_body)(Z, B);
   - [`record_of`](#record_of)(B, V);
   - [`names_own`](#names_own)(Z, V, K);
   - Y [has the type argument](js-callgraph.rofl.md#arg_type) at an index K a node X.

<a id="names_own"></a>`names_own`(X, V, K) if all of:
  - [`alias_body`](js-callgraph.rofl.md#alias_body)(X, B);
  - [`record_of`](#record_of)(B, V);
  - [`passes`](js-fields.rofl.md#passes)(V, N) in the type;
  - [`ref`](#ref)(N, Name) in the type;
  - [`own_param`](#own_param)(X, K, Name).

> THE SIGNATURE A CALL IS CHECKED AGAINST: the function's or method's own, or the call signature of the interface the
> callee is declared as (`onDidChange: Event<E>`). What it says of a parameter types a function handed there
> (`node.walk((child) => ..)`), and a type parameter of its own is what the call gives it, written
> (`Registry.as<IThing>(id)`) or by the argument that is of it (`store.add(x)` is of x's type)

<a id="sig_at"></a>`sig_at`(C, S) either:

1. if [`calls_at`](#calls_at)(C, something, S);
2. if [`fn_ret_at`](js-callgraph.rofl.md#fn_ret_at)(C, S);
3. if [`imported_call`](js-callgraph.rofl.md#imported_call)(C, Orig, Target) and [`export_fn_ret`](js-callgraph.rofl.md#export_fn_ret)(Target, Orig, S);
4. if [`by_iface`](#by_iface)(C, something, something, S).

<a id="by_iface"></a>`by_iface`(C, Y, H, S) if all of:
  - [`call`](#call)(C);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`place`](js-taint-checks.rofl.md#place)(N, Y) in the typed;
  - a node Y [names the type](js-callgraph.rofl.md#names_type) H;
  - [`call_sig`](#call_sig)(H, S).

<a id="call_sig"></a>`call_sig`(H, S) if all of:
  - a type H [owns members declared as types](js-callgraph.rofl.md#type_owner);
  - [`has`](js-jsx.rofl.md#has)(H, S) in the type;
  - [`oxc_k`](#oxc_k)(S, `tscall_signature_declaration`).

<a id="sig_param"></a>A node S takes the parameter at an index I a node X either:

1. if [`param`](js-named-calls.rofl.md#param)(S, I, X) in the value and [`declared`](js-callgraph.rofl.md#declared)(X, something) in the value;
2. if [`param`](js-named-calls.rofl.md#param)(S, I, X) in the type and [`declared`](js-callgraph.rofl.md#declared)(X, something) in the type.

<a id="own_param"></a>`own_param`(S, K, Name) if all of:
  - [`oxc_c`](#oxc_c)(S, `type_parameters`, 0, D);
  - [`oxc_c`](#oxc_c)(D, `params`, K, P);
  - [`parent`](#parent)(P, PI);
  - [`binds`](js-walk.rofl.md#binds)(PI, Name) in the type.

`own_param`(F, K, Name) if [`ox_fn_node`](#ox_fn_node)(F, S), S differs from F, and [`own_param`](#own_param)(S, K, Name).

<a id="says_own"></a>`says_own`(S, X, K) if all of:
  - [`own_param`](#own_param)(S, K, Name);
  - [`sig_place`](#sig_place)(S, X);
  - [`stated`](#stated)(X, Y);
  - [`passes`](js-fields.rofl.md#passes)(Y, N) in the type;
  - [`ref`](#ref)(N, Name) in the type.

<a id="says_in"></a>`says_in`(S, X, J, K) if all of:
  - [`own_param`](#own_param)(S, K, Name);
  - a node S [takes the parameter](#sig_param) at some index a node X;
  - [`stated`](#stated)(X, Y);
  - a node Y [has the type argument](js-callgraph.rofl.md#arg_type) at an index J a node V;
  - [`peel`](js-callgraph.rofl.md#peel)(V, W);
  - [`passes`](js-fields.rofl.md#passes)(W, N) in the type;
  - [`ref`](#ref)(N, Name) in the type.

<a id="sig_place"></a>`sig_place`(S, N) either:

1. if [`own_param`](#own_param)(S, something, something) and N is S;
2. if [`own_param`](#own_param)(S, something, something) and S [takes the parameter](#sig_param) at some index N;
3. if all of:
   - [`own_param`](#own_param)(S, something, something);
   - S [takes the parameter](#sig_param) at some index a node X;
   - [`fn_type_at`](#fn_type_at)(X, FT);
   - a node FT [takes the parameter](#sig_param) at some index N.

> the K-th type parameter of the function C calls, at C

<a id="given"></a>`given`(C, K, Z) either:

1. if all of:
   - [`sig_at`](#sig_at)(C, S);
   - [`own_param`](#own_param)(S, K, something);
   - a node C [has the type argument](js-callgraph.rofl.md#arg_type) at an index K a node X;
   - [`peel`](js-callgraph.rofl.md#peel)(X, Z);
2. if [`arg_says`](#arg_says)(C, K, W) and [`place`](js-taint-checks.rofl.md#place)(W, Z) in the typed;
3. if all of:
   - [`sig_at`](#sig_at)(C, S);
   - a node S [takes the parameter](#sig_param) at an index I a node X;
   - an invocation C [is handed](js-structure.rofl.md#arg_node) at I a node W;
   - [`says_in`](#says_in)(S, X, J, K);
   - [`arg_of`](#arg_of)(W, J, Z).

<a id="arg_says"></a>`arg_says`(C, K, Y) if all of:
  - [`sig_at`](#sig_at)(C, S);
  - [`says_own`](#says_own)(S, X, K);
  - a node S [takes the parameter](#sig_param) at an index I a node X;
  - an invocation C [is handed](js-structure.rofl.md#arg_node) at I a node Y.

`place`(C, Z), in the typed if [`sig_at`](#sig_at)(C, S), [`says_own`](#says_own)(S, S, K), and [`given`](#given)(C, K, Z).

<a id="same_as"></a>`same_as`(C, X) if [`sig_at`](#sig_at)(C, S), [`says_own`](#says_own)(S, S, K), and [`arg_says`](#arg_says)(C, K, X).

In the flow:

A node is declared of the type/library T if [`same_as`](#same_as)(it, X) and a node X [is declared of the type/library](js-callgraph.rofl.md#declared) T.

In the typed:

`place`(U, Z), in the typed if all of:
  - [`handed_param`](#handed_param)(C, U, P);
  - [`sig_at`](#sig_at)(C, S);
  - [`says_own`](#says_own)(S, P, K);
  - [`given`](#given)(C, K, Z).

<a id="handed_sig"></a>`handed_sig`(C, a [function](js-callgraph.rofl.md#fn_node) F, FT) if all of:
  - [`sig_at`](#sig_at)(C, S);
  - an invocation C [is handed](js-structure.rofl.md#arg_node) at an index I F;
  - a node S [takes the parameter](#sig_param) at I a node X;
  - [`fn_type_at`](#fn_type_at)(X, FT).

<a id="fn_type_at"></a>`fn_type_at`(X, Y) either:

1. if [`stated`](#stated)(X, Y) and a node Y [takes the parameter](#sig_param) at some index some node;
2. if all of:
   - [`stated`](#stated)(X, Z);
   - a node Z [names the type](js-callgraph.rofl.md#names_type) W;
   - [`assign`](#assign)(W, W, Y) in the type;
   - a node Y [takes the parameter](#sig_param) at some index some node.

<a id="handed_param"></a>`handed_param`(C, U, P) if all of:
  - [`handed_sig`](#handed_sig)(C, F, FT);
  - a node FT [takes the parameter](#sig_param) at an index J a node P;
  - [`bare_param`](#bare_param)(F, J, Name);
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

`place`(U, Z), in the typed either:

1. if [`handed_param`](#handed_param)(something, U, P) and [`stated`](#stated)(P, Z);
2. if all of:
   - [`handed_param`](#handed_param)(C, U, P);
   - [`by_iface`](#by_iface)(C, Y, H, something);
   - [`names_param`](#names_param)(H, P, K);
   - a node Y [has the type argument](js-callgraph.rofl.md#arg_type) at an index K a node X;
   - [`peel`](js-callgraph.rofl.md#peel)(X, Z).

<a id="names_param"></a>`names_param`(H, P, K) if all of:
  - [`own_param`](#own_param)(H, K, Name);
  - [`call_sig`](#call_sig)(H, S);
  - a node S [takes the parameter](#sig_param) at some index a node X;
  - [`fn_type_at`](#fn_type_at)(X, FT);
  - a node FT [takes the parameter](#sig_param) at some index a node P;
  - [`stated`](#stated)(P, Y);
  - [`passes`](js-fields.rofl.md#passes)(Y, N) in the type;
  - [`ref`](#ref)(N, Name) in the type.

In the flow:

A node

- is declared of the type T if [`place`](js-taint-checks.rofl.md#place)(it, Y) in the typed and a node Y [names the type](js-callgraph.rofl.md#names_type) T.
- is declared of the library P if [`place`](js-taint-checks.rofl.md#place)(it, Y) in the typed and [`names_lib`](js-callgraph.rofl.md#names_lib)(Y, P).

> the I-th type argument of what E is declared as

In the typed:

<a id="targ"></a>`targ`(E, I, T) if [`arg_of`](#arg_of)(E, I, Z) and a node Z [names the type](js-callgraph.rofl.md#names_type) T.

> A UNION, part by part (`x: Sub | DiskStore`); `instanceof K` in a test makes x a K where it holds and drops K from
> the parts where it fails; a guard whose function says `p is T` makes x a T where it holds

<a id="union_at"></a>`union_at`(X, T) if all of:
  - [`declared`](js-callgraph.rofl.md#declared)(X, U) in the value;
  - [`union_parts`](js-callgraph.rofl.md#union_parts)(U);
  - [`peel`](js-callgraph.rofl.md#peel)(U, Y);
  - a node Y [names the type](js-callgraph.rofl.md#names_type) T.

<a id="part"></a>`part`(U, T) either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`param`](js-named-calls.rofl.md#param)(F, J, X) in the value;
   - [`union_at`](#union_at)(X, T);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) X;
   - [`union_at`](#union_at)(X, T);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="narrowed"></a>`narrowed`(R, T, How) either:

1. if all of:
   - [`part`](#part)(R, something);
   - R [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`inside`](#inside)(N, R);
   - [`executes_if`](#executes_if)(N, G, How);
   - [`binary`](#binary)(G, "instanceof", O, K);
   - O [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`ref`](#ref)(K, KN);
   - a node T [declares the type](js-callgraph.rofl.md#type_decl) KN in File;
2. if all of:
   - [`part`](#part)(R, something);
   - R [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`inside`](#inside)(N, R);
   - [`executes_if`](#executes_if)(N, G, `truthy`);
   - [`call`](#call)(G);
   - an invocation G [is handed](js-structure.rofl.md#arg_node) at an index J a node O;
   - O [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`callee`](js-jsx.rofl.md#callee)(G, GN) in the value;
   - GN [sees the declaration](js-dataflow.rofl.md#sees_decl) F;
   - [`guard_of`](#guard_of)(F, J, T);
   - How is `truthy`.

> `function isStore(x: unknown): x is Store`: the guard's J-th parameter is a T where it returns true

<a id="guard_of"></a>`guard_of`(F, J, T) if all of:
  - [`declared`](js-callgraph.rofl.md#declared)(F, X) in the value;
  - [`oxc_k`](#oxc_k)(X, `tstype_predicate`);
  - [`oxc_c`](#oxc_c)(X, `parameter_name`, 0, PN);
  - [`ref`](#ref)(PN, Name) in the type;
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
  - [`guard_type`](#guard_type)(X, Y);
  - a node Y [names the type](js-callgraph.rofl.md#names_type) T.

<a id="guard_type"></a>`guard_type`(X, Y) if all of:
  - [`oxc_k`](#oxc_k)(X, `tstype_predicate`);
  - [`oxc_c`](#oxc_c)(X, `type_annotation`, 0, Z);
  - [`oxc_c`](#oxc_c)(Z, `type_annotation`, 0, Y).

<a id="narrowed_to"></a>`narrowed_to`(R) if [`narrowed`](#narrowed)(R, something, `truthy`).

`part_at`(R, T), in the typed either:

1. if [`narrowed`](#narrowed)(R, T, `truthy`);
2. if all of:
   - [`part`](#part)(R, T);
   - unless [`narrowed_to`](#narrowed_to)(R);
   - unless [`narrowed`](#narrowed)(R, T, `falsy`).

> A BASE'S TYPE ARGUMENTS: `class Files extends DriverFactoryBase<StorageDriver>` makes the base's type parameter 0
> StorageDriver in Files, so `files.getCurrentDriver()` (declared `TDriver` in the base) is a StorageDriver

<a id="base_targ"></a>`base_targ`(K, B, I, T) if all of:
  - [the super](js-dataflow.rofl.md#super_of) of a class K is a class B;
  - [`oxc_c`](#oxc_c)(K, `heritage_type_arguments`, 0, Ps);
  - [`oxc_c`](#oxc_c)(Ps, `params`, I, Y);
  - a node Y [names the type](js-callgraph.rofl.md#names_type) T.

In the flow:

A node is declared of the type T if all of:
  - it [calls a declared member](js-callgraph.rofl.md#declared_call) of a node K Key;
  - [`below`](#below)(K2, K);
  - [`base_targ`](#base_targ)(K2, B, I, T);
  - [`method_ret_at`](js-callgraph.rofl.md#method_ret_at)(B, Key, S);
  - [`param_named`](#param_named)(B, S, I).

> THE CALLS: every implementation the receiver's type stands for

In the typed:

<a id="dispatch"></a>`dispatch`(C, M) either:

1. if all of:
   - [`below`](#below)(T, K);
   - an invocation C [calls a declared member](js-callgraph.rofl.md#declared_call) of a node T Key;
   - [`impl`](#impl)(K, Key, M);
2. if all of:
   - [`part_at`](js-named-calls.rofl.md#part_at)(R, T) in the typed;
   - [`below`](#below)(T, K);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R Key;
   - [`impl`](#impl)(K, Key, M).

> a member that is a function held in a field (`readonly onDidClose = this.emitter.event`, called `m.onDidClose(cb)`)

`dispatch`(C, F) if all of:
  - [`below`](#below)(T, K);
  - an invocation C [calls a declared member](js-callgraph.rofl.md#declared_call) of a node T Key;
  - [`field_fn`](#field_fn)(K, Key, F).

<a id="field_fn"></a>`field_fn`(K, Key, F) if all of:
  - a class K [has the field](js-dataflow.rofl.md#field_of) Key at a node P holding a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - unless [`static`](#static)(P).

> an object literal written where a type is declared is a value of that type (`const log: ILog = { info() {} }`)

`sub_type`(O, T) if all of:
  - a node O [is an object literal](js-dataflow.rofl.md#obj_lit);
  - [`obj_typed`](#obj_typed)(O, X);
  - a node X [names the type](js-callgraph.rofl.md#names_type) T.

<a id="obj_typed"></a>`obj_typed`(O, I) either:

1. if D [binds the pattern](js-dataflow.rofl.md#declarator_id) I and [`assign`](#assign)(D, I, O);
2. if [`value`](#value)(I, O) and [`declared`](js-callgraph.rofl.md#declared)(I, something) in the value;
3. if [`passes`](js-fields.rofl.md#passes)(I, O) in the value and [`declared`](js-callgraph.rofl.md#declared)(I, something) in the value;
4. if I [returns](js-dataflow.rofl.md#returns) O.

`impl`(O, Key, M) either:

1. if [`obj_method`](js-dataflow.rofl.md#obj_method)(O, M) and [`key`](#key)(M, Key);
2. if all of:
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`key`](#key)(P, Key);
   - [`value`](#value)(P, M);
   - M is a [function](js-callgraph.rofl.md#fn_node).

> A METHOD BY ITS OWNER: `callers[code]("StorageDriver.delete", Site, Caller)` is every call that may run delete of
> StorageDriver: one the values or a declared receiver resolve to the method of a class it stands for, and every one on a
> receiver declared as it or as a type below it (an interface no class of the corpus implements too). A bare
> "delete" asks every function so named. A method is named by the class it is written in and what stands above it; a class
> that inherits it is named only at a call whose object is of that class, or whose receiver is declared so.

<a id="owner_label"></a>`owner_label`(M, Q) if all of:
  - [`written_in`](js-errors.rofl.md#written_in)(K, Key, M) in the typed;
  - [`below`](#below)(T, K);
  - a node T [declares the type](js-callgraph.rofl.md#type_decl) Name in some file;
  - Q is concat(Name, concat(".", Key)).

`written_in`(K, Key, M), in the typed either:

1. if [`own_method`](js-concurrency.rofl.md#own_method)(K, Key, M) in the typed;
2. if [`impl`](#impl)(K, Key, M) and K [is an object literal](js-dataflow.rofl.md#obj_lit).

<a id="owner_call"></a>`owner_call`(C, Q) either:

1. if an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) M and [`owner_label`](#owner_label)(M, Q);
2. if [`heir_at`](#heir_at)(C, CD, Key) and [`heir_label`](#heir_label)(CD, Key, Q);
3. if [`heir_read`](#heir_read)(C, CD, Key) and [`heir_label`](#heir_label)(CD, Key, Q).

<a id="heir_read"></a>`heir_read`(N, CD, Key) either:

1. if [`heir_run`](#heir_run)(to(N), CD, Key) and [`getkey`](js-walk.rofl.md#getkey)(Key);
2. if all of:
   - N [reads the key](js-bundles.rofl.md#mem) of a node X Key;
   - [`getkey`](js-walk.rofl.md#getkey)(Key);
   - X [holds the node](js-dataflow.rofl.md#node_of) made(something, CD);
   - [`impl`](#impl)(CD, Key, something);
   - unless [`own_method`](js-concurrency.rofl.md#own_method)(CD, Key, something) in the typed.

<a id="heir_label"></a>`heir_label`(CD, Key, Q) if all of:
  - [`heir`](#heir)(CD, Key);
  - [`below`](#below)(T, CD);
  - a node T [declares the type](js-callgraph.rofl.md#type_decl) Name in some file;
  - Q is concat(Name, concat(".", Key)).

<a id="heir"></a>`heir`(CD, Key) either:

1. if [`heir_at`](#heir_at)(something, CD, Key);
2. if [`heir_read`](#heir_read)(something, CD, Key).

<a id="heir_at"></a>`heir_at`(C, CD, Key) if [`heir_run`](#heir_run)(T, CD, Key) and a job T [hands on](js-libraries.rofl.md#jobs) run(C).

<a id="heir_run"></a>`heir_run`(T, CD, Key) either:

1. if all of:
   - [`meets`](js-walk-objects.rofl.md#meets)(O, M, T);
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class CD;
   - [`impl`](#impl)(CD, Key, M);
   - unless [`own_method`](js-concurrency.rofl.md#own_method)(CD, Key, M) in the typed;
2. if [`meets`](js-walk-objects.rofl.md#meets)(any(K), M, T) and [`heir_key`](#heir_key)(K, M, CD, Key).

<a id="heir_key"></a>`heir_key`(K, M, CD, Key) if all of:
  - [`met_any`](#met_any)(K, M);
  - [`impl`](#impl)(CD, Key, M);
  - a class CD [stands on](js-walk-objects.rofl.md#above) a class K;
  - [`made_cls`](#made_cls)(CD);
  - unless [`own_method`](js-concurrency.rofl.md#own_method)(CD, Key, M) in the typed.

<a id="met_any"></a>`met_any`(K, M) if [`meets`](js-walk-objects.rofl.md#meets)(any(K), M, something).

<a id="made_cls"></a>`made_cls`(CD) if some node [makes an object of](js-jsx.rofl.md#new) a class CD.

`heir_at`(E, CD, "constructor") if all of:
  - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
  - [`impl`](#impl)(CD, "constructor", M);
  - unless [`own_method`](js-concurrency.rofl.md#own_method)(CD, "constructor", M) in the typed.

`owner_call`(C, Q) if all of:
  - an invocation C [calls a declared member](js-callgraph.rofl.md#declared_call) of a node K Key;
  - [`below`](#below)(T, K);
  - a node T [declares the type](js-callgraph.rofl.md#type_decl) Name in some file;
  - Q is concat(Name, concat(".", Key)).

In the code:

`runs_named`(Q, C, M) if an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) M and [`owner_label`](#owner_label)(M, Q).

`callers`(Q, C, X) either:

1. if [`owner_call`](#owner_call)(C, Q) and X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if [`owner_call`](#owner_call)(C, Q) and a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

> `any` lets every call through: nothing to say what runs

In the typed:

<a id="any_at"></a>`any_at`(Y) if [`type_at`](js-callgraph.rofl.md#type_at)(Y, X) and [`ref`](#ref)(X, "any") in the type.

<a id="any_use"></a>`any_use`(U) either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`param`](js-named-calls.rofl.md#param)(F, J, X) in the value;
   - [`any_at`](#any_at)(X);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) X;
   - [`any_at`](#any_at)(X);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D.

`unknown_call`(C, `any`), in the typed if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R some key;
  - [`any_use`](#any_use)(R);
  - unless C [may run](js-answers.rofl.md#may_run) some function.

> A VALUE OF `any` WHERE A STRING IS DECLARED: `open(req.body.path as any)` into `path: string`. The walk believes the declaration
> (`prim_at[walk]`), so what an object there would run is not known, and the place E the value comes from says so: into a parameter,
> a field, or what a function gives back, declared at P

In the code:

<a id="unknown_string"></a>`unknown_string`(E, P) either:

1. if all of:
   - [`any_value`](js-dataflow.rofl.md#any_value)(E) in the typed;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node E at an index I;
   - C [may run](js-answers.rofl.md#may_run) F;
   - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
   - a node P [is a plain value](js-walk.rofl.md#prim_at);
2. if all of:
   - [`any_value`](js-dataflow.rofl.md#any_value)(E) in the typed;
   - a node P [gives back](js-text.rofl.md#ret) a node E;
   - P [is a plain value](js-walk.rofl.md#prim_at);
3. if all of:
   - [`any_value`](js-dataflow.rofl.md#any_value)(E) in the typed;
   - a class CD [keeps](js-walk-language.rofl.md#kept) K and E;
   - [`member_type_at`](js-callgraph.rofl.md#member_type_at)(CD, K, P);
   - a node P [is a plain value](js-walk.rofl.md#prim_at).

In the typed:

`any_value`(E), in the typed either:

1. if [`any_use`](#any_use)(E);
2. if [`cast`](js-callgraph.rofl.md#cast)(E) and [`any_at`](#any_at)(E);
3. if [`passes`](js-fields.rofl.md#passes)(E, X) in the value and [`any_value`](js-dataflow.rofl.md#any_value)(X) in the typed.

