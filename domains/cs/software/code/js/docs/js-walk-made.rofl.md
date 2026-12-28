---
world: js-walk-made
books: code, flow, tree, value, walk
default: walk
---

# js-walk-made

> js-walk-made.rofl — A CLASS THAT A CALL MAKES, for the walk of values (js-walk.rofl): `const Str = make('Str', (inst, def) => { inst.parse = .. }, { trim() {} })`,
> `new Str(def)`. The maker gives back one function for all its classes; what tells them apart is what each call hands it: functions run
> over the new object, which put its methods there, and a table laid on the prototype. So the class is the call.
>   initialiser[walk](E, M, J)   the class E is filled by the function M, whose parameter J is the new object
>   part(E, K)                   what the objects of E keep under K and their initialisers fill, `inst._zod.parse = ..`: a class of its own
>   member_table[walk](E, L)     the members of the literal L are laid on the prototype of E

> the maker F gives back G, a function that is run by `new`

Reads:

- from js-bundles: [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves)
- from js-concurrency, in the task: [own_run](js-concurrency.rofl.md#own_run)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [returns](js-dataflow.rofl.md#returns)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [new](js-jsx.rofl.md#new)
- from js-libraries: [jobs](js-libraries.rofl.md#jobs)
- from js-named-calls: [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [imp](js-text.rofl.md#imp), [modm](js-text.rofl.md#modm), [this_of](js-text.rofl.md#this_of)
- from js-types, in the typed: [made_cls](js-types.rofl.md#made_cls), [own_param](js-types.rofl.md#own_param)
- from js-walk-arms: [socket](js-walk-arms.rofl.md#socket)
- from js-walk-objects: [above](js-walk-objects.rofl.md#above), [class_of](js-walk-objects.rofl.md#class_of), [look](js-walk-objects.rofl.md#look)
- from js-walk-questions: [tok](js-walk-questions.rofl.md#tok)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="construct"></a>`construct`
  - <a id="enumerates"></a>`enumerates`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A class stands as a class if [`of_maker`](#of_maker)(it).
- A key K is asked for if [`has_part`](#has_part)(something, K).
- F is a member of a class if [`laid_fn`](#laid_fn)(something, something, something, F).
- A node is the value of a node P if [`made_alike`](#made_alike)(it, P).

<a id="makes_fn"></a>`makes_fn`(F, G) if all of:
  - some node [is the this of](js-text.rofl.md#this_of) a node G;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) G;
  - F [returns](js-dataflow.rofl.md#returns) X;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - [`inside`](#inside)(F, G).

> the object `new` made, by the names it has inside the maker

<a id="made_at"></a>`made_at`(F, T) if [`makes_fn`](#makes_fn)(F, G) and a node T [is the this of](js-text.rofl.md#this_of) G.

`made_at`(F, X) if [`made_at`](#made_at)(F, T) and a node X [is the value of](js-bundles.rofl.md#takes) a node T.

`made_at`(F, U) if all of:
  - [`made_at`](#made_at)(F, T);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at an index I;
  - [`own_param`](js-types.rofl.md#own_param)(F, C, I, U) in the walk.

> C runs a function written in the maker F, and U is its parameter I there

`own_param`(F, C, I, U), in the walk if [`own_run`](js-concurrency.rofl.md#own_run)(F, C, H) in the walk and [`param`](js-named-calls.rofl.md#param)(U, H, I).

`own_run`(F, C, H), in the walk if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
  - [`inside`](#inside)(F, H);
  - [`makes_fn`](#makes_fn)(F, something).

<a id="runs_over"></a>`runs_over`(F, C, I, J) if all of:
  - [`made_at`](#made_at)(F, T);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at an index J;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`param`](js-named-calls.rofl.md#param)(N, F, I).

<a id="initialiser"></a>`initialiser`(E, M, J) if all of:
  - [`runs_over`](#runs_over)(F, something, I, J);
  - a call E [resolves to](js-callgraph.rofl.md#resolves) F;
  - E [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - X [holds the node](js-dataflow.rofl.md#node_of) M;
  - M [is a function value](js-surface.rofl.md#fn_value).

`made_cls`(E), in the walk if [`initialiser`](#initialiser)(E, something, something).

<a id="made_by_fn"></a>`made_by_fn`(E, F) if [`made_cls`](js-types.rofl.md#made_cls)(E) in the walk and a call E [resolves to](js-callgraph.rofl.md#resolves) F.

> (`inst ??= {}` first, and it is still the object)

<a id="the_new"></a>`the_new`(T, E) if all of:
  - [`initialiser`](#initialiser)(E, M, J);
  - M [takes](js-dataflow.rofl.md#param_of) Name at an index J;
  - M [uses](js-dataflow.rofl.md#param_use) Name at a node T.

A node is the this of the class E if [`the_new`](#the_new)(it, E).

> a class stands on another where its initialiser runs the other's over the same object: `Base.init(inst, def)`, `init` a function the
> maker keeps on what it gives back

<a id="runs_inits"></a>`runs_inits`(F, K, I) if all of:
  - [`makes_fn`](#makes_fn)(F, G);
  - [`kept_on`](#kept_on)(G, K, H);
  - [`made_at`](#made_at)(F, U);
  - [`param`](js-named-calls.rofl.md#param)(U, H, I).

<a id="kept_on"></a>`kept_on`(G, K, H) either:

1. if all of:
   - [`makes_fn`](#makes_fn)(something, G);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) G;
   - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, K, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) H;
   - H [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`makes_fn`](#makes_fn)(something, G);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) G;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) X at 0;
   - C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node KN at 1;
   - KN [holds the literal](js-dataflow.rofl.md#lit_of) K;
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - [`has`](js-jsx.rofl.md#has)(D, "value", V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) H;
   - H [is a function value](js-surface.rofl.md#fn_value).

`stands_on`(E, B) if [`made_on`](#made_on)(E, B).

<a id="made_on"></a>`made_on`(E, B) if all of:
  - [`the_new`](#the_new)(T, E);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at an index I;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - [`names_made`](#names_made)(X, B);
  - [`made_by_fn`](#made_by_fn)(B, F);
  - [`runs_inits`](#runs_inits)(F, K, I).

<a id="names_made"></a>`names_made`(X, B) either:

1. if a node X [is the value of](js-bundles.rofl.md#takes) a node B and [`made_cls`](js-types.rofl.md#made_cls)(B) in the walk;
2. if [`imp`](js-text.rofl.md#imp)(X, B) and [`made_cls`](js-types.rofl.md#made_cls)(B) in the walk;
3. if all of:
   - [`imp`](js-text.rofl.md#imp)(O, P);
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node O a key K;
   - [`modm`](js-text.rofl.md#modm)(P, K, B);
   - [`made_cls`](js-types.rofl.md#made_cls)(B) in the walk;
4. if all of:
   - [`imp`](js-text.rofl.md#imp)(O, P);
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node O a key K;
   - [`modm`](js-text.rofl.md#modm)(P, K, V);
   - a node V [is the value of](js-bundles.rofl.md#takes) a node B;
   - [`made_cls`](js-types.rofl.md#made_cls)(B) in the walk.

> WHAT THE INITIALISER PUTS THERE, on the object or on a part of it

<a id="has_part"></a>`has_part`(E, K) either:

1. if all of:
   - [`the_new`](#the_new)(T, E);
   - a node X [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
   - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, something, something);
2. if [`made_on`](#made_on)(E, B) and [`has_part`](#has_part)(B, K).

`class_k`(E, K) if [`has_part`](#has_part)(E, K).

`stands_on`(part(E, K), part(B, K)) if [`made_on`](#made_on)(E, B) and [`has_part`](#has_part)(B, K).

<a id="the_part"></a>`the_part`(X, part(E, K)) if all of:
  - [`has_part`](#has_part)(E, K);
  - [`the_new`](#the_new)(T, E);
  - a node X [reads the key](js-bundles.rofl.md#mem) of a node T a key K.

A node is the this of the class P if [`the_part`](#the_part)(it, P).

A class holds for its objects K and F if [`laid_fn`](#laid_fn)(it, K, something, F).

<a id="laid_fn"></a>`laid_fn`(CD, K, V, F) either:

1. if all of:
   - [`the_new`](#the_new)(T, CD);
   - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(T, K, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`the_part`](#the_part)(X, CD);
   - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, K, V);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value).

<a id="laid_there"></a>`laid_there`(V) if [`laid_fn`](#laid_fn)(something, something, V, something).

> a class may stand on two, `Core.init(inst, def); Shown.init(inst, def)`: one below the second finds what the first gave it

<a id="look_below"></a>`look_below`(CD, K, M) if all of:
  - a class B [stands on](js-walk-objects.rofl.md#above) a class CD;
  - [`of_maker`](#of_maker)(B);
  - [`look`](js-walk-objects.rofl.md#look)(B, K, M).

<a id="of_maker"></a>`of_maker`(E) if [`made_cls`](js-types.rofl.md#made_cls)(E) in the walk.

`of_maker`(part(E, K)) if [`has_part`](#has_part)(E, K).

> the part of an object is asked what is asked of it under its name

<a id="part_asked"></a>`part_asked`(N, T) either:

1. if all of:
   - [`need`](js-named-calls.rofl.md#need)(O, K, T);
   - [`has_part`](#has_part)(E, K);
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class E;
   - N is of_one(part(E, K));
   - unless [`of_any`](#of_any)(O);
2. if all of:
   - [`need`](js-named-calls.rofl.md#need)(any(E), K, T);
   - [`has_part`](#has_part)(E, K);
   - N is any(part(E, K)).

An object

- asks of the object T if [`part_asked`](#part_asked)(it, T).
- asks of the object at(K, J) if [`part_asked`](#part_asked)(it, T) and a job T [hands on](js-libraries.rofl.md#jobs) at(K, J).

`class_else`(of_one(P), P) if [`part_asked`](#part_asked)(of_one(P), something).

<a id="of_any"></a>`of_any`(any(CD)) if a class CD [stands as a class](js-prototypes.rofl.md#cls).

> `zod.run = zod.parse` in the maker: of every class it makes

<a id="same_member"></a>`same_member`(F, K, L, L2) if all of:
  - [`part_in`](#part_in)(F, X, K);
  - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, L, V);
  - a node V [reads the key](js-bundles.rofl.md#mem) of a node Y a key L2;
  - [`part_in`](#part_in)(F, Y, K).

<a id="part_in"></a>`part_in`(F, X, K) either:

1. if [`made_at`](#made_at)(F, T) and a node X [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
2. if [`part_in`](#part_in)(F, Y, K) and a node X [is the value of](js-bundles.rofl.md#takes) a node Y.

`need`(O, L2, T) if all of:
  - [`need`](js-named-calls.rofl.md#need)(O, L, T);
  - an object O [is made of](js-walk-objects.rofl.md#class_of) part(E, K);
  - [`same_member`](#same_member)(F, K, L, L2);
  - [`made_by_fn`](#made_by_fn)(E, F).

> A TABLE OF MEMBERS laid on the prototype: `for (const k in table) Object.defineProperty(proto, k, ..)`

<a id="lays"></a>`lays`(H, I) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
  - [`param`](js-named-calls.rofl.md#param)(P, H, L);
  - [`walks_names`](#walks_names)(H, I);
  - L differs from I.

<a id="walks_names"></a>`walks_names`(H, I) if [`enumerates`](#enumerates)(something, something, X) and [`param`](js-named-calls.rofl.md#param)(X, H, I).

<a id="table_at_par"></a>`table_at_par`(F, J) if all of:
  - [`makes_fn`](#makes_fn)(F, something);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, J) in the walk;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - C [resolves to](js-callgraph.rofl.md#resolves) H;
  - [`lays`](#lays)(H, I).

<a id="table_from"></a>`table_from`(E, Y) if all of:
  - [`table_at_par`](#table_at_par)(F, J);
  - [`made_by_fn`](#made_by_fn)(E, F);
  - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node Y at an index J.

`table_from`(E, X) if [`table_from`](#table_from)(E, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) a node X.

`table_from`(E, X) if all of:
  - [`table_from`](#table_from)(E, Y);
  - a call Y [resolves to](js-callgraph.rofl.md#resolves) H;
  - H [returns](js-dataflow.rofl.md#returns) a node R;
  - [`param`](js-named-calls.rofl.md#param)(R, H, I);
  - Y [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="member_table"></a>`member_table`(E, L) if [`table_from`](#table_from)(E, L) and [`literal_obj`](js-bundles.rofl.md#literal_obj)(L).

A class holds for its objects K and M if all of:
  - [`member_table`](#member_table)(it, L);
  - [`has`](js-jsx.rofl.md#has)(L, K, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) M;
  - M [is a function value](js-surface.rofl.md#fn_value).

> WHAT `new` HANDS goes to the initialisers of its own class, and not to those of all the classes one maker makes

`bound_so`(M, I) if [`initialiser`](#initialiser)(something, M, something) and M [takes](js-dataflow.rofl.md#param_of) some name at an index I.

<a id="new_hands"></a>`new_hands`(F, I, K) if all of:
  - [`runs_over`](#runs_over)(F, C, something, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`from_new_arg`](#from_new_arg)(F, X, K).

<a id="from_new_arg"></a>`from_new_arg`(F, X, K) if [`makes_fn`](#makes_fn)(F, G) and [`param`](js-named-calls.rofl.md#param)(X, G, K).

`from_new_arg`(F, U, K) if all of:
  - [`from_new_arg`](#from_new_arg)(F, X, K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`own_param`](js-types.rofl.md#own_param)(F, C, I, U) in the walk.

A node Y is asked a job X either:

1. if all of:
   - as(M, I) [is a job of its own](js-walk-questions.rofl.md#tok);
   - [`initialiser`](#initialiser)(E, M, something);
   - [`made_by_fn`](#made_by_fn)(E, F);
   - [`new_hands`](#new_hands)(F, I, K);
   - a class B [stands on](js-walk-objects.rofl.md#above) a class E;
   - a node N [makes an object of](js-jsx.rofl.md#new) B;
   - N [gets](js-jsx.rofl.md#arg) at an index K Y;
   - X is as(M, I);
2. if all of:
   - M [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I run(C);
   - [`initialiser`](#initialiser)(E, M, something);
   - [`made_by_fn`](#made_by_fn)(E, F);
   - [`new_hands`](#new_hands)(F, I, K);
   - a class B [stands on](js-walk-objects.rofl.md#above) a class E;
   - a node N [makes an object of](js-jsx.rofl.md#new) B;
   - N [gets](js-jsx.rofl.md#arg) at an index K Y;
   - X is run(C).

> `new inst._zod.constr(def)`: another object of the class of inst, where the maker keeps what it gives back on the object

<a id="made_alike"></a>`made_alike`(N, P) if all of:
  - [`construct`](#construct)(N);
  - [`callee`](js-jsx.rofl.md#callee)(N, X) in the value;
  - a node X [reads the key](js-bundles.rofl.md#mem) of a node Y a key L;
  - Y [reads the key](js-bundles.rofl.md#mem) of a node P a key K;
  - [`keeps_itself`](#keeps_itself)(L);
  - [`has_part`](#has_part)(something, K).

<a id="keeps_itself"></a>`keeps_itself`(L) either:

1. if all of:
   - [`makes_fn`](#makes_fn)(F, G);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
   - [`inside`](#inside)(F, V);
   - [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(something, L, V);
2. if all of:
   - [`makes_fn`](#makes_fn)(F, G);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
   - [`inside`](#inside)(F, V);
   - [`has`](js-jsx.rofl.md#has)(something, L, V).

