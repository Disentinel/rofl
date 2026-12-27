---
world: js-structure
books: audit, code, main, tree, value
default: code
---

# js-structure

> js-structure.rofl — the GENERIC structure over a captured AST. No domain
> knowledge: everything here is true of any tree the scanner emits.
>   ast_in      parent/child, forgetting field and position
>   ast_within  the ancestor relation, ast_in's transitive closure
>   ast_name    the `name` attribute; ast_value the `value` attribute — thin
>               renames that claim nothing (`name` on an Identifier and on a
>               JSX attribute are one fact here)

> THE THREE ARE ALIASES (docs/data-structures.md): each reads its source and
> the Rust engine stores no row of one where no witness is kept.

Reads:

- from js-callgraph: [fn_node](js-callgraph.rofl.md#fn_node)
- from js-dataflow: [declarator_id](js-dataflow.rofl.md#declarator_id), [obj_lit](js-dataflow.rofl.md#obj_lit), [pat_computed](js-dataflow.rofl.md#pat_computed), [pat_in](js-dataflow.rofl.md#pat_in), [symbol_key](js-dataflow.rofl.md#symbol_key), [symbol_ref](js-dataflow.rofl.md#symbol_ref)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-model: [ast_node](js-model.rofl.md#ast_node)
- from js-named-calls, in the walk: [param](js-named-calls.rofl.md#param)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language, in the main: [strict](js-walk-language.rofl.md#strict)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="decl"></a>`decl`
  - <a id="discards"></a>`discards`
  - <a id="executes_if"></a>`executes_if`
  - <a id="hoisted"></a>`hoisted`
  - <a id="import_meta"></a>`import_meta`
  - <a id="iterates"></a>`iterates`
  - <a id="key"></a>`key`
  - <a id="key_expr"></a>`key_expr`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="member"></a>`member`
  - <a id="member_expr"></a>`member_expr`
  - <a id="new_target"></a>`new_target`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="private"></a>`private`
  - <a id="ref"></a>`ref`
  - <a id="rest_props"></a>`rest_props`
  - <a id="spread_args"></a>`spread_args`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| <a id="noun-meta_property"></a>a meta property | a node of kind `meta_property` |
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

`imports` lists:

| book | book |
|---|---|
| `code` | `value` |
| `code` | `tree` |
| `flow` | `value` |
| `flow` | `tree` |
| `flow` | `value` |
| `flow` | `tree` |
| `audit` | `value` |
| `audit` | `tree` |

> the world of execution (suspends, hidden_call, transfers, fallback, coerces) and narrows in [type]: the doc's «Миры поведения»

`imports` lists:

| book | book |
|---|---|
| `execution` | `value` |
| `execution` | `tree` |
| `execution` | `code` |
| `execution` | `flow` |
| `execution` | `main` |
| `code` | `execution` |
| `flow` | `execution` |
| `audit` | `execution` |
| `flow` | `execution` |
| `type` | `code` |
| `type` | `flow` |
| `code` | `type` |
| `flow` | `type` |

> the object a member reads, whether its key is a name or computed

<a id="object_of"></a>A node M reads a key of a node O either:

1. if [`member`](#member)(M, O, something);
2. if [`member_expr`](#member_expr)(M, O, something);
3. if [`pattern_prop`](#pattern_prop)(O, something, M), and some node [holds in its pattern](js-dataflow.rofl.md#pat_in) O and M;
4. if [`pat_computed`](js-dataflow.rofl.md#pat_computed)(O, M, something), and some node [holds in its pattern](js-dataflow.rofl.md#pat_in) O and M.

> the static name a member reads; a private name is no property

<a id="prop_name"></a>A node M names the key of a node O a key K either:

1. if [`member`](#member)(M, O, K), unless [`private`](#private)(M);
2. if [`pattern_prop`](#pattern_prop)(O, K, M), and some node [holds in its pattern](js-dataflow.rofl.md#pat_in) O and M.

> the I-th argument of a call, or what it spreads

<a id="argument_at"></a>An invocation is given at an index I a node X if [`callee`](js-jsx.rofl.md#callee)(it, something) in the value and [`nth`](#nth)(it, I, X).

> the I-th argument as the tree has it: a spread is its own node, not what it spreads

<a id="arg_node"></a>An invocation C is handed at an index I a node X either:

1. if C [is given](#argument_at) at I X, unless [`spread_args`](#spread_args)(C, I, something);
2. if [`spread_args`](#spread_args)(C, I, X).

> ORDER OF EXECUTION. The step of a strict sequence B at position I, as the tree has it: the child of B that holds
> the step (the statement around an expression, the label around a statement), whatever the sequence is: a block,
> the arguments of a call, the operands of an operator. B runs its steps in the order of I.

`seq_at` of B, I and S is read through its rules and never stored.

<a id="seq_at"></a>A node B runs in order at an index I a step S either:

1. if all of:
   - [`nth`](#nth)(B, I, S);
   - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
   - [`parent`](#parent)(B, S);
2. if all of:
   - [`nth`](#nth)(B, I, X);
   - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
   - [`parent`](#parent)(S, X);
   - [`parent`](#parent)(B, S);
   - unless [`executes_if`](#executes_if)(S, X, `matches`).

> what a step holds: what is inside it, and an expression statement's expression, which is the step itself

`step_in` of S and X is read through its rules and never stored.

<a id="step_in"></a>A step S runs within the step X either:

1. if some node [runs in order](#seq_at) at some index S and [`inside`](#inside)(S, X);
2. if [`discards`](#discards)(something, S) and X is S.

<a id="ast_in"></a>`ast_in` of P and C is another name for `ast_child` of P, _, _ and C.

> THE EDGES ARE A FOREST (one parent for each node, no cycle), and `ast_within`
> is their transitive closure, strict: the declaration promises the one and
> defines the other (docs/data-structures.md). The TypeScript engine derives the
> closure by the two rules it stands for; the Rust engine answers it from the
> tree and stores none of its rows where no witness is kept.

Each child of `ast_in` has one parent and no node is its own ancestor, and `ast_within` holds of each node and every ancestor of it.

<a id="ast_name"></a>`ast_name` of N and V is another name for `ast_attr` of N, name and V.

> THE NAME THE KEY OF A MEMBER STANDS FOR, wherever a key appears, written
> once: a name, or a literal written as the key (`{ "x-id": 1 }`, `{ ["x-id"]: 1 }`,
> `{ 1: x }`), by the role `key`. A private member is no such name: `#x` and `x`
> are two members. A well-known symbol is a key too, found where globals are
> (domains/cs/software/code/js/rules/js-dataflow.rofl, `symbol_ref`); `obj[someVar]` has no static name.

`key_name` has one N for each M.

<a id="key_name"></a>A node M spells N either:

1. if all of:
   - [`key`](#key)(M, N);
   - unless [`private`](#private)(M);
   - unless [`key_index`](#key_index)(N, something);
2. if [`key`](#key)(M, S) and [`key_index`](#key_index)(S, N), unless [`private`](#private)(M).

> A KEY IS ITS TEXT: `o['1']`, `o[1]` and `{ 1: x }` are one member, and `o[true]` is `o.true`. The model keeps an
> index as the integer (arrays read it so), so a key written as the digits of one, with no leading zero, is that
> integer, read digit by digit off the string; `true`, `false`, `null` and `undefined` are their names.

<a id="key_digit"></a>`key_digit` lists:

| arg 1 | arg 2 |
|---|---|
| "0" | 0 |
| "1" | 1 |
| "2" | 2 |
| "3" | 3 |
| "4" | 4 |
| "5" | 5 |
| "6" | 6 |
| "7" | 7 |
| "8" | 8 |
| "9" | 9 |

<a id="key_word"></a>`key_word` lists:

| arg 1 | arg 2 |
|---|---|
| `true` | "true" |
| `false` | "false" |
| `null` | "null" |
| `undefined` | "undefined" |

<a id="key_text"></a>`key_text`(S) if [`key`/`literal`](#key)(something, S) and `string` is type_of(S).

`key_text`(S) if [`literal`](#literal)(something, bigint(S)).

`key_text`(T) if all of:
  - [`key_text`](#key_text)(S);
  - N is the length of S;
  - N > 1;
  - "-" is the character 0 of S;
  - M is N - 1;
  - T is the substring of S from 1 of length M.

<a id="key_digits"></a>`key_digits`(S, E, V) either:

1. if all of:
   - [`key_text`](#key_text)(S);
   - N is the length of S;
   - N > 0;
   - N < 16;
   - C is the character 0 of S;
   - [`key_digit`](#key_digit)(C, V);
   - E is 1;
2. if all of:
   - [`key_digits`](#key_digits)(S, K, W);
   - N is the length of S;
   - K < N;
   - C is the character K of S;
   - [`key_digit`](#key_digit)(C, D);
   - E is K + 1;
   - V is W * 10 + D.

<a id="key_index"></a>`key_index`(S, V) either:

1. if [`key_digits`](#key_digits)(S, 1, V) and 1 is the length of S;
2. if all of:
   - [`key_digits`](#key_digits)(S, L, V);
   - L is the length of S;
   - L > 1;
   - C is the character 0 of S;
   - C differs from "0";
3. if all of:
   - [`key_text`](#key_text)(S);
   - N is the length of S;
   - N > 1;
   - "-" is the character 0 of S;
   - M is N - 1;
   - T is the substring of S from 1 of length M;
   - [`key_index`](#key_index)(T, U);
   - U > 0;
   - V is 0 - U.

A node M spells N either:

1. if [`key_expr`](#key_expr)(M, E) and a node E [is the well known symbol](js-dataflow.rofl.md#symbol_ref) N;
2. if [`key_expr`](#key_expr)(M, E) and [`symbol_key`](js-dataflow.rofl.md#symbol_key)(E, N).

<a id="ast_value"></a>`ast_value` of N and V is another name for `ast_attr` of N, value and V.

> A write by an operator expression: `x = v`, `x ||= v` and `x += v` put the right operand R into the place L. The
> first two give R or the old value; `+=` gives a new value from the old one; `x++` has no right operand and is no
> assignment here, a declarator and the default of a pattern are not written by an operator.

<a id="assign_op"></a>`assign_op`(X, L, R) either:

1. if [`assign`](#assign)(X, L, R) and [`gives`](js-walk-effects.rofl.md#gives)(X, R) in the value;
2. if [`assign`](#assign)(X, L, something) and [`logical`](#logical)(X, something, L, R);
3. if [`assign`](#assign)(X, L, something) and [`binary`](#binary)(X, something, L, R).

<a id="value_write"></a>`value_write`(X, L, R) if [`assign_op`](#assign_op)(X, L, R), unless [`binary`](#binary)(X, something, something, something).

<a id="compound_write"></a>`compound_write`(X, L) if [`assign_op`](#assign_op)(X, L, something) and [`binary`](#binary)(X, something, something, something).

> a write whose new value the model computes nothing of, `x += v` and `x++`

<a id="open_write"></a>`open_write`(Y, L) either:

1. if [`compound_write`](#compound_write)(Y, L);
2. if [`assign`](#assign)(Y, L, Y).

> A write whose value is only sometimes the source: the default of a pattern or a parameter, and `||=`, `&&=`, `??=`.
> `x = v` and a declarator's init are unconditional.
> an object pattern: it takes properties, or it is a pattern that takes nothing and does not iterate

<a id="object_pat"></a>`object_pat`(P) either:

1. if [`pattern_prop`](#pattern_prop)(P, something, something), unless [`assign`](#assign)(P, P, something);
2. if [`rest_props`](#rest_props)(P, something);
3. if [`pat_computed`](js-dataflow.rofl.md#pat_computed)(P, T, something), and some node [holds in its pattern](js-dataflow.rofl.md#pat_in) P and T;
4. if all of:
   - some declarator [binds the pattern](js-dataflow.rofl.md#declarator_id) P;
   - unless [`binds`](js-walk.rofl.md#binds)(P, something) in the value;
   - unless [`iterates`](#iterates)(P, P, something);
   - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) P and some target;
5. if all of:
   - [`param`](js-named-calls.rofl.md#param)(something, something, P) in the value;
   - unless [`binds`](js-walk.rofl.md#binds)(P, something) in the value;
   - unless [`iterates`](#iterates)(P, P, something);
   - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) P and some target.

> a place a pattern can stand in, with nothing in it: no name, no member, no entry, no iteration. It takes nothing and is no array.

<a id="pattern_slot"></a>`pattern_slot`(S) either:

1. if some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and S;
2. if [`assign`](#assign)(something, S, something);
3. if [`decl`](#decl)(S, `catch`).

`object_pat`(P) if all of:
  - [`pattern_slot`](#pattern_slot)(P);
  - unless [`binds`](js-walk.rofl.md#binds)(P, something) in the value;
  - unless [`ref`](#ref)(P, something);
  - unless [`member`](#member)(P, something, something);
  - unless [`member_expr`](#member_expr)(P, something, something);
  - unless [`iterates`](#iterates)(P, P, something);
  - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) P and some target;
  - unless [`assign`](#assign)(P, P, something).

> an expression that makes a value of its own, where it stands: an object, an array, a function that is not a
> declaration and not a member (a declaration is hoisted, a member is had)

<a id="value_expr"></a>`value_expr`(E) either:

1. if a node E [is an object literal](js-dataflow.rofl.md#obj_lit);
2. if [`array`](#array)(E);
3. if all of:
   - E is a [function](js-callgraph.rofl.md#fn_node);
   - unless [`hoisted`](#hoisted)(E, something);
   - unless [`has`](js-jsx.rofl.md#has)(something, E) in the value.

> a for-of: the S of iterates that is not the pattern it is

<a id="for_of"></a>A node is a for of if [`iterates`](#iterates)(it, L, something) and it differs from L.

<a id="pattern_target"></a>`pattern_target`(L) either:

1. if [`pattern_prop`](#pattern_prop)(something, something, L);
2. if [`pattern_elem`](#pattern_elem)(something, something, L);
3. if [`param`](js-named-calls.rofl.md#param)(something, something, L) in the value.

<a id="conditional_write"></a>`conditional_write`(W) either:

1. if [`assign`](#assign)(W, L, something) and [`pattern_target`](#pattern_target)(L);
2. if [`assign`](#assign)(W, something, something) and [`logical`](#logical)(W, something, something, something).

> ONE KIND, TWO CONSTRUCTS, AND THE DISCRIMINATOR IS A CHILD. `new.target` and
> `import.meta` are both a `meta_property` with zero attributes; three layers
> need the form and none owns it. Keyed on `meta`, the reserved word the
> grammar switches on: a future `import.defer` is still (meta="import").

<a id="meta_form"></a>A node M has the meta form N either:

1. if [`new_target`](#new_target)(M) and N is `new_target`;
2. if [`import_meta`](#import_meta)(M) and N is `import_meta`.

> a third form nothing classifies, and a node answering as both (the mutant
> keying the first arm on the wrong word gives every `import.meta` two forms)

In the audit:

<a id="meta_unformed"></a>A [meta property](#noun-meta_property) has no meta form unless it [has the meta form](#meta_form) some name.

<a id="meta_form_conflict"></a>A node has two forms X and B if it [has the meta form](#meta_form) X, it [has the meta form](#meta_form) B, and X differs from B.

