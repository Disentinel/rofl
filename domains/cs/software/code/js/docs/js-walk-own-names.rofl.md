---
world: js-walk-own-names
books: code, flow, main, tree, value, walk
default: walk
---

# js-walk-own-names

> js-walk-own-names.rofl — AN OBJECT WALKED BY ITS OWN NAMES, for the walk of values (js-walk.rofl): `for (const k in o) o[k]()`,
> `Object.keys(o).forEach((k) => o[k]())`, `for (const f of Object.values(o)) f()`, where o is what the caller hands or a field. What the
> object holds is what is run. It is said of the object the call itself hands: asked as a job through every hand it goes by, the
> walk of vue, whose components are such objects, did not end.
>   turn_name[walk](N, X)  N is a name of X's own, one after another
>   all_own[walk](U, X)    U is what X holds under such a name
>   walked_by[walk](U, X)  ...and it is not only put under a name again (`to[k] = from[k]`), nor gone on into by the same function

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [computed_key](js-dataflow.rofl.md#computed_key), [declarator_id](js-dataflow.rofl.md#declarator_id), [pat_in](js-dataflow.rofl.md#pat_in)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-named-calls: [goes_deep](js-named-calls.rofl.md#goes_deep), [holds_read](js-named-calls.rofl.md#holds_read), [in_turn](js-named-calls.rofl.md#in_turn), [jobs](js-named-calls.rofl.md#jobs), [param](js-named-calls.rofl.md#param)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-text: [is_fn](js-text.rofl.md#is_fn), [loop_decl](js-text.rofl.md#loop_decl)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-literals: [asked](js-walk-literals.rofl.md#asked)
- from js-walk-objects: [own_mem](js-walk-objects.rofl.md#own_mem)
- from outside these files, in the tree:
  - <a id="edge"></a>`edge`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="enumerates"></a>`enumerates`

<a id="turn_name"></a>`turn_name`(N, X) if [`in_names`](#in_names)(D, X) and a node D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node N.

> (apart: a rule that reads the tree is evaluated below all of the walk, with whatever its head's other rules read)

<a id="in_names"></a>`in_names`(D, X) if all of:
  - [`enumerates`](#enumerates)(something, T, X);
  - [`edge`](#edge)(T, D);
  - D [binds the pattern](js-dataflow.rofl.md#declarator_id) some node.

`turn_name`(N, X) if all of:
  - [`one_of_all`](#one_of_all)(N, C);
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "keys" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

> each thing of the list the host makes there and then

<a id="one_of_all"></a>`one_of_all`(N, C) either:

1. if all of:
   - [`of_names`](#of_names)(C);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, C);
   - a node D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node N;
2. if all of:
   - [`of_names`](#of_names)(C);
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, C);
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) N;
   - N [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and some target;
3. if all of:
   - [`of_names`](#of_names)(C);
   - an invocation E [calls a member](js-callgraph.rofl.md#member_call) of C a key W;
   - [`goes_through`](#goes_through)(W);
   - E [passes](js-dataflow.rofl.md#arg_at) a node H at 0;
   - H [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`param`](js-named-calls.rofl.md#param)(N, F, 0).

<a id="of_names"></a>`of_names`(C) if a call C [calls the static](js-globals.rofl.md#es_static_call) W of "Object" from some release and [`own_view`](#own_view)(W).

`own_view` includes "keys", "values", "entries".

`goes_through` includes "forEach", "map", "some", "every", "filter".

<a id="all_own"></a>`all_own`(U, X) either:

1. if all of:
   - [`turn_name`](#turn_name)(N, Y);
   - a node U [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - U [reads a key of](js-structure.rofl.md#object_of) a node X;
   - [`param`](js-named-calls.rofl.md#param)(Y, F, I);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
2. if all of:
   - [`one_of_all`](#one_of_all)(U, C);
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "values" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`param`](js-named-calls.rofl.md#param)(X, something, something).

Declared as facts:

- <a id="own_view"></a>`own_view` — rows in this file
- <a id="goes_through"></a>`goes_through` — rows in this file

> (a table out of a field too, by any names that are gone through: `for (const k of def.keys) def.shape[k].run()`)

`all_own`(U, X) if [`by_turns`](#by_turns)(U, X, Y) and a node Y [reads the key](js-bundles.rofl.md#mem) of some node some key.

<a id="by_turns"></a>`by_turns`(U, X, E) either:

1. if all of:
   - [`in_turn`](js-named-calls.rofl.md#in_turn)(N);
   - a node U [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - U [reads a key of](js-structure.rofl.md#object_of) a node X;
   - E is X;
2. if [`by_turns`](#by_turns)(U, X, Y) and a node Y [is the value of](js-bundles.rofl.md#takes) E.

<a id="walked_by"></a>`walked_by`(U, X) if all of:
  - [`all_own`](#all_own)(U, X);
  - unless [`put_again`](#put_again)(U);
  - unless [`goes_deep`](js-named-calls.rofl.md#goes_deep)(U);
  - unless [`assign`](#assign)(something, U, something).

<a id="put_again"></a>`put_again`(U) either:

1. if all of:
   - [`all_own`](#all_own)(U, something);
   - [`holds_read`](js-named-calls.rofl.md#holds_read)(V, U);
   - [`assign`](#assign)(something, L, V);
   - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
2. if all of:
   - [`all_own`](#all_own)(U, something);
   - a node V [is the value of](js-bundles.rofl.md#takes) U;
   - [`assign`](#assign)(something, L, V);
   - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node.

`asker`(U) if [`all_own`](#all_own)(U, something).

> THE OBJECT THE CALL ITSELF HANDS, `each({ a: () => .., b: .. })`
>   hands_table[walk](X, O)   the literal O is handed for the parameter X

<a id="hands_table"></a>`hands_table`(X, O) if all of:
  - [`table_gone`](#table_gone)(X);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - Y [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

<a id="table_gone"></a>`table_gone`(X) either:

1. if [`all_own`](#all_own)(something, X);
2. if [`gone_in_pairs`](#gone_in_pairs)(something, X).

A node V is asked a job J either:

1. if all of:
   - [`walked_by`](#walked_by)(U, X);
   - a node U [is asked](js-bundles.rofl.md#does) J;
   - [`hands_table`](#hands_table)(X, O);
   - [`has`](js-jsx.rofl.md#has)(O, something, V);
2. if all of:
   - [`put_again`](#put_again)(U);
   - [`all_own`](#all_own)(U, X);
   - a node U [is asked](js-bundles.rofl.md#does) J;
   - [`hands_table`](#hands_table)(X, O);
   - [`has`](js-jsx.rofl.md#has)(O, something, V);
   - V [is a function](js-text.rofl.md#is_fn).

> `for (const [k, f] of Object.entries(o))`: the second of each pair

<a id="gone_in_pairs"></a>`gone_in_pairs`(N, X) if all of:
  - [`one_of_all`](#one_of_all)(N, C);
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "entries" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

A node is asked a job J if all of:
  - [`gone_in_pairs`](#gone_in_pairs)(N, X);
  - a node N [is asked](js-bundles.rofl.md#does) at(nth(1), a job T);
  - T [hands on](js-named-calls.rofl.md#jobs) J;
  - [`hands_table`](#hands_table)(X, O);
  - [`has`](js-jsx.rofl.md#has)(O, something, it).

> A TABLE FILLED BY NAME, `register(k, f) { this.map[k] = f }`: found by who goes through a table of that name, `each(env.map)`

A node is asked a job J if all of:
  - [`walks_field`](#walks_field)(U, K);
  - a node U [is asked](js-bundles.rofl.md#does) J;
  - [`kept_by_name`](#kept_by_name)(K, it).

<a id="walks_field"></a>`walks_field`(U, K) either:

1. if [`walked_by`](#walked_by)(U, X) and a node X [reads the key](js-bundles.rofl.md#mem) of some node a key K;
2. if all of:
   - [`walked_by`](#walked_by)(U, X);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
   - Y [reads the key](js-bundles.rofl.md#mem) of some node a key K.

<a id="walked_field"></a>`walked_field`(K) if [`walks_field`](#walks_field)(something, K).

<a id="kept_by_name"></a>`kept_by_name`(K, V) if all of:
  - [`walked_field`](#walked_field)(K);
  - some class [reads its own key](js-walk-objects.rofl.md#own_mem) O and K;
  - a node L [reads a key of](js-structure.rofl.md#object_of) O;
  - L [has the computed key](js-dataflow.rofl.md#computed_key) N;
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - [`param`](js-named-calls.rofl.md#param)(N, F, something);
  - [`param`](js-named-calls.rofl.md#param)(V, F, something).

> OUT OF A FIELD, where what is found is an object and a method of it is run there: `def.shape[k]._zod.run()`. The key `own` is all a literal holds

A node is asked at(`own`, to(a node U)) if all of:
  - [`gives_method`](#gives_method)(U);
  - [`walked_by`](#walked_by)(U, it);
  - U [is asked something](js-walk-effects.rofl.md#busy).

`has_k`(O, `own`) if [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

`lands`(V, J), in the walk if all of:
  - [`asked`](js-walk-literals.rofl.md#asked)(O, `own`, J);
  - [`has`](js-jsx.rofl.md#has)(O, something, V);
  - unless V [is a function](js-text.rofl.md#is_fn).

<a id="gives_method"></a>`gives_method`(U) if all of:
  - [`read_from`](#read_from)(N, U);
  - some invocation [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of some node some key.

<a id="read_from"></a>`read_from`(U, N) either:

1. if [`walked_by`](#walked_by)(U, something) and N is U;
2. if [`read_from`](#read_from)(M, N) and U [is the value of](js-bundles.rofl.md#takes) a node M;
3. if [`read_from`](#read_from)(M, N) and U [reads the key](js-bundles.rofl.md#mem) of a node M some key.

