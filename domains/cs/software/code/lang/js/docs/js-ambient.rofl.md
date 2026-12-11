---
world: js-ambient
books: audit, code, execution, flow, main, value
default: main
---

# js-ambient

> js-ambient.rofl — THE AMBIENT SURFACE: which free name is which surface,
> and the map into the effect lattice. Both DERIVED: this pack authors not one
> effect row. Every `ambient_effect` is a JOIN over a table another layer
> generated (`host_module_effect`, `host_member_effect`, `host_global_effect`
> in domains/cs/software/code/lang/js/facts/js-host.rofl; lib.es*.d.ts through domains/cs/software/code/lang/js/facts/js-lib-surface.rofl) plus
> a TRANSLATION of its atoms into lattice landmarks, both arguable as rules.
> 
> domains/cs/software/code/lang/js/rules/js-effects.rofl declares two relations `edb` and reads them here:
>   surface_origin(Surface, Origin)          es_intrinsic | host_runtime | builtin_prototype
>   ambient_effect(Surface, Member, Effect)  one row per member
> The member is a STRING because `selects[flow]` carries keys as strings; an
> atom in that column joins nothing. Nothing here is written as a constant.
> 
> Needs domains/cs/software/code/lang/js/rules/js-effects, domains/cs/software/code/lang/js/rules/js-host with its fact packs, and
> domains/cs/software/code/lang/js/rules/js-globals with domains/cs/software/code/lang/js/facts/js-globals loaded; without them the premises
> are undefined rather than empty.

> The contract relations are [main], where js-effects reads them unbracketed;
> their premises are the scanner's book.

Reads:

- from domains/cs/software/code/lang/js/facts/js-effects.rofl:
  - <a id="eff_label"></a>An effect label L is a label at a host H (`eff_label(L, H)`)
  - <a id="eff_name"></a>An effect N is in the lattice (`eff_name(N)`)
- from domains/cs/software/code/lang/js/facts/js-globals.rofl:
  - <a id="lib_global"></a>A name Name is a global since a release Rel with a form Form (`lib_global(Name, Rel, Form)`)
  - <a id="lib_static"></a>A name Name has the static Key since a release Rel (`lib_static(Name, Key, Rel)`)
- from domains/cs/software/code/lang/js/facts/js-host-surface.rofl:
  - <a id="host_global"></a>A host H has the global Name (`host_global(H, Name)`)
  - <a id="host_module_member"></a>A host H exposes a key Key of a spec Spec (`host_module_member(H, Spec, Key)`)
- from domains/cs/software/code/lang/js/facts/js-host.rofl:
  - <a id="host_effect_atom"></a>An effect E is a host effect (`host_effect_atom(E)`)
  - <a id="host_global_effect"></a>A host H attributes the global Name to an effect E (`host_global_effect(H, Name, E)`)
- from js-callgraph, in the code: [callee_of](js-callgraph.rofl.md#callee_of), [resolved_site](js-callgraph.rofl.md#resolved_site), [resolves](js-callgraph.rofl.md#resolves), [unresolved_call](js-callgraph.rofl.md#unresolved_call)
- from js-callgraph, in the execution: [transfers](js-callgraph.rofl.md#transfers)
- from js-dataflow, in the code: [free_global](js-dataflow.rofl.md#free_global)
- from js-dataflow, in the flow: [member_node_v](js-dataflow.rofl.md#member_node_v), [prototype_of](js-dataflow.rofl.md#prototype_of), [selects](js-dataflow.rofl.md#selects)
- from js-dataflow: [builtin_prototype](js-dataflow.rofl.md#builtin_prototype), [lib_member](js-dataflow.rofl.md#lib_member)
- from js-effects, in the audit: [eff_exn_only](js-effects.rofl.md#eff_exn_only)
- from js-effects, in the code: [eff_discharged_at](js-effects.rofl.md#eff_discharged_at)
- from js-effects, in the flow: [concrete_effect](js-effects.rofl.md#concrete_effect), [concrete_unmapped](js-effects.rofl.md#concrete_unmapped), [eff_heap_of](js-effects.rofl.md#eff_heap_of)
- from js-effects: [eff_lt](js-effects.rofl.md#eff_lt), [eff_row](js-effects.rofl.md#eff_row)
- from js-globals: [constructible_form](js-globals.rofl.md#constructible_form)
- from js-host, in the code: [host_module_call](js-host.rofl.md#host_module_call), [member_effect](js-host.rofl.md#member_effect)
- from js-modules: [host_module](js-modules.rofl.md#host_module)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files:
  - <a id="host_global_member"></a>`host_global_member`
  - <a id="lib_readonly_member"></a>`lib_readonly_member`
  - <a id="lib_readonly_view"></a>`lib_readonly_view`
- from outside these files, in the value:
  - <a id="callee"></a>`callee`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a member access | a node [`member_node_v`](js-dataflow.rofl.md#member_node_v) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- Name is a constant global if Name [is a global](#lib_global) since some release with `plain_value`.
- <a id="amb_proto_untraced"></a>A prototype has an untraced receiver if [`primitive_prototype`](#primitive_prototype)(it).
- <a id="amb_surface_attributed"></a>A surface is attributed if it [has the ambient effect](#ambient_effect) some effect at some key.

<a id="imports"></a>`imports` lists:

| book | book |
|---|---|
| `main` | `code` |
| `flow` | `code` |
| `flow` | `main` |
| `audit` | `code` |
| `audit` | `flow` |
| `audit` | `main` |

## 1. THE SURFACES AND WHERE EACH NAME CAME FROM. `surface_origin` keeps the

> column derived: all four arms read a generated table, so no surface here
> can fail to name a declaration file. The surface is the name the
> declaration uses — the canonical specifier `"node:fs"` for a module, its
> own name for a global — never a nickname.

<a id="surface_origin"></a>The origin of a surface Spec is an origin N either:

1. if `node` [has the module](js-modules.rofl.md#host_module) Spec and N is `host_runtime`;
2. if some host [has the global](#host_global) Spec and N is `host_runtime`;
3. if Spec [is a global](#lib_global) since some release with some form and N is `es_intrinsic`;
4. if Spec [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype) and N is `builtin_prototype`.

> domains/cs/software/code/lang/js/scanner/host_lib.ts subtracts the ECMAScript baseline from both hosts; a
> surface with two origins would have every effect attributed twice.

In the audit:

<a id="surface_two_origins"></a>A surface has two origins X and B if all of:
  - [the origin](#surface_origin) of it is X;
  - [the origin](#surface_origin) of it is B;
  - X differs from B.

## 2. WHICH GLOBAL IS A SURFACE. A free global (domains/cs/software/code/lang/js/rules/js-globals.rofl) the

> host or the language carries stands for itself. A module is not a name: it
> is a value domains/cs/software/code/lang/js/rules/js-host.rofl follows, and its calls arrive in section 5
> already keyed.

In the main:

<a id="ambient_global"></a>Name is an ambient global either:

1. if some host [has the global](#host_global) Name;
2. if Name [is a global](#lib_global) since some release with some form.

## 3. THE TRANSLATION — a host effect atom is a lattice landmark, derived.

> domains/cs/software/code/lang/js/facts/js-host.rofl attributes one of eight atoms; six are `eff_name`
> landmarks, but `read` and `write` are LABELS parameterised by a heap. The
> heap is not chosen here: `eff_heap_of[flow]` already calls a receiver the
> value layer cannot trace `global`, and an ambient surface is by definition
> not allocated in this program.

`amb_heap` includes `none`, `global`.

<a id="amb_atom_label"></a>An effect is a label on the heap H if all of:
  - it [is a host effect](#host_effect_atom);
  - it [is a label](#eff_label) at H;
  - [`amb_heap`](#amb_heap)(H).

Declared as facts:

- <a id="amb_heap"></a>`amb_heap` — rows in this file

> The landmark is the LEAST name containing the label — the lattice's own
> closure, the same Moore argument `effect_of[flow]` stands on, unique because
> the join and meet audits in js-effects are empty. Written over (Label, Heap)
> rather than (Atom) because sections 7 and 8 need the same closure on a heap
> this section refuses.

<a id="amb_short_at"></a>An effect falls short of an effect label L at a host H if all of:
  - L [is a label](#eff_label) at H;
  - it [is in the lattice](#eff_name);
  - unless it [covers](js-effects.rofl.md#eff_row) L at H.

An effect label

- <a id="amb_covers_at"></a>is covered at a host H by an effect N if all of:
  - it [is a label](#eff_label) at H;
  - N [is in the lattice](#eff_name);
  - unless N [falls short](#amb_short_at) of it at H.
- <a id="amb_covers_at_low"></a>has a lower cover at a host H than an effect N if it [is covered](#amb_covers_at) at H by an effect M and M [is strictly below](js-effects.rofl.md#eff_lt) N.

<a id="eff_of_label"></a>The effect of an effect label L at a host H is an effect N if L [is covered](#amb_covers_at) at H by N, unless L [has a lower cover](#amb_covers_at_low) at H than N.

<a id="eff_of_host"></a>The landmark of an effect X is an effect N if X [is a label on the heap](#amb_atom_label) H and [the effect](#eff_of_label) of X at H is N.

> an atom that is a landmark and not a label (`total`, `io`) denotes itself

The landmark of an effect X is X if all of:
  - X [is a host effect](#host_effect_atom);
  - X [is in the lattice](#eff_name);
  - unless X [is a label](#eff_label) at some host.

> an atom with no landmark disappears silently; one with two is ambiguity

In the audit:

<a id="host_atom_unmapped"></a>An effect has no landmark if it [is a host effect](#host_effect_atom), unless [the landmark](#eff_of_host) of it is some effect.

<a id="host_atom_two_names"></a>A host has two host effects X and Y if all of:
  - [the landmark](#eff_of_host) of it is X;
  - [the landmark](#eff_of_host) of it is Y;
  - X differs from Y.

## 4. `ambient_effect` — THE MAP, ONE ROW PER MEMBER.

> 4a. The module half is corpus-independent: `member_effect[code]` ranges
> over `host_module_member`, which the TypeScript checker enumerated.

In the main:

<a id="ambient_effect"></a>A spec has the ambient effect E at Key if it [has the member effect](js-host.rofl.md#member_effect) X at Key and [the landmark](#eff_of_host) of X is E.

> 4b. The global half. domains/cs/software/code/lang/js/scanner/host_lib.ts enumerates node's globals one level
> below their names (`host_global_member`), so a node global's members are known whether or not a program
> selects them, as a module's are; the browser's are still the members the corpus selects. A member carries its
> surface's default: `console.log` and `console.table` alike are `io`, true and coarse.

<a id="ambient_global_default"></a>Name has the surface default E if some host [attributes the global](#host_global_effect) Name to an effect X and [the landmark](#eff_of_host) of X is E.

In the flow:

<a id="amb_global_member"></a>Key is selected on the global Name if all of:
  - a node O [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`object_of`](js-structure.rofl.md#object_of)(M, O);
  - M [selects](js-dataflow.rofl.md#selects) Key;
  - some host [attributes the global](#host_global_effect) Name to some effect;
  - unless [`host_global_member`](#host_global_member)(something, Name, something).

In the main:

A spec Name has the ambient effect E at Key either:

1. if Key [is selected on the global](#amb_global_member) Name and Name [has the surface default](#ambient_global_default) E;
2. if [`host_global_member`](#host_global_member)(something, Name, Key) and Name [has the surface default](#ambient_global_default) E.

> `fetch(u)` calls the surface itself and `new URL(s)` constructs it; neither
> selects a key, so the operation column carries a word rather than the
> surface's own name. `itself` is js-host's word; `construct` is new here.

`amb_operation_word` includes `itself`, `construct`.

A spec has the ambient effect E at a key W if [`amb_operation_word`](#amb_operation_word)(W) and it [has the surface default](#ambient_global_default) E.

Declared as facts:

- <a id="amb_operation_word"></a>`amb_operation_word` — rows in this file

> Which surfaces this model can list the members of — positive, non-empty by
> design. `lib_global` and not `lib_static` for the ES globals: a
> `plain_value` like `NaN` has no members, and an empty enumeration is still
> an enumeration.

<a id="ambient_enumerated"></a>A surface S is enumerated either:

1. if `node` [exposes](#host_module_member) some key of S;
2. if S [is a global](#lib_global) since some release with some form;
3. if S [has the member](js-dataflow.rofl.md#lib_member) some key since some release;
4. if [`host_global_member`](#host_global_member)(something, S, something).

In the flow:

<a id="ambient_unenumerated"></a>A surface is unenumerated if it [has the ambient effect](#ambient_effect) some effect at some key, unless it [is enumerated](#ambient_enumerated).

## 5. THE SITE SHAPES. A call of a member of a node module, however it was

> reached, is `host_module_call[code]` with its key.

A call

- <a id="eff_surface"></a>reaches the surface Spec if it [calls the module member](js-host.rofl.md#host_module_call) some key of Spec.
- <a id="eff_operation"></a>performs the operation Key if it [calls the module member](js-host.rofl.md#host_module_call) Key of some spec.

> 5a. A member call on an ambient global — `console.log(x)`.

A call reaches the surface Name if all of:
  - it [is unresolved](js-callgraph.rofl.md#unresolved_call) with some shape;
  - [the callee](js-callgraph.rofl.md#callee_of) of it is a node N;
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - a node O [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - Name [is an ambient global](#ambient_global).

> 5b. A plain call of an ambient global — `fetch(u)`, `BigInt(n)`.

A call

- <a id="amb_global_call"></a>calls the global Name if all of:
  - it [is unresolved](js-callgraph.rofl.md#unresolved_call) with some shape;
  - [the callee](js-callgraph.rofl.md#callee_of) of it [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - Name [is an ambient global](#ambient_global).
- reaches the surface Name if it [calls the global](#amb_global_call) Name.
- performs the operation `itself` if it [calls the global](#amb_global_call) some name.

> 5c. A construction — `new URL(s)`. A `new_expression` is a `transfers`
> and not a `call_site`, so the negation is on `resolved_site[code]`: a
> `new Box()` resolved to a class in this program is not ambient.

<a id="amb_construct"></a>A node constructs the ambient global Name if all of:
  - it [is a transfer site](js-callgraph.rofl.md#transfers) of `new_expression`;
  - [`callee`](#callee)(it, N);
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - Name [is an ambient global](#ambient_global);
  - unless it [is resolved](js-callgraph.rofl.md#resolved_site).

A call

- reaches the surface Name if it [constructs the ambient global](#amb_construct) Name.
- performs the operation `construct` if it [constructs the ambient global](#amb_construct) some name.

## 6. `identifier` — THE THIRD CASE. js-effects derives a reassigned name as

> `read<local>` and an unreassigned one as a value with no cell. A FREE
> GLOBAL is a read of the host's global object, a cell this program did not
> allocate: `global` by the test `eff_heap_of` applies to a receiver. A
> global no program can write (`undefined`, `NaN`, `Infinity`) is a constant.

<a id="eff_here"></a>A node has the effect `read` at `global` if it [refers to the free](js-dataflow.rofl.md#free_global) Name in some file, unless Name [is a constant global](#constant_global).

`constant_global` includes "undefined".

In the main:

Declared as facts:

- <a id="constant_global"></a>A name Name is a constant global — rows in this file

## 7. THE BUILTIN PROTOTYPES — the mutating half, read and not typed. Every

> mutable collection interface in lib.es*.d.ts has a `Readonly` twin with the
> mutating members removed, so the mutator list is a set difference over two
> generated tables; Array minus ReadonlyArray is exactly the nine mutators.
> The subtraction is here rather than in the scanner so the inference is a
> rule.

<a id="lib_mutator"></a>A prototype has the mutator Key if all of:
  - it [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
  - [`lib_readonly_view`](#lib_readonly_view)(it, something);
  - unless [`lib_readonly_member`](#lib_readonly_member)(it, Key).

> Without `lib_readonly_view(P, _)` every member of a prototype with no twin
> would read as a mutator. Those prototypes are SILENT here, as a row.

In the flow:

<a id="amb_proto_unsplit"></a>A prototype has no readonly twin if it [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype), unless [`lib_readonly_view`](#lib_readonly_view)(it, something).

> the property the subtraction rests on: the readonly view declares nothing extra

In the audit:

<a id="lib_readonly_only"></a>A prototype has a readonly only member Key if [`lib_readonly_member`](#lib_readonly_member)(it, Key), unless it [has the member](js-dataflow.rofl.md#lib_member) Key since some release.

> `ambient_effect` has no heap column, and a prototype's receiver is a value
> in THIS program, so a row can only be written where the receiver's heap is
> decided by the model: a primitive's prototype has an untraced receiver
> (`"ab".concat(x)`), while `array` and `regexp` are values the model traces.

`primitive_prototype` includes `string`, `number`, `boolean`, `bigint`.

In the main:

<a id="amb_proto_heap"></a>The heap of a prototype P is `local` if P [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype), unless P [has an untraced receiver](#amb_proto_untraced).

Declared as facts:

- <a id="primitive_prototype"></a>`primitive_prototype` — rows in this file

> the structural argument as a row: heap-decided here, `global` in js-effects

In the flow:

<a id="amb_proto_recv"></a>A [member access](js-dataflow.rofl.md#member_node_v) has the receiver prototype P if all of:
  - P [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype);
  - [the prototype](js-dataflow.rofl.md#prototype_of) of a node O is P;
  - [`object_of`](js-structure.rofl.md#object_of)(it, O).

In the audit:

<a id="amb_proto_heap_split"></a>A prototype is split on the heap at M if all of:
  - [the heap](#amb_proto_heap) of it is `local`;
  - M [has the receiver prototype](#amb_proto_recv) it;
  - M [touches the heap](js-effects.rofl.md#eff_heap_of) `global`.

> A member absent from the readonly view is a `write`; the landmark comes
> from the section 3 closure, so `wr_local` is typed nowhere. The
> non-mutating half stays owed: `join` calls each element's `toString`.

In the main:

A spec has the ambient effect E at Key if all of:
  - it [has the mutator](#lib_mutator) Key;
  - [the heap](#amb_proto_heap) of it is a heap H;
  - [the effect](#eff_of_label) of `write` at H is E.

## 8. A FORM THAT CANNOT BE CONSTRUCTED, CONSTRUCTED. The member map of the

> ES intrinsics is not derivable (`Math.max` and `Math.random` are the same
> MethodSignature), but the FORM of a binding is, and `new Math()` is a
> TypeError always — `constructible_form` in domains/cs/software/code/lang/js/rules/js-globals.rofl, arriving
> in the lattice as `exn`. Corpus-independent, like 4a.
> 
> The construction of a constructible form is refused: `new RegExp(s)`
> allocates AND may throw, the least name over both is `io`, and naming a
> landmark between `alloc` and `io` is the effect layer's move. Those rows
> stay in `ambient_owed`.

<a id="amb_not_constructible"></a>Name is not constructible if Name [is a global](#lib_global) since some release with a form Form, unless Form [is constructible](js-globals.rofl.md#constructible_form).

A spec has the ambient effect E at `construct` if it [is not constructible](#amb_not_constructible) and [the effect](#eff_of_label) of `exn` at `none` is E.

> An operation not on the surface at all is a different debt:
> `Error.captureStackTrace` is V8's, declared in @types/node and not in
> lib.es*.d.ts, so no ECMAScript table will ever map it. The two operation
> words are excluded because no declaration carries them as keys.

In the flow:

<a id="ambient_off_surface"></a>An operation Op is off the surface of a surface S either:

1. if all of:
   - some call [operates](js-effects.rofl.md#concrete_effect) on S by Op;
   - [the origin](#surface_origin) of S is `es_intrinsic`;
   - unless [`amb_operation_word`](#amb_operation_word)(Op);
   - unless S [has the static](#lib_static) Op since some release;
2. if all of:
   - some call [operates](js-effects.rofl.md#concrete_effect) on S by Op;
   - [the origin](#surface_origin) of S is `builtin_prototype`;
   - unless [`amb_operation_word`](#amb_operation_word)(Op);
   - unless S [has the member](js-dataflow.rofl.md#lib_member) Op since some release.

## 9. THE FRONTIER, AS POSITIVE RELATIONS — which SURFACE nobody has

> attributed, and therefore whose debt it is. Non-empty by design.

In the main:

In the flow:

<a id="ambient_surface_unattributed"></a>A surface is unattributed if some call [operates](js-effects.rofl.md#concrete_effect) on it by some operation, unless it [is attributed](#amb_surface_attributed).

> `ambient_owed` ranges over the unmapped OPERATIONS a call site reaches
> (`concrete_unmapped[flow]`), not over unattributed surfaces: one row for
> `Math.PI` would otherwise take `Math` out of the in-tray while `Math.max`
> stayed unanswered. The weaker relation is kept beside it, queryable.

A surface

- <a id="amb_owed_op"></a>owes the operation Op if it [is unmapped](js-effects.rofl.md#concrete_unmapped) at Op, unless Op [is off the surface](#ambient_off_surface) of it.
- <a id="ambient_owed"></a>is owed by an origin O if it [owes the operation](#amb_owed_op) Op and [the origin](#surface_origin) of it is O.

## 10. THE ORACLE THIS PACK NARROWS. `may_throw[code]` is seeded by

> `throw_statement` only; once an ambient call is attributed `io` (which
> contains `exn`) the enclosing function carries `exn` and the layers
> disagree in ONE direction. So `may_throw_only` must still be empty, and an
> `eff_exn_only` function that reaches no ambient `exn` source is a real
> divergence. The carrier closure is the propagation rule's own shape: one
> hop per `resolves` edge, minus what a handler discharges.

<a id="amb_exn_source"></a>A call is an exception source if all of:
  - it [operates](js-effects.rofl.md#concrete_effect) on a surface S by an operation Op;
  - S [has the ambient effect](#ambient_effect) E at Op;
  - E [covers](js-effects.rofl.md#eff_row) `exn` at `none`.

<a id="amb_exn_carrier"></a>F carries an exception either:

1. if a call C [is an exception source](#amb_exn_source) and F [is nearest to](#nearest_v) C;
2. if all of:
   - G [carries an exception](#amb_exn_carrier);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
   - F [is nearest to](#nearest_v) C;
   - unless C [discharges here](js-effects.rofl.md#eff_discharged_at) `exn`.

In the audit:

<a id="eff_exn_unexplained"></a>F has an unexplained exception if F [has only a latent exception](js-effects.rofl.md#eff_exn_only), unless F [carries an exception](#amb_exn_carrier).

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

