---
world: js-effects
books: audit, code, execution, flow, main, tree, value
default: flow
---

# js-effects

> js-effects.rofl — THE EFFECT LAYER. domains/cs/software/code/js/facts/js-effects.rofl declares
> `layer(effect)`, the Koka taxonomy (`eff_name`, `eff_row`, `eff_alias`,
> `eff_label`, `eff_heap`) and the verdicts; this file is the ORDER those
> verdicts are about, the rules that put a node into it, and the audits.
> 
> Three orders live in this tree and are deliberately not merged: ES releases
> (era layer, a total order in time, no join), runtime versions (a subkind
> order, no join — node20 and a browser have no common runtime), and this
> lattice, which HAS a join and a meet because it is asked exactly those two
> questions: a body's effect from its statements', and whether one call is at
> least as effectful as another. They share the word and nothing else.

Reads:

- from domains/cs/software/code/js/facts/js-effects.rofl, in the main:
  - <a id="eff_alias"></a>An effect X is an alias of an effect P (`eff_alias(X, P)`)
  - <a id="eff_heap"></a>A heap H is a heap (`eff_heap(H)`)
  - <a id="eff_label"></a>An effect label L is a label at a host H (`eff_label(L, H)`)
  - <a id="eff_name"></a>An effect N is in the lattice (`eff_name(N)`)
  - <a id="eff_origin"></a>An origin O is an origin (`eff_origin(O)`)
- from js-ambient: [eff_here](js-ambient.rofl.md#eff_here), [eff_operation](js-ambient.rofl.md#eff_operation), [eff_surface](js-ambient.rofl.md#eff_surface)
- from js-ambient, in the main: [ambient_effect](js-ambient.rofl.md#ambient_effect), [surface_origin](js-ambient.rofl.md#surface_origin)
- from js-answers, in the code: [runs_here](js-answers.rofl.md#runs_here)
- from js-answers, in the effect: [effect_of](js-answers.rofl.md#effect_of)
- from js-callgraph, in the code: [callee_of](js-callgraph.rofl.md#callee_of), [calls](js-callgraph.rofl.md#calls), [calls_back](js-callgraph.rofl.md#calls_back), [decorates](js-callgraph.rofl.md#decorates), [fn_node](js-callgraph.rofl.md#fn_node), [in_own_decorator](js-callgraph.rofl.md#in_own_decorator), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [runs](js-callgraph.rofl.md#runs), [unresolved_call](js-callgraph.rofl.md#unresolved_call)
- from js-controlflow, in the code: [caught_here](js-controlflow.rofl.md#caught_here), [in_fn](js-controlflow.rofl.md#in_fn), [in_try_block](js-controlflow.rofl.md#in_try_block), [may_throw](js-controlflow.rofl.md#may_throw), [try_catches](js-controlflow.rofl.md#try_catches)
- from js-dataflow, in the code: [bin_op](js-dataflow.rofl.md#bin_op), [call_like](js-dataflow.rofl.md#call_like), [class_slot](js-dataflow.rofl.md#class_slot), [corpus_file](js-dataflow.rofl.md#corpus_file), [name_scope](js-dataflow.rofl.md#name_scope), [top_read](js-dataflow.rofl.md#top_read), [un_op](js-dataflow.rofl.md#un_op), [yield_back](js-dataflow.rofl.md#yield_back)
- from js-dataflow: [delegates](js-dataflow.rofl.md#delegates), [has_lit](js-dataflow.rofl.md#has_lit), [has_node](js-dataflow.rofl.md#has_node), [isa](js-dataflow.rofl.md#isa), [lit_of](js-dataflow.rofl.md#lit_of), [member_node_v](js-dataflow.rofl.md#member_node_v), [member_obj](js-dataflow.rofl.md#member_obj), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign), [prototype_of](js-dataflow.rofl.md#prototype_of), [selects](js-dataflow.rofl.md#selects), [super_of](js-dataflow.rofl.md#super_of), [try_unhandled](js-dataflow.rofl.md#try_unhandled), [via_obj](js-dataflow.rofl.md#via_obj)
- from js-dataflow, in the main: [builtin_prototype](js-dataflow.rofl.md#builtin_prototype)
- from js-model, in the code: [ast_node](js-model.rofl.md#ast_node)
- from js-modules, in the code: [evaluates_at](js-modules.rofl.md#evaluates_at), [evaluates_unresolved](js-modules.rofl.md#evaluates_unresolved), [site_source](js-modules.rofl.md#site_source)
- from js-structure, in the code: [assign_op](js-structure.rofl.md#assign_op), [object_of](js-structure.rofl.md#object_of), [value_expr](js-structure.rofl.md#value_expr)
- from js-surface: [fn_value](js-surface.rofl.md#fn_value)
- from outside these files, in the code:
  - <a id="eff_comes_to"></a>`eff_comes_to`
- from outside these files:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="eff_bit"></a>`eff_bit`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="class"></a>`class`
  - <a id="construct"></a>`construct`
  - <a id="discards"></a>`discards`
  - <a id="enumerates"></a>`enumerates`
  - <a id="exits"></a>`exits`
  - <a id="extends"></a>`extends`
  - <a id="key_expr"></a>`key_expr`
  - <a id="ref"></a>`ref`
  - <a id="regexp"></a>`regexp`
  - <a id="repeats"></a>`repeats`
  - <a id="static"></a>`static`
  - <a id="static_block"></a>`static_block`
  - <a id="tagged"></a>`tagged`
  - <a id="template"></a>`template`
  - <a id="tries"></a>`tries`
  - <a id="unary"></a>`unary`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |
| a member access | a node [`member_node_v`](js-dataflow.rofl.md#member_node_v) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="eff_has_join"></a>An effect has a join with an effect B if [the join](#eff_join) of it and B is some effect.
- <a id="eff_has_meet"></a>An effect has a meet with an effect B if [the meet](#eff_meet) of it and B is some effect.
- <a id="eff_assign"></a>X is a write if [`assign_op`](js-structure.rofl.md#assign_op)(X, something, something).
- <a id="eff_member_target"></a>A [member access](js-dataflow.rofl.md#member_node_v) is a written member if some assignment [writes to](#eff_assign_target) it.
- <a id="eff_label_seen"></a>An effect label is seen at a host H if some node [has the effect](js-ambient.rofl.md#eff_here) it at H.
- <a id="eff_subject"></a>A [function](js-callgraph.rofl.md#fn_node) is an effect subject.
- <a id="eff_mod_subject"></a>A file F is a module subject if F [is in the corpus](js-dataflow.rofl.md#corpus_file).

## 1. The order, derived from the rows

> Aliases are DEFINITIONS, so rows close over `eff_alias` and `join(div, exn)
> = pure` is a derivation, not a coincidence between two typed tables.

In the main:

<a id="eff_row"></a>An effect covers an effect label L at a host H if it [is an alias of](#eff_alias) an effect P and P [covers](#eff_row) L at H.

> Inclusion via its own negation. `total` has no rows, lacks nothing, and is
> the bottom by construction rather than by declaration.

An effect

- <a id="eff_lacks"></a>lacks a label of an effect B if all of:
  - B [is in the lattice](#eff_name);
  - it [covers](#eff_row) an effect label L at a host H;
  - unless B [covers](#eff_row) L at H.
- <a id="eff_leq"></a>is at or below an effect B if all of:
  - it [is in the lattice](#eff_name);
  - B [is in the lattice](#eff_name);
  - unless it [lacks a label of](#eff_lacks) B.
- <a id="eff_lt"></a>is strictly below an effect B if it [is at or below](#eff_leq) B, unless B [is at or below](#eff_leq) it.

> Join and meet are the least NAME above the union, not the union: the
> fourteen landmarks are not closed under union. Sound exactly when the family
> is a Moore family — closed under intersection, containing the full row —
> and the four `missing`/`ambiguous` audits below are that theorem checked.
> Top and bottom are derived as SETS; the test asserts `{top}` and `{total}`.

An effect

- <a id="eff_ub"></a>is an upper bound of an effect X and B if X [is at or below](#eff_leq) it and B [is at or below](#eff_leq) it.
- <a id="eff_ub_lower"></a>is an upper bound above another of an effect X and B if an effect D [is an upper bound](#eff_ub) of X and B, and D [is strictly below](#eff_lt) it.

<a id="eff_join"></a>The join of an effect X and B is an effect C if C [is an upper bound](#eff_ub) of X and B, unless C [is an upper bound above another](#eff_ub_lower) of X and B.

An effect

- <a id="eff_lb"></a>is a lower bound of an effect X and B if it [is at or below](#eff_leq) X and it [is at or below](#eff_leq) B.
- <a id="eff_lb_higher"></a>is a lower bound below another of an effect X and B if an effect D [is a lower bound](#eff_lb) of X and B, and it [is strictly below](#eff_lt) D.

<a id="eff_meet"></a>The meet of an effect X and B is an effect C if C [is a lower bound](#eff_lb) of X and B, unless C [is a lower bound below another](#eff_lb_higher) of X and B.

In the audit:

An effect

- <a id="join_missing"></a>has no join with an effect B if all of:
  - it [is in the lattice](#eff_name);
  - B [is in the lattice](#eff_name);
  - unless it [has a join with](#eff_has_join) B.
- <a id="join_ambiguous"></a>has two joins with an effect B an effect C and D if all of:
  - [the join](#eff_join) of it and B is C;
  - [the join](#eff_join) of it and B is D;
  - C differs from D.
- <a id="meet_missing"></a>has no meet with an effect B if all of:
  - it [is in the lattice](#eff_name);
  - B [is in the lattice](#eff_name);
  - unless it [has a meet with](#eff_has_meet) B.
- <a id="meet_ambiguous"></a>has two meets with an effect B an effect C and D if all of:
  - [the meet](#eff_meet) of it and B is C;
  - [the meet](#eff_meet) of it and B is D;
  - C differs from D.

In the main:

An effect

- <a id="eff_not_top"></a>is not the top if all of:
  - it [is in the lattice](#eff_name);
  - an effect M [is in the lattice](#eff_name);
  - unless M [is at or below](#eff_leq) it.
- <a id="eff_not_bot"></a>is not the bottom if all of:
  - it [is in the lattice](#eff_name);
  - an effect M [is in the lattice](#eff_name);
  - unless it [is at or below](#eff_leq) M.
- <a id="eff_top"></a><a id="eff_bot"></a>is the top/bottom if it [is in the lattice](#eff_name), unless it [is not the top/bottom](#eff_not_top).

> Table hygiene. The dangerous one is a misspelt alias: it silently gets the
> empty row, becomes the bottom, and every comparison against it holds.

In the audit:

<a id="eff_row_unknown"></a>An effect is an unnamed row if it [covers](#eff_row) some effect label at some host, unless it [is in the lattice](#eff_name).

<a id="eff_label_unknown"></a>An effect label is an unknown label at a host H if some effect [covers](#eff_row) it at H, unless it [is a label](#eff_label) at H.

An effect

- <a id="eff_alias_unknown"></a>is an alias of an unknown P if it [is an alias of](#eff_alias) P, unless P [is in the lattice](#eff_name).
- <a id="eff_alias_unnamed"></a>is an unnamed alias if it [is an alias of](#eff_alias) some effect, unless it [is in the lattice](#eff_name).
- <a id="eff_name_empty"></a>is an empty effect if all of:
  - it [is in the lattice](#eff_name);
  - it differs from `total`;
  - unless it [covers](#eff_row) some effect label at some host.

<a id="eff_heap_unknown"></a>A heap is an unknown heap if some effect label [is a label](#eff_label) at it, unless it [is a heap](#eff_heap).

<a id="eff_label_unnamed"></a>An effect label is an uncovered label at a host H if it [is a label](#eff_label) at H, unless some effect [covers](#eff_row) it at H.

## 2. What a node contributes — the seeds

> `eff_here(Node, Label, Heap)`: one label a node contributes when REACHED.
> No join is performed here — rules with one head are a union, which is what
> a join over a row IS. That is why the carrier is a set of labels and not a
> name.
> 
> EXN: a `throw` its own function does not catch, the same seed `may_throw`
> uses, so the two can be compared row for row. `caught_here` reads
> `tries` (domains/cs/software/code/js/rules/js-controlflow.rofl): a handler discharges, a finalizer
> alone does not.

In the code:

<a id="eff_catch_here"></a>A node is caught in place if it [is caught here](js-controlflow.rofl.md#caught_here).

> Two arms of ONE relation, so "how many try statements lack a handler" is a
> query whose control is the same literal with one constant swapped.

In the flow:

<a id="eff_try_arm"></a>T has the arm N either:

1. if [`tries`](#tries)(T, something) and N is `handled`;
2. if [`try_unhandled`](js-dataflow.rofl.md#try_unhandled)(T, something) and N is `unhandled`.

A node has the effect `exn` at `none` if [`exits`](#exits)(it, `throw`), unless it [is caught in place](#eff_catch_here).

> DIV: loops, and RECURSION — a call whose callee reaches its own caller may
> not terminate for the same reason `while (true)` may not, and nothing in the
> tree shows it. `eff_calls` leads with `resolves` (binds both ends) so
> `nearest_fn` is probed, not enumerated. Every reader of a CALL here asks
> `nearest_fn`, the call graph's own caller, and not `nearest_v`: a decorator
> sits inside the method it decorates and runs when the class is defined, so
> `@mark() m() {}` is a call of the function around the class, never of `m`.
> A `for-in` walks the keys the object had when it started, so it ends; a
> `for-of` walks an iterator, which need not.

In the code:

<a id="eff_loop"></a>`eff_loop`(L) if [`repeats`](#repeats)(L, something), unless [`enumerates`](#enumerates)(L, something, something).

In the flow:

A node has the effect `div` at `none` if [`eff_loop`](#eff_loop)(it).

In the code:

<a id="eff_calls"></a>A node has a call to G if all of:
  - an invocation C [ends up running](js-answers.rofl.md#runs_here) G;
  - it [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
  - G [is a function value](js-surface.rofl.md#fn_value).

> A call on a cycle of the call graph, `eff_ring`: F calls G and G comes back to F. Asked of the closure of every call it
> is every function by every function it reaches (27 M pairs over 900 files of vscode, whose largest ring is of 1527 functions), so
> the calls that cannot be on a cycle go first: two functions of one cycle are reached from the same functions and reach
> the same, so the heaviest above them is one, and the heaviest below. A cycle through the heaviest itself needs no
> closure: it is above and below all of it.

<a id="eff_called"></a>`eff_called`(G) if some node [has a call to](#eff_calls) G.

<a id="eff_node"></a>`eff_node`(F) if a node F [has a call to](#eff_calls) some function and [`eff_called`](#eff_called)(F).

<a id="eff_weight"></a>`eff_weight`(F, W) if all of:
  - [`eff_node`](#eff_node)(F);
  - X is the number of G such that (a node F [has a call to](#eff_calls) G);
  - B is the number of H such that (H [has a call to](#eff_calls) F);
  - W is X * B.

`eff_above` keeps the greatest W for each F.

<a id="eff_above"></a>`eff_above`(F, W), in the code if [`eff_weight`](#eff_weight)(F, W).

`eff_above`(G, W), in the code if all of:
  - a node F [has a call to](#eff_calls) G;
  - [`eff_above`](#eff_above)(F, W) in the code;
  - [`eff_node`](#eff_node)(G).

`eff_below` keeps the greatest W for each F.

<a id="eff_below"></a>`eff_below`(F, W), in the code either:

1. if [`eff_weight`](#eff_weight)(F, W);
2. if all of:
   - F [has a call to](#eff_calls) G;
   - [`eff_below`](#eff_below)(G, W) in the code;
   - [`eff_node`](#eff_node)(F).

<a id="eff_near"></a>`eff_near`(F, G, U, D) if all of:
  - a node F [has a call to](#eff_calls) G;
  - [`eff_above`](#eff_above)(F, U) in the code;
  - [`eff_above`](#eff_above)(G, U) in the code;
  - [`eff_below`](#eff_below)(F, D) in the code;
  - [`eff_below`](#eff_below)(G, D) in the code.

<a id="eff_one"></a>`eff_one`(W) if [`eff_weight`](#eff_weight)(something, W) and 1 is the number of F such that ([`eff_weight`](#eff_weight)(F, W)).

<a id="eff_through"></a>`eff_through`(F, G) if [`eff_near`](#eff_near)(F, G, W, W) and [`eff_one`](#eff_one)(W).

> The same once more over the calls left, each with a heaviest of its own now: 600 files of vscode with tests leave 957 calls of
> 5968 and 6 K pairs of 1.9 M; 3602 files 1.7 K pairs of 31 M.

<a id="eff_rest"></a>`eff_rest`(F, G) if [`eff_near`](#eff_near)(F, G, something, something), unless [`eff_through`](#eff_through)(F, G).

<a id="eff_rest_node"></a>`eff_rest_node`(F) if [`eff_rest`](#eff_rest)(F, something) and [`eff_rest`](#eff_rest)(something, F).

<a id="eff_rest_step"></a>`eff_rest_step`(F, G) if all of:
  - [`eff_rest`](#eff_rest)(F, G);
  - [`eff_rest_node`](#eff_rest_node)(F);
  - [`eff_rest_node`](#eff_rest_node)(G).

<a id="eff_rest_weight"></a>`eff_rest_weight`(F, W) if all of:
  - [`eff_rest_node`](#eff_rest_node)(F);
  - X is the number of G such that ([`eff_rest`](#eff_rest)(F, G));
  - B is the number of H such that ([`eff_rest`](#eff_rest)(H, F));
  - W is X * B.

`eff_rest_above` keeps the greatest W for each F.

<a id="eff_rest_above"></a>`eff_rest_above`(F, W), in the code if [`eff_rest_weight`](#eff_rest_weight)(F, W).

`eff_rest_above`(G, W), in the code if [`eff_rest_step`](#eff_rest_step)(F, G) and [`eff_rest_above`](#eff_rest_above)(F, W) in the code.

`eff_rest_below` keeps the greatest W for each F.

<a id="eff_rest_below"></a>`eff_rest_below`(F, W), in the code either:

1. if [`eff_rest_weight`](#eff_rest_weight)(F, W);
2. if [`eff_rest_step`](#eff_rest_step)(F, G) and [`eff_rest_below`](#eff_rest_below)(G, W) in the code.

<a id="eff_rest_near"></a>`eff_rest_near`(F, G, U, D) if all of:
  - [`eff_rest_step`](#eff_rest_step)(F, G);
  - [`eff_rest_above`](#eff_rest_above)(F, U) in the code;
  - [`eff_rest_above`](#eff_rest_above)(G, U) in the code;
  - [`eff_rest_below`](#eff_rest_below)(F, D) in the code;
  - [`eff_rest_below`](#eff_rest_below)(G, D) in the code.

<a id="eff_rest_one"></a>`eff_rest_one`(W) if [`eff_rest_weight`](#eff_rest_weight)(something, W) and 1 is the number of F such that ([`eff_rest_weight`](#eff_rest_weight)(F, W)).

<a id="eff_rest_through"></a>`eff_rest_through`(F, G) if [`eff_rest_near`](#eff_rest_near)(F, G, W, W) and [`eff_rest_one`](#eff_rest_one)(W).

<a id="eff_ring"></a>A node calls on a cycle G if [`eff_rest_through`](#eff_rest_through)(it, G).

<a id="eff_maybe"></a>`eff_maybe`(F, G) if [`eff_rest_near`](#eff_rest_near)(F, G, something, something), unless [`eff_rest_through`](#eff_rest_through)(F, G).

`eff_comes_to` holds of each node and every node a path of `eff_maybe` leads to.

A node F calls on a cycle G either:

1. if [`eff_through`](#eff_through)(F, G);
2. if [`eff_maybe`](#eff_maybe)(F, G) and [`eff_comes_to`](#eff_comes_to)(G, F).

In the flow:

A node has the effect `div` at `none` if all of:
  - it [ends up running](js-answers.rofl.md#runs_here) G;
  - a node F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) it;
  - F [calls on a cycle](#eff_ring) G.

> ALLOC: a fresh mutable identity. `new_expression` is here although its cell
> is open: the allocation half is complete; the constructor's effect is the
> ambient-surface question. `class_declaration` is added in section 6.

A node N has the effect E at a host X either:

1. if [`value_expr`](js-structure.rofl.md#value_expr)(N), E is `alloc`, and X is `none`;
2. if [`class`](#class)(N), E is `alloc`, and X is `none`;
3. if [`construct`](#construct)(N), E is `alloc`, and X is `none`;
4. if [`regexp`](#regexp)(N), E is `alloc`, and X is `none`.

> READ AND WRITE, AND THEIR HEAP. `local` iff the value layer traces the
> receiver to an allocation; otherwise `global`. A negation pair rather than
> one arm with a default, so a receiver cannot fall out of both.
> `plain_assign` is borrowed: `+=` is a read-and-write. A member that is not
> an assignment target is a read (`console.log` really is `read<global>`; the
> unknown is what the function DOES). `eff_member_both` is the never-both half
> of that partition; the never-neither half is a sum in the test.

`eff_obj_traced` of A is read through its rules and never stored.

<a id="eff_obj_traced"></a>M has a traced object either:

1. if [`member_obj`](js-dataflow.rofl.md#member_obj)(M, something, something);
2. if [`via_obj`](js-dataflow.rofl.md#via_obj)(M, something, something, something).

<a id="eff_heap_of"></a>M touches the heap N either:

1. if all of:
   - M [has a traced object](#eff_obj_traced);
   - M is a [member access](js-dataflow.rofl.md#member_node_v);
   - N is `local`;
2. if all of:
   - M is a [member access](js-dataflow.rofl.md#member_node_v);
   - N is `global`;
   - unless M [has a traced object](#eff_obj_traced).

`eff_assign` of A is read through its rules and never stored.

In the code:

`eff_assign_target` of A and B is read through its rules and never stored.

<a id="eff_assign_target"></a>X writes to a node L if X [is a write](#eff_assign) and [`assign_op`](js-structure.rofl.md#assign_op)(X, L, something).

<a id="eff_compound"></a>X is a compound write if X [is a write](#eff_assign), unless X [is plain](js-dataflow.rofl.md#plain_assign).

<a id="eff_name_target"></a>A node is a written name if some assignment [writes to](#eff_assign_target) it and [`ref`](#ref)(it, something).

In the flow:

A node

- has the effect `write` at a host H if it [is a written member](#eff_member_target) and it [touches the heap](#eff_heap_of) H.
- has the effect `read` at a host H if all of:
  - X [is a compound write](#eff_compound);
  - [`assign_op`](js-structure.rofl.md#assign_op)(X, it, something);
  - it [is a written member](#eff_member_target);
  - it [touches the heap](#eff_heap_of) H.
- has the effect `write` at `local` if it [writes to](#eff_assign_target) a node L and [`ref`](#ref)(L, something).

<a id="eff_read_site"></a>A [member access](js-dataflow.rofl.md#member_node_v) is a read member unless it [is a written member](#eff_member_target).

A node has the effect `read` at a host H if it [touches the heap](#eff_heap_of) H and it [is a read member](#eff_read_site).

In the audit:

<a id="eff_member_both"></a>M is read and written if M [is a read member](#eff_read_site) and M [is a written member](#eff_member_target).

> `x++` is a read and a write, on either form.

In the code:

<a id="eff_update_arg"></a>U updates a node X if [`unary`](#unary)(U, "++" or "--", X).

In the flow:

A node U has the effect N at a host E either:

1. if U [updates](#eff_update_arg) a node X, [`ref`](#ref)(X, something), N is `read`, and E is `local`;
2. if all of:
   - U [updates](#eff_update_arg) a node X;
   - [`ref`](#ref)(X, something);
   - N is `write`;
   - E is `local`;
3. if U [updates](#eff_update_arg) a node X, X [touches the heap](#eff_heap_of) E, and N is `read`;
4. if U [updates](#eff_update_arg) a node X, X [touches the heap](#eff_heap_of) E, and N is `write`.

> Reading a MUTABLE binding is `read<local>`; reading an immutable one is
> nothing — Koka's answer: a binding nothing reassigns has no cell. A binding
> is the scope its name is found in (domains/cs/software/code/js/rules/js-dataflow.rofl, 3a), or the top
> of the file: a write of `n` in one function makes another function's own
> `n` no more mutable than before.

In the code:

<a id="eff_written"></a>A node X is written to either:

1. if X [is a written name](#eff_name_target);
2. if some update expression [updates](#eff_update_arg) X and [`ref`](#ref)(X, something).

<a id="eff_mutable_in"></a>Name is mutable in File and S if a node X [is written to](#eff_written) and X [finds its name in](js-dataflow.rofl.md#name_scope) Name in File S.

<a id="eff_mutable_top"></a>Name is mutable at the top File if a node X [is written to](#eff_written), and X [is read at the top of](js-dataflow.rofl.md#top_read) Name and File.

In the flow:

A node N has the effect E at a host X either:

1. if all of:
   - Name [is mutable in](#eff_mutable_in) File and S;
   - N [finds its name in](js-dataflow.rofl.md#name_scope) Name in File S;
   - E is `read`;
   - X is `local`;
   - unless N [is a written name](#eff_name_target);
2. if all of:
   - Name [is mutable at the top](#eff_mutable_top) File;
   - N [is read at the top of](js-dataflow.rofl.md#top_read) Name and File;
   - E is `read`;
   - X is `local`;
   - unless N [is a written name](#eff_name_target).

> Which labels the corpus exercises — POSITIVE, not an audit, because two are
> empty on an honest checkout: `write/global` has a seed and no site; `ndet`
> has no seed at all and cannot have one until `ambient_effect` exists, since
> nothing in the LANGUAGE is nondeterministic.

`eff_label_seen` of A and B is read through its rules and never stored.

<a id="eff_label_unseen"></a>An effect label is unseen at a host H if it [is a label](#eff_label) at H, unless it [is seen](#eff_label_seen) at H.

## 3. The join over a body, and the closure over the call graph

> `eff_latent(F, Label, Heap)`: what F may do when called. Arm one is its body;
> arm two its callees, minus what a handler discharges PER LABEL. Writing the
> discharge as `not eff_catch_here(C)` on the whole arm — correct for
> `may_throw`, which carries one label — would make a try around a call
> swallow the callee's WRITES too. The same reading keeps what a method's
> decorator does out of the method's own row (`not in_own_decorator`): it is
> the class's, through `eff_define_part`.

<a id="eff_latent"></a>F has the latent effect L at a host H if all of:
  - a node N [has the effect](js-ambient.rofl.md#eff_here) L at H;
  - F [is nearest to](#nearest_v) N;
  - unless F [has its decorator at](js-callgraph.rofl.md#in_own_decorator) N.

`eff_discharges` lists:

| kind | effect label |
|---|---|
| `catch_clause` | `exn` |

In the code:

<a id="eff_discharged_at"></a>A node discharges here an effect label L if it [is caught in place](#eff_catch_here) and `catch_clause` [discharges the label](#eff_discharges) L.

In the flow:

F has the latent effect L at a host H if all of:
  - G [has the latent effect](#eff_latent) L at H;
  - an invocation C [ends up running](js-answers.rofl.md#runs_here) G;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
  - unless C [discharges here](#eff_discharged_at) L.

Declared as facts:

- <a id="eff_discharges"></a>A kind M discharges the label L — rows in this file

> a callback called later does what it does, but its throw is a rejection or
> an uncaught error of the event loop, and its endless loop is not the caller's

F has the latent effect L at a host H either:

1. if all of:
   - G [has the latent effect](#eff_latent) L at H;
   - a call C [calls back](js-callgraph.rofl.md#calls_back) G `later`;
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
   - L differs from `exn`;
   - L differs from `div`;
2. if all of:
   - G [has the latent effect](#eff_latent) L at H;
   - a call C [calls back](js-callgraph.rofl.md#calls_back) G `at_once_caught`;
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
   - L differs from `exn`.

In the audit:

<a id="eff_discharge_unknown"></a>A kind M discharges an unknown label L if M [discharges the label](#eff_discharges) L, unless L [is a label](#eff_label) at some host.

> The one independent oracle: `may_throw` was built for the exception
> question alone, and the exn projection must reproduce it row for row, in
> BOTH directions. `eff_swallowed` is what that oracle cannot see: a whole-arm
> discharge agrees with it exactly, because the difference lives in the seven
> labels it does not carry.

<a id="eff_exn_only"></a>F has only a latent exception if F [has the latent effect](#eff_latent) `exn` at `none`, unless F [may throw](js-controlflow.rofl.md#may_throw).

<a id="may_throw_only"></a>F may throw without a latent exception if F [may throw](js-controlflow.rofl.md#may_throw), unless F [has the latent effect](#eff_latent) `exn` at `none`.

<a id="eff_swallowed"></a>A node swallows an effect label L at a host H in a call C if all of:
  - C [is caught in place](#eff_catch_here);
  - C [ends up running](js-answers.rofl.md#runs_here) G;
  - G [has the latent effect](#eff_latent) L at H;
  - L differs from `exn`;
  - it [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
  - unless it [has the latent effect](#eff_latent) L at H.

## 4. Naming a function's effect — the least landmark above its row

> A function with no labels gets `total`, a positive answer. The comparison
> "is this call at least as effectful as that one" is a two-join query over
> `effect_of` and `eff_leq`, NOT a relation: |functions|² rows for nothing.
> `eff_join_short` is the one place the join is READ: a caller's name joined
> with its callee's must give the caller's own back. `eff_purer_callee`
> compares rows: the callee lacks one of the caller's and has none it lacks.
> 
> A row is a set of labels, so it is a number: the sum of its labels' bits
> (`eff_bit`). The least landmark above a row is then solved once per row
> that occurs, a few dozen, and not once per function and landmark.

`eff_subject` of A is read through its rules and never stored.

In the flow:

<a id="eff_mask"></a>F has the effect row M if F [is an effect subject](#eff_subject), and M is the sum of B over (L, H) such that (F [has the latent effect](#eff_latent) L at H and [`eff_bit`](#eff_bit)(L, H, B)).

<a id="eff_unbit"></a>`eff_unbit`(F) if F [has the latent effect](#eff_latent) L at a host H, unless [`eff_bit`](#eff_bit)(L, H, something).

<a id="eff_mask_seen"></a>`eff_mask_seen`(M) either:

1. if F [has the effect row](#eff_mask) M, unless [`eff_unbit`](#eff_unbit)(F);
2. if a file F [has the module effect row](#eff_mod_mask) M, unless [`eff_mod_unbit`](#eff_mod_unbit)(F).

<a id="eff_mask_gap"></a>`eff_mask_gap`(M, N) if all of:
  - [`eff_mask_seen`](#eff_mask_seen)(M);
  - [`eff_bit`](#eff_bit)(L, H, B);
  - X is mod(M / B, 2);
  - X is 1;
  - an effect N [is in the lattice](#eff_name);
  - unless N [covers](#eff_row) an effect label L at a host H.

<a id="eff_mask_bound"></a>`eff_mask_bound`(M, N) if all of:
  - [`eff_mask_seen`](#eff_mask_seen)(M);
  - an effect N [is in the lattice](#eff_name);
  - unless [`eff_mask_gap`](#eff_mask_gap)(M, N).

<a id="eff_mask_low"></a>`eff_mask_low`(M, N) if [`eff_mask_bound`](#eff_mask_bound)(M, K) and an effect K [is strictly below](#eff_lt) an effect N.

<a id="eff_mask_name"></a>A number M is named by an effect N if [`eff_mask_bound`](#eff_mask_bound)(M, N), unless [`eff_mask_low`](#eff_mask_low)(M, N).

`effect_of`(F, N), in the flow if all of:
  - F [has the effect row](#eff_mask) M;
  - M [is named](#eff_mask_name) by an effect N;
  - unless [`eff_unbit`](#eff_unbit)(F).

In the audit:

<a id="eff_bit_missing"></a>`eff_bit_missing`(L, H) if an effect label L [is a label](#eff_label) at a host H, unless [`eff_bit`](#eff_bit)(L, H, something).

<a id="eff_bit_shared"></a>`eff_bit_shared`(L, H, B) either:

1. if [`eff_bit`](#eff_bit)(L, H, B), [`eff_bit`](#eff_bit)(L2, something, B), and L differs from L2;
2. if [`eff_bit`](#eff_bit)(L, H, B), [`eff_bit`](#eff_bit)(L, H2, B), and H differs from H2.

<a id="eff_unnamed"></a>F has no named effect if F [is an effect subject](#eff_subject), unless [`effect_of`](js-answers.rofl.md#effect_of)(F, something) in the flow.

<a id="eff_two_names"></a>F has two effects X and B if all of:
  - [`effect_of`](js-answers.rofl.md#effect_of)(F, X) in the flow;
  - [`effect_of`](js-answers.rofl.md#effect_of)(F, B) in the flow;
  - X differs from B.

<a id="eff_join_short"></a>F is short of the join J with G if all of:
  - an invocation C [ends up running](js-answers.rofl.md#runs_here) G;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
  - [`effect_of`](js-answers.rofl.md#effect_of)(F, NF) in the flow;
  - [`effect_of`](js-answers.rofl.md#effect_of)(G, NG) in the flow;
  - [the join](#eff_join) of an effect NF and NG is J;
  - J differs from NF;
  - unless C [is caught in place](#eff_catch_here).

In the flow:

A call

- <a id="eff_callee_less"></a>has a callee without a row G of F if all of:
  - it [ends up running](js-answers.rofl.md#runs_here) G;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) it;
  - F [has the latent effect](#eff_latent) L at a host H;
  - unless G [has the latent effect](#eff_latent) L at H.
- <a id="eff_callee_more"></a>has a callee with an extra row G over F if all of:
  - it [ends up running](js-answers.rofl.md#runs_here) G;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) it;
  - G [has the latent effect](#eff_latent) L at a host H;
  - unless F [has the latent effect](#eff_latent) L at H.
- <a id="eff_purer_callee"></a>calls a purer callee G from F if it [has a callee without a row](#eff_callee_less) G of F, unless it [has a callee with an extra row](#eff_callee_more) G over F.

## 5. THE CONCRETE COLUMN — `http:get` RATHER THAN `io`

> A concrete effect is a pair (Surface, Operation) and BOTH halves are
> derived: a surface somebody typed would be the taxonomy being invented
> after all. Derivable with no surface pack: the builtin prototypes; the
> ambient surfaces add their arms in domains/cs/software/code/js/rules/js-ambient.rofl.

A call

- reaches the surface P if all of:
  - it [is unresolved](js-callgraph.rofl.md#unresolved_call) with some shape;
  - [the callee](js-callgraph.rofl.md#callee_of) of it [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [the prototype](js-dataflow.rofl.md#prototype_of) of O is P;
  - P [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype).
- performs the operation Key if it [reaches the surface](js-ambient.rofl.md#eff_surface) some surface and [the callee](js-callgraph.rofl.md#callee_of) of it [selects](js-dataflow.rofl.md#selects) Key.
- <a id="concrete_effect"></a>operates on a surface S by an operation Op if it [reaches the surface](js-ambient.rofl.md#eff_surface) S and it [performs the operation](js-ambient.rofl.md#eff_operation) Op.

> `ambient_effect(S, Op, E)` is the one TABLE in this column, owned by the
> surface pack: a `.d.ts` fixes the surface and says nothing about the effect.
> `concrete_leq` ranges over `concrete_denotes` and NOT over `ambient_effect`:
> |ambient_effect|² was invisible while the table was empty and produced about
> 330 000 rows (space_exhausted) the day 571 rows arrived.

<a id="concrete_denotes"></a>A surface denotes an effect E at an operation Op if some call [operates](#concrete_effect) on it by Op and it [has the ambient effect](js-ambient.rofl.md#ambient_effect) E at Op.

A node has the effect L at a host H if all of:
  - it [operates](#concrete_effect) on a surface S by an operation Op;
  - S [has the ambient effect](js-ambient.rofl.md#ambient_effect) E at Op;
  - E [covers](#eff_row) L at H.

<a id="concrete_leq"></a>A surface is purer at an operation O1 than a surface S2 at an operation O2 if all of:
  - an effect E1 [is at or below](#eff_leq) an effect E2;
  - it [denotes](#concrete_denotes) E1 at O1;
  - S2 [denotes](#concrete_denotes) E2 at O2.

> The residue, POSITIVE and not an audit: non-empty by design until the
> surface pack exists. The audits below are about a pack that is WRONG rather
> than absent — including `concrete_async_smuggled`: async was refused as an
> effect on a measurement, and a concrete column is where it would come back
> as `promise:await` denoting `total`.

<a id="concrete_unmapped"></a>A surface is unmapped at an operation Op if some call [operates](#concrete_effect) on it by Op, unless it [has the ambient effect](js-ambient.rofl.md#ambient_effect) some effect at Op.

<a id="eff_call_unattributed"></a>A call has no surface if it [is unresolved](js-callgraph.rofl.md#unresolved_call) with some shape, unless it [operates](#concrete_effect) on some surface by some operation.

In the audit:

A spec

- <a id="concrete_unnamed"></a>denotes an unnamed effect E at an operation Op if it [has the ambient effect](js-ambient.rofl.md#ambient_effect) E at Op, unless E [is in the lattice](#eff_name).
- <a id="concrete_no_origin"></a>has no origin if it [has the ambient effect](js-ambient.rofl.md#ambient_effect) some effect at some key, unless [the origin](js-ambient.rofl.md#surface_origin) of it is some origin.

<a id="concrete_bad_origin"></a>A surface has a bad origin O if [the origin](js-ambient.rofl.md#surface_origin) of it is O, unless O [is an origin](#eff_origin).

<a id="concrete_async_smuggled"></a>A spec smuggles a suspension at an operation Op if all of:
  - it [has the ambient effect](js-ambient.rofl.md#ambient_effect) E at Op;
  - E [is the bottom](#eff_bot);
  - Op [is a suspension word](#eff_suspension_word).

`eff_suspension_word` includes `then`, `await`, `next`.

Declared as facts:

- <a id="eff_suspension_word"></a>An operation Op is a suspension word — rows in this file

## 5b. AN OPERATOR WHOSE SEMANTICS IS A CALL

> `a + b` runs `valueOf`/`Symbol.toPrimitive`, `` `${x}` `` runs `toString`.
> THE OPERAND DECIDES: a primitive converts to itself; an in-program object
> overriding a conversion key is a CALL and propagates as one; one overriding
> neither converts through `Object.prototype`, which performs nothing; an
> untraced operand may be any object, so it may run any conversion this
> program defines, and nothing else it could run is the program's.
> 
> The non-converting operators are a list and the rest are the complement
> (the safe direction for a may-set). One rule per constant, not a table:
> `attr_key_read_free` in domains/cs/software/code/js/rules/js-attrs.rofl would otherwise read the VALUE
> as free and switch `unconsumed_value[audit]` off for `operator`.
> `instanceof` and `delete` hide a call that is not ToPrimitive, so they stay
> in the converting complement: over-reporting a conversion, never missing a
> call.

In the code:

<a id="eff_op_inspects"></a>A node inspects if [`binary`](#binary)(it, "===" or "!==", something, something).

`op_only_looks` includes "typeof", "void", "!".

A node inspects if [`op_only_looks`](#op_only_looks)(Op) and [`unary`](#unary)(it, Op, something).

In the flow:

<a id="eff_op_beyond"></a>A node N runs the hook E either:

1. if [`binary`](#binary)(N, "instanceof", something, something) and E is `has_instance`;
2. if [`unary`](#unary)(N, "delete", something) and E is `delete_own`.

In the code:

<a id="eff_converts"></a>A node N converts either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(N, something, something, something), unless N [inspects](#eff_op_inspects);
2. if [`un_op`](js-dataflow.rofl.md#un_op)(N, something, something), unless N [inspects](#eff_op_inspects).

In the execution:

<a id="coerces"></a>A node N coerces a node X either:

1. if N [converts](#eff_converts) and [`bin_op`](js-dataflow.rofl.md#bin_op)(N, something, X, something);
2. if N [converts](#eff_converts) and [`bin_op`](js-dataflow.rofl.md#bin_op)(N, something, something, X);
3. if N [converts](#eff_converts) and [`un_op`](js-dataflow.rofl.md#un_op)(N, something, X);
4. if [`template`](#template)(N) and [`nth`](#nth)(N, something, X).

`eff_conv_key` includes `symbol_to_primitive`, "valueOf", "toString".

In the flow:

A node

- <a id="eff_conv_object"></a>coerces the object X if it [coerces](#coerces) X and [`has_node`](js-dataflow.rofl.md#has_node)(X).
- <a id="eff_conv_call"></a>coerces through a node M if all of:
  - Key [is a conversion key](#eff_conv_key);
  - [the member](js-dataflow.rofl.md#member_value) Key of a node O holds M;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
  - it [coerces](#coerces) X.
- <a id="eff_conv_overridden"></a>coerces with an override X if all of:
  - Key [is a conversion key](#eff_conv_key);
  - [the member](js-dataflow.rofl.md#member_value) Key of a node O holds some node;
  - X [holds the node](js-dataflow.rofl.md#node_of) O;
  - it [coerces](#coerces) X.

Declared as facts:

- <a id="op_only_looks"></a>`op_only_looks` — rows in this file
- <a id="eff_conv_key"></a>A key Key is a conversion key — rows in this file

> what a parameter is handed is asked once, at the parameter, whether it converts itself

A node

- <a id="eff_conv_default"></a>coerces by default a node X if it [coerces the object](#eff_conv_object) X, unless it [coerces with an override](#eff_conv_overridden) X.
- <a id="eff_conv_primitive"></a>coerces the primitive X if all of:
  - it [coerces](#coerces) X;
  - X [holds the literal](js-dataflow.rofl.md#lit_of) some literal;
  - unless it [coerces the object](#eff_conv_object) X.
- <a id="eff_conv_untraced"></a>coerces the untraced X if all of:
  - it [coerces](#coerces) X;
  - unless [`has_lit`](js-dataflow.rofl.md#has_lit)(X);
  - unless [`has_node`](js-dataflow.rofl.md#has_node)(X).

> A second arm of `eff_latent` rather than a row in `resolves`: the call-graph
> oracle is V8's stack frames, which know nothing about a conversion.

F has the latent effect L at a host H if all of:
  - a node N [coerces through](#eff_conv_call) a node M;
  - M [has the latent effect](#eff_latent) L at H;
  - F [is nearest to](#nearest_v) N;
  - unless F [has its decorator at](js-callgraph.rofl.md#in_own_decorator) N.

<a id="eff_conv_any"></a>An effect label may be done by a conversion H if all of:
  - Key [is a conversion key](#eff_conv_key);
  - [the member](js-dataflow.rofl.md#member_value) Key of some node holds a node M;
  - M [has the latent effect](#eff_latent) it at H.

F has the latent effect L at a host H if all of:
  - a node N [coerces the untraced](#eff_conv_untraced) some node;
  - F [is nearest to](#nearest_v) N;
  - L [may be done by a conversion](#eff_conv_any) H;
  - unless F [has its decorator at](js-callgraph.rofl.md#in_own_decorator) N.

> Totality: every coerced operand is primitive, object or untraced. And the
> operator table must not name a node that is neither binary nor unary —
> `operator` sits on five kinds and `eff_op_inspects` reads it without asking.

In the audit:

<a id="eff_conv_accounted"></a>A node N accounts for coercing a node X either:

1. if N [coerces the primitive](#eff_conv_primitive) X;
2. if N [coerces the object](#eff_conv_object) X;
3. if N [coerces the untraced](#eff_conv_untraced) X.

A node

- <a id="eff_conv_unaccounted"></a>coerces without an account X if it [coerces](#coerces) X, unless it [accounts for coercing](#eff_conv_accounted) X.
- <a id="eff_op_off_kind"></a>inspects off its kind K if all of:
  - it [inspects](#eff_op_inspects);
  - it [is of kind](js-model.rofl.md#ast_node) K;
  - K differs from `binary_expression`;
  - K differs from `unary_expression`.

## 5c. AN IMPORT EVALUATES A MODULE

> `import './m.js'` runs m's top level, so an import's effect is the target's
> module effect — a missing EDGE, not a missing surface. Which sites run their
> target is domains/cs/software/code/js/rules/js-modules.rofl's `evaluates_at`.

In the flow:

<a id="eff_import_outside"></a>A node imports outside the corpus Src if [the source text](js-modules.rofl.md#site_source) of it is Src and it [evaluates a module outside the corpus](js-modules.rofl.md#evaluates_unresolved).

> A module's own top level: the join over nodes no function encloses, plus
> top-level calls. `eff_here -> eff_module -> eff_here` is a POSITIVE cycle,
> and ES modules can be cyclic: the least fixpoint is the language's own
> answer (a cyclic group is evaluated once and every member sees the whole
> group's effect). No `load` label: the suspension of `import()` is CONTROL,
> as `await` is.

<a id="eff_module"></a>A file F has the module effect L at a host H either:

1. if all of:
   - a node N [has the effect](js-ambient.rofl.md#eff_here) L at H;
   - [`at`](#at)(N, F, something);
   - unless N [is inside a function](js-controlflow.rofl.md#in_fn);
2. if all of:
   - an invocation C [ends up running](js-answers.rofl.md#runs_here) G;
   - [`at`](#at)(C, F, something);
   - G [has the latent effect](#eff_latent) L at H;
   - unless C [is inside a function](js-controlflow.rofl.md#in_fn).

A node has the effect L at a host H if it [evaluates](js-modules.rofl.md#evaluates_at) T and T [has the module effect](#eff_module) L at H.

In the audit:

<a id="eff_import_invented"></a>A node invents the effect L at a host H if all of:
  - it [evaluates](js-modules.rofl.md#evaluates_at) T;
  - it [has the effect](js-ambient.rofl.md#eff_here) L at H;
  - unless T [has the module effect](#eff_module) L at H.

> The same Moore closure as section 4, over a file.

In the flow:

<a id="eff_mod_mask"></a>A file F has the module effect row M if F [is a module subject](#eff_mod_subject), and M is the sum of B over (L, H) such that (F [has the module effect](#eff_module) L at H and [`eff_bit`](#eff_bit)(L, H, B)).

<a id="eff_mod_unbit"></a>`eff_mod_unbit`(F) if a file F [has the module effect](#eff_module) L at a host H, unless [`eff_bit`](#eff_bit)(L, H, something).

<a id="effect_of_module"></a>The module effect of a file F is an effect N if all of:
  - F [has the module effect row](#eff_mod_mask) M;
  - M [is named](#eff_mask_name) by N;
  - unless [`eff_mod_unbit`](#eff_mod_unbit)(F).

In the audit:

A file F

- <a id="eff_mod_unnamed"></a>has no named module effect if F [is a module subject](#eff_mod_subject), unless [the module effect](#effect_of_module) of F is some effect.
- <a id="eff_mod_two_names"></a>has two module effects X and B if all of:
  - [the module effect](#effect_of_module) of F is X;
  - [the module effect](#effect_of_module) of F is B;
  - X differs from B.
- <a id="eff_mod_join_short"></a>is short of the module join J with a file T if all of:
  - a site I [evaluates](js-modules.rofl.md#evaluates_at) T;
  - [`at`](#at)(I, F, something);
  - [the module effect](#effect_of_module) of F is an effect NF;
  - [the module effect](#effect_of_module) of T is an effect NT;
  - [the join](#eff_join) of NF and NT is J;
  - J differs from NF.

## 5d. A HIDDEN CALL THAT REACHES `calls` AND NOT `resolves`

> `pattern_accessor` and `pattern_next` are not `resolves` rows (two true
> calls at one node must not read as `ambiguous_call`), and the effects close
> over `runs`, which carries them with a host's callback (js-callgraph.rofl).
> `eff_edge_unclosed` is the residue: a `calls` edge that `runs` lacks and
> whose effect the caller lost; it ranges over `calls`, wider than `runs`, so
> it sees an edge the propagation misses.

In the flow:

<a id="eff_edge_closed"></a>A node closes the edge to G if an invocation C [ends up running](js-answers.rofl.md#runs_here) G and it [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C.

<a id="eff_edge_unclosed"></a>A [function](js-callgraph.rofl.md#fn_node) leaves open the edge to G for an effect label L at a host H if all of:
  - it [calls](js-callgraph.rofl.md#calls) G;
  - G [has the latent effect](#eff_latent) L at H;
  - it neither [closes the edge to](#eff_edge_closed) G nor [has the latent effect](#eff_latent) L at H.

## 6. What runs when a class is defined, and what runs when one is built

> A function definition performs nothing (its body runs at a call); these
> run at ANOTHER moment. `static { f() }` and `static x = f()` run where the
> declaration stands; `x = f()` runs at every `new C()` and never otherwise.
> Construction hangs on the `new` through `may_be_node`; definition needed an
> edge to the class node, which runs where it is written: a declaration where
> it stands, an expression where it is evaluated (a mixin's
> `B => class extends B { static { init() } }` at each call). Methods are not
> field kinds: they are latent.
> `class_accessor_property` adds no label beyond a plain field.

`eff_class_body` of A and B is read through its rules and never stored.

In the code:

<a id="eff_class_body"></a>A node CD has the body member P either:

1. if [`class_slot`](js-dataflow.rofl.md#class_slot)(CD, P);
2. if [`static_block`](#static_block)(CD, P).

<a id="eff_field_value"></a>A class initialises the field at a node P with a node V if it [has the body member](#eff_class_body) P and [`value`](#value)(P, V).

> Two POSITIVE arms, not `not static`: a default would silently file every
> field the scanner stops flagging under construction time, and
> `eff_moment_unplaced` could no longer bite. A field with no initialiser is
> in neither. A `static_block` carries no `static` attribute — the word is in
> its kind — so it gets its own arm.

In the flow:

<a id="eff_field_moment"></a>A node P initialises at a moment N either:

1. if all of:
   - some class [initialises the field](#eff_field_value) at P with some node;
   - [`static`](#static)(P);
   - N is `definition`;
2. if all of:
   - some class [initialises the field](#eff_field_value) at P with some node;
   - N is `construction`;
   - unless [`static`](#static)(P).

A class

- <a id="eff_define_part"></a><a id="eff_construct_part"></a>defines/constructs by running a node V if it [initialises the field](#eff_field_value) at a node P with V and P [initialises at](#eff_field_moment) `definition`/`construction`.
- defines by running a node S if [`static_block`](#static_block)(it, S).

> Three more things run at definition: the `extends` expression, a COMPUTED
> key, a decorator. The computed-key arm negates `eff_plain_key` instead of
> testing `computed = true`, because a positive attribute test cannot reach a
> kind that carries no such attribute (private members) —
> `attr_blind_guard[audit]` said so in one run.

A class defines by running a node S if [`extends`](#extends)(it, S).

In the code:

<a id="eff_plain_key"></a>A node has a plain key if some node [has the body member](#eff_class_body) it, unless [`key_expr`](#key_expr)(it, something).

In the flow:

A class CD defines by running a node KN either:

1. if all of:
   - CD [has the body member](#eff_class_body) P;
   - [`key_expr`](#key_expr)(P, KN);
   - unless P [has a plain key](#eff_plain_key);
2. if [`class`](#class)(CD) and CD [is decorated by](js-callgraph.rofl.md#decorates) KN;
3. if CD [has the body member](#eff_class_body) P and P [is decorated by](js-callgraph.rofl.md#decorates) KN.

> What runs when a part is reached, stopping at a function: `static forge =
> (n) => hammered(n)` contributes `alloc`, not what `hammered` does. A try
> inside a class part has no enclosing function, so `caught_here` (which asks
> `nearest_v`) cannot see it: the second `eff_catch_here` arm is `caught_here`
> with `eff_runs_in` where `nearest_v` stands.

<a id="eff_runs_in"></a>A node P runs a node N either:

1. if some class [defines by running](#eff_define_part) P and N is P;
2. if some class [constructs by running](#eff_construct_part) P and N is P;
3. if all of:
   - P [runs](#eff_runs_in) a node Y;
   - [`parent`](#parent)(Y, N);
   - unless Y is a [function](js-callgraph.rofl.md#fn_node).

In the code:

A node is caught in place if all of:
  - a node P [runs](#eff_runs_in) a node TS;
  - TS [tries](js-controlflow.rofl.md#in_try_block) it;
  - P [runs](#eff_runs_in) it;
  - TS [has a handler](js-controlflow.rofl.md#try_catches).

> The two carriers: the join over parts, closed over the call graph, with
> `eff_runs_in` in place of `nearest_v`. A subclass runs its ancestors'
> instance initialisers INCLUDING the shadowed ones (both run, one value
> survives), so this walks `super_of` and not `inherited_field`.

In the flow:

<a id="class_define_eff"></a>A class CD defines with effect an effect label L at a host H either:

1. if all of:
   - CD [defines by running](#eff_define_part) a node P;
   - P [runs](#eff_runs_in) a node X;
   - X [has the effect](js-ambient.rofl.md#eff_here) L at H;
2. if all of:
   - CD [defines by running](#eff_define_part) a node P;
   - P [runs](#eff_runs_in) a node C;
   - C [ends up running](js-answers.rofl.md#runs_here) G;
   - G [has the latent effect](#eff_latent) L at H;
   - unless C [discharges here](#eff_discharged_at) L.

<a id="class_construct_eff"></a>A class CD constructs with effect an effect label L at a host H either:

1. if all of:
   - CD [constructs by running](#eff_construct_part) a node P;
   - P [runs](#eff_runs_in) a node X;
   - X [has the effect](js-ambient.rofl.md#eff_here) L at H;
2. if all of:
   - CD [constructs by running](#eff_construct_part) a node P;
   - P [runs](#eff_runs_in) a node C;
   - C [ends up running](js-answers.rofl.md#runs_here) G;
   - G [has the latent effect](#eff_latent) L at H;
   - unless C [discharges here](#eff_discharged_at) L;
3. if [the super](js-dataflow.rofl.md#super_of) of CD [constructs with effect](#class_construct_eff) L at H.

> `new C()` runs what C's instance initialisers call, its ancestors' too, so
> the call graph and `may_throw` see them as `eff_latent` does.

<a id="eff_constructs"></a>A class CD runs when constructed G either:

1. if all of:
   - CD [constructs by running](#eff_construct_part) a node P;
   - P [runs](#eff_runs_in) a node C;
   - C [runs the function](js-callgraph.rofl.md#runs) G;
2. if [the super](js-dataflow.rofl.md#super_of) of CD [runs when constructed](#eff_constructs) G.

In the code:

An invocation runs the function G if all of:
  - [`construct`](#construct)(it);
  - it [holds the node](js-dataflow.rofl.md#node_of) I;
  - [`isa`](js-dataflow.rofl.md#isa)(I, CD);
  - a class CD [runs when constructed](#eff_constructs) G.

> The two seeds. Evaluating a class DECLARATION allocates (a fresh mutable
> `prototype`, where a function declaration is hoisted and performs nothing
> where it is written).

In the flow:

A node

- has the effect L at a host H if it [defines with effect](#class_define_eff) L at H.
- has the effect L at a host H if all of:
  - [`construct`](#construct)(it);
  - it [holds the node](js-dataflow.rofl.md#node_of) I;
  - [`isa`](js-dataflow.rofl.md#isa)(I, CD);
  - a class CD [constructs with effect](#class_construct_eff) L at H.

> A field initialiser runs at definition or construction, never both, never
> neither — an identity, true of any corpus.

In the audit:

A node

- <a id="eff_moment_both"></a>has two moments X and B if all of:
  - it [initialises at](#eff_field_moment) X;
  - it [initialises at](#eff_field_moment) B;
  - X differs from B.
- <a id="eff_moment_unplaced"></a>has no moment if some class [initialises the field](#eff_field_value) at it with some node, unless it [initialises at](#eff_field_moment) some moment.

## 7. Where this pack cannot look

> 1. No implicit throw: `exn` is seeded from `throw_statement` only, as
>    `may_throw` is, so `null.x` and a failed coercion are `total` here.
> 2. No termination argument: every loop but a `for-in` is `div`.
> 3. The heap is two-valued and `global` means "the value layer lost it" —
>    a parameter's receiver is `global` though it may be a caller's local.
> 4. The join happens at the function boundary; a block's row is not
>    materialised (one rule over `ast_within` if ever wanted, and a large one).
> 5. A conversion of an untraced operand runs every conversion the program
>    defines, the may-set's price for not knowing the operand.
> 6. `Array.prototype.toString` converting its elements is not followed.
> 7. A conversion at a module's TOP LEVEL reaches no function and no module:
>    the conversion arm propagates through `nearest_v` only.
> 8. An instance initialiser reaches its enclosing function twice, once early:
>    `nearest_v` walks into a non-static field, so a function that merely
>    DEFINES a class carries the initialiser's labels. Narrowing it means
>    changing `nearest_v`, the value layer's relation.
> 9. `may_throw` has no construction edge, so the oracle in section 3 and the
>    rule in section 6 disagree in principle (`function g() { return new C() }`
>    with `class C { x = boom() }`) and agree on this corpus; the test plants
>    the shape. `f_may_throw_has_no_construction_edge`.

> What this pack's ledgers read; repeated from neighbouring packs so this one
> loads on its own without leaking.

`imports` lists:

| book | book |
|---|---|
| `code` | `main` |
| `code` | `flow` |
| `flow` | `code` |

## A DISCARDED EXPRESSION THAT DOES NOTHING. An expression whose value is

> dropped (`discards`) is there for what it does: it may call, write, throw,
> await or yield, itself or in an operand that is not inside a function it
> merely makes. One that may do none of these is an answer of its own, not an
> alarm: `x + 1;`, `a.b;`.

In the flow:

<a id="acts"></a>`acts`(N) either:

1. if an invocation N [is a call](js-dataflow.rofl.md#call_like);
2. if [`awaits`](#awaits)(N, something);
3. if [`yield_back`](js-dataflow.rofl.md#yield_back)(N);
4. if [`delegates`](js-dataflow.rofl.md#delegates)(N, something) in the value;
5. if [`tagged`](#tagged)(N, something, something);
6. if [`assign`](#assign)(N, something, something);
7. if [`unary`](#unary)(N, "delete", something);
8. if a node N [has the effect](js-ambient.rofl.md#eff_here) `write` or `exn` at some host.

> (and what it lies in, up to its function: a function written there does nothing yet)

<a id="acts_in"></a>`acts_in`(N) if [`acts`](#acts)(N).

`acts_in`(P) if all of:
  - [`acts_in`](#acts_in)(N);
  - [`parent`](#parent)(P, N);
  - unless P is a [function](js-callgraph.rofl.md#fn_node).

In the audit:

<a id="useless_expr"></a>`useless_expr`(E) if [`discards`](#discards)(something, E), unless [`acts_in`](#acts_in)(E).

`imports` lists:

| book | book |
|---|---|
| `flow` | `main` |
| `audit` | `code` |
| `audit` | `flow` |
| `audit` | `flow` |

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

