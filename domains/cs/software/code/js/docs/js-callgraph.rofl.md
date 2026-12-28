---
world: js-callgraph
books: ast_oxc, audit, code, execution, fixpointplan, flow, main, tree, type, value
default: code
---

# js-callgraph

> js-callgraph.rofl — ONE construct, the FUNCTION CALL, at the call-graph
> layer. Over the scanner's four relations plus js-structure's `ast_within`,
> `ast_name`, `ast_value` and `key_name`; resolution itself asks the value
> layer (`may_be_node`, domains/cs/software/code/js/rules/js-dataflow.rofl) what the callee expression
> denotes.
> 
> The finish line is not "the rule fires": every callee SHAPE either has a
> rule or a typed verdict saying why not. Classification is TOTAL — every call
> site gets exactly one shape — and `unresolved_call` is a POSITIVE relation,
> countable, rather than the absence of a row. Loads with domains/cs/software/code/js/rules/js-model.rofl
> for the `unknown_type` taxonomy.

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global"></a>A name Name is a global since a release Rel with a form Form (`lib_global(Name, Rel, Form)`)
  - <a id="lib_global_prototype"></a>A name Name has the prototype P (`lib_global_prototype(Name, P)`)
- from js-answers: [callers](js-answers.rofl.md#callers), [may_run](js-answers.rofl.md#may_run), [runs_here](js-answers.rofl.md#runs_here)
- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be)
- from js-controlflow: [pattern_accessor](js-controlflow.rofl.md#pattern_accessor), [pattern_next](js-controlflow.rofl.md#pattern_next)
- from js-dataflow: [assigned](js-dataflow.rofl.md#assigned), [binder](js-dataflow.rofl.md#binder), [binder_read](js-dataflow.rofl.md#binder_read), [call_like](js-dataflow.rofl.md#call_like), [cjs_file](js-dataflow.rofl.md#cjs_file), [class_method](js-dataflow.rofl.md#class_method), [class_or_namespace](js-dataflow.rofl.md#class_or_namespace), [class_slot](js-dataflow.rofl.md#class_slot), [decl_at_top](js-dataflow.rofl.md#decl_at_top), [declarator_id](js-dataflow.rofl.md#declarator_id), [export_local](js-dataflow.rofl.md#export_local), [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in), [imports_name](js-dataflow.rofl.md#imports_name), [imports_ns](js-dataflow.rofl.md#imports_ns), [keyed_quiet](js-dataflow.rofl.md#keyed_quiet), [logic_op](js-dataflow.rofl.md#logic_op), [named_decl](js-dataflow.rofl.md#named_decl), [obj_lit](js-dataflow.rofl.md#obj_lit), [obj_method](js-dataflow.rofl.md#obj_method), [obj_prop](js-dataflow.rofl.md#obj_prop), [own_name](js-dataflow.rofl.md#own_name), [param_local](js-dataflow.rofl.md#param_local), [param_wrap](js-dataflow.rofl.md#param_wrap), [pat_in](js-dataflow.rofl.md#pat_in), [pat_local](js-dataflow.rofl.md#pat_local), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl), [top_read](js-dataflow.rofl.md#top_read), [ts_namespace](js-dataflow.rofl.md#ts_namespace), [var_decl](js-dataflow.rofl.md#var_decl)
- from js-dataflow, in the flow: [applies](js-dataflow.rofl.md#applies), [arg_at](js-dataflow.rofl.md#arg_at), [assign_reaches_unscoped](js-dataflow.rofl.md#assign_reaches_unscoped), [class_field_this](js-dataflow.rofl.md#class_field_this), [class_like](js-dataflow.rofl.md#class_like), [class_member_static](js-dataflow.rofl.md#class_member_static), [class_method_of](js-dataflow.rofl.md#class_method_of), [ctor_of](js-dataflow.rofl.md#ctor_of), [data_of](js-dataflow.rofl.md#data_of), [decl_value](js-dataflow.rofl.md#decl_value), [has_node](js-dataflow.rofl.md#has_node), [input_param](js-dataflow.rofl.md#input_param), [invoked](js-dataflow.rofl.md#invoked), [isa](js-dataflow.rofl.md#isa), [kind_proto](js-dataflow.rofl.md#kind_proto), [lit_of](js-dataflow.rofl.md#lit_of), [member_any](js-dataflow.rofl.md#member_any), [member_node_v](js-dataflow.rofl.md#member_node_v), [member_obj_any](js-dataflow.rofl.md#member_obj_any), [member_value](js-dataflow.rofl.md#member_value), [module_object](js-dataflow.rofl.md#module_object), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [prototype_of](js-dataflow.rofl.md#prototype_of), [reassigned](js-dataflow.rofl.md#reassigned), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [super_of](js-dataflow.rofl.md#super_of), [this_host](js-dataflow.rofl.md#this_host), [yields](js-dataflow.rofl.md#yields)
- from js-dataflow, in the main: [builtin_prototype](js-dataflow.rofl.md#builtin_prototype), [lib_member](js-dataflow.rofl.md#lib_member)
- from js-es-effects, in the main: [host_calls_back](js-es-effects.rofl.md#host_calls_back)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals: [es_global](js-globals.rofl.md#es_global), [es_static](js-globals.rofl.md#es_static)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-host: [host_site](js-host.rofl.md#host_site)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-model, in the main: [unknown_type](js-model.rofl.md#unknown_type)
- from js-modules: [binding](js-modules.rofl.md#binding), [default_declaration](js-modules.rofl.md#default_declaration), [import_ident_key](js-modules.rofl.md#import_ident_key), [import_site](js-modules.rofl.md#import_site), [module_target](js-modules.rofl.md#module_target), [reexport_offers](js-modules.rofl.md#reexport_offers), [reexport_site](js-modules.rofl.md#reexport_site), [reexport_spec](js-modules.rofl.md#reexport_spec), [spec_external](js-modules.rofl.md#spec_external), [spec_internal](js-modules.rofl.md#spec_internal)
- from js-named-calls, in the walk: [getter](js-named-calls.rofl.md#getter), [param](js-named-calls.rofl.md#param)
- from js-structure: [arg_node](js-structure.rofl.md#arg_node), [argument_at](js-structure.rofl.md#argument_at), [assign_op](js-structure.rofl.md#assign_op), [for_of](js-structure.rofl.md#for_of), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [pattern_target](js-structure.rofl.md#pattern_target), [prop_name](js-structure.rofl.md#prop_name), [value_expr](js-structure.rofl.md#value_expr)
- from js-surface: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label), [fn_value](js-surface.rofl.md#fn_value), [module_value](js-surface.rofl.md#module_value), [ret_node_any](js-surface.rofl.md#ret_node_any)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language, in the walk: [keyed_by](js-walk-language.rofl.md#keyed_by)
- from outside these files, in the ast_oxc:
  - <a id="child"></a>`child`
  - <a id="node"></a>`node`
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="host_global_type"></a>`host_global_type`
  - <a id="host_type_extends"></a>`host_type_extends`
  - <a id="host_type_member"></a>`host_type_member`
  - <a id="host_type_open"></a>`host_type_open`
  - <a id="host_type_prop"></a>`host_type_prop`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
  - <a id="program"></a>`program`
- from outside these files, in the value:
  - <a id="ambient"></a>`ambient`
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="class"></a>`class`
  - <a id="construct"></a>`construct`
  - <a id="constructs"></a>`constructs`
  - <a id="decl"></a>`decl`
  - <a id="decorated"></a>`decorated`
  - <a id="discards"></a>`discards`
  - <a id="enumerates"></a>`enumerates`
  - <a id="executes_if"></a>`executes_if`
  - <a id="extends"></a>`extends`
  - <a id="hoisted"></a>`hoisted`
  - <a id="import_meta"></a>`import_meta`
  - <a id="iterates"></a>`iterates`
  - <a id="key"></a>`key`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="member"></a>`member`
  - <a id="member_expr"></a>`member_expr`
  - <a id="namespace"></a>`namespace`
  - <a id="object"></a>`object`
  - <a id="optional"></a>`optional`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="private"></a>`private`
  - <a id="ref"></a>`ref`
  - <a id="regexp"></a>`regexp`
  - <a id="rest_elems"></a>`rest_elems`
  - <a id="rest_props"></a>`rest_props`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_props"></a>`spread_props`
  - <a id="static"></a>`static`
  - <a id="super"></a>`super`
  - <a id="tagged"></a>`tagged`
  - <a id="target"></a>`target`
  - <a id="template"></a>`template`
  - <a id="this"></a>`this`
  - <a id="unary"></a>`unary`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](#fn_node) holds of |
| a member access | a node [`member_node_v`](js-dataflow.rofl.md#member_node_v) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="obj_kind_known"></a>A kind E is a classed kind if [`obj_kind_class`](#obj_kind_class)(E, something).
- <a id="has_class"></a>A node has an expression class if it [is of the class](#expr_class) some class.
- <a id="has_shape"></a>A call has a shape if it [has the known shape](#shape_known) some shape.
- <a id="shaped"></a>A call is shaped if it [has the shape](#shape) some shape.
- <a id="fn_node"></a>A node is a function if [`body`](#body)(it, something).
- <a id="fn_file"></a>A [function](#fn_node) is defined in File if [`at`](#at)(it, File, something).
- <a id="ctor_method"></a>A [function](#fn_node) is a constructor if [`constructs`](#constructs)(something, it).
- <a id="decorates"></a>A node is decorated by a node E if [`decorated`](#decorated)(it, E).
- <a id="enclosed"></a>A node is enclosed if some function [is the nearest function of](#nearest_fn) it.
- An invocation may run F if it [resolves to](#resolves) F.
- An invocation ends up running F if it [runs the function](#runs) F.
- <a id="resolved_site"></a>A node is resolved if it [may run](js-answers.rofl.md#may_run) some function.
- <a id="unresolved_shape"></a>A shape has residue if some call [is unresolved](#unresolved_call) with it.
- <a id="shape_seen"></a>A shape is seen if some call [has the shape](#shape) it.
- <a id="await_arg"></a>Y awaits a node X if [`awaits`](#awaits)(Y, X).
- <a id="performed_call"></a>A node performs the call F if it [awaits the then](#awaited_then) F.

## 1. Call sites

`call_site` has one File for each C.

`callee_of` has one N for each C.

<a id="call_site"></a>A call is a call site in File if [`call`](#call)(it) and [`at`](#at)(it, File, something).

<a id="call_line"></a>The line of a call C is Line if C [is a call site](#call_site) in some file and [`at`](#at)(C, something, Line).

<a id="callee_of"></a>The callee of a call C is a node N if C [is a call site](#call_site) in some file and [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

<a id="callee_class"></a>A node has the callee class E if [the callee](#callee_of) of it [is of the class](#expr_class) E.

> Calls the grammar gives no CallExpression: `new C()`, `` tag`x` ``, the
> iterator protocol of `for-of`, and a decorator. Naming them TRANSFER SITES
> does not resolve them; it makes a miss attributable instead of silent.

In the execution:

<a id="transfers"></a>A node X is a transfer site of a kind N either:

1. if [`construct`](#construct)(X) and N is `new_expression`;
2. if [`tagged`](#tagged)(X, something, something) and N is `tagged_template_expression`;
3. if X [is a for of](js-structure.rofl.md#for_of) and N is `for_of_statement`;
4. if [`decorated`](#decorated)(X, something) and N is `decorator`.

In the code:

<a id="site"></a>A node X is a site either:

1. if X [is a call site](#call_site) in some file;
2. if X [is a transfer site](#transfers) of some kind.

> The index is content: without it `f(a, b)` and `f(b, a)` are one fact set.

<a id="call_arg"></a>A call C passes the argument X at an index I either:

1. if all of:
   - C [is a call site](#call_site) in some file;
   - [`nth`](#nth)(C, I, X);
   - unless [`spread_args`](#spread_args)(C, something, X);
2. if all of:
   - C [is a call site](#call_site) in some file;
   - [`nth`](#nth)(C, I, X);
   - [`spread_args`](#spread_args)(C, something, X).

## 2. CALLEE SHAPE — a TOTAL classification, which IS the frontier

> Tables plus one catch-all rather than a chain of negations: a rule that says
> "everything else" by negating its own head is unstratifiable.
> `tsnon_null_expression`, not `ts_non_null_expression`: atomise() breaks only
> between a lower-case and an upper-case letter, so `TSN` survives whole.

`callee_shape` lists:

| arg 1 | arg 2 |
|---|---|
| `e_name` | `s_identifier` |
| `e_fn` | `s_iife` |
| `e_super` | `s_super` |
| `e_passes` | `s_passes` |
| `e_call` | `s_call_result` |
| `e_new` | `s_new_result` |
| `e_sequence` | `s_sequence` |
| `e_conditional` | `s_conditional` |
| `e_yield` | `s_yield_result` |
| `e_parenthesized` | `s_parenthesized` |

Declared as facts:

- <a id="callee_shape"></a>`callee_shape` — rows in this file

> What an expression IS, by its roles and not by the grammar's kind. A wrapper with no behaviour (`passes`: a
> parenthesis, `as`, `!`, `satisfies`, an assertion) is `e_passes`; an expression that gives one of its operands
> is a sequence, and one that gives two is a conditional or, with the logical role, a logical.
> `e_parenthesized` has no rule: no parenthesis is kept. An import() has no callee row: it is its own shape.

<a id="expr_class"></a>A node N is of the class E either:

1. if [`ref`](#ref)(N, something) and E is `e_name`;
2. if all of:
   - N is a [function](#fn_node);
   - E is `e_fn`;
   - unless [`hoisted`](#hoisted)(N, something);
   - unless [`member`](#member)(N, something, something);
3. if [`super`](#super)(N) and E is `e_super`;
4. if [`passes`](js-fields.rofl.md#passes)(N, something) in the value and E is `e_passes`;
5. if [`call`](#call)(N) and E is `e_call`, unless [`construct`](#construct)(N);
6. if [`construct`](#construct)(N) and E is `e_new`;
7. if [`yields`](js-dataflow.rofl.md#yields)(N, something) in the value and E is `e_yield`;
8. if [`member`](#member)(N, something, something) and E is `e_member`;
9. if [`member_expr`](#member_expr)(N, something, something) and E is `e_member`;
10. if [`this`](#this)(N) and E is `e_this`;
11. if [`array`](#array)(N) and E is `e_array`;
12. if [`object`](#object)(N) and E is `e_object`;
13. if [`class`](#class)(N) and E is `e_class`, unless [`hoisted`](#hoisted)(N, something);
14. if [`template`](#template)(N) and E is `e_template`;
15. if [`literal`](#literal)(N, something) and E is `e_literal`, unless [`template`](#template)(N);
16. if [`regexp`](#regexp)(N) and E is `e_literal`;
17. if [`import_meta`](#import_meta)(N) and E is `e_meta`;
18. if [`awaits`](#awaits)(N, something) and E is `e_await`;
19. if all of:
   - [`assign`](#assign)(N, something, something);
   - [`gives`](js-walk-effects.rofl.md#gives)(N, something) in the value;
   - E is `e_assignment`;
   - unless [`unary`](#unary)(N, something, something);
20. if all of:
   - [`logical`](#logical)(N, something, something, something);
   - E is `e_logical`;
   - unless [`assign`](#assign)(N, something, something);
21. if all of:
   - [`gives`](js-walk-effects.rofl.md#gives)(N, X) in the value;
   - [`gives`](js-walk-effects.rofl.md#gives)(N, Y) in the value;
   - X differs from Y;
   - E is `e_conditional`;
   - unless [`logical`](#logical)(N, something, something, something);
22. if all of:
   - [`gives`](js-walk-effects.rofl.md#gives)(N, something) in the value;
   - E is `e_sequence`;
   - unless [`assign`](#assign)(N, something, something);
   - unless [`logical`](#logical)(N, something, something, something);
   - unless [`unary`](#unary)(N, something, something);
   - unless N [gives two operands](#gives_two).

<a id="gives_two"></a>A node gives two operands if all of:
  - [`gives`](js-walk-effects.rofl.md#gives)(it, X) in the value;
  - [`gives`](js-walk-effects.rofl.md#gives)(it, Y) in the value;
  - X differs from Y.

<a id="member_kind_expr"></a>A node N is a member read either:

1. if [`member`](#member)(N, something, something);
2. if [`member_expr`](#member_expr)(N, something, something).

A call

- <a id="member_like"></a>calls through a node N if [the callee](#callee_of) of it is N and N [is a member read](#member_kind_expr).
- <a id="optional_member"></a>calls through an optional member if all of:
  - [the callee](#callee_of) of it is a node N;
  - [`executes_if`](#executes_if)(N, something, `defined`);
  - N [reads a key of](js-structure.rofl.md#object_of) some node.
- <a id="computed_member"></a><a id="static_member"></a>calls through a computed/static member N if [the callee](#callee_of) of it is N and [`member_expr`/`member`](#member_expr)(N, something, something).

<a id="callee_obj"></a>The receiver of a call C is a node O if C [calls through](#member_like) a node N and N [reads a key of](js-structure.rofl.md#object_of) O.

<a id="callee_obj_class"></a>A node has the receiver class E if [the receiver](#callee_obj) of it [is of the class](#expr_class) E.

> A member callee needs two more bits: `computed`, and the object's kind.
> Receivers are classed by VERDICT, not by type: a member on a string, number,
> bigint or regexp is answered by the standard library, so all four are
> `o_literal`. `import.meta` is `o_meta` and not `o_literal` because its
> members are the HOST's — `interface ImportMeta` in lib.es5.d.ts is empty —
> so the era axis cannot date them and `o_literal` would promise an answer
> that cannot arrive.

`obj_kind_class` lists:

| arg 1 | arg 2 |
|---|---|
| `e_name` | `o_ident` |
| `e_member` | `o_member` |
| `e_call` | `o_call` |
| `e_this` | `o_this` |
| `e_super` | `o_super` |
| `e_array` | `o_array` |
| `e_new` | `o_new` |
| `e_object` | `o_object_literal` |
| `e_literal` | `o_literal` |
| `e_conditional` | `o_conditional` |
| `e_sequence` | `o_sequence` |
| `e_logical` | `o_logical` |
| `e_assignment` | `o_assignment` |
| `e_await` | `o_await` |
| `e_template` | `o_template` |
| `e_passes` | `o_passes` |
| `e_meta` | `o_meta` |

In the main:

In the code:

<a id="obj_class"></a>The receiver class of a call C is a shape Cl either:

1. if C [has the receiver class](#callee_obj_class) E and [`obj_kind_class`](#obj_kind_class)(E, Cl);
2. if all of:
   - C [has the receiver class](#callee_obj_class) E;
   - Cl is `o_other`;
   - unless E [is a classed kind](#obj_kind_known);
3. if all of:
   - [the receiver](#callee_obj) of C is a node O;
   - Cl is `o_other`;
   - unless O [has an expression class](#has_class).

`has_class` of A is read through its rules and never stored.

`member_shape` lists:

| arg 1 | arg 2 |
|---|---|
| `o_ident` | `s_member_on_ident` |
| `o_member` | `s_member_on_member` |
| `o_call` | `s_member_on_call` |
| `o_this` | `s_member_on_this` |
| `o_super` | `s_member_on_super` |
| `o_array` | `s_member_on_array` |
| `o_new` | `s_member_on_new` |
| `o_object_literal` | `s_member_on_object_literal` |
| `o_literal` | `s_member_on_literal` |
| `o_conditional` | `s_member_on_conditional` |
| `o_sequence` | `s_member_on_sequence` |
| `o_logical` | `s_member_on_logical` |
| `o_assignment` | `s_member_on_assignment` |
| `o_await` | `s_member_on_await` |
| `o_template` | `s_member_on_template` |
| `o_passes` | `s_member_on_passes` |
| `o_meta` | `s_member_on_meta` |
| `o_other` | `s_member_on_other` |

Declared as facts:

- <a id="obj_kind_class"></a>`obj_kind_class` — rows in this file
- <a id="member_shape"></a>`member_shape` — rows in this file

> `o[k]()` with a non-literal k is the one honest `runtime_dependent`.
> `o[`fixed`]()` is a third case: fixed at parse time but not derivable,
> because the scanner carries scalar own properties only and a template's
> `value` is `{raw, cooked}`. So `not_yet` with a named cause, not either
> neighbour.

<a id="computed_key_static"></a>A call C has a static computed key either:

1. if all of:
   - C [calls through a computed member](#computed_member) N;
   - [`member_expr`](#member_expr)(N, something, P);
   - [`literal`](#literal)(P, V);
   - `string` is type_of(V);
   - unless [`template`](#template)(P);
2. if all of:
   - C [calls through a computed member](#computed_member) N;
   - [`member_expr`](#member_expr)(N, something, P);
   - [`literal`](#literal)(P, V);
   - `int` is type_of(V);
   - unless [`template`](#template)(P);
3. if all of:
   - C [calls through a computed member](#computed_member) N;
   - [`member_expr`](#member_expr)(N, something, P);
   - [`literal`](#literal)(P, V);
   - `term` is type_of(V).

<a id="computed_key_template"></a>A call has a template computed key if all of:
  - it [calls through a computed member](#computed_member) N;
  - [`member_expr`](#member_expr)(N, something, P);
  - [`template`](#template)(P).

<a id="shape_known"></a>A call C has the known shape S either:

1. if C [has the callee class](#callee_class) E and [`callee_shape`](#callee_shape)(E, S);
2. if all of:
   - C [is a call site](#call_site) in some file;
   - C [is an import site](js-modules.rofl.md#import_site) of `dynamic_import`;
   - S is `s_dynamic_import`;
3. if all of:
   - C [calls through a computed member](#computed_member) some member access;
   - C [has a static computed key](#computed_key_static);
   - S is `s_computed_literal_key`;
4. if C [has a template computed key](#computed_key_template) and S is `s_computed_template_key`;
5. if all of:
   - C [calls through a computed member](#computed_member) some member access;
   - S is `s_computed_dynamic_key`;
   - C neither [has a static computed key](#computed_key_static) nor [has a template computed key](#computed_key_template);
6. if all of:
   - C [calls through a static member](#static_member) some member access;
   - C [calls through an optional member](#optional_member);
   - S is `s_optional_member`;
7. if all of:
   - C [calls through a static member](#static_member) some member access;
   - [the receiver class](#obj_class) of C is a shape Cl;
   - [`member_shape`](#member_shape)(Cl, S);
   - unless C [calls through an optional member](#optional_member).

> `shape` may negate `has_shape` because `has_shape` does not depend on `shape`.
> A grammar form nobody anticipated lands in `s_unclassified` rather than
> vanishing; the two audits below name what sits in each catch-all.

<a id="shape"></a>A call C has the shape S either:

1. if C [has the known shape](#shape_known) S;
2. if all of:
   - C [is a call site](#call_site) in some file;
   - S is `s_unclassified`;
   - unless C [has a shape](#has_shape).

In the audit:

<a id="catch_all_occupied"></a>A class occupies the catch all if a call C [has the shape](#shape) `s_member_on_other` and C [has the receiver class](#callee_obj_class) it.

<a id="unnamed_callee"></a>A class K is an unnamed callee class either:

1. if a call C [has the shape](#shape) `s_unclassified` and C [has the callee class](#callee_class) K;
2. if all of:
   - a call C [has the shape](#shape) `s_unclassified`;
   - [the callee](#callee_of) of C is a node N;
   - K is `e_no_class`;
   - unless N [has an expression class](#has_class).

`shaped` of A is read through its rules and never stored.

In the code:

In the audit:

A call

- <a id="unshaped"></a>is unshaped if it [is a call site](#call_site) in some file and it neither [is shaped](#shaped) nor [has a shape](#has_shape).
- <a id="multi_shape"></a>has two shapes X and B if it [has the shape](#shape) X, it [has the shape](#shape) B, and X differs from B.

## 3. The enclosing function

`fn_node` of A is read through its rules and never stored.

In the code:

> A function's name is whatever binds it — several arms, and a node may hold
> more than one name. `key_name` rather than `ast_name` on a key, so a computed
> well-known symbol is a name too. A constructor answers to the CLASS's name:
> V8 reports the frame as `new Box`, and without `not ctor_method` the edge
> was derived twice, once as `-> constructor`, which no execution produces.
> The declarator arm leads with the declarator: written `fn_node(F)` first it
> laid every function beside every declarator (271 982 accumulator rows on
> sixteen eslint files). A PRIVATE method gets no name: V8 says `#rim`, the
> store holds `rim`, and the kernel has no operation that builds a string.

<a id="fn_name"></a>F answers to a name N either:

1. if all of:
   - F is a [function](#fn_node);
   - [`target`](#target)(F, I);
   - [`binds`](js-walk.rofl.md#binds)(I, N) in the value;
2. if some object literal [has the member function](#obj_member_fn) F at N.

A node F answers to a name N either:

1. if all of:
   - F [spells](js-structure.rofl.md#key_name) N;
   - some class [has the open method](js-dataflow.rofl.md#class_method) F;
   - unless F [is a constructor](#ctor_method);
2. if D [binds](js-dataflow.rofl.md#binder) N to F in some file and F is a [function](#fn_node);
3. if all of:
   - [`constructs`](#constructs)(CD, F);
   - F is a [function](#fn_node);
   - [`target`](#target)(CD, I);
   - [`binds`](js-walk.rofl.md#binds)(I, N) in the value;
4. if all of:
   - a node P [spells](js-structure.rofl.md#key_name) N;
   - [`class_slot`](js-dataflow.rofl.md#class_slot)(something, P);
   - [`value`](#value)(P, F);
   - F is a [function](#fn_node).

> A class expression with no `id` takes its binding's name — the language's own
> inference: `const A = class {}` has `A.name === "A"`, but
> `const W = class Hoist {}` has `"Hoist"`. The arm carries the negation so
> the two constructor arms never both fire.

<a id="anon_class"></a>CD is anonymous if [`class`](#class)(CD), unless [`decl`](#decl)(CD, `class`).

A [function](#fn_node) answers to a name N if all of:
  - [`constructs`](#constructs)(CD, it);
  - a node CD [is anonymous](#anon_class);
  - some declarator [binds](js-dataflow.rofl.md#binder) N to CD in some file.

> A decorator is INSIDE the thing it decorates and does not run there:
> `@decoFactory('m') marked() {}` puts the call in `marked`'s subtree and
> evaluates it at class definition. Two arms because the decorator node is
> itself a site and `ast_within` is irreflexive. `nearest_fn` is `nearest_v`,
> which is already the nearest function of every node, with the functions that
> hold the site in their own decorator stepped over (`dec_up`): the pairwise
> `F != G` nearest-of-all it replaces joined every encloser with every other.
> `top_call` reads `site` and not `call_site`: a transfer site at module top
> level reaches `calls` only through here. (`top_site` was its twin, written
> for transfer sites while `top_call` still read `call_site`; the 2026-09-08
> repair made them one rule and 2026-09-11 made them one name.)

<a id="in_own_decorator"></a>A node F has its decorator at a node C either:

1. if F [is decorated by](#decorates) a node D and [`inside`](#inside)(D, C);
2. if F [is decorated by](#decorates) C.

<a id="dec_up"></a>`dec_up`(C, G) if all of:
  - G [has its decorator at](#in_own_decorator) a node C;
  - C [is a site](#site);
  - G [is nearest to](#nearest_v) C.

`dec_up`(C, H) if all of:
  - [`dec_up`](#dec_up)(C, G);
  - H [is nearest to](#nearest_v) a node G;
  - H [has its decorator at](#in_own_decorator) a node C.

<a id="nearest_fn"></a>F is the nearest function of a node C either:

1. if all of:
   - C [is a site](#site);
   - F [is nearest to](#nearest_v) C;
   - unless F [has its decorator at](#in_own_decorator) C;
2. if all of:
   - [`dec_up`](#dec_up)(C, G);
   - F [is nearest to](#nearest_v) a node G;
   - unless F [has its decorator at](#in_own_decorator) C.

`enclosed` of A is read through its rules and never stored.

<a id="top_call"></a>A node runs at the top of a node R if all of:
  - it [is a site](#site);
  - [`at`](#at)(it, File, something);
  - [`program`](#program)(R, File);
  - unless it [is enclosed](#enclosed).

## 4. RESOLUTION — scope-blind on purpose: a name bound anywhere in the file

> answers a call anywhere in the file. Shadowing is the scope layer's job.
> 
> Every member shape is the same question — resolve the OBJECT half, look the
> KEY up in it — so there is one resolution rule (the last in this section)
> over `may_be_node`, and the shapes are entry points into the value layer.
> Both `obj_member_fn` arms lead with `key_name` for correctness AND cost:
> `ns[haspSpelling]()` must not resolve under the variable's spelling, and
> `key_name`'s rows bind the member so every later literal is an indexed lookup.

<a id="obj_member_fn"></a>O has the member function M at Key either:

1. if M [spells](js-structure.rofl.md#key_name) Key and [`obj_method`](js-dataflow.rofl.md#obj_method)(O, M);
2. if all of:
   - a node P [spells](js-structure.rofl.md#key_name) Key;
   - O [has the property](js-dataflow.rofl.md#obj_prop) P holding M;
   - M is a [function](#fn_node).

> The constructor edge is not a CallExpression at all; it needed the value
> question "which class does this expression construct". `super()` walks
> `ctor_of` (a class with no constructor forwards to its ancestor's — V8 skips
> the synthesised frame); `new` deliberately does NOT, because V8 names the
> frame after the class and makes it the caller.

<a id="class_ctor"></a>A class has the constructor M if it [has the method](js-dataflow.rofl.md#class_method_of) M and M [is a constructor](#ctor_method).

<a id="resolves"></a>A call X resolves to M either:

1. if all of:
   - X [is a transfer site](#transfers) of `new_expression`;
   - X [holds the node](js-dataflow.rofl.md#node_of) I;
   - [`isa`](js-dataflow.rofl.md#isa)(I, CD);
   - a class CD [has the constructor](#class_ctor) M;
2. if all of:
   - [`super`](#super)(N);
   - [the callee](#callee_of) of X is a node N;
   - N [holds the node](js-dataflow.rofl.md#node_of) SD;
   - [the constructor](js-dataflow.rofl.md#ctor_of) of SD is M.

> A tag is a callee in every sense but the grammar's (the field is `tag`, not
> `callee`); a decorator's `expression` is either the function or a factory
> call, and `may_be_node` carries what a call returns, so one arm covers both.

A call X resolves to a node F either:

1. if all of:
   - [`tagged`](#tagged)(X, T, something);
   - a node T [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`decorated`](#decorated)(X, E);
   - a node E [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value).

> `for (x of E)` calls `E[Symbol.iterator]()` and then `next()`. Only the first
> hop is a `resolves`: `ambiguous_call[audit]` reads two answers at one site
> as an over-approximation, and a for-of really makes two calls, so the second
> goes straight to `calls`. `member_value` names the node a member HOLDS — for
> `{ next: bump }` the identifier — hence the second `may_be_node` hop.

<a id="for_of_iterates"></a>X iterates through a node M if all of:
  - [`iterates`](#iterates)(X, something, R);
  - a node R [holds the node](js-dataflow.rofl.md#node_of) Obj;
  - [the member](js-dataflow.rofl.md#member_value) `symbol_iterator` of Obj holds M;
  - M [is a function value](js-surface.rofl.md#fn_value).

A call resolves to M if it [iterates through](#for_of_iterates) M.

<a id="calls"></a>Caller calls a node Next if all of:
  - a node X [iterates through](#for_of_iterates) M;
  - Caller [is the nearest function of](#nearest_fn) X;
  - [`ret_node_any`](js-surface.rofl.md#ret_node_any)(M, IterObj);
  - [the member](js-dataflow.rofl.md#member_value) "next" of a node IterObj holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) Next;
  - Next [is a function value](js-surface.rofl.md#fn_value).

> THE GENERAL RULE: whatever the callee expression may BE, if it is a function
> the site calls it. Covers `(f)()`, `f as T ()`, `f!()`, `(a, f)()`,
> `c ? f : g ()` and the next wrapper somebody adds, with no rule here.

A call resolves to a node F if all of:
  - a node N [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - [the callee](#callee_of) of it is N.

> `new F()` of a plain function (the constructor before `class`) calls F as surely as `F()` does.

A call resolves to a node F if all of:
  - [`construct`](#construct)(it);
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - a node N [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> the functions a call may run, for a question that goes on through them (js-taint.rofl); the walk of values adds its own

`ambiguous_call` of C, F and G is read through its rules and never stored.

In the audit:

<a id="ambiguous_call"></a>A call has two callees F and G if all of:
  - it [may run](js-answers.rofl.md#may_run) F;
  - it [may run](js-answers.rofl.md#may_run) G;
  - F differs from G.

## 5. THE EDGE — by node, by name (a stack frame carries a name), and by file

> (an oracle can only be compared against the files it ran).
> `calls` is `runs_now` below, by the function the call stands in.
> `passes_function` is recorded and NOT folded into `calls`: passing a
> function is not calling it.

In the code:

<a id="calls_named"></a>A name Z calls by name B either:

1. if all of:
   - X [calls](#calls) Y;
   - X [answers to](#fn_name) Z;
   - [`fn_label`](js-surface.rofl.md#fn_label)(Y, B);
2. if all of:
   - R [calls](#calls) Y;
   - [`program`](#program)(R, something);
   - [`fn_label`](js-surface.rofl.md#fn_label)(Y, B);
   - Z is `top`.

<a id="calls_in"></a>A name Z names a call to a name B in File either:

1. if all of:
   - X [calls](#calls) Y;
   - [`at`](#at)(X, File, something);
   - X [answers to](#fn_name) Z;
   - [`fn_label`](js-surface.rofl.md#fn_label)(Y, B);
2. if all of:
   - R [calls](#calls) Y;
   - [`program`](#program)(R, File);
   - [`fn_label`](js-surface.rofl.md#fn_label)(Y, B);
   - Z is `top`.

> By name, each call at its place: `callers[code]("f", Site, Caller)` every call of a function named f and the
> function it stands in (a file's program for a call at its top), `callees[code]("f", Site, Callee)` every call
> written in a function named f, in its callbacks too. All three are nodes, so the answer says each at File:Line
> with the line's text.

`callers`(B, C, X) either:

1. if all of:
   - an invocation C [runs before it returns](#runs_now) Y;
   - [`fn_label`](js-surface.rofl.md#fn_label)(Y, B);
   - X [is the nearest function of](#nearest_fn) C;
2. if all of:
   - an invocation C [runs before it returns](#runs_now) Y;
   - [`fn_label`](js-surface.rofl.md#fn_label)(Y, B);
   - C [runs at the top of](#top_call) X.

> `runs_named[code]("f", Site, F)`: which of the functions named f the call at Site runs (the answer to `callers` says it where
> there are several)

`runs_named`(B, C, Y) if an invocation C [runs before it returns](#runs_now) Y and [`fn_label`](js-surface.rofl.md#fn_label)(Y, B).

`callees`(Z, C, Y) if all of:
  - [`fn_label`](js-surface.rofl.md#fn_label)(X, Z);
  - [`inside`](#inside)(X, C);
  - an invocation C [runs before it returns](#runs_now) Y.

> `uses[code]("f", Site, User)`: every call of f, and every place f is written as a value and not called: handed to a
> call (`retry(f)`), put in an object (`{ getUrl }`, `export default { f }`), given as a default (`o.x ?? f`). What a
> change of f touches, and whether f is used at all, is these places, not only its calls.

<a id="value_use"></a>`value_use`(B, N) if all of:
  - [`ref`](#ref)(N, B);
  - a node N [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - [`fn_label`](js-surface.rofl.md#fn_label)(F, B);
  - unless [the callee](#callee_of) of some call is N.

`enclosed_use` of A is read through its rules and never stored.

<a id="enclosed_use"></a>`enclosed_use`(N) if [`value_use`](#value_use)(something, N) and some function [is nearest to](#nearest_v) a node N.

`uses` of B, N and X is read through its rules and never stored.

<a id="uses"></a>`uses`(B, C, X) either:

1. if [`callers`](js-answers.rofl.md#callers)(B, C, X);
2. if [`value_use`](#value_use)(B, C) and X [is nearest to](#nearest_v) C;
3. if all of:
   - [`value_use`](#value_use)(B, C);
   - [`at`](#at)(C, File, something);
   - [`program`](#program)(X, File);
   - unless [`enclosed_use`](#enclosed_use)(C).

> `defined[code]("f", D)`: where a function, class, interface or type named f is written; the answer says each whole,
> its signature and its body when short (`whole[fixpointplan]`, oxc-roles.rofl)

`defined`(Name, D) either:

1. if D [answers to](#fn_name) Name;
2. if D [declares the type](#type_decl) Name in some file.

<a id="whole"></a>`whole` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `defined` | `code` | `span` | `tree` |

<a id="passes_function"></a>A call passes the function F named Name at an index I if all of:
  - it [passes](js-dataflow.rofl.md#arg_at) a node X at I;
  - X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - [`ref`](#ref)(X, Name).

> a function written in place is named by its own name, `anonymous` when it has none

A call C passes the function X named Name at an index I either:

1. if all of:
   - C [is written as the argument](#written_arg) at I X;
   - X is a [function](#fn_node);
   - X [answers to](#fn_name) Name;
2. if all of:
   - C [is written as the argument](#written_arg) at I X;
   - X is a [function](#fn_node);
   - Name is `anonymous`;
   - unless X [answers to](#fn_name) some name.

> a member handed over (`bus.on(x, this.onMsg)`) is named by its key

A call

- passes the function F named Key at an index I if all of:
  - it [is written as the argument](#written_arg) at I a [member access](js-dataflow.rofl.md#member_node_v) X;
  - X [selects](js-dataflow.rofl.md#selects) Key;
  - X [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).
- <a id="written_arg"></a>is written as the argument at an index I a node X if it [passes](js-dataflow.rofl.md#arg_at) X at I and it [is given](js-structure.rofl.md#argument_at) at I X.

> A function handed over and CALLED, by domains/cs/software/code/js/facts/js-host.rofl's `host_calls_back`.
> Not a `resolves` edge: domains/cs/software/code/js/rules/js-dataflow.rofl binds a resolved call's
> arguments to the callee's parameters and its return to the call's value, and
> a callback gets neither (`map` passes elements and returns an array).

<a id="callback_site"></a>A call C is a callback site of an origin P at Key either:

1. if all of:
   - [the prototype](js-dataflow.rofl.md#prototype_of) of a node O is P;
   - a node N [reads a key of](js-structure.rofl.md#object_of) O;
   - [the callee](#callee_of) of C is N;
   - N [selects](js-dataflow.rofl.md#selects) Key;
   - P [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype);
2. if C [is a host site](js-host.rofl.md#host_site) of some host from P at Key;
3. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) P in some file;
   - P [is a global](#lib_global) since some release with some form;
   - Key is `itself`;
4. if all of:
   - [the callee](#callee_of) of C is a node M;
   - M [reads a key of](js-structure.rofl.md#object_of) a node G;
   - G [refers to the free](js-dataflow.rofl.md#free_global) P in some file;
   - P [is a global](#lib_global) since some release with some form;
   - M [selects](js-dataflow.rofl.md#selects) Key.

<a id="calls_back"></a>A call C calls back a node F a when When either:

1. if all of:
   - C [is a callback site](#callback_site) of an origin O at Key;
   - O [calls back its argument](js-es-effects.rofl.md#host_calls_back) Key and I and When;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at I;
   - X [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - C [is a callback site](#callback_site) of an origin O at Key;
   - O [calls back its argument](js-es-effects.rofl.md#host_calls_back) Key and `last` and When;
   - [`last_arg`](#last_arg)(C, X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
   - F [is a function value](js-surface.rofl.md#fn_value).

In the flow:

<a id="last_arg"></a>`last_arg`(C, X) if all of:
  - an invocation C [has the number of arguments](js-surface.rofl.md#arg_count) N;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - N is I + 1.

> A call RUNS a function when it applies it (resolves to it, or constructs
> its class), when a host calls it back
> before returning (`at_once`: `forEach`, `map`, `sort`), or when a pattern
> calls a getter or an iterator's `next`: whatever that function does, the
> call does. The effects and `may_throw` close over this edge, and dataflow
> over `resolves` alone. A callback called `later` (`then`, `setTimeout`) is
> not a frame of the call; js-effects.rofl carries what it does without its
> throw, and what an `at_once_caught` callback does without its throw.

In the code:

<a id="runs"></a>An invocation C runs the function G either:

1. if [`applies`](js-dataflow.rofl.md#applies)(C, G);
2. if C [calls back](#calls_back) G `at_once`;
3. if C [destructures through the accessor](js-controlflow.rofl.md#pattern_accessor) G;
4. if C [iterates with the next](js-controlflow.rofl.md#pattern_next) G.

> `f.call(t, a)` and `f.apply(t, [a])` run f

An invocation runs the function F if [`invoked`](js-dataflow.rofl.md#invoked)(it, F).

> `f.bind(t)` is f, called with the arguments its calls hand it; a bind that fixes arguments too shifts them, and is not read

In the flow:

A node may be as `node` a node F if all of:
  - it [calls on](#call_on) F and "bind";
  - F [is a function value](js-surface.rofl.md#fn_value);
  - it [has the number of arguments](js-surface.rofl.md#arg_count) N;
  - N < 2.

> a function bound with arguments is no longer f to the dataflow (its parameters shift), but a call of it runs f

<a id="bound_with_args"></a>`bound_with_args`(B, F) if all of:
  - an invocation B [calls on](#call_on) a node F and "bind";
  - F [is a function value](js-surface.rofl.md#fn_value);
  - B [has the number of arguments](js-surface.rofl.md#arg_count) N;
  - N >= 2.

A node may be as `node` it if [`bound_with_args`](#bound_with_args)(it, something).

In the code:

An invocation runs the function F if all of:
  - [`callee`](js-jsx.rofl.md#callee)(it, G) in the value;
  - a node G [holds the node](js-dataflow.rofl.md#node_of) B;
  - [`bound_with_args`](#bound_with_args)(B, F).

> `new Promise(executor)` calls the executor at once and catches its throw,
> which rejects the promise: the call runs it and does not throw what it throws

<a id="runs_now"></a>An invocation C runs before it returns F either:

1. if C [ends up running](js-answers.rofl.md#runs_here) F;
2. if C [calls back](#calls_back) F `at_once_caught`.

Caller calls F either:

1. if an invocation C [runs before it returns](#runs_now) F and Caller [is the nearest function of](#nearest_fn) C;
2. if an invocation C [runs before it returns](#runs_now) F and C [runs at the top of](#top_call) Caller.

> a row for a prototype member the library does not have is a misspelling

In the audit:

<a id="callback_key_unknown"></a>A prototype names an unknown callback member Key if all of:
  - it [calls back its argument](js-es-effects.rofl.md#host_calls_back) Key and some argument and some when;
  - it [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype);
  - unless it [has the member](js-dataflow.rofl.md#lib_member) Key since some release.

## 6. The frontier, as a positive relation

> `stdlib_member` resolves nothing: it moves "the receiver is a builtin
> prototype, so the method is not a node in this program" from prose into a
> row `w_env_api_surface` reads. `shape_because(Lang, Shape, Layer, Reason)`
> is the verdict ledger for SHAPES.

In the code:

A call

- <a id="resolved_call"></a>is a resolved call if it [is resolved](#resolved_site) and it [is a call site](#call_site) in some file.
- <a id="unresolved_call"></a>is unresolved with a shape S if it [has the shape](#shape) S, unless it [is resolved](#resolved_site).

In the audit:

> a function that may run code outside the model: it makes a call nothing resolves (a quiet
> collection method is not one, domains/cs/software/code/js/rules/js-dataflow.rofl 7c)

In the code:

<a id="runs_outside"></a>`runs_outside`(F) if all of:
  - a call C [is unresolved](#unresolved_call) with some shape;
  - F [is the nearest function of](#nearest_fn) C;
  - unless [`keyed_quiet`](js-dataflow.rofl.md#keyed_quiet)(C).

In the audit:

<a id="stdlib_member"></a>A call calls the stdlib member Key of a prototype P if all of:
  - it [is unresolved](#unresolved_call) with some shape;
  - [the callee](#callee_of) of it is a node N;
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [the prototype](js-dataflow.rofl.md#prototype_of) of O is P;
  - P [is a builtin prototype](js-dataflow.rofl.md#builtin_prototype);
  - N [selects](js-dataflow.rofl.md#selects) Key.

Declared as facts:

- <a id="shape_because"></a>`shape_because` — rows from domains/cs/software/code/js/facts/js-callgraph.rofl

> `o[k]()` with a key nothing traces resolves to nothing, and stays in
> `unresolved_call`. When the receiver is known, the functions it holds are what
> the call may reach: a may-set beside `calls`, never folded into it.

In the code:

<a id="may_resolve"></a>A call may resolve to a node F if all of:
  - it [is unresolved](#unresolved_call) with `s_computed_dynamic_key`;
  - [the callee](#callee_of) of it is a node N;
  - [`member_obj_any`](js-dataflow.rofl.md#member_obj_any)(N, something, Obj);
  - [the member](js-dataflow.rofl.md#member_value) some key of a node Obj holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="may_call"></a>Caller may call F either:

1. if a call C [may resolve to](#may_resolve) F and Caller [is the nearest function of](#nearest_fn) C;
2. if a call C [may resolve to](#may_resolve) F and C [runs at the top of](#top_call) Caller.

> A parameter handed more than one function is one place for all of them: what the function does with it (calls it, stores
> it, hands it on) is answered for their union, not per call. Named, so an answer through it is not taken as exact.

In the flow:

<a id="handed_fn"></a>F is handed the function at an index I a node G either:

1. if all of:
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
   - [`handed_in`](#handed_in)(S, X);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
   - [`handed_in`](#handed_in)(S, X);
   - a node X [may be](js-api-effects.rofl.md#may_be) as `input` T;
   - [`input_param`](js-dataflow.rofl.md#input_param)(T, F2, J);
   - F2 [is handed the function](#handed_fn) at an index J G.

In the audit:

<a id="merged_param"></a>F merges its parameter at an index I handed a functions N if all of:
  - F [is handed the function](#handed_fn) at I some function;
  - N is the number of G such that (F [is handed the function](#handed_fn) at I G);
  - N > 1.

> An unresolved site attributed to the unit that contains it; a missing edge
> whose caller has no row here is a SILENT under-report. A transfer site that
> resolves is no longer frontier. `frontier_line` is what a stack frame can be
> matched against.

In the code:

<a id="frontier_at"></a>F has the frontier S either:

1. if F [is the nearest function of](#nearest_fn) a node C and C [is unresolved](#unresolved_call) with S;
2. if a node C [runs at the top of](#top_call) F and C [is unresolved](#unresolved_call) with S;
3. if all of:
   - F [is the nearest function of](#nearest_fn) a node X;
   - X [is a transfer site](#transfers) of S;
   - unless X [is resolved](#resolved_site);
4. if all of:
   - a node X [runs at the top of](#top_call) F;
   - X [is a transfer site](#transfers) of S;
   - unless X [is resolved](#resolved_site).

<a id="frontier_named"></a>Name has the frontier by name Item either:

1. if F [has the frontier](#frontier_at) Item and F [answers to](#fn_name) Name;
2. if R [has the frontier](#frontier_at) Item, [`program`](#program)(R, something), and Name is `top`.

<a id="frontier_line"></a>File shows the frontier S at Line either:

1. if all of:
   - a call C [is unresolved](#unresolved_call) with S;
   - [`at`](#at)(C, File, something);
   - [`at`](#at)(C, something, Line);
2. if all of:
   - a node X [is a transfer site](#transfers) of S;
   - [`at`](#at)(X, File, something);
   - [`at`](#at)(X, something, Line);
   - unless X [is resolved](#resolved_site).

> The closed vocabulary of shapes, read off the tables: the denominator is the
> grammar, so a shape the corpus never produces still wants an answer.
> `shape_stale` is an excuse that outlived its cause.

In the audit:

<a id="shape_vocab"></a>A shape S is a shape either:

1. if [`callee_shape`](#callee_shape)(something, S);
2. if [`member_shape`](#member_shape)(something, S).

`shape_vocab` includes `s_dynamic_import`, `s_computed_literal_key`, `s_computed_dynamic_key`, `s_computed_template_key`, `s_optional_member`, `s_unclassified`.

<a id="resolved_shape"></a>A shape resolves somewhere if an invocation C [may run](js-answers.rofl.md#may_run) some function and C [has the shape](#shape) it.

<a id="shape_verdict"></a>The shape verdict of a shape S is a verdict N either:

1. if S [is a shape](#shape_vocab) and N is `absent`, unless S [is seen](#shape_seen);
2. if S [is seen](#shape_seen) and N is `fully_resolved`, unless S [has residue](#unresolved_shape);
3. if S [has residue](#unresolved_shape) and N is `has_residue`.

<a id="shape_reason"></a>The shape reason of a shape S is a reason R if S [has residue](#unresolved_shape) and [`shape_because`](#shape_because)(`js`, S, `callgraph`, R).

A shape

- <a id="shape_unexplained"></a>is unexplained if it [has residue](#unresolved_shape), unless [`shape_because`](#shape_because)(`js`, it, `callgraph`, something).
- <a id="shape_bad_reason"></a>has a bad reason R if [`shape_because`](#shape_because)(`js`, it, `callgraph`, R), unless [`unknown_type`](js-model.rofl.md#unknown_type)(R, something).
- <a id="shape_orphan"></a>is a shape nobody lists if [`shape_because`](#shape_because)(`js`, it, `callgraph`, something), unless it [is a shape](#shape_vocab).
- <a id="shape_stale"></a>is a stale shape if all of:
  - [`shape_because`](#shape_because)(`js`, it, `callgraph`, something);
  - it [is seen](#shape_seen);
  - unless it [has residue](#unresolved_shape).
- <a id="shape_unexercised"></a>is an unexercised shape if [`shape_because`](#shape_because)(`js`, it, `callgraph`, something), unless it [is seen](#shape_seen).
- <a id="shape_irreducible"></a>is irreducible if [the shape reason](#shape_reason) of it is a reason R and [`unknown_type`](js-model.rofl.md#unknown_type)(R, `irreducible`).
- <a id="shape_ours"></a>is ours if [the shape reason](#shape_reason) of it is a reason R and [`unknown_type`](js-model.rofl.md#unknown_type)(R, `ours`).

In the code:

<a id="fn_binder"></a>A node D binds the function F either:

1. if all of:
   - [`decl`](#decl)(D, something);
   - [`assign`](#assign)(D, something, F);
   - F is a [function](#fn_node);
2. if some node [has the property](js-dataflow.rofl.md#obj_prop) D holding F and F is a [function](#fn_node);
3. if D [has the member function](#obj_member_fn) F at some key.

## 7. A call the language performs, with no caller

> `calls` says a caller is a lexical region: the nearest function or the
> module root. `await` breaks that. Measured on V8 11.3 and 13.6 with
> `Promise.prototype.then` monkey-patched: `await <native promise>` and
> `await 5` call it ZERO times (the spec's Await uses PerformPromiseThen, an
> internal operation); only a user thenable's own `then` is called, and it is
> called on a stack of depth ONE — no caller frame at all. The execution
> oracle drops caller-less edges before comparing, so it can neither confirm
> nor refute this section.
> 
> So `performed_call` is one column short of `calls` on purpose and never
> reaches `calls_named`/`calls_in`. The two `may_be_node` hops are the same
> last step the iterator protocol takes: `member_value` names the identifier.

<a id="awaited_then"></a>Y awaits the then F if all of:
  - Y [awaits](#await_arg) a node X;
  - X [holds the node](js-dataflow.rofl.md#node_of) O;
  - [the member](js-dataflow.rofl.md#member_value) "then" of O holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

In the audit:

<a id="callerless_call"></a>Name is called without a caller if some node [performs the call](#performed_call) F and [`fn_label`](js-surface.rofl.md#fn_label)(F, Name).

> Three-way split of every await: value known and no `then` (the language
> performs NO call — a positive statement, and the one arm here that can be
> WRONG rather than silent, since `may_be_node` is a may-set); value unknown
> (the frontier, deliberately not wired into `frontier_at`, which is keyed by
> a caller this call has not got).

In the code:

<a id="await_value_known"></a>Y awaits a known value if Y [awaits](#await_arg) a node X and X [holds the node](js-dataflow.rofl.md#node_of) some node.

<a id="await_no_call"></a>X awaits without a call if X [awaits a known value](#await_value_known), unless X [awaits the then](#awaited_then) some function.

In the audit:

<a id="await_value_unknown"></a>X awaits an unknown value if X [awaits](#await_arg) some node, unless X [awaits a known value](#await_value_known).

> The gate: a performed call must never become an ordinary edge. It cannot use
> `nearest_fn`, because it demands `site(C)` and an await is not a site
> — written that way it was permanently silent.

In the code:

<a id="awaiting_fn"></a>A [function](#fn_node) awaits at a node X if X [performs the call](#performed_call) some function and [`inside`](#inside)(it, X).

In the audit:

<a id="performed_as_edge"></a>Fn performs as an edge F if all of:
  - a node X [performs the call](#performed_call) F;
  - Fn [awaits at](#awaiting_fn) X;
  - Fn [calls](#calls) F.

## 8. A CALL OF A MEMBER THE RECEIVER HAS NOT GOT — `plain.sett(k)` on

> `const plain = { set() {} }` throws a TypeError. Said only where the
> receiver is seen WHOLE: the expression is closed (`whole_expr`: every value
> it may be is a node named here) and every such value is an object whose
> members are all written in the corpus or carried by the library surface,
> and nothing writes it out of sight (`open_obj`). Two answers, never one:
> `missing_member_call[audit]` where no value has the key and nothing is open,
> `member_unknown[audit]` where no value seen has it and something is open. A
> call some value answers is neither. The corpus is the program: an importer
> outside it is not counted.

In the flow:

<a id="whole_expr"></a>`whole_expr`(E) either:

1. if [`value_expr`](js-structure.rofl.md#value_expr)(E);
2. if [`class`](#class)(E), unless [`hoisted`](#hoisted)(E, something);
3. if E [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
4. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, CE) in the value;
   - [`whole_expr`](#whole_expr)(CE);
5. if [`passes`](js-fields.rofl.md#passes)(E, X) in the value and [`whole_expr`](#whole_expr)(X);
6. if all of:
   - E [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [binds](js-dataflow.rofl.md#binder) some name to a node Init in some file;
   - [`whole_expr`](#whole_expr)(Init);
   - unless [`many_binders`](#many_binders)(E);
   - unless [`reassigned`](js-dataflow.rofl.md#reassigned)(D);
   - unless E [may hold by name alone](js-dataflow.rofl.md#assign_reaches_unscoped) what node some Src;
7. if all of:
   - E [sees the declaration](js-dataflow.rofl.md#sees_decl) F;
   - [`whole_decl`](#whole_decl)(F);
   - unless [`many_binders`](#many_binders)(E);
   - unless E [may hold by name alone](js-dataflow.rofl.md#assign_reaches_unscoped) what node some Src.

<a id="whole_decl"></a>`whole_decl`(F) either:

1. if [`hoisted`](#hoisted)(F, something) and F is a [function](#fn_node);
2. if [`class_or_namespace`](js-dataflow.rofl.md#class_or_namespace)(F).

<a id="many_binders"></a>`many_binders`(E) either:

1. if all of:
   - a node E [sees](js-dataflow.rofl.md#sees_binder) X;
   - E [sees](js-dataflow.rofl.md#sees_binder) B;
   - X differs from B;
2. if all of:
   - E [sees the declaration](js-dataflow.rofl.md#sees_decl) X;
   - E [sees the declaration](js-dataflow.rofl.md#sees_decl) B;
   - X differs from B;
3. if a node E [sees](js-dataflow.rofl.md#sees_binder) some declarator and E [sees the declaration](js-dataflow.rofl.md#sees_decl) some declaration.

> The objects whose members can be known, and the classes whose prototype they read.

<a id="receivable"></a>`receivable`(O) either:

1. if a node O [is an object literal](js-dataflow.rofl.md#obj_lit);
2. if [`array`](#array)(O);
3. if [`isa`](js-dataflow.rofl.md#isa)(O, something);
4. if O [is an instance](js-globals.rofl.md#es_instance) of Name from some release and Name [has the prototype](#lib_global_prototype) some prototype;
5. if all of:
   - [`ts_namespace`](js-dataflow.rofl.md#ts_namespace)(O);
   - [`namespace`](#namespace)(O, B);
   - [`has`](js-jsx.rofl.md#has)(B, something) in the value;
6. if all of:
   - [`ts_namespace`](js-dataflow.rofl.md#ts_namespace)(O);
   - [`namespace`](#namespace)(O, B);
   - [`has`](js-jsx.rofl.md#has)(B, something) in the type.

<a id="surveyed"></a>`surveyed`(O) either:

1. if [`receivable`](#receivable)(O);
2. if O [is a class](js-dataflow.rofl.md#class_like).

> the three, mirrored for a node that left its file

> A place that hands its value nowhere the model cannot follow: a member read
> off it, a binding, a name it is assigned to, a test, a closed function's
> argument, or a value dropped (`discards`). Any other place (returned, in an array, an argument of a call the
> model does not resolve to a closed function) lets it out of sight.
> oxc's names (domains/cs/software/code/js/scanner/oxc_scan): a parameter's pattern is the child of its formal_parameter, a function's body a function_body

`holds_in_place` lists:

| arg 1 | arg 2 |
|---|---|
| `static_member_expression` | `object` |
| `static_member_expression` | `property` |
| `computed_member_expression` | `object` |
| `computed_member_expression` | `expression` |
| `private_field_expression` | `object` |
| `private_field_expression` | `field` |
| `variable_declarator` | `id` |
| `variable_declarator` | `init` |
| `class` | `id` |
| `class` | `heritage_expression` |
| `function` | `id` |
| `formal_parameter` | `pattern` |
| `assignment_expression` | `left` |
| `call_expression` | `callee` |
| `new_expression` | `callee` |
| `program` | `body` |
| `function_body` | `statements` |
| `block_statement` | `body` |
| `class_body` | `body` |
| `binary_expression` | `left` |
| `binary_expression` | `right` |
| `unary_expression` | `argument` |
| `if_statement` | `test` |
| `conditional_expression` | `test` |
| `while_statement` | `test` |
| `template_literal` | `expressions` |
| `export_declaration` | `declaration` |
| `export_named_declaration` | `declaration` |
| `export_specifier` | `local` |
| `import_specifier` | `local` |
| `import_default_specifier` | `local` |
| `tsnamespace_declaration` | `id` |
| `tsmodule_declaration` | `id` |
| `tsmodule_block` | `body` |
| `object_property` | `value` |

Declared as facts:

- <a id="holds_in_place"></a>`holds_in_place` — rows in this file

> asked only of a place that may hold a surveyed object of its own file

<a id="placed"></a>`placed`(X) either:

1. if all of:
   - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
   - [`surveyed`](#surveyed)(O);
   - [`parent`](#parent)(something, X);
2. if all of:
   - a node X [may be](js-api-effects.rofl.md#may_be) as `input` S;
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, something, something);
   - [`parent`](#parent)(something, X).

<a id="held"></a>`held`(X) either:

1. if all of:
   - [`placed`](#placed)(X);
   - [`child`](#child)(P, F, something, X);
   - [`node`](#node)(P, PK, something);
   - [`holds_in_place`](#holds_in_place)(PK, F);
2. if [`placed`](#placed)(X) and [`discards`](#discards)(something, X);
3. if [`placed`](#placed)(X), and some assignment [is written by](js-dataflow.rofl.md#assigned) some target and some name value X in some file;
4. if all of:
   - [`placed`](#placed)(X);
   - [`nth`](#nth)(C, something, X);
   - [`callee`](js-jsx.rofl.md#callee)(C, CE) in the value;
   - [`whole_expr`](#whole_expr)(CE);
   - unless [`spread_args`](#spread_args)(C, something, X);
5. if [`placed`](#placed)(X) and [`stored_in`](#stored_in)(X, something).

> `() => m.set(k, v)` gives the Map to whoever calls it, and a caller that is a statement of its own drops it

`held`(X) either:

1. if all of:
   - [`placed`](#placed)(X);
   - a node F [returns](js-dataflow.rofl.md#returns) a node X;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) F at an index I;
   - C [runs the function](#runs) G;
   - [`param`](js-named-calls.rofl.md#param)(G, I, something) in the value;
   - unless [`result_kept`](#result_kept)(G, I);
2. if all of:
   - [`placed`](#placed)(X);
   - a node F [returns](js-dataflow.rofl.md#returns) a node X;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) F at 0;
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [names the key](js-structure.rofl.md#prop_name) of some node "forEach".

In the code:

<a id="result_kept"></a>`result_kept`(G, I) if all of:
  - [`param`](js-named-calls.rofl.md#param)(G, I, P) in the value;
  - [`binds`](js-walk.rofl.md#binds)(P, N) in the value;
  - G [uses](js-dataflow.rofl.md#param_use) N at a node U;
  - U differs from P;
  - unless [`dropped_call`](#dropped_call)(U).

<a id="dropped_call"></a>`dropped_call`(U) if [`callee`](js-jsx.rofl.md#callee)(C, U) in the value and [`discards`](#discards)(something, C).

> a member of an object literal holds the value as long as the literal is not open

In the flow:

<a id="literal_part"></a>`literal_part`(O, P) if a node O [is an object literal](js-dataflow.rofl.md#obj_lit) and [`parent`](#parent)(O, P).

`held`(P) if [`placed`](#placed)(P) and [`literal_part`](#literal_part)(something, P).

<a id="stored_in"></a>`stored_in`(V, H) if all of:
  - [`assign_op`](js-structure.rofl.md#assign_op)(something, a [member access](js-dataflow.rofl.md#member_node_v) L, V);
  - L [reads a key of](js-structure.rofl.md#object_of) a node HE;
  - [`whole_expr`](#whole_expr)(HE);
  - HE [holds the data](js-dataflow.rofl.md#data_of) H.

> A member written: by a known key it is had, by an unknown one the object is open.

<a id="member_written"></a>`member_written`(N) either:

1. if all of:
   - N is a [member access](js-dataflow.rofl.md#member_node_v);
   - [`assign`](#assign)(something, N, something);
   - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and N;
2. if all of:
   - N is a [member access](js-dataflow.rofl.md#member_node_v);
   - [`pattern_target`](js-structure.rofl.md#pattern_target)(N);
   - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and N;
3. if all of:
   - N is a [member access](js-dataflow.rofl.md#member_node_v);
   - [`rest_props`](#rest_props)(something, N);
   - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and N;
4. if all of:
   - N is a [member access](js-dataflow.rofl.md#member_node_v);
   - [`rest_elems`](#rest_elems)(something, something, N);
   - unless some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and N;
5. if all of:
   - N is a [member access](js-dataflow.rofl.md#member_node_v);
   - [`iterates`](#iterates)(S, N, something);
   - a node S [is a for of](js-structure.rofl.md#for_of);
6. if N is a [member access](js-dataflow.rofl.md#member_node_v) and [`enumerates`](#enumerates)(something, N, something).

<a id="mkey"></a>`mkey`(O, Key) if [`member_written`](#member_written)(N) and [`member_any`](js-dataflow.rofl.md#member_any)(N, something, O, Key).

<a id="open_obj"></a>`open_obj`(O) if all of:
  - [`placed`](#placed)(X);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`surveyed`](#surveyed)(O);
  - unless [`held`](#held)(X).

> what a function lets out of its parameter is let out of what each call hands it there

`open_obj`(O) if all of:
  - [`open_in`](#open_in)(S);
  - [`handed_in`](#handed_in)(S, X);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`surveyed`](#surveyed)(O).

<a id="open_in"></a>`open_in`(T) either:

1. if all of:
   - [`open_in`](#open_in)(S);
   - [`handed_in`](#handed_in)(S, X);
   - a node X [may be](js-api-effects.rofl.md#may_be) as `input` T;
2. if all of:
   - [`placed`](#placed)(Y);
   - a node Y [may be](js-api-effects.rofl.md#may_be) as `input` T;
   - unless [`held`](#held)(Y);
3. if all of:
   - [`literal_part`](#literal_part)(L, P);
   - [`open_obj`](#open_obj)(L);
   - a node P [may be](js-api-effects.rofl.md#may_be) as `input` T;
4. if all of:
   - [`stored_in`](#stored_in)(V, H);
   - [`open_obj`](#open_obj)(H);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `input` T.

<a id="handed_in"></a>`handed_in`(S, X) if all of:
  - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

`open_obj`(O) either:

1. if all of:
   - [`member_written`](#member_written)(N);
   - [`member_obj_any`](js-dataflow.rofl.md#member_obj_any)(N, something, O);
   - unless N [selects](js-dataflow.rofl.md#selects) some key;
2. if all of:
   - a node P [holds the node](js-dataflow.rofl.md#node_of) O;
   - [`literal_part`](#literal_part)(L, P);
   - [`open_obj`](#open_obj)(L);
3. if all of:
   - [`stored_in`](#stored_in)(V, H);
   - [`open_obj`](#open_obj)(H);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) O.

> an object literal with a spread, a computed key or a `__proto__`

`open_obj`(O) either:

1. if a node O [is an object literal](js-dataflow.rofl.md#obj_lit) and [`spread_props`](#spread_props)(O, something, something);
2. if all of:
   - [`literal_part`](#literal_part)(O, P);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - unless a node P [spells](js-structure.rofl.md#key_name) some key;
3. if [`literal_part`](#literal_part)(O, P) and a node P [spells](js-structure.rofl.md#key_name) "__proto__".

> a member function whose `this` the model does not follow may write onto it

<a id="this_unfollowed"></a>`this_unfollowed`(F) if a node F [hosts](js-dataflow.rofl.md#this_host) some this, unless some class [has the open method](js-dataflow.rofl.md#class_method) F.

`open_obj`(O) if all of:
  - [`receivable`](#receivable)(O);
  - [the member](js-dataflow.rofl.md#member_value) some key of a node O holds a node V;
  - V [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`this_unfollowed`](#this_unfollowed)(F).

> a class whose prototype may change: read as `C.prototype`, decorated, a base not
> seen or open, a constructor returning a value

`open_obj`(CD) if N [selects](js-dataflow.rofl.md#selects) "prototype" and [`member_obj_any`](js-dataflow.rofl.md#member_obj_any)(N, something, CD).

`open_obj`(CD) if a node CD [is a class](js-dataflow.rofl.md#class_like) and [`decorated`](#decorated)(CD, something).

`open_obj`(CD) if all of:
  - a node CD [is a class](js-dataflow.rofl.md#class_like);
  - [`class_slot`](js-dataflow.rofl.md#class_slot)(CD, M);
  - [`decorated`](#decorated)(M, something).

`open_obj`(CD) if a node CD [is a class](js-dataflow.rofl.md#class_like) and [`type_open`](#type_open)(CD).

`open_obj`(CD) if [the super](js-dataflow.rofl.md#super_of) of a class CD is a class SD and [`open_obj`](#open_obj)(SD).

`open_obj`(CD) if all of:
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M;
  - M [is a constructor](#ctor_method);
  - M [returns](js-dataflow.rofl.md#returns) some node.

`open_obj`(I) if [`isa`](js-dataflow.rofl.md#isa)(I, CD) and [`open_obj`](#open_obj)(CD).

> a value has the key: written in the corpus, or on Object.prototype, or on its library prototype

An invocation

- <a id="member_call"></a>calls a member of a node R Key if all of:
  - [`call`](#call)(it);
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - [`member`](#member)(N, something, something);
  - a node N [selects](js-dataflow.rofl.md#selects) Key;
  - N [reads a key of](js-structure.rofl.md#object_of) R.
- <a id="call_on"></a>calls on a node O and Key if it [calls a member](#member_call) of a node R Key and R [holds the data](js-dataflow.rofl.md#data_of) O.

<a id="call_finds"></a>`call_finds`(C) either:

1. if all of:
   - an invocation C [calls on](#call_on) a node O and Key;
   - [the member](js-dataflow.rofl.md#member_value) Key of O holds some node;
   - unless O [is a class](js-dataflow.rofl.md#class_like);
2. if an invocation C [calls on](#call_on) a node O and Key, and [`mkey`](#mkey)(O, Key);
3. if all of:
   - an invocation C [calls on](#call_on) a node O and Key;
   - [`receivable`](#receivable)(O);
   - `object` [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
4. if all of:
   - an invocation C [calls on](#call_on) a node O and Key;
   - [`kind_proto`](js-dataflow.rofl.md#kind_proto)(O, P);
   - a prototype P [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
5. if all of:
   - an invocation C [calls on](#call_on) a node O and Key;
   - O [is an instance](js-globals.rofl.md#es_instance) of Name from some release;
   - Name [has the prototype](#lib_global_prototype) P;
   - P [has the member](js-dataflow.rofl.md#lib_member) Key since some release.

<a id="call_open"></a>`call_open`(C) either:

1. if all of:
   - an invocation C [calls a member](#member_call) of a node R some key;
   - unless [`whole_expr`](#whole_expr)(R);
   - unless [`whole_global`](#whole_global)(R);
2. if all of:
   - an invocation C [calls a member](#member_call) of a node R some key;
   - [`whole_expr`](#whole_expr)(R);
   - unless [`has_node`](js-dataflow.rofl.md#has_node)(R);
3. if an invocation C [calls a member](#member_call) of a node R some key and R [holds the literal](js-dataflow.rofl.md#lit_of) some literal;
4. if all of:
   - an invocation C [calls on](#call_on) a node O and some key;
   - unless [`surveyed`](#surveyed)(O);
   - unless [`module_value`](js-surface.rofl.md#module_value)(something, O);
5. if an invocation C [calls on](#call_on) a node O and some key, and [`open_obj`](#open_obj)(O).

> A class object answers its static half, inherited statics included, and what a
> function has. It is open where it is `declare`d (no body to read) or a function
> whose `this` the model does not follow may write onto it.

`call_finds`(C) either:

1. if all of:
   - an invocation C [calls on](#call_on) a node O and Key;
   - O [is a class](js-dataflow.rofl.md#class_like);
   - [the static member](js-dataflow.rofl.md#class_member_static) Key of O is some node;
2. if all of:
   - an invocation C [calls on](#call_on) a node O and Key;
   - O [is a class](js-dataflow.rofl.md#class_like);
   - `function` or `object` [has the member](js-dataflow.rofl.md#lib_member) Key since some release.

<a id="static_open"></a>`static_open`(CD) either:

1. if a node CD [is a class](js-dataflow.rofl.md#class_like) and [`ambient`](#ambient)(CD);
2. if all of:
   - a node CD [is a class](js-dataflow.rofl.md#class_like);
   - [the member](js-dataflow.rofl.md#member_value) some key of CD holds a node V;
   - V [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`this_unfollowed`](#this_unfollowed)(F).

`call_open`(C) if an invocation C [calls on](#call_on) a node O and some key, and [`static_open`](#static_open)(O).

> A TypeScript namespace has every name its body exports, a value or not
> (`export let x;`, `export declare function f()`).

In the code:

<a id="ns_key"></a>`ns_key`(NS, Name) either:

1. if all of:
   - [`ts_namespace`](js-dataflow.rofl.md#ts_namespace)(NS);
   - [`namespace`](#namespace)(NS, B);
   - [`has`](js-jsx.rofl.md#has)(B, X) in the value;
   - [`key`](#key)(X, Name);
2. if all of:
   - [`ts_namespace`](js-dataflow.rofl.md#ts_namespace)(NS);
   - [`namespace`](#namespace)(NS, B);
   - [`has`](js-jsx.rofl.md#has)(B, X) in the type;
   - [`key`](#key)(X, Name) in the type.

In the flow:

`call_finds`(C) if an invocation C [calls on](#call_on) a node O and Key, and [`ns_key`](#ns_key)(O, Key).

> An ES module's namespace object (`import * as m`) is frozen and has no prototype:
> exactly the names the module exports. It is open where a name comes from where
> the model cannot see: `export *` of a module it does not resolve or of an open
> one, `export =`, CommonJS.

`whole_expr`(E) if all of:
  - Local [imports the namespace](js-dataflow.rofl.md#imports_ns) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) some file;
  - a node E [is read at the top of](js-dataflow.rofl.md#top_read) Local and File.

In the code:

<a id="export_member"></a>`export_member`(File, Name, M) if all of:
  - [`program`](#program)(P, File);
  - [`has`](js-jsx.rofl.md#has)(P, M) in the value;
  - [`key`](#key)(M, Name).

<a id="export_key"></a>`export_key`(File, Name) either:

1. if [`export_member`](#export_member)(File, Name, something);
2. if all of:
   - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
   - [`at`](#at)(E, File, something);
   - E [means the file](js-modules.rofl.md#module_target) T;
   - [`export_key`](#export_key)(T, Name);
   - Name differs from "default".

<a id="ns_open_file"></a>`ns_open_file`(File) either:

1. if all of:
   - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
   - [`at`](#at)(E, File, something);
   - unless E [means the file](js-modules.rofl.md#module_target) some file;
2. if all of:
   - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
   - [`at`](#at)(E, File, something);
   - E [means the file](js-modules.rofl.md#module_target) T;
   - [`ns_open_file`](#ns_open_file)(T);
3. if all of:
   - [`namespace`](#namespace)(something, Ns);
   - [`assign`](#assign)(E, Ns, something);
   - [`at`](#at)(E, File, something);
4. if [`cjs_file`](js-dataflow.rofl.md#cjs_file)(File).

In the flow:

<a id="mod_key"></a>`mod_key`(P, Key) if a node P [is the module object of](js-dataflow.rofl.md#module_object) File and [`export_key`](#export_key)(File, Key).

<a id="mod_open"></a>`mod_open`(P) if a node P [is the module object of](js-dataflow.rofl.md#module_object) File and [`ns_open_file`](#ns_open_file)(File).

`call_finds`(C) if an invocation C [calls on](#call_on) a node P and Key, and [`mod_key`](#mod_key)(P, Key).

`call_open`(C) if an invocation C [calls on](#call_on) a node P and some key, and [`mod_open`](#mod_open)(P).

> An imported name is whole where its module exports a declaration under it that
> is declared once and never assigned there.

`whole_expr`(E) if all of:
  - Local [imports](js-dataflow.rofl.md#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) T;
  - a node E [is read at the top of](js-dataflow.rofl.md#top_read) Local and File;
  - [`whole_export`](#whole_export)(T, Name).

In the code:

<a id="decl_twice"></a>`decl_twice`(File, Name) if all of:
  - X [declares the name](js-dataflow.rofl.md#named_decl) Name in File;
  - B [declares the name](js-dataflow.rofl.md#named_decl) Name in File;
  - X differs from B;
  - X [is declared at the top](js-dataflow.rofl.md#decl_at_top);
  - B [is declared at the top](js-dataflow.rofl.md#decl_at_top);
  - unless [`bodiless`](#bodiless)(X);
  - unless [`bodiless`](#bodiless)(B).

> a function declared without a body: an overload signature or `declare function`

<a id="bodiless"></a>`bodiless`(F) if [`decl`](#decl)(F, `function`) and [`ambient`](#ambient)(F).

In the flow:

<a id="whole_export"></a>`whole_export`(File, Name) either:

1. if all of:
   - [`whole_decl`](#whole_decl)(D);
   - a node D [carries its own name](js-dataflow.rofl.md#own_name) Name and File and `around`;
   - [`target`](#target)(D, I);
   - [`has`](js-jsx.rofl.md#has)(P, I) in the value;
   - [`program`](#program)(P, File);
   - unless [`decl_twice`](#decl_twice)(File, Name);
   - unless some assignment [is written by](js-dataflow.rofl.md#assigned) some target and Name value some node in File;
2. if File [reexports](js-modules.rofl.md#reexport_offers) Int of a file T as Name and [`whole_export`](#whole_export)(T, Int);
3. if a node L [is exported locally as](js-dataflow.rofl.md#export_local) Name from File and [`whole_expr`](#whole_expr)(L).

> An ES global (`Math`, `JSON`, `Object`) has no node: its members are its statics, what
> every function or object inherits, and what the corpus writes onto it by name. It is
> open where it is rebound, written under a key the model cannot read, or handed on, and
> where the host adds statics TypeScript does not declare (`host_extends_global`).

`host_extends_global` includes "Error".

<a id="whole_global"></a>`whole_global`(R) if all of:
  - a node R [is the global](js-globals.rofl.md#es_global) Name of some release with a form Form;
  - Form differs from `plain_value`;
  - unless [`host_extends_global`](#host_extends_global)(Name);
  - unless R [may hold by name alone](js-dataflow.rofl.md#assign_reaches_unscoped) what node some Src;
  - unless [`global_open`](#global_open)(Name).

<a id="global_key"></a>`global_key`(Name, Key) if all of:
  - [`member_written`](#member_written)(N);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node G;
  - G [is the global](js-globals.rofl.md#es_global) Name of some release with some form;
  - N [selects](js-dataflow.rofl.md#selects) Key.

<a id="global_open"></a>`global_open`(Name) either:

1. if all of:
   - [`member_written`](#member_written)(N);
   - a node N [reads a key of](js-structure.rofl.md#object_of) a node G;
   - G [is the global](js-globals.rofl.md#es_global) Name of some release with some form;
   - unless N [selects](js-dataflow.rofl.md#selects) some key;
2. if all of:
   - a node G [is the global](js-globals.rofl.md#es_global) Name of some release with some form;
   - unless [`global_held`](#global_held)(G);
   - unless [`discards`](#discards)(something, G).

<a id="global_held"></a>`global_held`(G) if all of:
  - a node G [is the global](js-globals.rofl.md#es_global) some name of some release with some form;
  - [`child`](#child)(P, F, something, G);
  - [`node`](#node)(P, PK, something);
  - [`holds_in_place`](#holds_in_place)(PK, F).

`call_finds`(C) either:

1. if [`callee`](js-jsx.rofl.md#callee)(C, N) in the value and N [selects the static](js-globals.rofl.md#es_static) some key of some name from some release;
2. if all of:
   - C [calls a member](#member_call) of a node R Key;
   - R [is the global](js-globals.rofl.md#es_global) Name of some release with some form;
   - [`global_key`](#global_key)(Name, Key);
3. if all of:
   - C [calls a member](#member_call) of a node R Key;
   - R [is the global](js-globals.rofl.md#es_global) some name of some release with `constructor_binding`;
   - `function` [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
4. if all of:
   - C [calls a member](#member_call) of a node R Key;
   - R [is the global](js-globals.rofl.md#es_global) some name of some release with some form;
   - `object` [has the member](js-dataflow.rofl.md#lib_member) Key since some release.

In the audit:

<a id="missing_member_call"></a>`missing_member_call`(C, R, Key) if all of:
  - an invocation C [calls a member](#member_call) of a node R Key;
  - unless [`call_finds`](#call_finds)(C);
  - unless [`call_open`](#call_open)(C).

<a id="member_unknown"></a>`member_unknown`(C) if all of:
  - an invocation C [calls a member](#member_call) of some node some key;
  - [`call_open`](#call_open)(C);
  - unless [`call_finds`](#call_finds)(C).

Declared as facts:

- <a id="host_extends_global"></a>`host_extends_global` — rows in this file

## 9. WHAT A RECEIVER IS DECLARED TO BE — a sort of its own, never mixed with

> what may reach it (the owner, 2026-10-24). `declared[flow](E, T)`: the
> program says E is of the named type T, an interface or a class of the
> corpus or a library prototype (`p: IFoo`, `this.foo` of `private foo: IFoo`,
> `const x: IFoo`). A type annotation is a claim the code makes, not a value
> the model saw: `any` and a cast can make it false. Its answers are
> `member_declared[audit](C, T)` (the type has the member) and
> `missing_declared_member[audit](C, T, Key)` (every type the receiver is
> declared as is known whole and none has it); `member_undeclared[audit](C)`
> is a call neither the values nor the declarations answer.

In the code:

<a id="type_decl"></a>A node T declares the type Name in File either:

1. if all of:
   - [`object`](#object)(T) in the type;
   - [`parent`](#parent)(T, I);
   - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
   - [`at`](#at)(T, File, something);
2. if [`decl`](#decl)(T, `class`), and T [carries its own name](js-dataflow.rofl.md#own_name) Name and File and `around`.

> the type an annotation states: itself, or the one part of a union that is not `undefined`
> or `null` (`IFoo | undefined`: a member call throws on either); a type that is read through to another
> (`readonly X[]`, `Readonly<X>`) is peeled first (`peel[code]`)

`nullish_type` includes "undefined", "null".

Declared as facts:

- <a id="nullish_type"></a>`nullish_type` — rows in this file

> the type a place is declared as, an annotation or a cast (`x as IFoo`, `<IFoo>x`), in the world of values or of types;
> an interface's `extends` states its type in itself.

<a id="nullish"></a>`nullish`(Y) if [`ref`](#ref)(Y, Name) in the type and [`nullish_type`](#nullish_type)(Name).

> WHAT IS WRITTEN AS A TYPE, peeled: the types a type stands for once `readonly`, the library's wrappers that keep
> the members (`Readonly<X>`) and the parts `undefined` and `null` are taken off; a union gives each of its parts

<a id="type_word_at"></a>`type_word_at`(X) either:

1. if [`declared`](#declared)(something, X) in the value;
2. if [`declared`](#declared)(something, X) in the type;
3. if [`assign`](#assign)(W, W, X) in the type;
4. if some node [has the type argument](#arg_type) at some index X;
5. if [`oxc_c`](#oxc_c)(something, `heritage_type_arguments`, 0, Ps) and [`oxc_c`](#oxc_c)(Ps, `params`, something, X);
6. if [`type_at`](#type_at)(X, X).

<a id="arg_type"></a>A node X has the type argument at an index I a node Z either:

1. if all of:
   - [`type_word_at`](#type_word_at)(X);
   - [`nth`](#nth)(X, I, Z);
   - unless [`union_type`](#union_type)(X);
2. if all of:
   - X [is a call](js-dataflow.rofl.md#call_like);
   - [`oxc_c`](#oxc_c)(X, `type_arguments`, 0, Ps);
   - [`oxc_c`](#oxc_c)(Ps, `params`, I, Z).

<a id="union_type"></a>`union_type`(U) if [`oxc_k`](#oxc_k)(U, `tsunion_type`) and [`nth`](#nth)(U, 1, something).

<a id="union_part"></a>`union_part`(U, Y) if all of:
  - [`union_type`](#union_type)(U);
  - [`nth`](#nth)(U, something, Y);
  - unless [`nullish`](#nullish)(Y).

<a id="union_parts"></a>`union_parts`(U) either:

1. if [`union_part`](#union_part)(U, Y1), [`union_part`](#union_part)(U, Y2), and Y1 differs from Y2;
2. if [`through`](#through)(U, V) and [`union_parts`](#union_parts)(V).

`keeps_members` includes "Readonly", "Partial", "Required", "NonNullable", "Pick", "Omit".

<a id="through"></a>`through`(X, Y) either:

1. if [`unary`](#unary)(X, "readonly", Y) in the type;
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(X, N) in the type;
   - [`ref`](#ref)(N, Name) in the type;
   - [`keeps_members`](#keeps_members)(Name);
   - [`nth`](#nth)(X, 0, Y);
3. if [`oxc_k`](#oxc_k)(X, `tsparenthesized_type`) and [`oxc_c`](#oxc_c)(X, `type_annotation`, 0, Y);
4. if [`union_part`](#union_part)(X, Y).

<a id="peels"></a>`peels`(X) if [`through`](#through)(X, something).

<a id="peel"></a>`peel`(X, N) either:

1. if [`type_word_at`](#type_word_at)(X) and N is X, unless [`peels`](#peels)(X);
2. if [`type_word_at`](#type_word_at)(X) and [`under`](#under)(X, N), unless [`peels`](#peels)(N).

<a id="under"></a>`under`(X, Y) either:

1. if [`through`](#through)(X, Y);
2. if [`through`](#through)(X, Z) and [`under`](#under)(Z, Y).

<a id="type_at"></a>`type_at`(X, Y) either:

1. if all of:
   - [`declared`](#declared)(X, U) in the value;
   - [`peel`](#peel)(U, Y);
   - unless [`union_parts`](#union_parts)(U);
2. if all of:
   - [`declared`](#declared)(X, U) in the type;
   - [`peel`](#peel)(U, Y);
   - unless [`union_parts`](#union_parts)(U);
3. if [`peel`](#peel)(something, X) and Y is X;
4. if [`extends`](#extends)(something, X) in the type and Y is X.

Declared as facts:

- <a id="keeps_members"></a>`keeps_members` — rows in this file

> a name in type position: a type reference, with or without arguments

<a id="type_name_at"></a>A node Y names a type Name in File either:

1. if all of:
   - [`type_at`](#type_at)(Y, X);
   - [`passes`](js-fields.rofl.md#passes)(X, N) in the type;
   - [`ref`](#ref)(N, Name) in the type;
   - [`at`](#at)(X, File, something);
2. if all of:
   - [`type_at`](#type_at)(Y, X);
   - [`callee`](js-jsx.rofl.md#callee)(X, N) in the type;
   - [`ref`](#ref)(N, Name) in the type;
   - [`at`](#at)(X, File, something).

In the flow:

<a id="export_type"></a>`export_type`(File, Name, T) either:

1. if all of:
   - a node T [declares the type](#type_decl) Name in File;
   - [`parent`](#parent)(T, I);
   - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
   - [`has`](js-jsx.rofl.md#has)(something, I) in the type;
2. if all of:
   - a node L [is exported locally as](js-dataflow.rofl.md#export_local) Name from File;
   - [`ref`](#ref)(L, Local);
   - a node T [declares the type](#type_decl) Local in File;
3. if all of:
   - [`assign`](#assign)(Y, Y, T) in the type;
   - [`object`](#object)(T) in the type;
   - a node T [declares the type](#type_decl) Name in File;
   - [`parent`](#parent)(Y, I);
   - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
   - [`has`](js-jsx.rofl.md#has)(something, I) in the type.

> `export default App` and `export default class App`: the class under the name `default`

`export_type`(File, N, T) either:

1. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is a node X;
   - [`at`](#at)(E, File, something);
   - [`ref`](#ref)(X, Name);
   - a node T [declares the type](#type_decl) Name in File;
   - N is "default";
2. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is a node T;
   - [`at`](#at)(E, File, something);
   - T [declares the type](#type_decl) some name in File;
   - N is "default".

> a type re-exported: `export * from "./Scene"` (a package's index) and `export { type Scene as S } from "./Scene"`

`export_type`(File, Name, T) if all of:
  - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
  - [`at`](#at)(E, File, something);
  - E [means the file](js-modules.rofl.md#module_target) Target;
  - [`export_type`](#export_type)(Target, Name, T);
  - Name differs from "default";
  - unless [`says_export`](#says_export)(File, Name).

> (a star carries no default, and gives way to a name the file exports itself)

In the code:

<a id="says_export"></a>`says_export`(File, Ext) either:

1. if all of:
   - a node E [has the reexport specifier](js-modules.rofl.md#reexport_spec) Sp;
   - Sp [exports as](js-modules.rofl.md#spec_external) Ext;
   - [`at`](#at)(E, File, something);
2. if some node [is exported locally as](js-dataflow.rofl.md#export_local) Ext from File;
3. if all of:
   - a node T [declares the type](#type_decl) Ext in File;
   - [`parent`](#parent)(T, I);
   - [`binds`](js-walk.rofl.md#binds)(I, Ext) in the type;
   - [`has`](js-jsx.rofl.md#has)(something, I) in the type.

In the flow:

`export_type`(File, Ext, T) if all of:
  - a node E [has the reexport specifier](js-modules.rofl.md#reexport_spec) Sp;
  - Sp [exports as](js-modules.rofl.md#spec_external) Ext;
  - Sp [exports the local](js-modules.rofl.md#spec_internal) Int;
  - E [means the file](js-modules.rofl.md#module_target) Target;
  - [`at`](#at)(E, File, something);
  - [`export_type`](#export_type)(Target, Int, T).

<a id="names_type"></a>A node X names the type T either:

1. if X [names a type](#type_name_at) Name in File and T [declares the type](#type_decl) Name in File;
2. if all of:
   - X [names a type](#type_name_at) Name in File;
   - Name [imports](js-dataflow.rofl.md#imports_name) Orig at a site D in File;
   - D [means the file](js-modules.rofl.md#module_target) Target;
   - [`export_type`](#export_type)(Target, Orig, T).

> `import type App from "./App"`: the type the other module exports as its default

A node names the type T if all of:
  - it [names a type](#type_name_at) Name in File;
  - a site D [binds the name](js-modules.rofl.md#binding) Name to "default" at a specifier Sp;
  - [`import_ident_key`](js-modules.rofl.md#import_ident_key)(Sp, "default");
  - [`at`](#at)(D, File, something);
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`export_type`](#export_type)(Target, "default", T).

> the type of a member by its key, `App["scene"]`: what the member of the type is declared as

In the code:

`type_at`(O, O) if [`type_at`](#type_at)(something, X) and [`member`](#member)(X, O, something) in the type.

> a name of a module taken whole, `import * as model` and `m: model.ITextModel`

In the flow:

A node names the type T if all of:
  - [`space_type`](#space_type)(it, Name, D);
  - a site D [means the file](js-modules.rofl.md#module_target) Target;
  - [`export_type`](#export_type)(Target, Name, T).

In the code:

<a id="space_type"></a>`space_type`(Y, Name, D) if all of:
  - [`type_at`](#type_at)(Y, X);
  - [`type_word`](#type_word)(X, N);
  - [`member`](#member)(N, O, Name) in the type;
  - [`ref`](#ref)(O, Space) in the type;
  - [`at`](#at)(X, File, something);
  - a site D [binds the name](js-modules.rofl.md#binding) Space to "*" at some specifier;
  - [`at`](#at)(D, File, something).

<a id="type_word"></a>`type_word`(X, N) either:

1. if [`passes`](js-fields.rofl.md#passes)(X, N) in the type;
2. if [`callee`](js-jsx.rofl.md#callee)(X, N) in the type.

> a type written in place (`w: { model: Model }`) is the type it writes, and a name of a type that only stands for
> another (`type Row = Cell`) names that one too

In the flow:

A node

- names the type X if [`type_at`](#type_at)(it, X) and [`object`](#object)(X) in the type.
- names the type T if all of:
  - it [names the type](#names_type) L;
  - [`alias_body`](#alias_body)(L, X);
  - a node X [names the type](#names_type) T.

<a id="names_lib"></a>`names_lib`(Y, P) if all of:
  - a node Y [names the type](#names_type) L;
  - [`alias_body`](#alias_body)(L, X);
  - [`names_lib`](#names_lib)(X, P).

A node names the type T2 if all of:
  - a node O [names the type](#names_type) T;
  - [`member`](#member)(X, O, Key) in the type;
  - [`type_at`](#type_at)(it, X);
  - [`member_type_at`](#member_type_at)(T, Key, S);
  - a node S [names the type](#names_type) T2.

> a library type by its prototype (`m: Map<K, V>`), where the corpus declares no such name

`names_lib`(X, P) if all of:
  - a node X [names a type](#type_name_at) Name in File;
  - Name [has the prototype](#lib_global_prototype) P;
  - unless some node [declares the type](#type_decl) Name in File or Name [imports](js-dataflow.rofl.md#imports_name) some name at some site in File.

> a browser type (`el: HTMLElement`), from domains/cs/software/code/js/facts/js-host-surface.rofl

`names_lib`(X, Name) if all of:
  - a node X [names a type](#type_name_at) Name in File;
  - [`host_type_member`](#host_type_member)(something, Name, something);
  - Name neither [has the prototype](#lib_global_prototype) some prototype nor [imports](js-dataflow.rofl.md#imports_name) some name at some site in File;
  - unless some node [declares the type](#type_decl) Name in File.

> a keyword and an array type

`keyword_prototype` lists:

| arg 1 | arg 2 |
|---|---|
| "string" | `string` |
| "number" | `number` |
| "boolean" | `boolean` |
| "bigint" | `bigint` |
| "Array" | `array` |

Declared as facts:

- <a id="keyword_prototype"></a>`keyword_prototype` — rows in this file

> the library's read-only views of its collections: interfaces with no value of their own

`view_prototype` lists:

| arg 1 | arg 2 |
|---|---|
| "ReadonlyArray" | `array` |
| "ReadonlyMap" | `map` |
| "ReadonlySet" | `set` |

`names_lib`(Y, P) either:

1. if all of:
   - a node Y [names a type](#type_name_at) Name in File;
   - [`view_prototype`](#view_prototype)(Name, P);
   - unless some node [declares the type](#type_decl) Name in File or Name [imports](js-dataflow.rofl.md#imports_name) some name at some site in File;
2. if all of:
   - [`type_at`](#type_at)(Y, X);
   - [`ref`](#ref)(X, Name) in the type;
   - [`keyword_prototype`](#keyword_prototype)(Name, P).

Declared as facts:

- <a id="view_prototype"></a>`view_prototype` — rows in this file

> what a type has, and where it cannot be known whole

<a id="type_member"></a>`type_member`(T, Key) either:

1. if all of:
   - a type T [owns members declared as types](#type_owner);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the type;
   - [`key`](#key)(S, Key) in the type;
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S);
2. if all of:
   - a node T [is a class](js-dataflow.rofl.md#class_like);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the value;
   - [`key`](#key)(S, Key);
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S).

> `private foo: IFoo` and `private foo: IFoo = d`: the name and its annotation

In the code:

<a id="param_property"></a>`param_property`(P, Key, X) if all of:
  - [`has`](js-jsx.rofl.md#has)(something, P) in the value;
  - [`assign`](#assign)(P, P, X);
  - [`key`](#key)(P, Key).

In the flow:

<a id="type_base"></a>A node T stands on the type B either:

1. if [`extends`](#extends)(T, H) in the type and a node H [names the type](#names_type) B;
2. if [the super](js-dataflow.rofl.md#super_of) of T is B.

`type_member`(T, Key) if a node T [stands on the type](#type_base) B and [`type_member`](#type_member)(B, Key).

<a id="type_open"></a>`type_open`(T) if [`any_key`](#any_key)(T, something).

<a id="any_key"></a>`any_key`(T, S) if all of:
  - a type T [owns members declared as types](#type_owner);
  - [`has`](js-jsx.rofl.md#has)(T, S) in the type;
  - [`keyed_by`](js-walk-language.rofl.md#keyed_by)(S, something) in the type.

`type_open`(T) either:

1. if [`alias_other`](#alias_other)(T);
2. if [`extends`](#extends)(T, H) in the type, unless a node H [names the type](#names_type) some node;
3. if all of:
   - T [is a class](js-dataflow.rofl.md#class_like);
   - [`extends`](#extends)(T, something);
   - unless [the super](js-dataflow.rofl.md#super_of) of T is some class;
4. if T [stands on the type](#type_base) B and [`type_open`](#type_open)(B).

> the place a member is declared as a type at: an interface's property, a class's field or parameter property.
> A method signature is a member whose value is a function type, so a property signature is a member with no value.
> A class writes a field it declares in [type] only: `declare x: T`, `abstract x: T`.

<a id="type_owner"></a>A type T owns members declared as types either:

1. if T [declares the type](#type_decl) some name in some file;
2. if T [is a class](js-dataflow.rofl.md#class_like);
3. if [`peel`](#peel)(something, T) and [`object`](#object)(T) in the type.

<a id="member_type_at"></a>`member_type_at`(T, Key, S) either:

1. if all of:
   - a type T [owns members declared as types](#type_owner);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the type;
   - [`key`](#key)(S, Key) in the type;
   - [`declared`](#declared)(S, something) in the type;
   - unless [`value`](#value)(S, something) in the type;
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S);
2. if all of:
   - a node T [is a class](js-dataflow.rofl.md#class_like);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the value;
   - [`key`](#key)(S, Key);
   - [`declared`](#declared)(S, something) in the value;
   - unless [`body`](#body)(S, something);
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S);
3. if all of:
   - a class T [has the method](js-dataflow.rofl.md#class_method_of) M;
   - M [is a constructor](#ctor_method);
   - [`parent`](#parent)(M, P);
   - [`param_property`](#param_property)(P, Key, S);
   - [`declared`](#declared)(S, something) in the value.

> a getter is read as a member of the type it returns

`member_type_at`(T, Key, M) if all of:
  - a class T [has the method](js-dataflow.rofl.md#class_method_of) M;
  - [`getter`](js-named-calls.rofl.md#getter)(M, M) in the value;
  - [`key`](#key)(M, Key);
  - [`declared`](#declared)(M, something) in the value;
  - unless [`static`](#static)(M);
  - unless [`private`](#private)(M).

<a id="member_type"></a>`member_type`(T, Key, T2) either:

1. if [`member_type_at`](#member_type_at)(T, Key, X) and a node X [names the type](#names_type) T2;
2. if T [stands on the type](#type_base) B and [`member_type`](#member_type)(B, Key, T2).

<a id="member_lib"></a>`member_lib`(T, Key, P) either:

1. if [`member_type_at`](#member_type_at)(T, Key, X) and [`names_lib`](#names_lib)(X, P);
2. if T [stands on the type](#type_base) B and [`member_lib`](#member_lib)(B, Key, P).

> a field declared by its initialiser (`private inner = new Maker()`)

`member_type`(T, Key, T2) if [`field_init`](#field_init)(T, Key, V) and a node V [is declared of the type](#declared) T2.

`member_lib`(T, Key, P) if [`field_init`](#field_init)(T, Key, V) and a node V [is declared of the library](#declared_lib) P.

<a id="field_init"></a>`field_init`(T, Key, V) if all of:
  - a node T [is a class](js-dataflow.rofl.md#class_like);
  - [`has`](js-jsx.rofl.md#has)(T, S) in the value;
  - [`key`](#key)(S, Key);
  - [`value`](#value)(S, V);
  - unless [`body`](#body)(S, something);
  - unless [`static`](#static)(S);
  - unless [`private`](#private)(S);
  - unless [`declared`](#declared)(S, something) in the value.

> the place whose return type says what a call of a member yields: a method signature, a property whose type is a
> function type, a class's method

<a id="method_ret_at"></a>`method_ret_at`(T, Key, F) either:

1. if all of:
   - a type T [owns members declared as types](#type_owner);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the type;
   - [`value`](#value)(S, F) in the type;
   - [`key`](#key)(S, Key) in the type;
   - [`declared`](#declared)(F, something) in the type;
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S);
2. if all of:
   - a type T [owns members declared as types](#type_owner);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the type;
   - [`key`](#key)(S, Key) in the type;
   - [`declared`](#declared)(S, F) in the type;
   - [`declared`](#declared)(F, something) in the type;
   - unless [`value`](#value)(S, something) in the type;
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S);
3. if all of:
   - a node T [is a class](js-dataflow.rofl.md#class_like);
   - [`has`](js-jsx.rofl.md#has)(T, S) in the value;
   - [`key`](#key)(S, Key);
   - [`declared`](#declared)(S, F) in the value;
   - [`declared`](#declared)(F, something) in the type;
   - unless [`body`](#body)(S, something);
   - unless [`static`](#static)(S);
   - unless [`private`](#private)(S);
4. if all of:
   - a class T [has the method](js-dataflow.rofl.md#class_method_of) F;
   - [`key`](#key)(F, Key);
   - [`declared`](#declared)(F, something) in the value;
   - unless [`static`](#static)(F);
   - unless [`private`](#private)(F).

<a id="method_type"></a>`method_type`(T, Key, T2) either:

1. if [`method_ret_at`](#method_ret_at)(T, Key, X) and a node X [names the type](#names_type) T2;
2. if T [stands on the type](#type_base) B and [`method_type`](#method_type)(B, Key, T2).

<a id="method_lib"></a>`method_lib`(T, Key, P) either:

1. if [`method_ret_at`](#method_ret_at)(T, Key, X) and [`names_lib`](#names_lib)(X, P);
2. if T [stands on the type](#type_base) B and [`method_lib`](#method_lib)(B, Key, P).

> the receivers: an annotated parameter, binder or field, `this` in an instance method, and a
> member read off a declared receiver

A node

- <a id="declared"></a>is declared of the type T if all of:
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - [`param`](js-named-calls.rofl.md#param)(F, I, X) in the value;
  - a node X [names the type](#names_type) T;
  - F [uses](js-dataflow.rofl.md#param_use) Name at it.
- <a id="declared_lib"></a>is declared of the library L if all of:
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - [`param`](js-named-calls.rofl.md#param)(F, I, X) in the value;
  - [`names_lib`](#names_lib)(X, L);
  - F [uses](js-dataflow.rofl.md#param_use) Name at it.
- is declared of the type T if all of:
  - D [binds the pattern](js-dataflow.rofl.md#declarator_id) I;
  - I [names the type](#names_type) T;
  - it [sees](js-dataflow.rofl.md#sees_binder) D.

> a name a typed pattern takes out: `({ scene }: Props) =>`, `({ scene }: { scene: Scene }) =>`, `const { scene } = props`
> with `props: Props`, and a pattern inside one by the member it takes

A type owns members declared as types if all of:
  - [`declared`](#declared)(R, it) in the value;
  - [`pattern_prop`](#pattern_prop)(R, something, something);
  - [`object`](#object)(it) in the type.

<a id="pat_type"></a>`pat_type`(R, T) if [`pattern_prop`](#pattern_prop)(R, something, something) and a node R [names the type](#names_type) T.

`pat_type`(R, X) if all of:
  - [`pattern_prop`](#pattern_prop)(R, something, something);
  - [`declared`](#declared)(R, X) in the value;
  - [`object`](#object)(X) in the type.

`pat_type`(R, T) if all of:
  - [`pattern_prop`](#pattern_prop)(R, something, something);
  - D [binds the pattern](js-dataflow.rofl.md#declarator_id) R;
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
  - X [is declared of the type](#declared) T.

`pat_type`(Q, T2) if all of:
  - [`pat_type`](#pat_type)(P, T);
  - [`pattern_prop`](#pattern_prop)(P, Key, Q);
  - [`member_type`](#member_type)(T, Key, T2).

A node U is declared of the type T either:

1. if all of:
   - [`param_local`](js-dataflow.rofl.md#param_local)(F, Name, B);
   - [`pat_type`](#pat_type)(B, T);
   - F [uses](js-dataflow.rofl.md#param_use) Name at U;
2. if all of:
   - a node D [binds in its pattern](js-dataflow.rofl.md#pat_local) Local at a node B in File;
   - [`pat_type`](#pat_type)(B, T);
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Local in File at U.

> a function a declarator's type gives its parameters: `const f: Cb<P> = ({ scene }) => ...` with
> `type Cb<P> = (props: { scene: Scene }) => void`, or the function type written in place

In the code:

A node declares the type Name in File if all of:
  - [`assign`](#assign)(it, it, FT) in the type;
  - [`param`](js-named-calls.rofl.md#param)(FT, something, something) in the type;
  - [`parent`](#parent)(it, I);
  - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
  - [`at`](#at)(it, File, something).

> `type Props = { scene: Scene }`: the object type is what the name declares

A node declares the type Name in File if all of:
  - [`assign`](#assign)(Y, Y, it) in the type;
  - [`object`](#object)(it) in the type;
  - [`parent`](#parent)(Y, I);
  - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
  - [`at`](#at)(Y, File, something).

> a name of any other type: a union (`type Expr = Key | Not`), an intersection, a name of a name (`type Rows = Row[]`)

<a id="alias_other"></a>`alias_other`(Y) if all of:
  - [`assign`](#assign)(Y, Y, X) in the type;
  - [`oxc_k`](#oxc_k)(Y, `tstype_alias_declaration`);
  - unless [`object`](#object)(X) in the type;
  - unless [`param`](js-named-calls.rofl.md#param)(X, something, something) in the type.

A node declares the type Name in File if all of:
  - [`alias_other`](#alias_other)(it);
  - [`parent`](#parent)(it, I);
  - [`binds`](js-walk.rofl.md#binds)(I, Name) in the type;
  - [`at`](#at)(it, File, something).

<a id="alias_body"></a>`alias_body`(Z, Y) if all of:
  - [`alias_other`](#alias_other)(Z);
  - [`assign`](#assign)(Z, Z, X) in the type;
  - [`peel`](#peel)(X, Y);
  - unless [`union_parts`](#union_parts)(X).

In the flow:

<a id="fn_typed"></a>`fn_typed`(F, FT) either:

1. if all of:
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) I;
   - I [names the type](#names_type) X;
   - [`assign`](#assign)(X, X, FT) in the type;
   - D [is a variable](js-dataflow.rofl.md#var_decl);
   - [`assign`](#assign)(D, something, F);
   - F is a [function](#fn_node);
2. if all of:
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) I;
   - [`type_at`](#type_at)(I, FT);
   - [`param`](js-named-calls.rofl.md#param)(FT, something, something) in the type;
   - D [is a variable](js-dataflow.rofl.md#var_decl);
   - [`assign`](#assign)(D, something, F);
   - F is a [function](#fn_node).

<a id="ctx_param"></a>`ctx_param`(F, J, P) if [`fn_typed`](#fn_typed)(F, FT) and [`param`](js-named-calls.rofl.md#param)(FT, J, P) in the type.

A type owns members declared as types if all of:
  - [`ctx_param`](#ctx_param)(something, something, P);
  - [`declared`](#declared)(P, it) in the type;
  - [`object`](#object)(it) in the type.

`pat_type`(R, T) either:

1. if all of:
   - [`ctx_param`](#ctx_param)(F, J, P);
   - [`param`](js-named-calls.rofl.md#param)(F, J, R) in the value;
   - [`pattern_prop`](#pattern_prop)(R, something, something);
   - a node P [names the type](#names_type) T;
2. if all of:
   - [`ctx_param`](#ctx_param)(F, J, P);
   - [`param`](js-named-calls.rofl.md#param)(F, J, R) in the value;
   - [`pattern_prop`](#pattern_prop)(R, something, something);
   - [`declared`](#declared)(P, T) in the type;
   - [`object`](#object)(T) in the type.

A node

- is declared of the type T if all of:
  - [`ctx_param`](#ctx_param)(F, J, P);
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index J;
  - a node P [names the type](#names_type) T;
  - F [uses](js-dataflow.rofl.md#param_use) Name at it.
- is declared of the library L if all of:
  - D [binds the pattern](js-dataflow.rofl.md#declarator_id) I;
  - [`names_lib`](#names_lib)(I, L);
  - it [sees](js-dataflow.rofl.md#sees_binder) D.
- is declared of the type CD if all of:
  - CD [has the method](js-dataflow.rofl.md#class_method_of) M;
  - M [hosts](js-dataflow.rofl.md#this_host) it;
  - unless [`static`](#static)(M).
- is declared of the type CD if all of:
  - CD [has the field site](js-dataflow.rofl.md#class_field_this) P;
  - P [hosts](js-dataflow.rofl.md#this_host) it;
  - unless [`static`](#static)(P).

A [member access](js-dataflow.rofl.md#member_node_v)

- is declared of the type T2 if all of:
  - it [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is declared of the type](#declared) T;
  - it [selects](js-dataflow.rofl.md#selects) Key;
  - [`member_type`](#member_type)(T, Key, T2).
- is declared of the library L if all of:
  - it [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is declared of the type](#declared) T;
  - it [selects](js-dataflow.rofl.md#selects) Key;
  - [`member_lib`](#member_lib)(T, Key, L).

> what TypeScript infers from declarations alone: `new C()` is a C, a call is what its
> method or function is declared to return, and a binder with no annotation is what its
> initialiser is declared to be

A node E is declared of the type T either:

1. if all of:
   - [`new_of`](#new_of)(E, Name, File);
   - T [declares the type](#type_decl) Name in File;
   - [`decl`](#decl)(T, `class`);
2. if all of:
   - [`new_of`](#new_of)(E, Name, File);
   - Name [imports](js-dataflow.rofl.md#imports_name) Orig at a site D in File;
   - D [means the file](js-modules.rofl.md#module_target) Target;
   - [`export_type`](#export_type)(Target, Orig, T).

In the code:

<a id="new_of"></a>`new_of`(E, Name, File) if all of:
  - [`construct`](#construct)(E);
  - [`at`](#at)(E, File, something);
  - [`callee`](js-jsx.rofl.md#callee)(E, N) in the value;
  - [`ref`](#ref)(N, Name).

> `new Map<K, V>()` of the library's own

In the flow:

A node

- is declared of the library P if all of:
  - [`new_of`](#new_of)(it, Name, File);
  - Name [has the prototype](#lib_global_prototype) P;
  - unless some node [declares the type](#type_decl) Name in File or Name [imports](js-dataflow.rofl.md#imports_name) some name at some site in File.
- is declared of the type T if [`cast`](#cast)(it) and it [names the type](#names_type) T.
- is declared of the library P if [`cast`](#cast)(it) and [`names_lib`](#names_lib)(it, P).

In the code:

<a id="cast"></a>`cast`(E) if [`passes`](js-fields.rofl.md#passes)(E, something) in the value and [`declared`](#declared)(E, something) in the value.

In the flow:

A node

- is declared of the type T if all of:
  - [`passes`](js-fields.rofl.md#passes)(it, X) in the value;
  - a node X [is declared of the type](#declared) T;
  - unless [`cast`](#cast)(it).
- is declared of the library P if all of:
  - [`passes`](js-fields.rofl.md#passes)(it, X) in the value;
  - a node X [is declared of the library](#declared_lib) P;
  - unless [`cast`](#cast)(it).

> `super` in an instance method is declared as the base class

A node S is declared of the type B either:

1. if all of:
   - [`super`](#super)(S);
   - [`inside`](#inside)(M, S);
   - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M;
   - [the super](js-dataflow.rofl.md#super_of) of CD is B;
   - unless [`static`](#static)(M);
2. if S [calls a declared member](#declared_call) of a node T Key and [`method_type`](#method_type)(T, Key, B).

A node is declared of the library P if it [calls a declared member](#declared_call) of a node T Key and [`method_lib`](#method_lib)(T, Key, P).

In the code:

<a id="fn_ret_at"></a>`fn_ret_at`(C, F) if all of:
  - [`call`](#call)(C);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`ref`](#ref)(N, something);
  - N [sees the declaration](js-dataflow.rofl.md#sees_decl) F;
  - [`declared`](#declared)(F, something) in the value;
  - unless [`optional`](#optional)(C).

In the flow:

A node is declared of the type T if [`fn_ret_at`](#fn_ret_at)(it, F) and a node F [names the type](#names_type) T.

> a function another module exports, by what its declaration returns

<a id="fn_ret"></a>`fn_ret`(File, Name, T) if [`export_fn_ret`](#export_fn_ret)(File, Name, F) and a node F [names the type](#names_type) T.

<a id="fn_ret_lib"></a>`fn_ret_lib`(File, Name, P) if [`export_fn_ret`](#export_fn_ret)(File, Name, F) and [`names_lib`](#names_lib)(F, P).

In the code:

<a id="export_fn_ret"></a>`export_fn_ret`(File, Name, F) if all of:
  - a node F [carries its own name](js-dataflow.rofl.md#own_name) Name and File and `around`;
  - [`target`](#target)(F, I);
  - [`has`](js-jsx.rofl.md#has)(P, I) in the value;
  - [`program`](#program)(P, File);
  - [`declared`](#declared)(F, something) in the value.

<a id="imported_call"></a>`imported_call`(C, Orig, Target) if all of:
  - [`call`](#call)(C);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [is read at the top of](js-dataflow.rofl.md#top_read) Name and File;
  - Name [imports](js-dataflow.rofl.md#imports_name) Orig at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - unless [`optional`](#optional)(C).

In the flow:

A node is declared of the type T if [`imported_call`](#imported_call)(it, Orig, Target) and [`fn_ret`](#fn_ret)(Target, Orig, T).

A node C is declared of the library P either:

1. if [`imported_call`](#imported_call)(C, Orig, Target) and [`fn_ret_lib`](#fn_ret_lib)(Target, Orig, P);
2. if [`fn_ret_at`](#fn_ret_at)(C, F) and [`names_lib`](#names_lib)(F, P).

In the code:

<a id="inferred_init"></a>`inferred_init`(D, X) if all of:
  - D [is a variable](js-dataflow.rofl.md#var_decl);
  - [`assign`](#assign)(D, I, X);
  - unless [`declared`](#declared)(I, something) in the value.

In the flow:

A node

- is declared of the type T if all of:
  - [`inferred_init`](#inferred_init)(D, X);
  - a node X [is declared of the type](#declared) T;
  - it [sees](js-dataflow.rofl.md#sees_binder) D.
- is declared of the library P if all of:
  - [`inferred_init`](#inferred_init)(D, X);
  - a node X [is declared of the library](#declared_lib) P;
  - it [sees](js-dataflow.rofl.md#sees_binder) D.

> a browser global by the interface it is declared as (`document: Document`), and a
> member of a browser type by the interface the member is declared as

A node R is declared of the library N either:

1. if R [refers to the free](js-dataflow.rofl.md#free_global) Name in some file and [`host_global_type`](#host_global_type)(something, Name, N);
2. if all of:
   - R is a [member access](js-dataflow.rofl.md#member_node_v);
   - R [reads a key of](js-structure.rofl.md#object_of) a node O;
   - O [is declared of the library](#declared_lib) P;
   - R [selects](js-dataflow.rofl.md#selects) Key;
   - [`host_up`](#host_up)(P, B);
   - [`host_type_prop`](#host_type_prop)(something, B, Key, N).

> a browser type and what it extends, walked only from a type a program names

<a id="host_up"></a>`host_up`(P, N) either:

1. if some node [is declared of the library](#declared_lib) P and N is P;
2. if [`host_up`](#host_up)(P, B) and [`host_type_extends`](#host_type_extends)(something, B, N).

<a id="declared_call"></a>An invocation calls a declared member of a node T Key if it [calls a member](#member_call) of a node R Key and R [is declared of the type](#declared) T.

In the audit:

<a id="member_declared"></a>`member_declared`(C, T) either:

1. if an invocation C [calls a declared member](#declared_call) of a node T Key and [`type_member`](#type_member)(T, Key);
2. if an invocation C [calls a declared member](#declared_call) of a node T Key and `object` [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
3. if all of:
   - an invocation C [calls a member](#member_call) of a node R Key;
   - R [is declared of the library](#declared_lib) T;
   - T [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
4. if all of:
   - an invocation C [calls a member](#member_call) of a node R Key;
   - R [is declared of the library](#declared_lib) T;
   - `object` [has the member](js-dataflow.rofl.md#lib_member) Key since some release;
5. if all of:
   - an invocation C [calls a member](#member_call) of a node R Key;
   - R [is declared of the library](#declared_lib) T;
   - [`host_up`](#host_up)(T, B);
   - [`host_type_member`](#host_type_member)(something, B, Key).

In the flow:

<a id="declared_open"></a>`declared_open`(C) if all of:
  - an invocation C [calls a member](#member_call) of a node R some key;
  - R [is declared of the library](#declared_lib) P;
  - [`host_up`](#host_up)(P, B);
  - [`host_type_open`](#host_type_open)(something, B).

`declared_has` of A is read through its rules and never stored.

<a id="declared_has"></a>`declared_has`(C) if [`member_declared`](#member_declared)(C, something).

`declared_open`(C) if an invocation C [calls a declared member](#declared_call) of a node T some key and [`type_open`](#type_open)(T).

> TypeScript narrows a declared type where the code tests it (`x instanceof Sub`, `'k' in x`,
> a guard `isSub(x)` in a test): a receiver of that name or key anywhere in the file is not
> held to its declaration

In the type:

<a id="narrows"></a>`narrows`(O) either:

1. if [`binary`](#binary)(something, "instanceof", O, something);
2. if [`binary`](#binary)(something, "in", something, O);
3. if all of:
   - [`executes_if`](#executes_if)(something, G, `truthy` or `falsy`);
   - [`call`](#call)(G);
   - an invocation G [is handed](js-structure.rofl.md#arg_node) at some index O;
4. if all of:
   - [`logical`](#logical)(P, something, G, something);
   - an invocation G [is handed](js-structure.rofl.md#arg_node) at some index O;
   - unless [`assign`](#assign)(P, something, something);
5. if all of:
   - [`unary`](#unary)(P, something, G);
   - an invocation G [is handed](js-structure.rofl.md#arg_node) at some index O;
   - unless [`assign`](#assign)(P, something, something);
6. if all of:
   - [`logical`](#logical)(P, something, something, G);
   - an invocation G [is handed](js-structure.rofl.md#arg_node) at some index O;
   - unless [`assign`](#assign)(P, something, something).

In the code:

<a id="narrowed_name"></a>`narrowed_name`(File, Name) if [`narrows`](#narrows)(O) and O [reads](js-dataflow.rofl.md#ident_in) Name in File.

In the flow:

<a id="narrowed_key"></a>`narrowed_key`(File, Key) if all of:
  - [`narrows`](#narrows)(a [member access](js-dataflow.rofl.md#member_node_v) O);
  - [`at`](#at)(O, File, something);
  - O [selects](js-dataflow.rofl.md#selects) Key.

`declared_open`(C) either:

1. if all of:
   - [`declared_any`](#declared_any)(C);
   - an invocation C [calls a member](#member_call) of a node R some key;
   - R [reads](js-dataflow.rofl.md#ident_in) Name in File;
   - [`narrowed_name`](#narrowed_name)(File, Name);
2. if all of:
   - [`declared_any`](#declared_any)(C);
   - an invocation C [calls a member](#member_call) of a [member access](js-dataflow.rofl.md#member_node_v) R some key;
   - [`at`](#at)(R, File, something);
   - R [selects](js-dataflow.rofl.md#selects) Key;
   - [`narrowed_key`](#narrowed_key)(File, Key).

<a id="declared_any"></a>`declared_any`(C) either:

1. if an invocation C [calls a declared member](#declared_call) of some node some key;
2. if an invocation C [calls a member](#member_call) of a node R some key and R [is declared of the library](#declared_lib) some prototype.

In the audit:

<a id="missing_declared_member"></a>`missing_declared_member`(C, T, Key) either:

1. if all of:
   - an invocation C [calls a declared member](#declared_call) of a node T Key;
   - unless [`declared_has`](#declared_has)(C);
   - unless [`declared_open`](#declared_open)(C);
2. if all of:
   - an invocation C [calls a member](#member_call) of a node R Key;
   - R [is declared of the library](#declared_lib) T;
   - unless [`declared_has`](#declared_has)(C);
   - unless [`declared_open`](#declared_open)(C).

<a id="member_undeclared"></a>`member_undeclared`(C) if [`member_unknown`](#member_unknown)(C), unless [`declared_any`](#declared_any)(C).

> The call graph reads the value layer; declared by the reader.

`imports` lists:

| book | book |
|---|---|
| `code` | `flow` |
| `audit` | `flow` |
| `code` | `flow` |

## A CALL SHORT OF ITS CALLEE: `requestLog(logger)` against

> `function requestLog(req, res, next) { res.on(...) }`. The parameter the call
> does not pass is `undefined` in the body, and the body reads a member of it
> without ever testing it (`res && ...`, `res ? ... : ...`, `if (!res)`): a
> TypeError when that line runs. A call with a spread passes what it cannot
> count, and a parameter with a default is never `undefined`; neither is asked.

In the code:

<a id="call_spreads"></a>`call_spreads`(C) if [`spread_args`](#spread_args)(C, something, something).

`call_passes` of A and B is read through its rules and never stored.

<a id="call_passes"></a>`call_passes`(C, I) if an invocation C [is given](js-structure.rofl.md#argument_at) at an index I some node.

<a id="param_defaulted"></a>`param_defaulted`(F, I) if [`param_wrap`](js-dataflow.rofl.md#param_wrap)(F, I, something, something).

`logic_word` includes "&&", "||", "??".

<a id="param_test"></a>`param_test`(B, T) either:

1. if [`logic_word`](#logic_word)(Op), and a node B [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of a node T and some node;
2. if [`unary`](#unary)(B, "!", T).

`truth_word` includes `truthy`, `falsy`, `matches`.

`param_test`(B, T) if all of:
  - [`truth_word`](#truth_word)(Truth);
  - [`executes_if`](#executes_if)(something, T, Truth);
  - [`parent`](#parent)(B, T).

In the flow:

<a id="param_tested"></a>`param_tested`(F, Name) if F [uses](js-dataflow.rofl.md#param_use) Name at a node T and [`param_test`](#param_test)(something, T).

Declared as facts:

- <a id="logic_word"></a>`logic_word` — rows in this file
- <a id="truth_word"></a>`truth_word` — rows in this file

> the callee's side, published: parameter I of F is read through, untested, at DefFile:DefLine

<a id="param_deref"></a>`param_deref`(F, I, Name, DefFile, DefLine) if all of:
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
  - a [member access](js-dataflow.rofl.md#member_node_v) M [reads a key of](js-structure.rofl.md#object_of) U;
  - [`at`](#at)(U, DefFile, something);
  - [`at`](#at)(U, something, DefLine);
  - unless [`param_defaulted`](#param_defaulted)(F, I);
  - unless [`param_tested`](#param_tested)(F, Name);
  - unless [`executes_if`](#executes_if)(M, something, `defined`).

<a id="unpassed_deref_at"></a>`unpassed_deref_at`(File, Line, Name, DefFile, DefLine) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - [`param_deref`](#param_deref)(F, I, Name, DefFile, DefLine);
  - [`at`](#at)(C, File, something);
  - [`at`](#at)(C, something, Line);
  - unless [`call_passes`](#call_passes)(C, I);
  - unless [`call_spreads`](#call_spreads)(C).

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

