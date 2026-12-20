---
world: js-types
books: ast_oxc, code, flow, main, tree, type, typed, value
default: typed
---

# js-types

> js-types.rofl — WHICH METHOD A TYPED RECEIVER RUNS. Where the values do not reach a receiver (a parameter of an
> exported function, a field a constructor was handed, a result), TypeScript's declaration still says what it is, and
> a call on it runs that member of every class the type stands for: the class itself and every class below it, an
> interface's implementations and theirs, each by its own method or the nearest one it inherits. The declared type
> of a place is `declared[flow]` of js-callgraph.rofl (section 9); this file carries its type arguments
> (`Box<Store>`, `Map<string, Base>`, `Sub[]`) to what hands one back (a method whose return is a type parameter of
> its class, `Map.get`, an element of a `for ... of`), reads a union part by part and narrows it by `instanceof`
> and by a guard that says `x is T`. A call TypeScript allows on anything (`any`) is said unknown, not guessed.
> 
>   below[typed](T, K)          K is the type T or a class or interface below it (extends, implements)
>   impl[typed](K, Key, M)      the method M a value of class K runs for Key: its own or the nearest inherited
>   targ[typed](E, I, T)        the I-th type argument of what E is declared as names the corpus type T
>   dispatch[typed](C, M)       the call C on a typed receiver runs M (also resolves[code](C, M))
>   owner_call[typed](C, Q)     the call C may run the method Q, said "Type.method" (also callers[code](Q, C, _))
>   unknown_call[typed](C, any) the receiver of C is declared `any`: no type says what runs

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global_prototype"></a>A name Name has the prototype P (`lib_global_prototype(Name, P)`)
- from js-callgraph, in the code: [cast](js-callgraph.rofl.md#cast), [inferred_init](js-callgraph.rofl.md#inferred_init), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [resolves](js-callgraph.rofl.md#resolves), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call), [type_at](js-callgraph.rofl.md#type_at), [type_decl](js-callgraph.rofl.md#type_decl), [type_name_at](js-callgraph.rofl.md#type_name_at), [union_part](js-callgraph.rofl.md#union_part), [union_parts](js-callgraph.rofl.md#union_parts)
- from js-callgraph, in the flow: [declared](js-callgraph.rofl.md#declared), [declared_call](js-callgraph.rofl.md#declared_call), [declared_lib](js-callgraph.rofl.md#declared_lib), [member_call](js-callgraph.rofl.md#member_call), [member_type_at](js-callgraph.rofl.md#member_type_at), [method_ret_at](js-callgraph.rofl.md#method_ret_at), [names_type](js-callgraph.rofl.md#names_type), [type_base](js-callgraph.rofl.md#type_base), [type_owner](js-callgraph.rofl.md#type_owner)
- from js-dataflow, in the code: [declarator_id](js-dataflow.rofl.md#declarator_id), [ident_in](js-dataflow.rofl.md#ident_in), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl)
- from js-dataflow, in the flow: [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [member_node_v](js-dataflow.rofl.md#member_node_v), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [selects](js-dataflow.rofl.md#selects), [super_of](js-dataflow.rofl.md#super_of)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-structure, in the code: [arg_node](js-structure.rofl.md#arg_node), [object_of](js-structure.rofl.md#object_of)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the main:
  - <a id="lib_returns_arg"></a>`lib_returns_arg`
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the type:
  - <a id="binary"></a>`binary`
- from outside these files, in the value:
  - <a id="ambient"></a>`ambient`
  - <a id="binds"></a>`binds`
  - <a id="call"></a>`call`
  - <a id="callee"></a>`callee`
  - <a id="executes_if"></a>`executes_if`
  - <a id="implements"></a>`implements`
  - <a id="iterates"></a>`iterates`
  - <a id="key"></a>`key`
  - <a id="param"></a>`param`
  - <a id="private"></a>`private`
  - <a id="ref"></a>`ref`
  - <a id="static"></a>`static`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a member access | a node [`member_node_v`](js-dataflow.rofl.md#member_node_v) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- A call resolves to M if [`dispatch`](#dispatch)(it, M).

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
| `code` | `typed` |
| `flow` | `typed` |
| `main` | `typed` |

> WHAT A TYPE STANDS FOR: itself and every type below it; a class's `implements` names its interfaces

In the code:

`type_at`(H, H) if [`implements`](#implements)(something, H).

In the typed:

<a id="sub_type"></a>`sub_type`(K, T) either:

1. if [`type_base`](js-callgraph.rofl.md#type_base)(K, T);
2. if [`implements`](#implements)(K, H) and [`names_type`](js-callgraph.rofl.md#names_type)(H, T).

<a id="below"></a>`below`(T, N) either:

1. if a type T [owns members declared as types](js-callgraph.rofl.md#type_owner) and N is T;
2. if [`below`](#below)(T, B) and [`sub_type`](#sub_type)(N, B).

> the method a value of class K runs for Key: its own, or the nearest a base class has

<a id="own_method"></a>`own_method`(K, Key, M) if all of:
  - a class K [has the method](js-dataflow.rofl.md#class_method_of) M;
  - [`key`](#key)(M, Key);
  - unless [`static`](#static)(M);
  - unless [`private`](#private)(M);
  - unless [`ambient`](#ambient)(M).

<a id="impl"></a>`impl`(K, Key, M) either:

1. if [`own_method`](#own_method)(K, Key, M);
2. if all of:
   - K [is a class](js-dataflow.rofl.md#class_like);
   - [the super](js-dataflow.rofl.md#super_of) of K is a class B;
   - [`impl`](#impl)(B, Key, M);
   - unless [`owns_key`](#owns_key)(K, Key).

<a id="owns_key"></a>`owns_key`(K, Key) if [`own_method`](#own_method)(K, Key, something).

> TYPE ARGUMENTS: a type reference's arguments are places of their own, and a place declared `Box<Store>` carries
> Store as its argument 0, as `declared[flow]` carries Box

In the code:

`type_at`(Y, Y) if [`type_at`](js-callgraph.rofl.md#type_at)(something, X) and [`nth`](#nth)(X, something, Y).

In the typed:

<a id="targ_at"></a>`targ_at`(Z, I, T) if all of:
  - [`type_at`](js-callgraph.rofl.md#type_at)(Z, X);
  - [`nth`](#nth)(X, I, Y);
  - [`names_type`](js-callgraph.rofl.md#names_type)(Y, T).

<a id="targ"></a>`targ`(U, I, T) either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`param`](#param)(F, J, X);
   - [`targ_at`](#targ_at)(X, I, T);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - [`declarator_id`](js-dataflow.rofl.md#declarator_id)(D, X);
   - [`targ_at`](#targ_at)(X, I, T);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
3. if all of:
   - U is a [member access](js-dataflow.rofl.md#member_node_v);
   - [`object_of`](js-structure.rofl.md#object_of)(U, O);
   - [`declared`](js-callgraph.rofl.md#declared)(O, H);
   - U [selects](js-dataflow.rofl.md#selects) Key;
   - [`member_type_at`](js-callgraph.rofl.md#member_type_at)(H, Key, Y);
   - [`targ_at`](#targ_at)(Y, I, T);
4. if all of:
   - [`passes`](js-fields.rofl.md#passes)(U, X) in the value;
   - [`targ`](#targ)(X, I, T);
   - unless [`cast`](js-callgraph.rofl.md#cast)(U);
5. if [`cast`](js-callgraph.rofl.md#cast)(U) and [`targ_at`](#targ_at)(U, I, T);
6. if all of:
   - [`inferred_init`](js-callgraph.rofl.md#inferred_init)(D, X);
   - [`targ`](#targ)(X, I, T);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
7. if all of:
   - [`declared_call`](js-callgraph.rofl.md#declared_call)(U, H, Key);
   - [`method_ret_at`](js-callgraph.rofl.md#method_ret_at)(H, Key, F);
   - [`targ_at`](#targ_at)(F, I, T).

> WHAT HANDS AN ARGUMENT BACK: a method whose return is a type parameter of its class (`get(): T` of `Box<T>`), a
> library member that returns one (lib_returns_arg: `Map.get`, `Array.pop`), an element of a `for ... of`

<a id="returns_param"></a>`returns_param`(H, Key, I) if all of:
  - [`method_ret_at`](js-callgraph.rofl.md#method_ret_at)(H, Key, F);
  - [`type_name_at`](js-callgraph.rofl.md#type_name_at)(F, Name, something);
  - [`param`](#param)(H, I, P) in the type;
  - [`parent`](#parent)(P, PI);
  - [`binds`](#binds)(PI, Name) in the type.

In the flow:

`declared`(C, T) if all of:
  - [`declared_call`](js-callgraph.rofl.md#declared_call)(C, H, Key);
  - [`returns_param`](#returns_param)(H, Key, I);
  - [`targ`](#targ)(R, I, T);
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, R, Key).

In the typed:

<a id="lib_proto_arg"></a>`lib_proto_arg`(P, Key, I) if [`lib_returns_arg`](#lib_returns_arg)(G, Key, I) and a name G [has the prototype](#lib_global_prototype) P.

In the flow:

`declared`(C, T) either:

1. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, R, Key);
   - [`declared_lib`](js-callgraph.rofl.md#declared_lib)(R, P);
   - [`lib_proto_arg`](#lib_proto_arg)(P, Key, I);
   - [`targ`](#targ)(R, I, T);
2. if all of:
   - [`iterates`](#iterates)(something, Left, X);
   - [`nth`](#nth)(Left, 0, D);
   - [`declared_lib`](js-callgraph.rofl.md#declared_lib)(X, P);
   - [`lib_proto_arg`](#lib_proto_arg)(P, "", I);
   - [`targ`](#targ)(X, I, T);
   - C [sees](js-dataflow.rofl.md#sees_binder) D.

> A UNION, part by part (`x: Sub | DiskStore`); `instanceof K` in a test makes x a K where it holds and drops K from
> the parts where it fails; a guard whose function says `p is T` makes x a T where it holds

In the typed:

<a id="union_at"></a>`union_at`(X, T) if all of:
  - [`declared`](js-callgraph.rofl.md#declared)(X, U) in the value;
  - [`union_parts`](js-callgraph.rofl.md#union_parts)(U);
  - [`union_part`](js-callgraph.rofl.md#union_part)(U, Y);
  - [`type_at`](js-callgraph.rofl.md#type_at)(Y, Y);
  - [`names_type`](js-callgraph.rofl.md#names_type)(Y, T).

In the code:

`type_at`(Y, Y) if all of:
  - [`declared`](js-callgraph.rofl.md#declared)(something, U) in the value;
  - [`union_parts`](js-callgraph.rofl.md#union_parts)(U);
  - [`union_part`](js-callgraph.rofl.md#union_part)(U, Y).

In the typed:

<a id="part"></a>`part`(U, T) either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`param`](#param)(F, J, X);
   - [`union_at`](#union_at)(X, T);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - [`declarator_id`](js-dataflow.rofl.md#declarator_id)(D, X);
   - [`union_at`](#union_at)(X, T);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="narrowed"></a>`narrowed`(R, T, How) either:

1. if all of:
   - [`part`](#part)(R, something);
   - R [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`inside`](#inside)(N, R);
   - [`executes_if`](#executes_if)(N, G, How);
   - [`binary`](#binary)(G, "instanceof", O, K) in the value;
   - O [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`ref`](#ref)(K, KN);
   - [`type_decl`](js-callgraph.rofl.md#type_decl)(T, KN, File);
2. if all of:
   - [`part`](#part)(R, something);
   - R [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`inside`](#inside)(N, R);
   - [`executes_if`](#executes_if)(N, G, `truthy`);
   - [`call`](#call)(G);
   - [`arg_node`](js-structure.rofl.md#arg_node)(G, J, O);
   - O [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`callee`](#callee)(G, GN);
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
  - [`oxc_c`](#oxc_c)(X, `type_annotation`, 0, Z);
  - [`oxc_c`](#oxc_c)(Z, `type_annotation`, 0, Y);
  - [`type_at`](js-callgraph.rofl.md#type_at)(Y, Y);
  - [`names_type`](js-callgraph.rofl.md#names_type)(Y, T).

In the code:

`type_at`(Y, Y) if all of:
  - [`oxc_k`](#oxc_k)(X, `tstype_predicate`);
  - [`oxc_c`](#oxc_c)(X, `type_annotation`, 0, Z);
  - [`oxc_c`](#oxc_c)(Z, `type_annotation`, 0, Y).

In the typed:

<a id="narrowed_to"></a>`narrowed_to`(R) if [`narrowed`](#narrowed)(R, something, `truthy`).

<a id="part_at"></a>`part_at`(R, T) either:

1. if [`narrowed`](#narrowed)(R, T, `truthy`);
2. if all of:
   - [`part`](#part)(R, T);
   - unless [`narrowed_to`](#narrowed_to)(R);
   - unless [`narrowed`](#narrowed)(R, T, `falsy`).

> A BASE'S TYPE ARGUMENTS: `class Files extends DriverFactoryBase<StorageDriver>` makes the base's type parameter 0
> StorageDriver in Files, so `files.getCurrentDriver()` (declared `TDriver` in the base) is a StorageDriver

In the code:

`type_at`(Y, Y) if [`oxc_c`](#oxc_c)(something, `heritage_type_arguments`, 0, Ps) and [`oxc_c`](#oxc_c)(Ps, `params`, something, Y).

In the typed:

<a id="base_targ"></a>`base_targ`(K, B, I, T) if all of:
  - [the super](js-dataflow.rofl.md#super_of) of a class K is a class B;
  - [`oxc_c`](#oxc_c)(K, `heritage_type_arguments`, 0, Ps);
  - [`oxc_c`](#oxc_c)(Ps, `params`, I, Y);
  - [`names_type`](js-callgraph.rofl.md#names_type)(Y, T).

In the flow:

`declared`(C, T) if all of:
  - [`declared_call`](js-callgraph.rofl.md#declared_call)(C, K, Key);
  - [`below`](#below)(K2, K);
  - [`base_targ`](#base_targ)(K2, B, I, T);
  - [`returns_param`](#returns_param)(B, Key, I).

> THE CALLS: every implementation the receiver's type stands for

In the typed:

<a id="dispatch"></a>`dispatch`(C, M) either:

1. if all of:
   - [`declared_call`](js-callgraph.rofl.md#declared_call)(C, T, Key);
   - [`below`](#below)(T, K);
   - [`impl`](#impl)(K, Key, M);
2. if all of:
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, R, Key);
   - [`part_at`](#part_at)(R, T);
   - [`below`](#below)(T, K);
   - [`impl`](#impl)(K, Key, M).

In the code:

> A METHOD BY ITS OWNER: `callers[code]("StorageDriver.delete", Site, Caller)` is every call that may run delete of
> StorageDriver: one the values or a declared receiver resolve to the method of a class it stands for, and every one on a
> receiver declared as it or as a type below it (an interface no class of the corpus implements too). A bare
> "delete" asks every function so named.

In the typed:

<a id="owner_label"></a>`owner_label`(M, Q) if all of:
  - [`impl`](#impl)(K, Key, M);
  - [`below`](#below)(T, K);
  - [`type_decl`](js-callgraph.rofl.md#type_decl)(T, Name, something);
  - Q is concat(Name, concat(".", Key)).

<a id="owner_call"></a>`owner_call`(C, Q) either:

1. if an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) M and [`owner_label`](#owner_label)(M, Q);
2. if all of:
   - [`declared_call`](js-callgraph.rofl.md#declared_call)(C, K, Key);
   - [`below`](#below)(T, K);
   - [`type_decl`](js-callgraph.rofl.md#type_decl)(T, Name, something);
   - Q is concat(Name, concat(".", Key)).

In the code:

`callers`(Q, C, X) either:

1. if [`owner_call`](#owner_call)(C, Q) and X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if [`owner_call`](#owner_call)(C, Q) and a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

> `any` lets every call through: nothing to say what runs

In the typed:

<a id="any_at"></a>`any_at`(Y) if [`type_at`](js-callgraph.rofl.md#type_at)(Y, X) and [`ref`](#ref)(X, "any") in the type.

<a id="any_use"></a>`any_use`(U) either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
   - [`param`](#param)(F, J, X);
   - [`any_at`](#any_at)(X);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if all of:
   - [`declarator_id`](js-dataflow.rofl.md#declarator_id)(D, X);
   - [`any_at`](#any_at)(X);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="unknown_call"></a>`unknown_call`(C, `any`) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, R, something);
  - [`any_use`](#any_use)(R);
  - unless a call C [resolves to](js-callgraph.rofl.md#resolves) some function.

