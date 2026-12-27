---
world: js-walk-options
books: code, flow, main, type, value, walk
default: walk
---

# js-walk-options

> js-walk-options.rofl — FUNCTIONS THAT CAME IN AN OBJECT OF OPTIONS, for the walk of values (js-walk.rofl). A compiler is handed
> `{ lists: [...a, ...b], tables: extend({}, a, b), onError }`, keeps it far from where it was written, and runs what it holds
> (world js_by_name, examples/checks/by-name/src/options.js, hooks.ts, casts.ts).

> `const fn = model[hook] as Hook; fn && fn(el)`, `const s = own[k] || (more && more[k]); s(..)`: the member is run as the name is.
> So is that of `has(T, k) ? T[k] : T.plain`, unless T is a table in sight that nothing is put on later: all it
> holds is run there by `from_table`, and which key came is not asked. Asked of two settings that name one, in the chat of vscode, it
> kept the whole of src/vs from ending

Reads:

- from js-bundles: [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [cast](js-callgraph.rofl.md#cast), [type_at](js-callgraph.rofl.md#type_at)
- from js-dataflow, in the code: [computed_key](js-dataflow.rofl.md#computed_key), [obj_prop](js-dataflow.rofl.md#obj_prop), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [has_node](js-dataflow.rofl.md#has_node), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [node_of](js-dataflow.rofl.md#node_of)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [spread](js-jsx.rofl.md#spread)
- from js-named-calls: [filled_here](js-named-calls.rofl.md#filled_here), [run_as](js-named-calls.rofl.md#run_as)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [elof](js-text.rofl.md#elof), [written](js-text.rofl.md#written)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-forms: [from_table](js-walk-forms.rofl.md#from_table), [in_sight_table](js-walk-forms.rofl.md#in_sight_table), [key_goes_along](js-walk-forms.rofl.md#key_goes_along), [table_at](js-walk-forms.rofl.md#table_at), [table_fn](js-walk-forms.rofl.md#table_fn)
- from js-walk-lists: [in_bag](js-walk-lists.rofl.md#in_bag)
- from js-walk-literals: [asked](js-walk-literals.rofl.md#asked)
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="enumerates"></a>`enumerates`
  - <a id="logical"></a>`logical`
  - <a id="spread_args"></a>`spread_args`
  - <a id="unary"></a>`unary`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A node is the value of a node O if [`cast_names`](#cast_names)(it, O).

`run_as`(X) if [`run_behind`](#run_behind)(X) and a node X [has the computed key](js-dataflow.rofl.md#computed_key) some node.

<a id="run_behind"></a>`run_behind`(X) either:

1. if [`run_as`](js-named-calls.rofl.md#run_as)(E) and [`run_through`](#run_through)(E, X);
2. if [`run_behind`](#run_behind)(E) and [`run_through`](#run_through)(E, X).

<a id="run_through"></a>`run_through`(E, X) either:

1. if [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
2. if [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value and [`logical`](#logical)(E, something, something, something);
3. if [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value, unless [`of_near_table`](#of_near_table)(X).

<a id="of_near_table"></a>`of_near_table`(X) if all of:
  - a node X [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`table_fn`](js-walk-forms.rofl.md#table_fn)(O, something);
  - unless [`put_later`](#put_later)(O).

<a id="put_later"></a>`put_later`(O) if all of:
  - [`assign`](#assign)(something, L, something);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O).

> `context.tables[name](node)`, where the table came from further than its text: any function it holds. Where the table is in sight this
> is `from_table` (js-walk-forms.rofl). Only the run goes to look for the table, as `put(run_any, U)`, a job like any write; and only where the
> table is a member under a name some object of the program keeps a table under: asked of any object read by a computed key,
> `arr[method]()` on what may be every list there is, vue did not end

A node is asked put(`run_any`, U) if [`far_table`](#far_table)(U, it).

<a id="far_table"></a>`far_table`(U, X) if [`far_run`](#far_run)(something, U) and [`far_read`](#far_read)(U, X).

<a id="far_read"></a>`far_read`(U, X) if all of:
  - a node U [is an element of](js-text.rofl.md#elof) a node X;
  - [`kept_as`](#kept_as)(X, something);
  - unless [`in_sight_table`](js-walk-forms.rofl.md#in_sight_table)(U).

<a id="to_far"></a>`to_far`(U) if [`far_read`](#far_read)(U, something).

`to_far`(F) if [`to_far`](#to_far)(U) and a node F [is the value of](js-bundles.rofl.md#takes) a node U.

<a id="far_run"></a>`far_run`(C, U) either:

1. if [`to_far`](#to_far)(U) and an invocation C [calls what is at](js-jsx.rofl.md#callee) a node U;
2. if all of:
   - [`far_run`](#far_run)(C, F);
   - a node F [is the value of](js-bundles.rofl.md#takes) a node U;
   - [`to_far`](#to_far)(U).

<a id="kept_as"></a>`kept_as`(X, K) either:

1. if [`names_table`](#names_table)(K) and a node X [reads the key](js-bundles.rofl.md#mem) of some node a key K;
2. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`kept_as`](#kept_as)(Y, K).

<a id="names_table"></a>`names_table`(K) if [`has`](js-jsx.rofl.md#has)(something, K, V) and [`table_at`](js-walk-forms.rofl.md#table_at)(V, something).

<a id="run_any_of"></a>`run_any_of`(O, U) if [`written`](js-text.rofl.md#written)(O, `run_any`, U).

A node S is asked a job N either:

1. if all of:
   - [`run_any_of`](#run_any_of)(O, U);
   - [`written`](js-text.rofl.md#written)(O, `copied`, S);
   - N is put(`run_any`, U);
2. if all of:
   - [`run_any_of`](#run_any_of)(O, U);
   - [`spread`](js-jsx.rofl.md#spread)(O, S);
   - N is put(`run_any`, U);
3. if all of:
   - [`run_any_of`](#run_any_of)(O, U);
   - [`table_fn`](js-walk-forms.rofl.md#table_fn)(O, S);
   - [`far_run`](#far_run)(C, U);
   - N is run(C).

> a table made of tables, `extend({}, more, own)`, `{ ...more, on }`, is in sight where they are

`table_at`(C, O) either:

1. if [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C) and [`table_at`](js-walk-forms.rofl.md#table_at)(S, O);
2. if [`spread`](js-jsx.rofl.md#spread)(C, S) and [`table_at`](js-walk-forms.rofl.md#table_at)(S, O).

> `strats[k](to[k], from[k])` runs each function of the table; each handed what lies under its key (`key_goes_along`)

`runs`(C, F), in the walk if all of:
  - [`from_table`](js-walk-forms.rofl.md#from_table)(U, V);
  - [`key_goes_along`](js-walk-forms.rofl.md#key_goes_along)(C, U);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> `exits.push(...more)`: what lies in more lies in exits

`puts`(X, `all_of`, Y) if all of:
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, something);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key P;
  - [`adds`](js-text.rofl.md#adds)(P, something);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
  - [`spread_args`](#spread_args)(C, something, Y).

A node is asked a job N if all of:
  - [`asked`](js-walk-literals.rofl.md#asked)(B, `each` or nth(something), J);
  - [`written`](js-text.rofl.md#written)(B, `all_of`, it);
  - N is at(`each`, J).

> `now = Object.assign({}, defaults); let k; for (k in options) now[k] = options[k]`: an object made there and filled, by a name
> declared before the loop, and only where the loop writes under that name

`in_the_text`(T) if all of:
  - [`filled_here`](js-named-calls.rofl.md#filled_here)(T);
  - a node T [is the value of](js-bundles.rofl.md#takes) a node C;
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(X, C);
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(X).

`walked_name`(D) if all of:
  - [`enumerates`](#enumerates)(something, T, something);
  - a node T [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`writes_under`](#writes_under)(D).

<a id="writes_under"></a>`writes_under`(D) if all of:
  - [`assign`](#assign)(something, N, something);
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) E;
  - E [sees](js-dataflow.rofl.md#sees_binder) D.

> `(node.type as typeof Impl).run(node, tools)`: whoever handed the node in, the cast names the one object it is. Of an object written
> out in sight, whose functions are run there; a value that is in sight itself says what it is (`{ .. } as typeof defaults`)

<a id="cast_names"></a>`cast_names`(E, O) if all of:
  - [`cast`](js-callgraph.rofl.md#cast)(E);
  - [`type_at`](js-callgraph.rofl.md#type_at)(E, T);
  - [`unary`](#unary)(T, "typeof", Q) in the type;
  - a node Q [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`table_fn`](js-walk-forms.rofl.md#table_fn)(O, something);
  - [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
  - unless [`has_node`](js-dataflow.rofl.md#has_node)(X).

> `const { message } = rows[key]; message(..)`, `rows[key].message(..)`: a table in sight whose rows are objects; the member asked for is
> run in each row that has it, and which key came is not asked, as with a table of functions

A node is asked run(C) if all of:
  - [`inner_run`](#inner_run)(C, N);
  - [`inner_says`](#inner_says)(N, R, K);
  - [`has`](js-jsx.rofl.md#has)(R, K, it).

<a id="inner_run"></a>`inner_run`(C, N) either:

1. if [`inner_name`](#inner_name)(N) and an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
2. if all of:
   - [`inner_run`](#inner_run)(C, F);
   - a node F [is the value of](js-bundles.rofl.md#takes) a node N;
   - [`inner_name`](#inner_name)(N).

<a id="inner_name"></a>`inner_name`(N) if [`inner_says`](#inner_says)(N, something, something).

`inner_name`(F) if [`inner_name`](#inner_name)(N) and a node F [is the value of](js-bundles.rofl.md#takes) a node N.

<a id="inner_says"></a>`inner_says`(N, R, K) if [`inner_of`](#inner_of)(U, R) and a node N [reads the key](js-bundles.rofl.md#mem) of a node U a key K.

<a id="inner_of"></a>`inner_of`(U, R) if all of:
  - a node U [is an element of](js-text.rofl.md#elof) a node X;
  - [`inners_at`](#inners_at)(X, O);
  - [`inner_in`](#inner_in)(O, R).

`inner_of`(Y, R) if [`inner_of`](#inner_of)(U, R) and a node Y [is the value of](js-bundles.rofl.md#takes) a node U.

<a id="inners_at"></a>`inners_at`(O, N) either:

1. if [`inner_in`](#inner_in)(O, something) and N is O;
2. if [`inners_at`](#inners_at)(Y, N) and O [is the value of](js-bundles.rofl.md#takes) a node Y.

<a id="inner_in"></a>`inner_in`(O, R) if all of:
  - a node O [has the property](js-dataflow.rofl.md#obj_prop) some node holding a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) R;
  - [`table_fn`](js-walk-forms.rofl.md#table_fn)(R, something).

