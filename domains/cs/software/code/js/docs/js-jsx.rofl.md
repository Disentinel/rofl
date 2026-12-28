---
world: js-jsx
books: ast_oxc, code, flow, main, tree, walk
default: walk
---

# js-jsx

> js-jsx.rofl — WHAT JSX SAYS. `<App onSave={f}>text</App>` is written for `jsx(App, { onSave: f, children: text })`, and
> the `jsx` is the runtime of the file's compiler: a package's, or a module of the program itself.
> 
>   jsx_of(E, Nm)     the element E is of what Nm is: a name of the program, `App`, `Menu.Item`; `<div>` is of a string
>   props_of(E, P)       the object of its attributes, stood for by the opening tag P: a call hands it as one argument
>   own_call(E, F)     the program has a runtime of its own: E is a call of its function F, given what E is of and P
> 
> A package's runtime runs what E is of, a function with P, or a class made with P, which is asked its `render` and told of
> its life by names of its own. It does so when it draws, after the function E is written in has gone on: an error of
> App's leaves by the package, and no `try` around the element meets it.

Reads:

- from js-callgraph, in the code: [fn_name](js-callgraph.rofl.md#fn_name), [fn_node](js-callgraph.rofl.md#fn_node)
- from js-dataflow, in the code: [exports_value](js-dataflow.rofl.md#exports_value)
- from js-dataflow, in the flow: [node_of](js-dataflow.rofl.md#node_of)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [ctor](js-prototypes.rofl.md#ctor)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few)
- from outside these files, in the ast_oxc:
  - <a id="child"></a>`child`
  - <a id="oxc_a"></a>`oxc_a`
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="at"></a>`at`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- A node may be as `lit` `true` if [`jsx_bare`](#jsx_bare)(it).
- <a id="new"></a>A node makes an object of a class CD if [`draws_class`](#draws_class)(it, CD).

`imports` lists:

| book | book |
|---|---|
| `walk` | `ast_oxc` |
| `walk` | `value` |
| `walk` | `code` |
| `walk` | `flow` |
| `walk` | `tree` |

<a id="jsx_el"></a>`jsx_el`(E, P, Nm) if all of:
  - [`oxc_k`](#oxc_k)(E, `jsxelement`);
  - [`oxc_c`](#oxc_c)(E, `opening_element`, 0, P);
  - [`oxc_c`](#oxc_c)(P, `name`, 0, Nm).

<a id="jsx_of"></a>`jsx_of`(E, Nm) if [`jsx_el`](#jsx_el)(E, something, Nm) and [`oxc_k`](#oxc_k)(Nm, `identifier_reference` or `jsxmember_expression`).

> (the raw tree is read by relations of its own, below the walk: a rule of the walk that read it would put the whole model
> under the cut of the raw tree, and `why` would stop at every step)

<a id="jsx_member"></a>`jsx_member`(M, O, K) if all of:
  - [`oxc_k`](#oxc_k)(M, `jsxmember_expression`);
  - [`oxc_c`](#oxc_c)(M, `object`, 0, O);
  - [`oxc_c`](#oxc_c)(M, `property`, 0, I);
  - [`oxc_a`](#oxc_a)(I, `name`, K).

A node reads the key of a node O a key K if [`jsx_member`](#jsx_member)(it, O, K).

<a id="known"></a>A key K is asked for if [`jsx_member`](#jsx_member)(something, something, K).

> THE PROPS

<a id="props_of"></a>`props_of`(E, P) if [`jsx_el`](#jsx_el)(E, P, something).

`literal_obj`(P) if [`props_of`](#props_of)(something, P).

<a id="has"></a>`has`(P, K, V) if [`jsx_attr`](#jsx_attr)(P, K, X) and [`jsx_said`](#jsx_said)(X, V).

<a id="jsx_attr"></a>`jsx_attr`(P, K, X) if all of:
  - [`props_of`](#props_of)(something, P);
  - [`oxc_c`](#oxc_c)(P, `attributes`, something, X);
  - [`oxc_c`](#oxc_c)(X, `name`, 0, N);
  - [`oxc_a`](#oxc_a)(N, `name`, K).

A key K is asked for if [`jsx_attr`](#jsx_attr)(something, K, something).

<a id="jsx_said"></a>`jsx_said`(Y, V) if all of:
  - [`jsx_attr`](#jsx_attr)(something, something, Y);
  - [`oxc_c`](#oxc_c)(Y, `value`, 0, X);
  - [`jsx_value`](#jsx_value)(X, V).

<a id="jsx_value"></a>`jsx_value`(X, V) either:

1. if [`oxc_k`](#oxc_k)(X, `jsxexpression_container`) and [`oxc_c`](#oxc_c)(X, `expression`, 0, V);
2. if [`oxc_k`](#oxc_k)(X, `jsxelement` or `jsxfragment`) and V is X;
3. if all of:
   - [`jsx_attr`](#jsx_attr)(something, something, Y);
   - [`oxc_c`](#oxc_c)(Y, `value`, 0, X);
   - [`oxc_k`](#oxc_k)(X, `string_literal`);
   - V is X.

> `<input disabled/>`: true

`jsx_said`(X, X) if [`jsx_bare`](#jsx_bare)(X).

<a id="jsx_bare"></a>`jsx_bare`(X) if [`jsx_attr`](#jsx_attr)(something, something, X), unless [`child`](#child)(X, `value`, 0, something).

In the flow:

In the walk:

<a id="jsx_spread"></a>`jsx_spread`(P, X) if all of:
  - [`props_of`](#props_of)(something, P);
  - [`oxc_c`](#oxc_c)(P, `attributes`, something, Y);
  - [`oxc_c`](#oxc_c)(Y, `argument`, 0, X).

<a id="spread"></a>`spread`(P, X) if [`jsx_spread`](#jsx_spread)(P, X).

> what stands between the tags: one thing is itself, several are a list of them

<a id="jsx_kid"></a>`jsx_kid`(E, I, V) if all of:
  - [`props_of`](#props_of)(E, something);
  - [`oxc_c`](#oxc_c)(E, `children`, I, X);
  - [`jsx_value`](#jsx_value)(X, V).

<a id="jsx_kids"></a>`jsx_kids`(E, N) if [`jsx_kid`](#jsx_kid)(E, something, something) and N is the number of I such that ([`jsx_kid`](#jsx_kid)(E, I, something)).

`has`(P, X, V) either:

1. if all of:
   - [`props_of`](#props_of)(E, P);
   - [`jsx_kids`](#jsx_kids)(E, 1);
   - [`jsx_kid`](#jsx_kid)(E, something, V);
   - X is "children";
2. if all of:
   - [`props_of`](#props_of)(E, P);
   - [`jsx_kids`](#jsx_kids)(E, N);
   - N > 1;
   - X is "children";
   - V is kids(E).

<a id="elem"></a>`elem`(kids(E), V) if [`jsx_kids`](#jsx_kids)(E, N), N > 1, and [`jsx_kid`](#jsx_kid)(E, something, V).

"children" is asked for if [`jsx_kids`](#jsx_kids)(something, something).

> A RUNTIME OF THE PROGRAM'S OWN: the module every such package answers the compiler by, `jsx-runtime`

`jsx_module` includes "jsx-runtime", "jsx-dev-runtime".

`jsx_fn` includes "jsx", "jsxs", "jsxDEV".

<a id="own_runtime"></a>`own_runtime`(File) if all of:
  - [`oxc_k`](#oxc_k)(R, `program`);
  - [`at`](#at)(R, File, something);
  - N is the number of segments of File split by "/";
  - J is N - 1;
  - B is the segment J of File split by "/";
  - M is the segment 0 of B split by ".";
  - [`jsx_module`](#jsx_module)(M).

<a id="jsx_makes"></a>`jsx_makes`(F) either:

1. if all of:
   - [`own_runtime`](#own_runtime)(File);
   - F [answers to](js-callgraph.rofl.md#fn_name) a name K;
   - [`jsx_fn`](#jsx_fn)(K);
   - [`at`](#at)(F, File, something);
2. if all of:
   - [`own_runtime`](#own_runtime)(File);
   - [`exports_value`](js-dataflow.rofl.md#exports_value)(X, K, File);
   - [`jsx_fn`](#jsx_fn)(K);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
   - F is a [function](js-callgraph.rofl.md#fn_node).

<a id="own_call"></a>`own_call`(E, F) if [`jsx_makes`](#jsx_makes)(F) and [`props_of`](#props_of)(E, something).

<a id="settled"></a>`settled`(E, F) if [`own_call`](#own_call)(E, F).

<a id="arg"></a>An invocation E gets at an index N a node Nm either:

1. if [`own_call`](#own_call)(E, something), [`jsx_of`](#jsx_of)(E, Nm), and N is 0;
2. if [`own_call`](#own_call)(E, something), [`props_of`](#props_of)(E, Nm), and N is 1.

Declared as facts:

- <a id="jsx_module"></a>`jsx_module` — rows in this file
- <a id="jsx_fn"></a>`jsx_fn` — rows in this file

> and gives back what F does: `const page = <App/>; page.toString()`, a renderer that reads `page.tag`

<a id="result"></a>An invocation is asked of its result J if [`does_few`](js-walk-questions.rofl.md#does_few)(it, J) and [`own_call`](#own_call)(it, something).

> A PACKAGE'S

<a id="pkg_draws"></a>`pkg_draws`(E, Nm) if [`jsx_of`](#jsx_of)(E, Nm), unless [`own_runtime`](#own_runtime)(something).

An invocation

- <a id="callee"></a>calls what is at a node Nm if [`pkg_draws`](#pkg_draws)(it, Nm).
- gets at 0 a node P if [`pkg_draws`](#pkg_draws)(it, something) and [`props_of`](#props_of)(it, P).

<a id="new_at"></a>`new_at`(E) if [`draws_class`](#draws_class)(E, something).

<a id="draws_class"></a>`draws_class`(E, CD) if all of:
  - [`pkg_draws`](#pkg_draws)(E, Nm);
  - a node Nm [holds the node](js-dataflow.rofl.md#node_of) CD;
  - CD [stands as a class](js-prototypes.rofl.md#cls).

<a id="runs_plain"></a>`runs_plain`(E, M) if [`draws_class`](#draws_class)(E, CD) and a class CD [is built by](js-prototypes.rofl.md#ctor) M.

Life(a node E, a key K) reads the key of E K if [`pkg_draws`](#pkg_draws)(E, something) and [`life_of`](#life_of)(K).

A key K is asked for if [`pkg_draws`](#pkg_draws)(something, something) and [`life_of`](#life_of)(K).

An invocation calls what is at life(it, K) if [`draws_class`](#draws_class)(it, something) and [`life_of`](#life_of)(K).

`puts`(E, "props", P) if [`draws_class`](#draws_class)(E, something) and [`props_of`](#props_of)(E, P).

`life_of` includes "render", "componentDidMount", "componentDidUpdate", "componentWillUnmount", "shouldComponentUpdate", "componentDidCatch", "getSnapshotBeforeUpdate".

Declared as facts:

- <a id="life_of"></a>`life_of` — rows in this file

> who writes an element of App is a caller of it

In the code:

F is the nearest function of a node E if [`jsx_of`](#jsx_of)(E, something) and F [is nearest to](#nearest_v) E.

