---
world: js-fields
books: code, effect, execution, field, fixpointplan, flow, main, tree, value
default: field
---

# js-fields

> js-fields.rofl — WHAT A CALL IS HANDED, FIELD BY FIELD, AND WHERE A FIELD IS WRITTEN. Two words over the value
> layer (js-dataflow.rofl), for the questions an agent asks of a request and of a state change:
> 
>   sends[field](Name, Call, Path, Value)   a call of a function written `Name` (`fetch`, `post`, `mutateElement`)
>                                           is handed, in an argument, an object whose field Path holds the
>                                           expression Value: `method`, `headers.Accept`, `body.title` (a FormData
>                                           or URLSearchParams filled by `append`/`set`, or `JSON.stringify(o)`, is
>                                           read as its fields); two levels deep; Value is the expression, each
>                                           literal it may be and each object it holds built elsewhere
>   passes[field](Name, Param, Call, Value)  a call of a function written `Name` hands its parameter Param (the
>                                           name, or the place from 0 where the callee is not seen) Value: each
>                                           literal the argument may be, else the argument and the object it holds
>   writes_field[field](Key, Value, Site)   the field Key is written at Site: `o.k = v`, `{ k: v }` (a spread
>                                           around it, or handed to an updater, alike); Value is each literal the
>                                           value may be (`true`, `"post"`), however it got there, and where the
>                                           model knows none, the expression itself
> 
> Every Call, Value and Site is a node, so an answer says each at File:Line with its text. The object is followed
> through the value layer as far as the function that calls: `const opts = {...}; fetch(u, opts)` and a FormData
> filled in other statements read the same as one written in place, but an object a caller handed in is named and
> not opened (an element passed down through every helper would name all its fields at each). Only objects the
> program builds are read (object literals, the forms), not class instances: `f(this)` names no fields.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at)
- from js-callgraph, in the code: [callee_of](js-callgraph.rofl.md#callee_of)
- from js-callgraph, in the execution: [transfers](js-callgraph.rofl.md#transfers)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [free_global](js-dataflow.rofl.md#free_global), [obj_lit](js-dataflow.rofl.md#obj_lit)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_lit](js-dataflow.rofl.md#arg_lit), [arg_node](js-dataflow.rofl.md#arg_node), [array_elem](js-dataflow.rofl.md#array_elem), [has_lit](js-dataflow.rofl.md#has_lit), [lit_of](js-dataflow.rofl.md#lit_of), [member_key](js-dataflow.rofl.md#member_key), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign), [selects](js-dataflow.rofl.md#selects)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-named-calls, in the walk: [param](js-named-calls.rofl.md#param)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at), [node_at](js-walk-values.rofl.md#node_at)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="effect"></a>`effect`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="ref"></a>`ref`
  - <a id="value"></a>`value`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A node may be as `node` it if [`form_new`](#form_new)(it).

`imports` lists:

| book | book |
|---|---|
| `field` | `value` |
| `field` | `code` |
| `field` | `flow` |
| `field` | `tree` |
| `field` | `execution` |
| `field` | `main` |
| `main` | `field` |
| `flow` | `field` |

> A FORM: `new FormData()`, `new URLSearchParams()`, `new Headers()` (the web's, not the language's: no lib_global)
> holds what `append`/`set` put on it, and what the object it is made with holds

`form_global` includes "FormData", "URLSearchParams", "Headers".

`form_put` includes "append", "set".

<a id="form_new"></a>`form_new`(X) if all of:
  - a node X [is a transfer site](js-callgraph.rofl.md#transfers) of `new_expression`;
  - [`callee`](js-jsx.rofl.md#callee)(X, N) in the value;
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`form_global`](#form_global)(Name).

In the flow:

In the field:

<a id="form_entry"></a>`form_entry`(X, Key, V) either:

1. if all of:
   - [`form_new`](#form_new)(X);
   - a node O [holds the node](js-dataflow.rofl.md#node_of) X;
   - [`member_key`](js-dataflow.rofl.md#member_key)(N, O, Put);
   - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node N;
   - [`form_put`](#form_put)(Put);
   - [`arg_lit`](js-dataflow.rofl.md#arg_lit)(C, 0, Key);
   - C [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
2. if all of:
   - [`form_new`](#form_new)(X);
   - an invocation X [is handed](js-dataflow.rofl.md#arg_node) at 0 a node O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [the member](js-dataflow.rofl.md#member_value) Key of O holds a node V.

Declared as facts:

- <a id="form_global"></a>`form_global` — rows in this file
- <a id="form_put"></a>`form_put` — rows in this file

> what an expression holds as fields where it is written: an object literal, a form it may be (filled anywhere), and
> `JSON.stringify(o)` as o

<a id="fields_here"></a>`fields_here`(E, Key, V) either:

1. if a node E [is an object literal](js-dataflow.rofl.md#obj_lit) and [the member](js-dataflow.rofl.md#member_value) Key of E holds a node V;
2. if a node E [holds the node](js-dataflow.rofl.md#node_of) X and [`form_entry`](#form_entry)(X, Key, V);
3. if all of:
   - a call E [calls the static](js-globals.rofl.md#es_static_call) "stringify" of "JSON" from some release;
   - E [is handed](js-dataflow.rofl.md#arg_node) at 0 a node O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [the member](js-dataflow.rofl.md#member_value) Key of O holds a node V.

> the name a call is written with: `f(...)` and `x.f(...)`

<a id="call_name"></a>`call_name`(C, Name) either:

1. if [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node N and [`ref`](#ref)(N, Name);
2. if [the callee](js-callgraph.rofl.md#callee_of) of a call C [selects](js-dataflow.rofl.md#selects) Name and `string` is type_of(Name).

> an argument's fields: what is written in it, and an object literal built in the same function and passed by name
> (`const opts = { ... }; fetch(url, opts)`). An object that came from elsewhere is not opened: an element handed
> down through every helper would name all its fields at each of them

<a id="sends_top"></a>`sends_top`(C, Key, V) either:

1. if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and [`fields_here`](#fields_here)(X, Key, V);
2. if all of:
   - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at some index a node O;
   - O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - F [is nearest to](#nearest_v) O;
   - F [is nearest to](#nearest_v) C;
   - [the member](js-dataflow.rofl.md#member_value) Key of O holds V.

<a id="sends_at"></a>`sends_at`(Name, C, Key, V) if [`sends_top`](#sends_top)(C, Key, V) and [`call_name`](#call_name)(C, Name).

`sends_at`(Name, C, Path, V2) if all of:
  - [`sends_top`](#sends_top)(C, Key, V);
  - [`fields_here`](#fields_here)(V, K2, V2);
  - [`call_name`](#call_name)(C, Name);
  - `string` is type_of(Key);
  - `string` is type_of(K2);
  - P0 is concat(Key, ".");
  - Path is concat(P0, K2).

> a field's value is said as the expression, each literal it may be, and each object the flow says it holds that is
> built elsewhere (`body: payload.buffer`, where the payload is made): what the agent read the helper for

<a id="sends"></a>`sends`(Name, C, Path, V) if [`sends_at`](#sends_at)(Name, C, Path, V).

`sends`(Name, C, Path, L) if [`sends_at`](#sends_at)(Name, C, Path, V) and [`value_lit`](#value_lit)(V, L).

`sends`(Name, C, Path, N) if all of:
  - [`sends_at`](#sends_at)(Name, C, Path, V);
  - [`value_node`](#value_node)(V, N);
  - N differs from V.

`sends`(Name, C, Path, N) if all of:
  - [`sends_at`](#sends_at)(Name, C, Path, V);
  - a node V [reads a key of](js-structure.rofl.md#object_of) a node X;
  - [`value_node`](#value_node)(X, N).

<a id="value_lit"></a>`value_lit`(V, L) either:

1. if a node V [holds the literal](js-dataflow.rofl.md#lit_of) L;
2. if a node V [is found to be](js-walk-values.rofl.md#lit_at) L.

<a id="value_node"></a>`value_node`(V, N) either:

1. if a node V [holds the node](js-dataflow.rofl.md#node_of) N;
2. if a node V [is found to point to](js-walk-values.rofl.md#node_at) a node N.

> what a request carries out of the program is asked across functions, what other calls are handed is read in place

In the flow:

`value_asked`(V) if [`request`](#request)(C) and [`sends_top`](#sends_top)(C, something, V).

`value_asked`(X) if all of:
  - [`request`](#request)(C);
  - [`sends_top`](#sends_top)(C, something, V);
  - a node V [reads a key of](js-structure.rofl.md#object_of) a node X.

In the field:

<a id="request"></a>`request`(C) if all of:
  - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and K;
  - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, K, E);
  - [`effect`](#effect)(E, `net`).

> A HANDED VALUE: what each call of a function written `Name` hands its parameter Param (its name, where the call
> reaches a function the model sees; its place from 0 where not): each literal the argument may be, however it got
> there, and where the model knows none, the argument itself, and the object it holds if built elsewhere

<a id="param_name"></a>`param_name`(G, I, Name) if [`param`](js-named-calls.rofl.md#param)(G, I, P) in the value and [`binds`](js-walk.rofl.md#binds)(P, Name) in the value.

<a id="named_arg"></a>`named_arg`(C, I) if an invocation C [may run](js-answers.rofl.md#may_run) G and [`param_name`](#param_name)(G, I, something).

<a id="arg_param"></a>`arg_param`(C, I, Param) either:

1. if an invocation C [may run](js-answers.rofl.md#may_run) G and [`param_name`](#param_name)(G, I, Param);
2. if all of:
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) some node at I;
   - Param is I;
   - unless [`named_arg`](#named_arg)(C, I).

<a id="passes_at"></a>`passes_at`(Name, Param, C, X) if all of:
  - [`call_name`](#call_name)(C, Name);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`arg_param`](#arg_param)(C, I, Param).

<a id="passes"></a>`passes`(Name, Param, C, L) either:

1. if [`passes_at`](#passes_at)(Name, Param, C, Y) and a node Y [holds the literal](js-dataflow.rofl.md#lit_of) L;
2. if [`passes_at`](#passes_at)(Name, Param, C, L), unless [`has_lit`](js-dataflow.rofl.md#has_lit)(L);
3. if all of:
   - [`passes_at`](#passes_at)(Name, Param, C, Y);
   - a node Y [holds the node](js-dataflow.rofl.md#node_of) L;
   - L differs from Y;
   - unless [`has_lit`](js-dataflow.rofl.md#has_lit)(Y);
4. if all of:
   - [`passes_at`](#passes_at)(Name, Param, C, Y);
   - a node Y [reads a key of](js-structure.rofl.md#object_of) a node X;
   - X [holds the node](js-dataflow.rofl.md#node_of) L;
   - unless [`has_lit`](js-dataflow.rofl.md#has_lit)(Y).

> (such an argument is said by its own text, not by the line of its call)

<a id="handed_at"></a>`handed_at`(X, File, Line, Name, I) if all of:
  - [`passes_at`](#passes_at)(Name, something, C, X);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`at`](#at)(C, File, Line);
  - unless [`has_lit`](js-dataflow.rofl.md#has_lit)(X).

`whole` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `passes` | `field` | `handed_at` | `field` |

> A WRITE: a property of an object literal, and an assignment to a member. What a database is asked for writes nothing:
> `db.user.findMany({ where: { disabled: true }, select: { disabled: true } })`, to any depth (`OR: [{ .. }]`)

`query_verb` includes "findFirst", "findFirstOrThrow", "findMany", "findUnique", "findUniqueOrThrow", "create", "createMany", "createManyAndReturn", "update", "updateMany", "updateManyAndReturn", "upsert", "delete", "deleteMany", "count", "aggregate", "groupBy".

`query_key` includes "where", "select", "include", "omit", "orderBy", "cursor", "having".

<a id="asks_in"></a>`asks_in`(V) either:

1. if all of:
   - [`query_verb`](#query_verb)(K);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(X, P) in the value;
   - a node P [spells](js-structure.rofl.md#key_name) W;
   - [`query_key`](#query_key)(W);
   - [`value`](#value)(P, V);
2. if all of:
   - [`asks_obj`](#asks_obj)(O);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`value`](#value)(P, V);
3. if [`asks_in`](#asks_in)(X) and a node X [has the element](js-dataflow.rofl.md#array_elem) at some index V.

<a id="asks_obj"></a>`asks_obj`(O) if [`asks_in`](#asks_in)(O) and a node O [is an object literal](js-dataflow.rofl.md#obj_lit).

<a id="field_site"></a>`field_site`(Key, V, P) either:

1. if all of:
   - a node O [is an object literal](js-dataflow.rofl.md#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`value`](#value)(P, V);
   - a node P [spells](js-structure.rofl.md#key_name) Key;
   - unless [`asks_obj`](#asks_obj)(O);
2. if all of:
   - a node L [reads a key of](js-structure.rofl.md#object_of) some node;
   - L [selects](js-dataflow.rofl.md#selects) Key;
   - [`assign`](#assign)(P, L, V);
   - P [is plain](js-dataflow.rofl.md#plain_assign).

<a id="writes_field"></a>`writes_field`(Key, Lit, S) either:

1. if [`field_site`](#field_site)(Key, V, S) and a node V [holds the literal](js-dataflow.rofl.md#lit_of) Lit;
2. if [`field_site`](#field_site)(Key, Lit, S), unless [`has_lit`](js-dataflow.rofl.md#has_lit)(Lit).

Declared as facts:

- <a id="query_verb"></a>`query_verb` — rows in this file
- <a id="query_key"></a>`query_key` — rows in this file

