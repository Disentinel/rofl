---
world: js-dataflow
books: assume, audit, code, execution, flow, main, tree, type, value
default: flow
---

# js-dataflow

> js-dataflow.rofl — THE VALUE LAYER: what an expression may evaluate to.
> 
> One carrier, `may_be(E, V)`: E may evaluate to V, where V is `lit(Text)` (a
> literal, as written), `node(N)` (the object, function or class AT node N, by
> identity) or `input(S)` (what the enclosing function was handed: `param(F, I)`,
> `this(M)`). An input is what makes a function's rules a SUMMARY: the body says
> what it does with `param(F, I)` once, and a call applies that to its own
> argument (section 6). `may_be_lit(E, Text)` and `may_be_node(E, N)` are the
> view the readers use: E's own values, and an input's values where E holds one.
> No `unknown`: the absence of a row already says "nothing here says so". All are
> MAY-sets — rows mean "either of these", a value the rules cannot see leaves no
> row, so a reader may add an edge on a row and may never conclude an absence.
> Every value comes from the parsed program, so the domain is finite and the
> fixpoint terminates.
> 
> Loads after domains/cs/software/code/js/rules/js-structure.rofl (`ast_name`, `key_name`, `ast_within`).
> This layer and the call graph are ONE fixpoint: rules here read
> `resolves[code]` and domains/cs/software/code/js/rules/js-callgraph.rofl reads `may_be_node`; the
> recursion is positive. Loaded alone, this half is silent rather than wrong.

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global"></a>A name Name is a global since a release Rel with a form Form (`lib_global(Name, Rel, Form)`)
  - <a id="lib_global_prototype"></a>A name Name has the prototype P (`lib_global_prototype(Name, P)`)
- from js-api-effects: [may_be](js-api-effects.rofl.md#may_be)
- from js-callgraph, in the code: [bodiless](js-callgraph.rofl.md#bodiless), [call_site](js-callgraph.rofl.md#call_site), [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back), [ctor_method](js-callgraph.rofl.md#ctor_method), [decorates](js-callgraph.rofl.md#decorates), [fn_node](js-callgraph.rofl.md#fn_node), [member_kind_expr](js-callgraph.rofl.md#member_kind_expr), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [new_of](js-callgraph.rofl.md#new_of), [resolved_site](js-callgraph.rofl.md#resolved_site), [resolves](js-callgraph.rofl.md#resolves), [runs_outside](js-callgraph.rofl.md#runs_outside), [site](js-callgraph.rofl.md#site), [unresolved_call](js-callgraph.rofl.md#unresolved_call)
- from js-callgraph: [call_on](js-callgraph.rofl.md#call_on), [field_init](js-callgraph.rofl.md#field_init), [reassigned](js-callgraph.rofl.md#reassigned)
- from js-concat: [sx_mwrite](js-concat.rofl.md#sx_mwrite)
- from js-controlflow, in the code: [accessor_read](js-controlflow.rofl.md#accessor_read), [arm_first](js-controlflow.rofl.md#arm_first), [async_body](js-controlflow.rofl.md#async_body), [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [declares_export](js-controlflow.rofl.md#declares_export), [entry_point](js-controlflow.rofl.md#entry_point), [in_fn](js-controlflow.rofl.md#in_fn), [written_member](js-controlflow.rofl.md#written_member)
- from js-controlflow, in the execution: [suspends](js-controlflow.rofl.md#suspends)
- from js-controlflow: [caught_value](js-controlflow.rofl.md#caught_value)
- from js-effects, in the code: [eff_calls](js-effects.rofl.md#eff_calls), [eff_loop](js-effects.rofl.md#eff_loop)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_global_construct](js-globals.rofl.md#es_global_construct), [es_static](js-globals.rofl.md#es_static), [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals: [es_instance](js-globals.rofl.md#es_instance)
- from js-modules, in the code: [binding](js-modules.rofl.md#binding), [builtin_canonical](js-modules.rofl.md#builtin_canonical), [default_declaration](js-modules.rofl.md#default_declaration), [export_spec](js-modules.rofl.md#export_spec), [import_ident_key](js-modules.rofl.md#import_ident_key), [import_site](js-modules.rofl.md#import_site), [module_target](js-modules.rofl.md#module_target), [reexport_offers](js-modules.rofl.md#reexport_offers), [reexport_site](js-modules.rofl.md#reexport_site), [require_site](js-modules.rofl.md#require_site), [site_file](js-modules.rofl.md#site_file), [site_shape](js-modules.rofl.md#site_shape), [site_source](js-modules.rofl.md#site_source), [spec_imported](js-modules.rofl.md#spec_imported), [spec_local](js-modules.rofl.md#spec_local), [str_char0](js-modules.rofl.md#str_char0), [str_seg](js-modules.rofl.md#str_seg), [type_only_site](js-modules.rofl.md#type_only_site), [value_binding](js-modules.rofl.md#value_binding)
- from js-structure, in the code: [arg_node](js-structure.rofl.md#arg_node), [argument_at](js-structure.rofl.md#argument_at), [assign_op](js-structure.rofl.md#assign_op), [compound_write](js-structure.rofl.md#compound_write), [for_of](js-structure.rofl.md#for_of), [key_index](js-structure.rofl.md#key_index), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [object_pat](js-structure.rofl.md#object_pat), [open_write](js-structure.rofl.md#open_write), [pattern_target](js-structure.rofl.md#pattern_target), [prop_name](js-structure.rofl.md#prop_name), [seq_at](js-structure.rofl.md#seq_at), [step_in](js-structure.rofl.md#step_in), [value_expr](js-structure.rofl.md#value_expr), [value_write](js-structure.rofl.md#value_write)
- from js-structure, in the main: [key_word](js-structure.rofl.md#key_word)
- from js-surface: [call_returns](js-surface.rofl.md#call_returns), [fn_value](js-surface.rofl.md#fn_value), [ret_node_any](js-surface.rofl.md#ret_node_any), [ret_plain](js-surface.rofl.md#ret_plain), [store_sym](js-surface.rofl.md#store_sym), [sx_arg_lit](js-surface.rofl.md#sx_arg_lit), [sx_arg_node](js-surface.rofl.md#sx_arg_node), [sx_called](js-surface.rofl.md#sx_called), [sx_cb](js-surface.rofl.md#sx_cb), [sx_esc](js-surface.rofl.md#sx_esc), [sx_export_lit](js-surface.rofl.md#sx_export_lit), [sx_gen_ret](js-surface.rofl.md#sx_gen_ret), [sx_gen_rlit](js-surface.rofl.md#sx_gen_rlit), [sx_module](js-surface.rofl.md#sx_module), [sx_ret_field](js-surface.rofl.md#sx_ret_field), [sx_ret_hop](js-surface.rofl.md#sx_ret_hop), [sx_ret_input](js-surface.rofl.md#sx_ret_input), [sx_ret_inst](js-surface.rofl.md#sx_ret_inst), [sx_ret_lit](js-surface.rofl.md#sx_ret_lit), [sx_ret_own](js-surface.rofl.md#sx_ret_own), [sx_ret_param](js-surface.rofl.md#sx_ret_param), [sx_ret_pfield](js-surface.rofl.md#sx_ret_pfield), [sx_ret_self](js-surface.rofl.md#sx_ret_self), [sx_ret_this](js-surface.rofl.md#sx_ret_this)
- from outside these files, in the code:
  - <a id="dreach"></a>`dreach`
  - <a id="eff_reaches"></a>A node F reaches by calling a node G (`eff_reaches(F, G)`)
  - <a id="keyed_upstream"></a>`keyed_upstream`
  - <a id="scope_of"></a>`scope_of`
- from outside these files:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="fn_invoker"></a>`fn_invoker`
  - <a id="host_gives_result"></a>`host_gives_result`
  - <a id="host_makes_array"></a>`host_makes_array`
  - <a id="host_makes_object"></a>`host_makes_object`
  - <a id="host_passes"></a>`host_passes`
  - <a id="host_puts"></a>`host_puts`
  - <a id="host_returns"></a>`host_returns`
  - <a id="this_giver"></a>`this_giver`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
  - <a id="program"></a>`program`
  - <a id="span"></a>`span`
  - <a id="strict"></a>`strict`
- from outside these files, in the type:
  - <a id="access"></a>`access`
  - <a id="binary"></a>`binary`
  - <a id="frozen"></a>`frozen`
- from outside these files, in the value:
  - <a id="ambient"></a>`ambient`
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="async"></a>`async`
  - <a id="awaits"></a>`awaits`
  - <a id="binds"></a>`binds`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="callee"></a>`callee`
  - <a id="class"></a>`class`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="discards"></a>`discards`
  - <a id="enumerates"></a>`enumerates`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="extends"></a>`extends`
  - <a id="finalizes"></a>`finalizes`
  - <a id="generator"></a>`generator`
  - <a id="getter"></a>`getter`
  - <a id="gives"></a>`gives`
  - <a id="has"></a>`has`
  - <a id="hoisted"></a>`hoisted`
  - <a id="iterates"></a>`iterates`
  - <a id="key"></a>`key`
  - <a id="key_expr"></a>`key_expr`
  - <a id="labeled_as"></a>`labeled_as`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="mark"></a>`mark`
  - <a id="member"></a>`member`
  - <a id="member_expr"></a>`member_expr`
  - <a id="module_ref"></a>`module_ref`
  - <a id="namespace"></a>`namespace`
  - <a id="object"></a>`object`
  - <a id="optional"></a>`optional`
  - <a id="param"></a>`param`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="private"></a>`private`
  - <a id="rebinds"></a>`rebinds`
  - <a id="ref"></a>`ref`
  - <a id="regexp"></a>`regexp`
  - <a id="repeats"></a>`repeats`
  - <a id="rest_elems"></a>`rest_elems`
  - <a id="rest_params"></a>`rest_params`
  - <a id="rest_props"></a>`rest_props`
  - <a id="setter"></a>`setter`
  - <a id="spread_args"></a>`spread_args`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="spread_props"></a>`spread_props`
  - <a id="static"></a>`static`
  - <a id="static_block"></a>`static_block`
  - <a id="super"></a>`super`
  - <a id="target"></a>`target`
  - <a id="template"></a>`template`
  - <a id="template_part"></a>`template_part`
  - <a id="this"></a>`this`
  - <a id="throws"></a>`throws`
  - <a id="tries"></a>`tries`
  - <a id="unary"></a>`unary`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| <a id="noun-external_shape"></a>an external shape | a node of one of the kinds `bare`, `node_builtin` (`external_shape`) |
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |
| a member access | a node [`member_node_v`](#member_node_v) holds of |
| a scope | a node [`scope_node`](#scope_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="ident"></a>N reads Name if N [reads](#ident_in) Name in some file.
- <a id="may_be_lit"></a>A node may be the literal V if [`lit_of`](#lit_of)(it, V).
- <a id="may_be_node"></a>A node points to a node N if [`data_of`](#data_of)(it, N).
- <a id="named_decl"></a>A node declares the name Name in File if it [carries its own name](#own_name) Name and File and `around`.
- <a id="scoped_name"></a>Name is declared in a scope in File if some scope [declares](#scope_declares) Name in File.
- <a id="spread_arg"></a>An invocation has a spread at an index I if [`spread_args`](#spread_args)(it, I, something).
- <a id="class_like"></a>A node is a class if [`class`](#class)(it).
- <a id="inst_of"></a>Inst(a class CD) stands for an instance of CD if CD [is a class](#class_like).
- <a id="member_node_v"></a>A node is a member access if [`object_of`](js-structure.rofl.md#object_of)(it, something).
- <a id="static_block_of"></a>A class has the static block SB if [`static_block`](#static_block)(it, SB).
- <a id="corpus_file"></a>File is in the corpus if [`program`](#program)(something, File).
- <a id="module_object"></a>A node is the module object of File if [`program`](#program)(it, File).
- <a id="external_module"></a>A module is an external module if some node [is an external site](#external_site) of it.
- <a id="has_own_ctor"></a>A class has its own constructor if it [has its own constructor](#own_ctor) some method.
- <a id="gen_fn"></a>A [function](js-callgraph.rofl.md#fn_node) is a generator function if [`generator`](#generator)(it).

## 1. Names

> `ident_in` carries the file so a rule can lead with (Name, File), which the
> store indexes; leading with `ast_node(E, identifier, …)` enumerated every
> identifier in the corpus — 39 % of a fixpoint.

`ident_in` has one Name and File for each N.

In the code:

<a id="ident_in"></a>N reads Name in File either:

1. if [`ref`](#ref)(N, Name) and [`at`](#at)(N, File, something);
2. if all of:
   - [`binds`](#binds)(N, Name);
   - [`at`](#at)(N, File, something);
   - unless N is a [function](js-callgraph.rofl.md#fn_node).

`ident` of A and B is read through its rules and never stored.

## 2. What a value is

> A literal is its own value. A bigint's term is its decimal string, so `1n`
> and `"1"` collide here, as `1e21` and its spelling already do. A regexp is
> NOT a literal: it has identity and methods, so it is a node value below.
> `inst`: `via(C, O)`, the O that the call C handed out (section 7). `own_node` is the object an expression
> holds itself, labelled or not, as against one its input holds.

`own_node` of A and B is read through its rules and never stored.

In the flow:

<a id="own_node"></a>`own_node`(E, N) either:

1. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `node`, N);
2. if [`via_node`](#via_node)(E, N).

> kept, so that a rule that knows the object and not the call finds the expressions that hold it by its key

<a id="via_node"></a>`via_node`(E, N) if [`may_be`](js-api-effects.rofl.md#may_be)(E, `inst`, via(something, N)).

> what an expression may be as a literal: its own, and an input's as the input holds them, read where a rule asks
> (`lit_of`) and not copied to every expression that holds the input; `may_be_lit` is the answer to a question

`lit_of` of A and B is read through its rules and never stored.

<a id="lit_of"></a>`lit_of`(E, V) either:

1. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `lit`, V);
2. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S) and [`input_lit`](#input_lit)(S, V).

<a id="has_lit"></a>`has_lit`(E) if [`lit_of`](#lit_of)(E, something).

> the same for an object: `node_of`, `has_node` whether there is one, `may_be_node` the answer. `node_of` is kept,
> not a view: some hundred rules read it, and unfolded in each of them a parameter a helper of every package is
> handed (packages/math of excalidraw: 194 arrays) was joined again in every one (f_node_of_is_kept_not_unfolded)

<a id="node_of"></a>`node_of`(E, N) either:

1. if [`via_node`](#via_node)(E, N);
2. if [`bare_node`](#bare_node)(E, N).

<a id="has_node"></a>`has_node`(E) either:

1. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `node`, something);
2. if [`via_node`](#via_node)(E, something);
3. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S) and [`input_has_node`](#input_has_node)(S).

<a id="input_has_node"></a>`input_has_node`(S) if [`input_node`](#input_node)(S, something).

`may_be`(E, `lit`, V) if [`literal`](#literal)(E, V).

> `undefined` is a value too, the atom `undefined` (the string "undefined" is
> another): the global of that name, `void`, a `let` or `var` with no
> initialiser wherever it is read, a parameter a call leaves out and a call of
> a function that may end without a value (domains/cs/software/code/js/rules/js-surface.rofl), a get that
> may find no entry (section 7c). Where an object lacks a property is not
> here: the layer does not know what an object lacks.

`may_be`(E, N, X) either:

1. if all of:
   - a node E [refers to the free](#free_global) "undefined" in some file;
   - N is `lit`;
   - X is `undefined`;
2. if [`unary`](#unary)(E, "void", something), N is `lit`, and X is `undefined`.

In the code:

<a id="undef_binder"></a>`undef_binder`(D) if all of:
  - D [declares without a value](#bare_binder) some name in some file;
  - [`parent`](#parent)(V, D);
  - unless [`iterates`](#iterates)(something, V, something);
  - unless [`enumerates`](#enumerates)(something, V, something).

In the flow:

`may_be`(E, `lit`, `undefined`) if all of:
  - [`undef_binder`](#undef_binder)(D);
  - a node E [sees](#sees_binder) D;
  - unless [`target`](#target)(D, E);
  - unless [`write_misses`](#write_misses)(D, E).

> A template with no interpolation is a string — `cooked`, which is what it
> evaluates to, not `raw`. No arm for an interpolated one: the kernel builds no
> strings and a partial answer is wrong where silence is right (w_concat_value).

In the code:

<a id="interpolated"></a>T is interpolated if [`template`](#template)(T) and [`nth`](#nth)(T, something, something).

> An object, array, function, class or regexp expression is its own node.
> `may_be_node(E, E)` names the SITE: a literal in a loop makes a new object
> each time round.

In the flow:

`may_be`(E, N, X) either:

1. if [`value_expr`](js-structure.rofl.md#value_expr)(E), N is `node`, and X is E;
2. if [`class`](#class)(E), N is `node`, and X is E;
3. if [`regexp`](#regexp)(E), N is `node`, and X is E.

## 3. A name is what its binder's initialiser is, where the binder is in scope

> `binder` is a declarator whose id is a plain name. Destructuring forms bind
> names too (`binds_name`) but evaluate to a MEMBER of the init, so they are
> not `binder` rows; `scoped_binder` is the union every scope rule ranges over.
> A declarator is a place a `var`, `let`, `const` or `using` declares.

`var_decl_kind` includes `var`, `let`, `const`, `using`, `await_using`.

`var_decl` of A is read through its rules and never stored.

In the code:

<a id="var_decl"></a>`var_decl`(D) if [`var_decl_kind`](#var_decl_kind)(K) and [`decl`](#decl)(D, K).

<a id="declarator_id"></a>`declarator_id`(D, I) either:

1. if [`var_decl`](#var_decl)(D) and [`assign`](#assign)(D, I, something);
2. if [`var_decl`](#var_decl)(D) and [`target`](#target)(D, I).

`binder` has one Name, Init and File for each D.

<a id="binder"></a>D binds Name to a node Init in File if all of:
  - [`var_decl`](#var_decl)(D);
  - [`assign`](#assign)(D, I, Init);
  - [`binds`](#binds)(I, Name);
  - [`at`](#at)(D, File, something).

`scoped_binder` of A and B is read through its rules and never stored.

<a id="scoped_binder"></a>D is scoped in File if D [binds](#binder) some name to some node in File.

Declared as facts:

- <a id="var_decl_kind"></a>`var_decl_kind` — rows in this file

> A declarator with a plain name and NO initialiser (`let r;`, `var r;`, the
> head of a for-of) binds the name and says nothing about a value. It is a
> scope fact all the same: an assignment is scoped through it (section 4), and
> it hides an outer binder of the name in its region.

<a id="bare_binder"></a>D declares without a value Name in File if all of:
  - [`var_decl`](#var_decl)(D);
  - [`target`](#target)(D, I);
  - [`binds`](#binds)(I, Name);
  - [`at`](#at)(D, File, something).

D is scoped in File if D [declares without a value](#bare_binder) some name in File.

> A binder's region: the nearest block for `let`/`const`, the nearest function
> for `var` (function-scoped, hoisted), none at the top of a file. A name is
> resolved where it is READ: from the identifier outward through the scopes
> around it, nearest first, to the first that declares the name (section 3a).
> What it sees there is every binder of the name whose region that scope is,
> less those it reads before their line (the TDZ below); a name no scope
> declares sees the binders at the top of its file.

<a id="binder_region"></a>The region of D is a node R either:

1. if D [is lexical](#lexical_binder) and R [is the nearest scope of](#nearest_s) D;
2. if all of:
   - D [is scoped](#scoped_binder) in some file;
   - R [is nearest to](#nearest_v) D;
   - unless D [is lexical](#lexical_binder).

<a id="binder_at_top"></a>D is at the top if D [is scoped](#scoped_binder) in some file, unless [the region](#binder_region) of D is some node.

<a id="sees_binder"></a>A node sees D if all of:
  - it [finds its name in](#name_scope) Name in File S;
  - [`region_binds`](#region_binds)(S, Name, File, D);
  - unless it [is in the dead zone of](#tdz_at) D.

> the binders of a name in a region, one row a binder: by the name alone a minified file's thousand `e`s each met every other

<a id="region_binds"></a>`region_binds`(S, Name, File, D) if [the region](#binder_region) of D is a node S and D [introduces](#binds_name) Name in File.

> a read of a binder under the name it reads, one row a read: joined by the name, each read of `e` met every `e` of its file

<a id="binder_read"></a>`binder_read`(D, Name, File, E) if a node E [sees](#sees_binder) D and E [reads](#ident_in) Name in File.

A node sees D if all of:
  - D [is at the top](#binder_at_top);
  - D [introduces](#binds_name) Name in File;
  - it [is read at the top of](#top_read) Name and File.

> Scope kinds are only those a declarator can be nearest to AND a fixture
> reaches. `catch_clause`/`switch_case` never are (grammar); a for-of/for-in
> head is a `bare_binder` whose region is the loop; `switch_statement`/
> `static_block` hold no declaration in this corpus. Leaving one out widens a
> region: the safe direction for what a binder SEES, the unsafe one for what it
> HIDES, which is why the loop heads are here.
> the roles' scopes; the program's is the top of the file, which top_read and decl_at_top answer

<a id="scope_node"></a>A node R is a scope either:

1. if [`mark`](#mark)(R, `scope`), unless [`program`](#program)(R, something);
2. if R is a [function](js-callgraph.rofl.md#fn_node).

<a id="lexical_binder"></a>D is lexical if [`decl`](#decl)(D, `let` or `const`).

> The nearest scope around a node, walked up the tree.

`scope_of` in the `code` of R and D holds where R is the nearest ancestor of D along `parent` in the `tree` that `scope_node` in the `code` holds of.

<a id="nearest_s"></a>R is the nearest scope of D if D [is scoped](#scoped_binder) in some file and [`scope_of`](#scope_of)(R, D).

<a id="encloses_s"></a>A [scope](#scope_node) encloses D if D [is scoped](#scoped_binder) in some file and [`inside`](#inside)(it, D).

<a id="closer_s"></a>R is outranked for D if R [encloses](#encloses_s) D, S [is the nearest scope of](#nearest_s) D, and R differs from S.

> Shadowing is a question about a NAME; this is the projection that carries one.

<a id="binds_name"></a>D introduces Name in File either:

1. if D [binds](#binder) Name to some node in File;
2. if D [declares without a value](#bare_binder) Name in File;
3. if [`pat_local`](#pat_local)(D, Name, something, File).

> 3a. THE LOOKUP. A scope declares a name by a binder whose region it is, or
> by a parameter of the function it is. An identifier's name is found in the
> nearest scope around it that declares the name: its ancestors are walked
> up the tree (`ast_within` with the identifier bound is the parent chain, no
> rows), each asked whether it declares the name, and of the scopes that do,
> an outer one is passed over. Matching by name joined every reader of a name
> to every binder of it in the file, `e` a few thousand times over
> (f_all_of_vscode_answers_in_pieces_once_names_are_looked_up_in_their_file).
> A name nothing in its file declares in a scope is not looked up: it is at the top.

<a id="scope_declares"></a>A node S declares Name in File either:

1. if [the region](#binder_region) of D is S and D [introduces](#binds_name) Name in File;
2. if [`param_bound`](#param_bound)(S, Name) and [`at`](#at)(S, File, something);
3. if [`binds`](#binds)(S, "arguments"), [`at`](#at)(S, File, something), and Name is "arguments";
4. if D [declares the name](#named_decl) Name in File and D [is scoped to](#decl_region) S;
5. if S [declares its caught name](#catch_names) Name in File;
6. if all of:
   - [`decl`](#decl)(S, `enum`);
   - [`has`](#has)(S, M);
   - [`key`](#key)(M, Name);
   - [`at`](#at)(S, File, something);
7. if S [carries its own name](#own_name) Name and File and `itself`.

> A function or class declaration declares its name in the scope around it,
> as a binder does; a function or class expression inside itself. A
> declaration with no scope around it is at the top of its file.
> What a declaration names is where it stands: a function or class declaration (hoisted), an enum, a namespace and a
> `declare function` (not hoisted: ambient) name themselves in the scope around; an expression in itself.

<a id="named_here"></a>`named_here`(X) either:

1. if [`hoisted`](#hoisted)(X, something);
2. if [`decl`](#decl)(X, `enum` or `namespace`);
3. if [`bodiless`](js-callgraph.rofl.md#bodiless)(X).

<a id="own_name"></a>A node X carries its own name Name and File and N either:

1. if all of:
   - [`named_here`](#named_here)(X);
   - [`at`](#at)(X, File, something);
   - [`target`](#target)(X, I);
   - [`binds`](#binds)(I, Name);
   - N is `around`;
2. if all of:
   - [`decl`](#decl)(X, `function` or `class`);
   - [`at`](#at)(X, File, something);
   - [`target`](#target)(X, I);
   - [`binds`](#binds)(I, Name);
   - N is `itself`;
   - unless [`named_here`](#named_here)(X).

<a id="decl_region"></a>D is scoped to R if D [declares the name](#named_decl) some name in some file and [`scope_of`](#scope_of)(R, D).

<a id="decl_at_top"></a>D is declared at the top if D [declares the name](#named_decl) some name in some file, unless D [is scoped to](#decl_region) some scope.

A clause

- <a id="catch_local"></a>catches into Name and P if [`decl`](#decl)(P, `catch`), [`binds`](#binds)(P, Name), and [`parent`](#parent)(it, P).
- catches into Name and T if all of:
  - [`decl`](#decl)(P, `catch`);
  - [`parent`](#parent)(it, P);
  - [`pat_in`](#pat_in)(P, something, T);
  - [`binds`](#binds)(T, Name).
- <a id="catch_names"></a>declares its caught name Name in File if it [catches into](#catch_local) Name and some target, and [`at`](#at)(it, File, something).

> which declaration a read of its name sees, found by the same lookup

<a id="sees_decl"></a>A node E sees the declaration D either:

1. if all of:
   - D [declares the name](#named_decl) Name in File;
   - D [is scoped to](#decl_region) S;
   - E [finds its name in](#name_scope) Name in File S;
2. if all of:
   - D [is declared at the top](#decl_at_top);
   - D [declares the name](#named_decl) Name in File;
   - E [is read at the top of](#top_read) Name and File.

<a id="name_cand"></a>A node may find its name in Name in File S if [`read_under`](#read_under)(it, Name, File, S) and S [declares](#scope_declares) Name in File.

> a read with each node around it, walked up from the read: joined by the name, a scope declaring `item` met every `item`

<a id="read_under"></a>`read_under`(E, Name, File, S) if all of:
  - E [reads](#ident_in) Name in File;
  - Name [is declared in a scope](#scoped_name) in File;
  - [`inside`](#inside)(S, E).

<a id="name_outer"></a>A node passes over S if all of:
  - it [may find its name in](#name_cand) Name in File S;
  - it [may find its name in](#name_cand) Name in File S2;
  - [`inside`](#inside)(S, S2).

`name_scope` has one Name, File and S for each E.

<a id="name_scope"></a>A node finds its name in Name in File S if it [may find its name in](#name_cand) Name in File S, unless it [passes over](#name_outer) S.

> 3c. WHAT IS DECLARED AT THE TOP OF A FILE. A name no scope around its
> reading declares is the file's own top-level binding or import, else global.

`top_read` has one Name and File for each E.

<a id="top_read"></a>A node is read at the top of Name and File if it [reads](#ident_in) Name in File, unless it [may find its name in](#name_cand) some name in some file some scope.

<a id="top_declares"></a>Name is declared at the top of File either:

1. if D [is at the top](#binder_at_top) and D [introduces](#binds_name) Name in File;
2. if D [is declared at the top](#decl_at_top) and D [declares the name](#named_decl) Name in File;
3. if Name [imports](#imports_name) some name at some site in File;
4. if Name [imports the namespace](#imports_ns) at some site in File;
5. if Name [imports the default](#imports_default) at some site in File.

<a id="free_global"></a>A node refers to the free Name in File if it [is read at the top of](#top_read) Name and File, unless Name [is declared at the top of](#top_declares) File.

> A WELL-KNOWN SYMBOL is a key of its own kind: `[Symbol.iterator]` and a
> method called `iterator` are two members. The thirteen are the language's.

`well_known_symbol` lists:

| name | key |
|---|---|
| "asyncIterator" | `symbol_async_iterator` |
| "hasInstance" | `symbol_has_instance` |
| "isConcatSpreadable" | `symbol_is_concat_spreadable` |
| "iterator" | `symbol_iterator` |
| "match" | `symbol_match` |
| "matchAll" | `symbol_match_all` |
| "replace" | `symbol_replace` |
| "search" | `symbol_search` |
| "species" | `symbol_species` |
| "split" | `symbol_split` |
| "toPrimitive" | `symbol_to_primitive` |
| "toStringTag" | `symbol_to_string_tag` |
| "unscopables" | `symbol_unscopables` |

<a id="symbol_ref"></a>A node is the well known symbol Key if all of:
  - [`prop_name`](js-structure.rofl.md#prop_name)(it, O, N);
  - a node O [refers to the free](#free_global) "Symbol" in some file;
  - a name N [names the well known symbol](#well_known_symbol) Key.

Declared as facts:

- <a id="well_known_symbol"></a>A name Name names the well known symbol Key — rows in this file

> The TDZ, the one place the LINE matters: a read of a `let`/`const` name
> above its declaration in the same region throws, so the model says nothing
> there. A closure between the use and the region is deferred and keeps its
> value: `const via = () => later; const later = f;` is legal.
> only a read that resolves to the binder's region asks: a read of the name in a nearer scope sees another binder

A node

- <a id="tdz_cand"></a>is a dead zone candidate of D if all of:
  - it [finds its name in](#name_scope) Name in File R;
  - [`region_binds`](#region_binds)(R, Name, File, D);
  - D [is lexical](#lexical_binder);
  - [`at`](#at)(D, something, LD);
  - [`at`](#at)(it, something, LE);
  - LE < LD.
- <a id="tdz_deferred"></a>is deferred for D if all of:
  - it [is a dead zone candidate of](#tdz_cand) D;
  - [the region](#binder_region) of D is a node R;
  - G [is nearest to](#nearest_v) it;
  - [`inside`](#inside)(R, G).
- <a id="tdz_at"></a>is in the dead zone of D if it [is a dead zone candidate of](#tdz_cand) D, unless it [is deferred for](#tdz_deferred) D.

In the flow:

`may_be`(E, VK, V) if all of:
  - [`may_be`](js-api-effects.rofl.md#may_be)(Init, VK, V);
  - D [binds](#binder) Name to a node Init in File;
  - [`binder_read`](#binder_read)(D, Name, File, E);
  - unless [`write_misses`](#write_misses)(D, E).

## 4. ASSIGNMENT: `x = "a"` makes the BINDING `x` names may-be "a" where that

> binding is read: an assignment reaches the readers of the binding its target
> names, found with the machinery section 3 states for a declarator, less the
> reads ORDER below says it cannot reach.
> 
> Only an operator whose result IS the right-hand side counts: `=` and the
> three logical ones (`x ||= v` is x or v, a superset of v). `x += v` is a sum
> and used to be read as v.

In the code:

<a id="assigned"></a>`assigned`(X, L, Name, Src, File) if all of:
  - [`value_write`](js-structure.rofl.md#value_write)(X, L, Src);
  - [`at`](#at)(X, File, something);
  - [`ref`](#ref)(L, Name).

> THE TARGET, decided three ways. (a) a declarator in scope at the target:
> closures, `var` hoisting and top-of-file binders are all `sees_binder`.
> (b) a parameter of the function that owns the target. (c) a read of a
> `let`/`const` above its declaration: it throws, nothing is assigned.

<a id="assign_binder"></a>X is written into D if all of:
  - [`assigned`](#assigned)(X, L, Name, something, File);
  - D [introduces](#binds_name) Name in File;
  - a node L [sees](#sees_binder) D.

In the flow:

<a id="assign_param"></a>X is written into a parameter of F if [`assigned`](#assigned)(X, L, Name, something, something) and F [uses](#param_use) Name at a node L.

In the code:

<a id="assign_dead"></a>X is written in the dead zone if [`assigned`](#assigned)(X, L, something, something, something) and a node L [is in the dead zone of](#tdz_at) some declarator.

In the flow:

<a id="assign_decided"></a>X has a decided target either:

1. if X [is written into](#assign_binder) some declarator;
2. if X [is written into a parameter of](#assign_param) some function;
3. if X [is written in the dead zone](#assign_dead).

`may_be`(E, VK, V) either:

1. if all of:
   - X [is written into](#assign_binder) D;
   - [`assigned`](#assigned)(X, something, Name, Src, File);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Src, VK, V);
   - [`binder_read`](#binder_read)(D, Name, File, E);
   - unless [`write_misses`](#write_misses)(X, E);
2. if all of:
   - X [is written into a parameter of](#assign_param) F;
   - [`assigned`](#assigned)(X, something, Name, Src, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Src, VK, V);
   - F [uses](#param_use) Name at E;
   - unless [`write_misses`](#write_misses)(X, E).

> ORDER, where the binding lives in the function that reads it. A write W of the binding D does not reach a read E
> when (a) E runs before W and nothing runs W again before E: W is on a later line than E (or E is in W's own right
> side) and no loop of that function holds both; or (b) another write A of D, a plain `=` standing as a step of a
> list, comes before the step that holds E, and W is in none of the steps from A's to E's: a list is entered at its
> first step only, so every way from W to E goes through A. A write in another function (a closure, a callee) is
> never cut: it may run between any two steps. The binding is the function's own (a call of the same function makes
> a binding of its own), so another run of the function writes another binding. The declared name itself is no read:
> it stands for the binding whatever is written to it later.

<a id="home_of"></a>`home_of`(N, F) if F [is nearest to](#nearest_v) a node N.

> the binding: a declarator, or a parameter named by its identifier; either is also the write it starts with

`reassigned`(D) either:

1. if some assignment [is written into](#assign_binder) D;
2. if [`param_written`](#param_written)(D, something).

<a id="param_node"></a>`param_node`(F, I, Name, P) either:

1. if all of:
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`param_wrap`](#param_wrap)(F, I, something, P);
   - [`binds`](#binds)(P, Name);
2. if all of:
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`param`](#param)(F, I, P);
   - [`parent`](#parent)(F, P);
   - [`binds`](#binds)(P, Name).

<a id="param_written"></a>`param_written`(P, X) if all of:
  - X [is written into a parameter of](#assign_param) F;
  - [`assigned`](#assigned)(X, something, Name, something, something);
  - [`param_node`](#param_node)(F, something, Name, P).

<a id="read_of"></a>`read_of`(D, E) either:

1. if all of:
   - [`reassigned`](js-callgraph.rofl.md#reassigned)(D);
   - [`binder_read`](#binder_read)(D, something, something, E);
   - unless [`declarator_id`](#declarator_id)(D, E);
2. if all of:
   - [`reassigned`](js-callgraph.rofl.md#reassigned)(D);
   - [`param_node`](#param_node)(F, something, Name, D);
   - F [uses](#param_use) Name at E;
   - E differs from D.

> the function a binding lives in: a parameter's is its own function, a declarator's the nearest around it

<a id="bhome"></a>`bhome`(D, F) either:

1. if all of:
   - [`reassigned`](js-callgraph.rofl.md#reassigned)(D);
   - [`home_of`](#home_of)(D, F);
   - unless [`is_param`](#is_param)(D);
2. if [`reassigned`](js-callgraph.rofl.md#reassigned)(D) and [`param_node`](#param_node)(F, something, something, D).

<a id="is_param"></a>`is_param`(P) if [`param_node`](#param_node)(something, something, something, P).

<a id="own_read"></a>`own_read`(D, E) either:

1. if all of:
   - [`read_of`](#read_of)(D, E);
   - [`bhome`](#bhome)(D, F);
   - [`home_of`](#home_of)(E, F);
   - unless [`in_field_init`](#in_field_init)(E);
2. if all of:
   - [`read_of`](#read_of)(D, E);
   - unless [`bhome`](#bhome)(D, something);
   - unless [`home_of`](#home_of)(E, something);
   - unless [`in_field_init`](#in_field_init)(E).

> a field's initialiser runs when the class is constructed, whatever its line

<a id="in_field_init"></a>`in_field_init`(E) either:

1. if [`field_init`](js-callgraph.rofl.md#field_init)(something, E) in the code;
2. if [`field_init`](js-callgraph.rofl.md#field_init)(something, V) in the code and [`inside`](#inside)(V, E).

<a id="write_of"></a>`write_of`(D, X) either:

1. if X [is written into](#assign_binder) D;
2. if [`cw_binder`](#cw_binder)(X, D);
3. if [`param_written`](#param_written)(D, X).

> a write that makes the new value of the old one, `x += v` and `x++`: what it gives is open

In the code:

<a id="cw_binder"></a>`cw_binder`(X, D) if all of:
  - [`open_write`](js-structure.rofl.md#open_write)(X, L);
  - [`ref`](#ref)(L, Name);
  - [`at`](#at)(X, File, something);
  - D [introduces](#binds_name) Name in File;
  - a node L [sees](#sees_binder) D.

In the flow:

<a id="cw_param"></a>`cw_param`(X, F) if all of:
  - [`open_write`](js-structure.rofl.md#open_write)(X, L);
  - [`ref`](#ref)(L, Name);
  - F [uses](#param_use) Name at a node L.

`reassigned`(D) if [`cw_binder`](#cw_binder)(something, D).

`param_written`(P, X) if all of:
  - [`cw_param`](#cw_param)(X, F);
  - [`open_write`](js-structure.rofl.md#open_write)(X, L);
  - [`ref`](#ref)(L, Name);
  - [`param_node`](#param_node)(F, something, Name, P).

<a id="own_write"></a>`own_write`(D, N) either:

1. if [`reassigned`](js-callgraph.rofl.md#reassigned)(D) and N is D;
2. if [`write_of`](#write_of)(D, N), [`bhome`](#bhome)(D, F), and [`home_of`](#home_of)(N, F);
3. if all of:
   - [`write_of`](#write_of)(D, N);
   - unless [`bhome`](#bhome)(D, something);
   - unless [`home_of`](#home_of)(N, something).

> (a) a write later in the text than the read, with no loop of the function around both

<a id="write_misses"></a>`write_misses`(W, E) either:

1. if all of:
   - [`own_read`](#own_read)(D, E);
   - [`own_write`](#own_write)(D, W);
   - W differs from D;
   - [`at`](#at)(W, something, LW);
   - [`at`](#at)(E, something, LE);
   - LW > LE;
   - unless [`loop_holds`](#loop_holds)(W, E);
2. if all of:
   - [`own_read`](#own_read)(D, E);
   - [`own_write`](#own_write)(D, W);
   - W differs from D;
   - [`inside`](#inside)(W, E);
   - unless [`loop_holds`](#loop_holds)(W, E).

<a id="loop_holds"></a>`loop_holds`(W, E) if all of:
  - [`own_read`](#own_read)(D, E);
  - [`own_write`](#own_write)(D, W);
  - [`inside`](#inside)(L, E);
  - [`repeats`](#repeats)(L, something);
  - [`inside`](#inside)(L, W);
  - [`same_home`](#same_home)(L, E).

<a id="same_home"></a>`same_home`(L, E) either:

1. if [`repeats`](#repeats)(L, something), [`home_of`](#home_of)(L, F), and [`home_of`](#home_of)(E, F);
2. if all of:
   - [`repeats`](#repeats)(L, something);
   - [`inside`](#inside)(L, E);
   - unless [`home_of`](#home_of)(L, something);
   - unless [`home_of`](#home_of)(E, something).

> (b) a step I of a list that writes the binding for certain, the read in a later step J. A write: `x = v`, `x += v`,
> `x++`, `x ||= v` (it writes v or keeps what the operator passes over, below), a pattern that takes x apart. A
> statement that, completing normally, has written it: a list whose step did (a list that completes ran every step:
> a block, a call's arguments), an `if` whose arms each write it or leave, a `try` whose block and handler both do, a
> loop's first part, run once whatever follows, a `switch` with a default whose every case writes before any `break`
> or leaves. A labelled statement, a loop and a switch end early and normally on a `break` or `continue`: they are
> no list here.

<a id="surely_base"></a>`surely_base`(D, Y) either:

1. if [`own_write`](#own_write)(D, Y), Y differs from D, and [`gives`](#gives)(Y, something);
2. if all of:
   - [`own_write`](#own_write)(D, Y);
   - Y differs from D;
   - [`open_write`](js-structure.rofl.md#open_write)(Y, something);
3. if all of:
   - [`own_write`](#own_write)(D, Y);
   - Y differs from D;
   - [`logical`](#logical)(Y, something, something, something);
4. if all of:
   - Y [takes apart on the left](#assign_pat) R the some value;
   - [`pat_in`](#pat_in)(R, something, T);
   - [`own_write`](#own_write)(D, T);
5. if [`passes`](js-fields.rofl.md#passes)(Y, X) in the value and [`surely_base`](#surely_base)(D, X).

<a id="surely"></a>`surely`(D, X) if [`surely_base`](#surely_base)(D, X).

> a call of the one function it can reach, neither async nor a generator, whose body writes the binding in a step of
> its own: the call runs that body before it returns

`surely`(D, C) if all of:
  - [`local_call`](#local_call)(C, G);
  - [`body_writes`](#body_writes)(D, G);
  - [`bhome`](#bhome)(D, F);
  - [`home_of`](#home_of)(C, F).

<a id="body_writes"></a>`body_writes`(D, G) if all of:
  - [`write_of`](#write_of)(D, X);
  - [`gives`](#gives)(X, something);
  - [`home_of`](#home_of)(X, G);
  - [`body`](#body)(G, B);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](#strict)(B);
  - unless [`mark`](#mark)(G, `async`);
  - unless [`mark`](#mark)(G, `generator`);
  - unless [`returns_before`](#returns_before)(B, I).

In the code:

<a id="returns_before"></a>`returns_before`(B, I) if all of:
  - [`body`](#body)(something, B);
  - [`nth`](#nth)(B, I, something);
  - [`nth`](#nth)(B, J, S);
  - J < I;
  - [`holds_return`](#holds_return)(S).

<a id="holds_return"></a>`holds_return`(S) either:

1. if [`exits`](#exits)(S, `return`);
2. if [`exits`](#exits)(X, `return`) and [`inside`](#inside)(S, X).

> the function a call reaches where it is written: `(function () {...})()`, or a function declaration called by its name

<a id="local_call"></a>`local_call`(C, G) either:

1. if [`callee`](#callee)(C, G) and G is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`callee`](#callee)(C, N);
   - [`passes`](js-fields.rofl.md#passes)(N, G) in the value;
   - G is a [function](js-callgraph.rofl.md#fn_node);
3. if all of:
   - [`callee`](#callee)(C, N);
   - N [sees the declaration](#sees_decl) G;
   - [`decl`](#decl)(G, `function`);
   - G [carries its own name](#own_name) Name and File and some where;
   - unless [`name_rebound`](#name_rebound)(G, Name, File).

> a declared name the file writes or declares again (a later declaration wins, a block's own declaration shadows)

<a id="name_rebound"></a>`name_rebound`(G, Name, File) either:

1. if a node G [carries its own name](#own_name) Name and File and some where, and [`assigned`](#assigned)(something, something, Name, something, File);
2. if all of:
   - a node G [carries its own name](#own_name) Name and File and some where;
   - a node G2 [carries its own name](#own_name) Name and File and some where;
   - G2 differs from G.

In the flow:

`surely`(D, P) either:

1. if [`passes`](js-fields.rofl.md#passes)(P, X) in the value and [`surely`](#surely)(D, X);
2. if all of:
   - [`sure_arm`](#sure_arm)(D, P);
   - [`nth`](#nth)(something, something, P);
   - unless [`labeled_as`](#labeled_as)(P, something);
   - unless [`repeats`](#repeats)(P, something);
   - unless [`sw_case`](#sw_case)(P, something);
   - unless [`executes_if`](#executes_if)(P, something, something);
3. if all of:
   - [`both_arms`](#both_arms)(P, C1, C2);
   - [`sure_arm`](#sure_arm)(D, C1);
   - [`sure_arm`](#sure_arm)(D, C2);
   - unless [`labeled_as`](#labeled_as)(P, something);
4. if all of:
   - [`both_arms`](#both_arms)(P, C1, C2);
   - [`sure_arm`](#sure_arm)(D, C1);
   - a node C2 [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
   - unless [`labeled_as`](#labeled_as)(P, something);
5. if all of:
   - [`both_arms`](#both_arms)(P, C1, C2);
   - a node C1 [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
   - [`sure_arm`](#sure_arm)(D, C2);
   - unless [`labeled_as`](#labeled_as)(P, something);
6. if all of:
   - [`tries`](#tries)(P, B);
   - [`executes_if`](#executes_if)(H, B, `thrown`);
   - [`sure_arm`](#sure_arm)(D, B);
   - [`sure_arm`](#sure_arm)(D, H);
   - unless [`labeled_as`](#labeled_as)(P, something);
7. if all of:
   - [`tries`](#tries)(P, B);
   - [`executes_if`](#executes_if)(H, B, `thrown`);
   - [`sure_arm`](#sure_arm)(D, B);
   - a node H [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
   - unless [`labeled_as`](#labeled_as)(P, something);
8. if all of:
   - [`repeats`](#repeats)(P, Body);
   - [`nth`](#nth)(P, 0, X);
   - X differs from Body;
   - [`surely`](#surely)(D, X);
   - unless [`labeled_as`](#labeled_as)(P, something);
9. if all of:
   - [`sw_case`](#sw_case)(P, C);
   - [`executes_if`](#executes_if)(C, something, `unmatched`);
   - [`sw_written`](#sw_written)(D, P);
   - unless [`sw_open`](#sw_open)(D, P);
   - unless [`labeled_as`](#labeled_as)(P, something).

<a id="sure_arm"></a>`sure_arm`(D, C) either:

1. if [`surely`](#surely)(D, C);
2. if all of:
   - [`nth`](#nth)(C, something, T);
   - [`strict`](#strict)(C);
   - [`surely`](#surely)(D, T);
   - unless [`executes_if`](#executes_if)(T, something, something).

<a id="both_arms"></a>`both_arms`(S, C1, C2) if all of:
  - [`executes_if`](#executes_if)(C1, G, `truthy`);
  - [`parent`](#parent)(S, C1);
  - [`executes_if`](#executes_if)(C2, G, `falsy`);
  - [`parent`](#parent)(S, C2);
  - [`parent`](#parent)(S, G);
  - C1 differs from C2.

> the cases of a switch; one covers the binding when a step writes it, or leaves the switch otherwise than by `break`,
> with no `break` in a step before; a case with no step falls into the next

In the code:

<a id="sw_case"></a>`sw_case`(S, C) if [`executes_if`](#executes_if)(C, something, `matches` or `unmatched`) and [`parent`](#parent)(S, C).

<a id="sw_broken"></a>`sw_broken`(C, I) if all of:
  - [`sw_case`](#sw_case)(something, C);
  - [`nth`](#nth)(C, I, something);
  - [`nth`](#nth)(C, J, S);
  - J < I;
  - [`holds_break`](#holds_break)(S).

<a id="holds_break"></a>`holds_break`(S) either:

1. if [`exits`](#exits)(S, `break`);
2. if [`exits`](#exits)(X, `break`) and [`inside`](#inside)(S, X).

In the flow:

<a id="sw_written"></a>`sw_written`(D, S) if all of:
  - [`sw_case`](#sw_case)(S, C);
  - [`nth`](#nth)(C, I, X);
  - [`surely_base`](#surely_base)(D, X);
  - unless [`sw_broken`](#sw_broken)(C, I).

<a id="sw_covers"></a>`sw_covers`(D, C) either:

1. if all of:
   - [`sw_written`](#sw_written)(D, S);
   - [`sw_case`](#sw_case)(S, C);
   - [`nth`](#nth)(C, I, Y);
   - [`surely_base`](#surely_base)(D, Y);
   - unless [`sw_broken`](#sw_broken)(C, I);
2. if all of:
   - [`sw_written`](#sw_written)(D, S);
   - [`sw_case`](#sw_case)(S, C);
   - [`nth`](#nth)(C, I, X);
   - [`exits`](#exits)(X, How);
   - How differs from `break`;
   - unless [`sw_broken`](#sw_broken)(C, I);
3. if all of:
   - [`sw_written`](#sw_written)(D, S);
   - [`sw_case`](#sw_case)(S, C);
   - unless [`nth`](#nth)(C, something, something).

<a id="sw_open"></a>`sw_open`(D, S) if all of:
  - [`sw_written`](#sw_written)(D, S);
  - [`sw_case`](#sw_case)(S, C);
  - unless [`sw_covers`](#sw_covers)(D, C).

<a id="overwrites"></a>`overwrites`(D, X, E, B, I, J) if all of:
  - [`own_read`](#own_read)(D, E);
  - [`surely`](#surely)(D, X);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](#strict)(B);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, J, S);
  - I < J;
  - [`step_in`](js-structure.rofl.md#step_in)(S, E).

`write_misses`(W, E) if all of:
  - [`overwrites`](#overwrites)(D, X, E, something, something, something);
  - [`own_write`](#own_write)(D, W);
  - W differs from X;
  - unless [`inside`](#inside)(X, W);
  - unless [`write_between`](#write_between)(W, X, E).

<a id="write_between"></a>`write_between`(W, X, E) either:

1. if all of:
   - [`overwrites`](#overwrites)(D, X, E, B, I, J);
   - [`own_write`](#own_write)(D, W);
   - [`step_in`](js-structure.rofl.md#step_in)(S, W);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, K, S);
   - I < K;
   - K <= J;
2. if all of:
   - [`overwrites`](#overwrites)(D, X, E, B, I, J);
   - [`own_write`](#own_write)(D, W);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, K, W);
   - I < K;
   - K <= J.

> (a') a write inside a function made after the read: a function expression, an arrow, a method exists only once the
> line that makes it ran, so what it writes cannot reach a read on an earlier line (no loop of the binding's function
> holding both); a function declaration is made before its body runs and is not cut so

<a id="closure_write"></a>`closure_write`(D, W, X) either:

1. if all of:
   - [`write_of`](#write_of)(D, W);
   - [`bhome`](#bhome)(D, F);
   - [`inside`](#inside)(X, W);
   - X is a [function](js-callgraph.rofl.md#fn_node);
   - [`home_of`](#home_of)(X, F);
   - unless [`decl`](#decl)(X, `function`);
2. if all of:
   - [`write_of`](#write_of)(D, W);
   - [`inside`](#inside)(X, W);
   - X is a [function](js-callgraph.rofl.md#fn_node);
   - unless [`bhome`](#bhome)(D, something);
   - unless [`home_of`](#home_of)(X, something);
   - unless [`decl`](#decl)(X, `function`).

`write_misses`(W, E) if all of:
  - [`closure_write`](#closure_write)(D, W, X);
  - [`own_read`](#own_read)(D, E);
  - [`at`](#at)(X, something, LX);
  - [`at`](#at)(E, something, LE);
  - LX > LE;
  - unless [`closure_loop`](#closure_loop)(X, E).

<a id="closure_loop"></a>`closure_loop`(X, E) if all of:
  - [`closure_write`](#closure_write)(D, something, X);
  - [`own_read`](#own_read)(D, E);
  - [`inside`](#inside)(L, E);
  - [`repeats`](#repeats)(L, something);
  - [`inside`](#inside)(L, X);
  - [`same_home`](#same_home)(L, E).

> (d) a read in the handler or the finalizer of a `try`. The block is entered at its first step: where its steps up to
> a plain write of a literal are such writes too, nothing before that write throws, and every way into the handler or
> the finalizer passes it, so no write outside the `try` reaches the read. And a write that is a step of the block,
> with only such writes after it, is never followed by a throw: it does not reach the handler.
> a write of a literal that cannot throw: to a `let` or `var` declared on an earlier line of the same function

In the code:

<a id="quiet_write"></a>`quiet_write`(X) if all of:
  - [`assign`](#assign)(X, L, R);
  - [`gives`](#gives)(X, R);
  - [`literal`](#literal)(R, something);
  - a node L [sees](#sees_binder) a node D;
  - [`decl`](#decl)(D, K);
  - K differs from `const`;
  - [`at`](#at)(D, something, LD);
  - [`at`](#at)(X, something, LA);
  - LD < LA;
  - F [is nearest to](#nearest_v) a node X;
  - F [is nearest to](#nearest_v) D.

In the flow:

<a id="loud_before"></a>`loud_before`(B, I) if all of:
  - [the block](#try_block) of some try is a node B;
  - [`nth`](#nth)(B, I, something);
  - [`nth`](#nth)(B, J, S);
  - J < I;
  - unless [`quiet_write`](#quiet_write)(S).

<a id="loud_after"></a>`loud_after`(B, K) if all of:
  - [the block](#try_block) of some try is a node B;
  - [`nth`](#nth)(B, K, something);
  - [`nth`](#nth)(B, J, S);
  - J > K;
  - unless [`quiet_write`](#quiet_write)(S).

<a id="caught_read"></a>`caught_read`(D, E, T, B, N) either:

1. if all of:
   - [`own_read`](#own_read)(D, E);
   - [`inside`](#inside)(H, E);
   - [`executes_if`](#executes_if)(H, B, `thrown`);
   - [`tries`](#tries)(T, B);
   - N is `handler`;
2. if all of:
   - [`own_read`](#own_read)(D, E);
   - [`inside`](#inside)(Fin, E);
   - [`finalizes`](#finalizes)(Fin, B);
   - [the block](#try_block) of T is B;
   - N is `final`.

<a id="try_first"></a>`try_first`(D, B) if all of:
  - [`surely_base`](#surely_base)(D, X);
  - [`quiet_write`](#quiet_write)(X);
  - [`nth`](#nth)(B, I, X);
  - [the block](#try_block) of some try is a node B;
  - unless [`loud_before`](#loud_before)(B, I).

`write_misses`(W, E) either:

1. if all of:
   - [`caught_read`](#caught_read)(D, E, T, B, something);
   - [`try_first`](#try_first)(D, B);
   - [`own_write`](#own_write)(D, W);
   - unless [`inside`](#inside)(T, W);
2. if all of:
   - [`caught_read`](#caught_read)(D, E, T, B, `handler`);
   - [`own_write`](#own_write)(D, W);
   - [`nth`](#nth)(B, K, W);
   - unless [`loud_after`](#loud_after)(B, K);
   - unless [`try_looped`](#try_looped)(T, E).

> a loop around the try runs the block again: a throw there finds the last turn's write

<a id="try_looped"></a>`try_looped`(T, E) if all of:
  - [`caught_read`](#caught_read)(something, E, T, something, `handler`);
  - [`inside`](#inside)(L, T);
  - [`repeats`](#repeats)(L, something);
  - [`same_home`](#same_home)(L, E).

> (c) a write followed in its own list by a `return`, with no `break` or `continue` between and no `try` around:
> after it the function has returned, so it reaches only the reads of the steps from its own to the return

<a id="returns_after"></a>`returns_after`(W, B, I, K) either:

1. if all of:
   - [`own_write`](#own_write)(D, W);
   - W differs from D;
   - [`step_in`](js-structure.rofl.md#step_in)(S, W);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, S);
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K;
   - unless [`jumps_between`](#jumps_between)(B, I, K);
   - unless [`tried`](#tried)(W);
2. if all of:
   - [`own_write`](#own_write)(D, W);
   - W differs from D;
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, W);
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K;
   - unless [`jumps_between`](#jumps_between)(B, I, K);
   - unless [`tried`](#tried)(W).

<a id="jumps_between"></a>`jumps_between`(B, I, K) if all of:
  - [`returning_list`](#returning_list)(B, I, K);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, M, S);
  - I < M;
  - M < K;
  - [`inside`](#inside)(S, X);
  - [`exits`](#exits)(X, How);
  - How differs from `return`;
  - How differs from `throw`.

<a id="returning_list"></a>`returning_list`(B, I, K) either:

1. if all of:
   - [`own_write`](#own_write)(D, W);
   - W differs from D;
   - [`step_in`](js-structure.rofl.md#step_in)(S, W);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, S);
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K;
2. if all of:
   - [`own_write`](#own_write)(D, W);
   - W differs from D;
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, W);
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K.

<a id="tried"></a>`tried`(W) either:

1. if all of:
   - [`own_write`](#own_write)(something, W);
   - [`inside`](#inside)(Blk, W);
   - [`tries`](#tries)(something, Blk);
2. if all of:
   - [`own_write`](#own_write)(something, W);
   - [`inside`](#inside)(Blk, W);
   - [`finalizes`](#finalizes)(something, Blk).

`write_misses`(W, E) if all of:
  - [`returns_after`](#returns_after)(W, B, I, K);
  - [`own_write`](#own_write)(D, W);
  - [`own_read`](#own_read)(D, E);
  - unless [`ret_reach`](#ret_reach)(W, E).

<a id="ret_reach"></a>`ret_reach`(W, E) if all of:
  - [`returns_after`](#returns_after)(W, B, I, K);
  - [`own_write`](#own_write)(D, W);
  - [`own_read`](#own_read)(D, E);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, J, S);
  - I <= J;
  - J <= K;
  - [`step_in`](js-structure.rofl.md#step_in)(S, E).

> `x ||= v`, `x &&= v`, `x ??= v` write v, or keep the old value where the operator passes over it: the old values it
> keeps are those of its target, filtered as the operator filters its left

<a id="lkeeps"></a>`lkeeps`(X, VK, V) either:

1. if all of:
   - [`logical`](#logical)(X, something, L, something);
   - [`assign`](#assign)(X, L, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(L, VK, V);
   - VK differs from `lit`;
2. if all of:
   - [`logical`](#logical)(X, "||", L, something);
   - [`assign`](#assign)(X, L, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(L, `lit`, V);
   - VK is `lit`;
   - unless [`falsy_lit`](#falsy_lit)(V);
3. if all of:
   - [`logical`](#logical)(X, "&&", L, something);
   - [`assign`](#assign)(X, L, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(L, `lit`, V);
   - [`falsy_lit`](#falsy_lit)(V);
   - VK is `lit`;
4. if all of:
   - [`logical`](#logical)(X, "??", L, something);
   - [`assign`](#assign)(X, L, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(L, `lit`, V);
   - V differs from `null`;
   - V differs from `undefined`;
   - VK is `lit`.

`may_be`(E, VK, V) either:

1. if all of:
   - [`lkeeps`](#lkeeps)(X, VK, V);
   - X [is written into](#assign_binder) D;
   - [`binder_read`](#binder_read)(D, something, something, E);
   - unless [`write_misses`](#write_misses)(X, E);
2. if all of:
   - [`lkeeps`](#lkeeps)(X, VK, V);
   - X [is written into a parameter of](#assign_param) F;
   - [`assigned`](#assigned)(X, something, Name, something, something);
   - F [uses](#param_use) Name at E;
   - unless [`write_misses`](#write_misses)(X, E).

> THE SAME ORDER ON THE MEMBERS OF AN OBJECT ONE BINDING HOLDS. `const o = { k: 'a' }` (or `[...]`) in a function,
> never written again and used only as `o.k` (read, written, deleted; never handed on, called a method of, or read
> whole): no other name, call or method reaches that object, so its members are written only by `o.k = v` in that
> function, and each call of the function makes a new one. A read `o.k` then misses what such a write puts at k when
> the write is on a later line (no loop around both), and what the literal or an earlier write put there when a plain
> `o.k = v` stands as a step of a list before the step that holds the read. A literal with a getter, setter or
> `__proto__` is not so held: a write may run code or not land.

In the code:

<a id="mx_key"></a>`mx_key`(N, Key) either:

1. if [`object_of`](js-structure.rofl.md#object_of)(N, something) and [`prop_name`](js-structure.rofl.md#prop_name)(N, something, Key);
2. if [`computed_key`](#computed_key)(N, P), [`literal`](#literal)(P, Key), and `int` is type_of(Key);
3. if all of:
   - [`computed_key`](#computed_key)(N, P);
   - [`literal`](#literal)(P, Key);
   - `string` is type_of(Key);
   - unless [`key_index`](js-structure.rofl.md#key_index)(Key, something);
4. if all of:
   - [`computed_key`](#computed_key)(N, P);
   - [`literal`](#literal)(P, S);
   - [`key_index`](js-structure.rofl.md#key_index)(S, Key);
5. if all of:
   - [`computed_key`](#computed_key)(N, P);
   - [`literal`](#literal)(P, X);
   - [`key_word`](js-structure.rofl.md#key_word)(X, Key);
6. if [`computed_key`](#computed_key)(N, P) and [`neg_key`](#neg_key)(P, Key).

> `o[-1]` is the key -1, and `o[-0]` the key 0

<a id="neg_key"></a>`neg_key`(P, V) if [`unary`](#unary)(P, "-", X), [`literal`](#literal)(X, U), `int` is type_of(U), and V is 0 - U.

<a id="mx_held"></a>`mx_held`(D, Obj) either:

1. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`obj_lit`](#obj_lit)(Obj);
   - unless [`mx_loose`](#mx_loose)(D, Obj);
2. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`array`](#array)(Obj);
   - unless [`mx_loose`](#mx_loose)(D, Obj).

<a id="mx_loose"></a>`mx_loose`(D, Obj) either:

1. if D [binds](#binder) some name to a node Obj in some file and some assignment [is written into](#assign_binder) D;
2. if D [binds](#binder) some name to a node Obj in some file and [`cw_binder`](#cw_binder)(something, D);
3. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`binder_read`](#binder_read)(D, something, something, E);
   - unless [`declarator_id`](#declarator_id)(D, E);
   - unless [`object_of`](js-structure.rofl.md#object_of)(something, E);
4. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`binder_read`](#binder_read)(D, something, something, E);
   - [`object_of`](js-structure.rofl.md#object_of)(M, E);
   - [`callee`](#callee)(something, M);
5. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`has`](#has)(Obj, Q);
   - [`getter`](#getter)(Q, Q);
6. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`has`](#has)(Obj, Q);
   - [`setter`](#setter)(Q, Q);
7. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`has`](#has)(Obj, Q);
   - a node Q [spells](js-structure.rofl.md#key_name) "__proto__".

> a read of o.k and a write of o.k in o's own function

In the flow:

<a id="mx_read"></a>`mx_read`(N, D, Key) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`binder_read`](#binder_read)(D, something, something, O);
  - [`mx_held`](#mx_held)(D, something);
  - [`mx_key`](#mx_key)(N, Key);
  - [`bhome_any`](#bhome_any)(D, F);
  - [`home_of`](#home_of)(N, F);
  - unless [`written_target`](#written_target)(N).

<a id="mx_write"></a>`mx_write`(X, D, Key, V) if all of:
  - [`assign`](#assign)(X, L, V);
  - [`gives`](#gives)(X, V);
  - [`object_of`](js-structure.rofl.md#object_of)(L, O);
  - [`binder_read`](#binder_read)(D, something, something, O);
  - [`mx_held`](#mx_held)(D, something);
  - [`mx_key`](#mx_key)(L, Key);
  - [`bhome_any`](#bhome_any)(D, F);
  - [`home_of`](#home_of)(X, F).

<a id="bhome_any"></a>`bhome_any`(D, F) if [`mx_held`](#mx_held)(D, something) and [`home_of`](#home_of)(D, F).

> a later write

<a id="mem_misses"></a>`mem_misses`(V, N) either:

1. if all of:
   - [`mx_read`](#mx_read)(N, D, Key);
   - [`mx_write`](#mx_write)(W, D, Key, V);
   - [`at`](#at)(W, something, LW);
   - [`at`](#at)(N, something, LN);
   - LW > LN;
   - unless [`mx_loop`](#mx_loop)(W, N);
2. if all of:
   - [`mx_read`](#mx_read)(N, D, Key);
   - [`mx_write`](#mx_write)(W, D, Key, V);
   - [`inside`](#inside)(W, N);
   - unless [`mx_loop`](#mx_loop)(W, N).

<a id="mx_loop"></a>`mx_loop`(W, N) if all of:
  - [`mx_read`](#mx_read)(N, D, Key);
  - [`mx_write`](#mx_write)(W, D, Key, something);
  - [`inside`](#inside)(L, N);
  - [`repeats`](#repeats)(L, something);
  - [`inside`](#inside)(L, W);
  - [`same_home`](#same_home)(L, N).

> an earlier write overwritten: a plain write of a key it names as written, a step before the read's

<a id="mx_over"></a>`mx_over`(D, Key, X, N, B, I, J) if all of:
  - [`mx_read`](#mx_read)(N, D, Key);
  - [`mx_sure`](#mx_sure)(X, D, Key);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](#strict)(B);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, J, S);
  - I < J;
  - [`step_in`](js-structure.rofl.md#step_in)(S, N).

> a plain write at a key named as written (`o.k`, `o['1']`), or its `delete`; after a write the member is set

<a id="mx_sure"></a>`mx_sure`(X, D, Key) either:

1. if [`mx_write`](#mx_write)(X, D, Key, something);
2. if all of:
   - [`un_op`](#un_op)(X, "delete", L);
   - [`object_of`](js-structure.rofl.md#object_of)(L, O);
   - [`binder_read`](#binder_read)(D, something, something, O);
   - [`mx_held`](#mx_held)(D, something);
   - [`mx_key`](#mx_key)(L, Key);
   - [`bhome_any`](#bhome_any)(D, F);
   - [`home_of`](#home_of)(X, F).

<a id="mx_set"></a>`mx_set`(N) if [`mx_over`](#mx_over)(something, something, X, N, something, something, something) and [`mx_write`](#mx_write)(X, something, something, something).

`may_be`(N, `lit`, `undefined`) if [`mx_over`](#mx_over)(something, something, X, N, something, something, something) and [`un_op`](#un_op)(X, "delete", something).

`mem_misses`(V, N) either:

1. if all of:
   - [`mx_over`](#mx_over)(D, Key, something, N, something, something, something);
   - [`mx_held`](#mx_held)(D, Obj);
   - [`obj_prop`](#obj_prop)(Obj, P, V);
   - a node P [spells](js-structure.rofl.md#key_name) Key;
2. if all of:
   - [`mx_over`](#mx_over)(D, Key, something, N, something, something, something);
   - [`mx_held`](#mx_held)(D, Obj);
   - [`array`](#array)(Obj);
   - [`nth`](#nth)(Obj, Key, V);
   - [`parent`](#parent)(Obj, V);
   - unless [`spread_elems`](#spread_elems)(Obj, something, something);
3. if all of:
   - [`mx_over`](#mx_over)(D, Key, X, N, B, I, J);
   - [`mx_write`](#mx_write)(W, D, Key, V);
   - W differs from X;
   - unless [`inside`](#inside)(X, W);
   - unless [`mx_between`](#mx_between)(W, B, I, J).

<a id="mx_between"></a>`mx_between`(W, B, I, J) if all of:
  - [`mx_over`](#mx_over)(D, Key, something, something, B, I, J);
  - [`mx_write`](#mx_write)(W, D, Key, something);
  - [`step_in`](js-structure.rofl.md#step_in)(S, W);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, K, S);
  - I < K;
  - K <= J.

> A NAME `with` OR A DIRECT `eval` MAY WRITE: a read inside `with (o)` may be a member of o, and a binding whose
> region holds an `eval(...)` may be written by the string it runs. Neither is followed: the read is open.

In the code:

<a id="in_with"></a>`in_with`(E) if [`rebinds`](#rebinds)(S, something) and [`inside`](#inside)(S, E).

In the flow:

`may_be`(E, `open`, `open`) if [`in_with`](#in_with)(E) and E [reads](#ident_in) some name in some file.

<a id="evals_in"></a>`evals_in`(R) if all of:
  - [`callee`](#callee)(C, N);
  - a node N [refers to the free](#free_global) "eval" in some file;
  - [`inside`](#inside)(R, C).

`may_be`(E, X, Y) either:

1. if all of:
   - [the region](#binder_region) of D is a node R;
   - [`evals_in`](#evals_in)(R);
   - [`binder_read`](#binder_read)(D, something, something, E);
   - X is `open`;
   - Y is `open`;
2. if all of:
   - a node N [refers to the free](#free_global) "eval" in File;
   - [`callee`](#callee)(something, N);
   - D [introduces](#binds_name) some name in File;
   - D [is at the top](#binder_at_top);
   - [`binder_read`](#binder_read)(D, something, File, E);
   - X is `open`;
   - Y is `open`.

> A LOOP HEAD THAT TAKES A PATTERN APART ONTO NAMES ALREADY DECLARED, `for ([k, v] of xs)`: each name is written
> each turn with what the model does not follow (open), or its default

In the code:

<a id="head_pat"></a>`head_pat`(R) either:

1. if all of:
   - [`iterates`](#iterates)(S, R, something);
   - [`for_of`](js-structure.rofl.md#for_of)(S);
   - a pattern R [places](#pat_place) some target;
2. if [`enumerates`](#enumerates)(something, R, something) and a pattern R [places](#pat_place) some target.

In the flow:

<a id="head_pat_name"></a>`head_pat_name`(L) either:

1. if [`head_pat`](#head_pat)(R), [`pat_in`](#pat_in)(R, something, L), and [`ref`](#ref)(L, something);
2. if all of:
   - [`head_pat`](#head_pat)(R);
   - [`pat_in`](#pat_in)(R, something, W);
   - [`assign`](#assign)(W, L, something);
   - [`ref`](#ref)(L, something).

`may_be`(U, N, E) either:

1. if all of:
   - [`head_pat_name`](#head_pat_name)(L);
   - a node L [sees](#sees_binder) D;
   - [`binder_read`](#binder_read)(D, something, something, U);
   - N is `open`;
   - E is `open`;
2. if all of:
   - [`head_pat_name`](#head_pat_name)(L);
   - [`assign`](#assign)(something, L, Init);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Init, N, E);
   - a node L [sees](#sees_binder) D;
   - [`binder_read`](#binder_read)(D, something, something, U).

> `arguments[i] = v` in a sloppy function writes the parameter at i, and so may anything `arguments` is handed to:
> unless every use of `arguments` is a member read (`arguments.length`, `arguments[i]`), the reads are open there

<a id="arguments_written"></a>`arguments_written`(F) if a node E [finds its name in](#name_scope) "arguments" in some file F, unless [`args_member_read`](#args_member_read)(E).

<a id="args_member_read"></a>`args_member_read`(E) if all of:
  - a node E [finds its name in](#name_scope) "arguments" in some file some scope;
  - [`object_of`](js-structure.rofl.md#object_of)(M, E);
  - unless [`written_target`](#written_target)(M);
  - unless [`compound_write`](js-structure.rofl.md#compound_write)(something, M);
  - unless [`open_write`](js-structure.rofl.md#open_write)(something, M).

`may_be`(U, `open`, `open`) if all of:
  - [`arguments_written`](#arguments_written)(F);
  - F [takes](#param_of) Name at some index;
  - F [uses](#param_use) Name at a node U.

> A LOOP HEAD THAT NAMES A BINDING ALREADY DECLARED, `for (p of xs)`, `for (k in o)`, writes it each turn: the reads
> of that binding take the elements, or the keys, and what the model does not keep of them is open.

<a id="head_writes"></a>`head_writes`(S, T, D, X) either:

1. if all of:
   - [`iterates`](#iterates)(S, T, X);
   - [`for_of`](js-structure.rofl.md#for_of)(S);
   - [`ref`](#ref)(T, something);
   - a node T [sees](#sees_binder) D;
2. if all of:
   - [`enumerates`](#enumerates)(S, T, X);
   - [`ref`](#ref)(T, something);
   - a node T [sees](#sees_binder) D.

`may_be`(U, VK, V) either:

1. if all of:
   - [`head_writes`](#head_writes)(S, T, D, X);
   - [`for_of`](js-structure.rofl.md#for_of)(S);
   - a node X [has an element](#iter_elem) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, V);
   - [`binder_read`](#binder_read)(D, something, something, U);
2. if all of:
   - [`head_writes`](#head_writes)(S, T, D, X);
   - [`enumerates`](#enumerates)(S, something, something);
   - [`node_of`](#node_of)(X, O);
   - [the member](#member_value) V of a node O holds some node;
   - `string` is type_of(V);
   - [`binder_read`](#binder_read)(D, something, something, U);
   - VK is `lit`;
3. if all of:
   - [`head_writes`](#head_writes)(something, something, D, X);
   - [`opaque`](#opaque)(X);
   - [`binder_read`](#binder_read)(D, something, something, U);
   - VK is `open`;
   - V is `open`;
4. if all of:
   - [`head_writes`](#head_writes)(something, something, D, X);
   - [`has_open`](#has_open)(X);
   - [`binder_read`](#binder_read)(D, something, something, U);
   - VK is `open`;
   - V is `open`.

> A TARGET NO DECLARATOR OR PARAMETER OWNS — a function or class name, a
> catch parameter, an import, an implicit global — is still a name found by
> the same lookup: it reaches the reads that find the scope it finds, or, at
> the top of the file, the reads at the top. `assign_unscoped` is the queue.

<a id="assign_unscoped"></a>X has no decided target if [`assigned`](#assigned)(X, something, something, something, something), unless X [has a decided target](#assign_decided).

<a id="assign_reaches_unscoped"></a>A node E may hold by name alone what node a Src Src either:

1. if all of:
   - X [has no decided target](#assign_unscoped);
   - [`assigned`](#assigned)(X, L, Name, Src, File);
   - a node L [finds its name in](#name_scope) Name in File S;
   - E [finds its name in](#name_scope) Name in File S;
2. if all of:
   - X [has no decided target](#assign_unscoped);
   - [`assigned`](#assigned)(X, L, Name, Src, File);
   - a node L [is read at the top of](#top_read) Name and File;
   - E [is read at the top of](#top_read) Name and File.

`may_be`(E, VK, V) if a node E [may hold by name alone](#assign_reaches_unscoped) what node a Src Src and [`may_be`](js-api-effects.rofl.md#may_be)(Src, VK, V).

> A parenthesis, a TS cast, a non-null assertion, `satisfies` and an instantiation
> change nothing about the value (`passes`); the call graph lists them as shapes and
> this layer does not.

`may_be`(E, VK, V) if [`passes`](js-fields.rofl.md#passes)(E, X) in the value and [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V).

## 5. WHICH PROTOTYPE A VALUE HAS — from the KIND of a receiver written in

> place, and through the value layer for one reached by a binder. A template
> literal is in neither value table, so only the kind arm reaches it.
> `builtin_prototype` names the prototypes whose methods live in a library
> this model has not got; `object` and `function` are deliberately absent
> (`member_value` and the language answer those).

`kind_proto` has one P for each E.

<a id="kind_proto"></a>`kind_proto`(E, N) either:

1. if [`array`](#array)(E) and N is `array`;
2. if [`rest_params`](#rest_params)(something, something, E) and N is `array`;
3. if all of:
   - [`host_src`](#host_src)(E, What, something);
   - [`host_makes_array`](#host_makes_array)(What);
   - N is `array`;
4. if [`obj_lit`](#obj_lit)(E) and N is `object`;
5. if E is a [function](js-callgraph.rofl.md#fn_node) and N is `function`;
6. if [`class`](#class)(E) and N is `function`, unless E is a [function](js-callgraph.rofl.md#fn_node);
7. if [`regexp`](#regexp)(E) and N is `regexp`;
8. if all of:
   - [`literal`](#literal)(E, V);
   - `string` is type_of(V);
   - N is `string`;
   - unless [`template_part`](#template_part)(something, something, E);
9. if [`template`](#template)(E) and N is `string`;
10. if [`literal`](#literal)(E, V), `int` is type_of(V), and N is `number`;
11. if [`literal`](#literal)(E, float(something)) and N is `number`;
12. if [`literal`](#literal)(E, bigint(something)) and N is `bigint`;
13. if [`literal`](#literal)(E, `true` or `false`) and N is `boolean`.

<a id="prototype_of"></a>The prototype of a node E is P either:

1. if [`kind_proto`](#kind_proto)(E, P);
2. if [`node_of`](#node_of)(E, N) and [`kind_proto`](#kind_proto)(N, P);
3. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S) and [`input_proto`](#input_proto)(S, P).

<a id="input_proto"></a>`input_proto`(S, P) if [`input_data`](#input_data)(S, N) and [`kind_proto`](#kind_proto)(N, P).

`builtin_prototype` includes `array`, `string`, `number`, `boolean`, `regexp`, `bigint`, `promise`, `map`, `set`, `weakmap`, `weakset`.

Declared as facts:

- <a id="builtin_prototype"></a>A name P is a builtin prototype — rows in this file

> A promise has no node to be: it is made by calling an async function, by
> `new Promise`, by a static of `Promise`, and by `then`, `catch` or `finally`
> on a promise, and a name bound to one is one.

The prototype of a node C is Y either:

1. if all of:
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [is async](js-controlflow.rofl.md#async_body);
   - Y is `promise`;
2. if C [is an import site](js-modules.rofl.md#import_site) of `dynamic_import` and Y is `promise`;
3. if all of:
   - [`construct`](#construct)(C);
   - [`callee`](#callee)(C, G);
   - a node G [refers to the free](#free_global) "Promise" in some file;
   - Y is `promise`;
4. if all of:
   - [`callee`](#callee)(C, N);
   - [`object_of`](js-structure.rofl.md#object_of)(N, G);
   - a node G [refers to the free](#free_global) "Promise" in some file;
   - Y is `promise`;
5. if all of:
   - [`callee`](#callee)(C, N);
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
   - [the prototype](#prototype_of) of a node O is `promise`;
   - N [selects](#selects) Key;
   - `promise` [has the member](#lib_member) Key since some release;
   - Y is `promise`;
6. if all of:
   - D [binds](#binder) some name to a node Init in some file;
   - [the prototype](#prototype_of) of Init is `promise`;
   - C [sees](#sees_binder) D;
   - Y is `promise`.

Declared as facts:

- <a id="lib_member"></a>A prototype P has the member Key since a release Rel — rows from domains/cs/software/code/js/facts/js-lib-surface.rofl

## 6. DESTRUCTURING — a name bound from a PATTERN. `{ pulled: taken }` binds

> `taken` to member `pulled` of the init; shorthand and rename are one case
> (key for the member, value for the local). An array pattern binds by
> POSITION over the raw array, so `[, second]` keeps index 1.
> Every member of a pattern is the target T under the pattern P it sits in, at any depth, found from its root R: a
> declarator's pattern, a parameter, a catch parameter or the left of `=`. `{ a: { b }, [k]: c, d = 1 } = o` and
> `[x, , y = 2] = arr` alike. A member on the left of `=` (`({ a: o.x } = src)`) is a write of that member, not a
> target of the pattern: it is no step.

In the code:

<a id="pat_in"></a>`pat_in`(R, N, T) either:

1. if [`declarator_id`](#declarator_id)(something, R), [`pat_step`](#pat_step)(R, T), and N is R;
2. if [`param`](#param)(something, something, R), [`pat_step`](#pat_step)(R, T), and N is R;
3. if [`decl`](#decl)(R, `catch`), [`pat_step`](#pat_step)(R, T), and N is R;
4. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the some value;
   - [`pat_step`](#pat_step)(R, T);
   - N is R;
5. if [`head_pat`](#head_pat)(R), [`pat_step`](#pat_step)(R, T), and N is R;
6. if [`pat_in`](#pat_in)(R, something, N) and [`pat_step`](#pat_step)(N, T).

<a id="pat_place"></a>A pattern P places a target T either:

1. if [`pattern_prop`](#pattern_prop)(P, something, T);
2. if [`pattern_elem`](#pattern_elem)(P, something, T);
3. if [`rest_at`](#rest_at)(P, T).

<a id="pat_step"></a>`pat_step`(P, T) either:

1. if a pattern P [places](#pat_place) a target T, unless T [is a member read](js-callgraph.rofl.md#member_kind_expr);
2. if [`pat_computed`](#pat_computed)(P, T, something).

> `({ p } = o)`, `[q] = arr`: the pattern on the left of an assignment, and the value it takes apart

<a id="assign_pat"></a>X takes apart on the left R the Src either:

1. if [`value_write`](js-structure.rofl.md#value_write)(X, R, Src) and R [places](#pat_place) some target;
2. if all of:
   - [`value_write`](js-structure.rofl.md#value_write)(X, R, Src);
   - [`pat_computed`](#pat_computed)(R, something, something);
   - unless R [places](#pat_place) some target.

<a id="pat_computed"></a>`pat_computed`(P, T, E) either:

1. if all of:
   - [`key_expr`](#key_expr)(Q, E);
   - [`parent`](#parent)(P, Q);
   - [`parent`](#parent)(Q, T);
   - T differs from E;
2. if all of:
   - [`key_expr`](#key_expr)(Q, E);
   - [`parent`](#parent)(P, Q);
   - [`parent`](#parent)(Q, W);
   - [`assign`](#assign)(W, T, something);
   - [`parent`](#parent)(W, T).

> A destructuring is value resolution: `const { readFile: rf } = fs` is `rf = fs.readFile`. The target T is a member of
> the pattern, read like `fs.readFile` (object_of, prop_name, computed_key in domains/cs/software/code/js/rules/js-structure.rofl); the pattern
> holds the value it takes apart, a declarator's init or the argument of its call.

In the flow:

`may_be`(R, E, N) either:

1. if all of:
   - [`declarator_id`](#declarator_id)(D, R);
   - [`pat_in`](#pat_in)(R, something, something);
   - D [takes its value from](#decl_value) a node Init;
   - [`own_node`](#own_node)(Init, N);
   - E is `node`;
2. if all of:
   - [`declarator_id`](#declarator_id)(D, R);
   - [`pat_in`](#pat_in)(R, something, something);
   - D [takes its value from](#decl_value) a node Init;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Init, `input`, N);
   - E is `input`;
3. if all of:
   - [`input_param`](#input_param)(N, F, I);
   - [`param`](#param)(F, I, R);
   - [`pat_in`](#pat_in)(R, something, something);
   - E is `input`;
4. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the Src;
   - [`own_node`](#own_node)(Src, N);
   - E is `node`;
5. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the Src;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Src, `input`, N);
   - E is `input`.

<a id="pat_arr"></a>`pat_arr`(T, I, X) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - [`pat_in`](#pat_in)(something, P, T);
  - [`bare_data`](#bare_data)(P, X).

> an array a call hands out is read through the call's label, its inputs mapped to the call's arguments

<a id="key_wanted"></a>`key_wanted`(P, I) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - [`pat_in`](#pat_in)(something, P, T);
  - [`may_be`](js-api-effects.rofl.md#may_be)(P, `inst`, via(something, something)).

`may_be`(T, VK, X) either:

1. if all of:
   - [`pattern_elem`](#pattern_elem)(P, I, T);
   - [`pat_in`](#pat_in)(something, P, T);
   - [`key_on`](#key_on)(P, I, VK, X);
2. if all of:
   - [`pat_arr`](#pat_arr)(T, I, Y);
   - [`array_elem`](#array_elem)(Y, I, V);
   - [`own_node`](#own_node)(V, X);
   - VK is `node`;
3. if all of:
   - [`pat_arr`](#pat_arr)(T, I, Y);
   - [`array_elem`](#array_elem)(Y, I, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, X);
   - VK is `input`;
4. if all of:
   - [`pat_arr`](#pat_arr)(T, I, Y);
   - [`array_elem`](#array_elem)(Y, I, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `lit`, X);
   - VK is `lit`;
5. if [`pat_arr`](#pat_arr)(T, something, Y) and [`elem_value`](#elem_value)(Y, VK, X).

> an array pattern over what is not an array literal walks an iterator (a generator, a Set, a string) the model does
> not follow, and a computed key names a member it may not know: such targets are open

`may_be`(T, N, E) either:

1. if all of:
   - [`pattern_elem`](#pattern_elem)(P, something, T);
   - [`pat_in`](#pat_in)(R, something, T);
   - [`pat_src`](#pat_src)(R, Src);
   - N is `open`;
   - E is `open`;
   - unless [`array`](#array)(Src);
2. if [`pat_computed`](#pat_computed)(something, T, something), N is `open`, and E is `open`.

> the default of a target is a conditional source of it

`may_be`(T, VK, V) if all of:
  - [`pat_in`](#pat_in)(something, something, T);
  - [`assign`](#assign)(something, T, Init);
  - [`may_be`](js-api-effects.rofl.md#may_be)(Init, VK, V).

> a name a declarator's pattern binds, and the target that binds it

In the code:

<a id="pat_local"></a>`pat_local`(D, Local, T, File) if all of:
  - [`declarator_id`](#declarator_id)(D, R);
  - [`pat_in`](#pat_in)(R, something, T);
  - [`binds`](#binds)(T, Local);
  - [`at`](#at)(D, File, something).

D is scoped in File if [`pat_local`](#pat_local)(D, something, something, File).

> a name the left of `=` writes through its pattern is assigned the target, as `p = o.p` assigns `o.p`

`assigned`(T, T, Name, T, File) if all of:
  - some assignment [takes apart on the left](#assign_pat) R the some value;
  - [`pat_in`](#pat_in)(R, something, T);
  - [`ref`](#ref)(T, Name);
  - [`at`](#at)(T, File, something).

> `[p = d] = o`: the name inside a default is assigned the element, or the default where the element is undefined

`assigned`(W, L, Name, W, File) if all of:
  - some assignment [takes apart on the left](#assign_pat) R the some value;
  - [`pat_in`](#pat_in)(R, something, W);
  - [`assign`](#assign)(W, L, something);
  - [`ref`](#ref)(L, Name);
  - [`at`](#at)(W, File, something).

In the flow:

`may_be`(W, VK, V) either:

1. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the some value;
   - [`pat_in`](#pat_in)(R, something, W);
   - [`assign`](#assign)(W, L, Init);
   - [`ref`](#ref)(L, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Init, VK, V);
2. if all of:
   - [`pat_local`](#pat_local)(D, Local, T, File);
   - [`may_be`](js-api-effects.rofl.md#may_be)(T, VK, V);
   - [`binder_read`](#binder_read)(D, Local, File, W).

> What a declarator's pattern takes apart: its initialiser, or at the head of
> a for-of each element the loop walks (section 14).

<a id="decl_value"></a>D takes its value from a node X if [`var_decl`](#var_decl)(D) and [`assign`](#assign)(D, something, X).

In the code:

<a id="destructures_at"></a>D destructures Local at Index in File if all of:
  - [`declarator_id`](#declarator_id)(D, R);
  - [`pattern_elem`](#pattern_elem)(R, Index, T);
  - [`binds`](#binds)(T, Local);
  - [`at`](#at)(D, File, something).

In the flow:

<a id="array_elem"></a>`array_elem`(Y, I, E) either:

1. if [`array`](#array)(Y), [`nth`](#nth)(Y, I, E), and [`parent`](#parent)(Y, E);
2. if [`spread_elems`](#spread_elems)(Y, I, E).

> the element of the array an expression holds, read where a rule asks: both readers know the expression

`elem_at` of X, I and E is read through its rules and never stored.

<a id="elem_at"></a>The element I of a node X is a node E if [`data_of`](#data_of)(X, Y) and [`array_elem`](#array_elem)(Y, I, E).

> `list[0]`: a read by an index the layer knows is the element at that index

`may_be`(N, VK, V) if all of:
  - [`member_cp`](#member_cp)(N, X, I);
  - [`array_elem`](#array_elem)(X, I, E);
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, V);
  - unless [`mem_misses`](#mem_misses)(E, N).

> WHAT A HOST MEMBER RETURNS OF ITS RECEIVER (domains/cs/software/code/js/facts/js-host.rofl `host_returns`): one of its
> elements (`find`, `at`, `pop`), or a new array of them whose places the layer does not keep (`filter`, `slice`,
> `concat`, `Array.from`, `[...xs]`), or of an object's values or keys (`Object.values`, `Object.keys`). An
> element of such an array is read at any index, walked by for-of, handed to a callback.

<a id="host_call_on"></a>`host_call_on`(C, O, Key, R) either:

1. if all of:
   - a call C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
   - [the callee](js-callgraph.rofl.md#callee_of) of C is a node M;
   - [`object_of`](js-structure.rofl.md#object_of)(M, R);
2. if all of:
   - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
   - [`object_of`](js-structure.rofl.md#object_of)(M, G);
   - a node G [refers to the free](#free_global) O in some file;
   - O [is a global](#lib_global) since some release with some form;
   - M [selects](#selects) Key;
   - C [passes](#arg_at) R at 0.

<a id="host_src"></a>`host_src`(C, What, R) if [`host_call_on`](#host_call_on)(C, O, Key, R) and [`host_returns`](#host_returns)(O, Key, What).

<a id="elem_any"></a>`elem_any`(X, E) either:

1. if [`array_elem`](#array_elem)(X, something, E);
2. if [`elem_somewhere`](#elem_somewhere)(X, E).

<a id="host_on"></a>`host_on`(C, What, X) if [`host_src`](#host_src)(C, What, R) and [`data_of`](#data_of)(R, X).

`may_be`(C, VK, V) either:

1. if [`host_on`](#host_on)(C, `element`, X) and [`any_value`](#any_value)(X, VK, V);
2. if [`host_src`](#host_src)(C, `element`, something), VK is `lit`, and V is `undefined`;
3. if all of:
   - [`host_src`](#host_src)(C, What, something);
   - [`host_makes_array`](#host_makes_array)(What);
   - VK is `node`;
   - V is C.

<a id="elem_somewhere"></a>`elem_somewhere`(C, E) either:

1. if [`host_src`](#host_src)(C, `elements`, R) and a node R [has an element](#iter_elem) E;
2. if [`concat_of`](#concat_of)(C, X) and [`elem_any`](#elem_any)(X, E).

<a id="concat_of"></a>`concat_of`(C, Y) if all of:
  - [`host_src`](#host_src)(C, `elements`, something);
  - [`host_call_on`](#host_call_on)(C, `array`, "concat", something);
  - an invocation C [passes](#arg_at) a node X at some index;
  - [`node_of`](#node_of)(X, Y).

`elem_somewhere`(C, V) if [`host_on`](#host_on)(C, `values`, O) and [the member](#member_value) some key of a node O holds a node V.

<a id="lit_somewhere"></a>`lit_somewhere`(C, Key) if [`host_on`](#host_on)(C, `keys`, O) and [the member](#member_value) Key of a node O holds some node.

> `Object.entries(o)`: each entry a pair `[Key, value]` of its own, `entry(C, Key)`

<a id="entry_of"></a>`entry_of`(C, Key, V) if [`host_on`](#host_on)(C, `entries`, O) and [the member](#member_value) Key of a node O holds a node V.

`elem_somewhere`(C, entry(C, Key)) if [`entry_of`](#entry_of)(C, Key, something).

`may_be`(entry(C, Key), `node`, entry(C, Key)) if [`entry_of`](#entry_of)(C, Key, something).

`array_elem`(N, E, X) either:

1. if all of:
   - [`entry_of`](#entry_of)(C, Key, something);
   - N is entry(C, Key);
   - E is 0;
   - X is entry_key(C, Key);
2. if [`entry_of`](#entry_of)(C, Key, X), N is entry(C, Key), and E is 1.

`may_be`(entry_key(C, Key), `lit`, Key) if [`entry_of`](#entry_of)(C, Key, something).

`elem_somewhere`(Y, E) if [`spread_elems`](#spread_elems)(Y, something, X) and a node X [has an element](#iter_elem) E.

> AN OBJECT COPIED ENTRY BY ENTRY: `for (const [k, v] of Object.entries(x)) o[k] = ...v...` and
> `Object.entries(x).forEach(([k, v]) => { o[k] = ...v... })` put x's value at each of x's keys on o, as `{ ...x }`
> does: the key and the value of one entry stay paired. Read as two names, each value landed at every key, and every
> caller's x on one o (vscode's deepClone: 57 K values on one settings object, 77 % of the labels' rows).

In the code:

<a id="entries_of_arg"></a>`entries_of_arg`(C, X) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - [`prop_name`](js-structure.rofl.md#prop_name)(M, G, "entries");
  - a node G [refers to the free](#free_global) "Object" in some file;
  - [`argument_at`](js-structure.rofl.md#argument_at)(C, 0, X).

<a id="entries_walk"></a>`entries_walk`(W, P, X) either:

1. if all of:
   - [`entries_of_arg`](#entries_of_arg)(C, X);
   - [`iterates`](#iterates)(W, R, C);
   - [`for_of`](js-structure.rofl.md#for_of)(W);
   - [`nth`](#nth)(R, something, D);
   - [`nth`](#nth)(D, something, P);
   - [`pattern_elem`](#pattern_elem)(P, 0, something);
2. if all of:
   - [`entries_of_arg`](#entries_of_arg)(C, X);
   - [`object_of`](js-structure.rofl.md#object_of)(M, C);
   - [`prop_name`](js-structure.rofl.md#prop_name)(M, C, "forEach");
   - [the callee](js-callgraph.rofl.md#callee_of) of a call FE is a node M;
   - [`argument_at`](js-structure.rofl.md#argument_at)(FE, 0, W);
   - [`param`](#param)(W, 0, P).

<a id="entry_names"></a>`entry_names`(W, K, V, X) if all of:
  - [`entries_walk`](#entries_walk)(W, P, X);
  - [`pattern_elem`](#pattern_elem)(P, 0, KT);
  - [`binds`](#binds)(KT, K);
  - [`pattern_elem`](#pattern_elem)(P, 1, VT);
  - [`binds`](#binds)(VT, V).

> (a for-of has no end of its own: its lines run from it to the end of the function it is in)

<a id="entry_lines"></a>`entry_lines`(W, File, L1, L2) either:

1. if [`entry_names`](#entry_names)(W, something, something, something) and [`span`](#span)(W, File, L1, something, L2);
2. if all of:
   - [`entry_names`](#entry_names)(W, something, something, something);
   - [`for_of`](js-structure.rofl.md#for_of)(W);
   - [`at`](#at)(W, File, L1);
   - [`inside`](#inside)(G, W);
   - [`span`](#span)(G, File, something, something, L2).

<a id="entry_key_at"></a>`entry_key_at`(L, V, X, File) if all of:
  - [`entry_names`](#entry_names)(W, K, V, X);
  - [`entry_lines`](#entry_lines)(W, File, L1, L2);
  - [`ref`](#ref)(KR, K);
  - [`at`](#at)(KR, File, LK);
  - LK >= L1;
  - LK <= L2;
  - [`computed_key`](#computed_key)(L, KR).

<a id="entry_rhs"></a>`entry_rhs`(L, V, X, File, R1, R2) either:

1. if all of:
   - [`entry_key_at`](#entry_key_at)(L, V, X, File);
   - [`assign`](#assign)(something, L, R);
   - [`span`](#span)(R, File, R1, something, R2);
2. if all of:
   - [`entry_key_at`](#entry_key_at)(L, V, X, File);
   - [`assign`](#assign)(something, L, R);
   - [`at`](#at)(R, File, R1);
   - R2 is R1.

<a id="entry_write"></a>`entry_write`(L, X) if all of:
  - [`entry_rhs`](#entry_rhs)(L, V, X, File, R1, R2);
  - [`ref`](#ref)(U, V);
  - [`at`](#at)(U, File, LU);
  - LU >= R1;
  - LU <= R2.

In the flow:

<a id="entry_copy"></a>`entry_copy`(O, Src) if all of:
  - [`entry_write`](#entry_write)(L, X);
  - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
  - [`own_node`](#own_node)(Obj, O);
  - [`data_of`](#data_of)(X, Src).

`sx_mwrite`(O, Key, V) if [`entry_copy`](#entry_copy)(O, Src) and [the member](#member_value) Key of a node Src holds a node V.

`may_be`(N, VK, V) if [`at_index`](#at_index)(N, X) and [`elem_value`](#elem_value)(X, VK, V).

> what any element of an array read by index may be, once for the array and not again for each read

<a id="elem_value"></a>`elem_value`(X, VK, V) if all of:
  - [`indexed`](#indexed)(X);
  - [`elem_somewhere`](#elem_somewhere)(X, E);
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, V).

<a id="indexed"></a>`indexed`(X) either:

1. if [`at_index`](#at_index)(something, X);
2. if [`pat_arr`](#pat_arr)(something, something, X).

<a id="any_value"></a>`any_value`(X, VK, V) if all of:
  - [`any_read`](#any_read)(X);
  - [`elem_any`](#elem_any)(X, E);
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, V).

<a id="any_read"></a>`any_read`(X) either:

1. if [`host_on`](#host_on)(something, `element`, X);
2. if [`open_key`](#open_key)(something, X).

`may_be`(N, `lit`, K) if [`at_index`](#at_index)(N, X) and [`lit_somewhere`](#lit_somewhere)(X, K).

<a id="at_index"></a>`at_index`(N, X) if [`sel_int`](#sel_int)(N) and [`member_ob`](#member_ob)(N, X).

<a id="sel_int"></a>`sel_int`(N) if [`selects_c`](#selects_c)(N, I) and `int` is type_of(I).

> `Object.freeze(o)` is o; `Object.create(p)` reads p's members; `Object.fromEntries(pairs)` has them

`may_be`(C, VK, V) either:

1. if [`host_src`](#host_src)(C, `same`, R) and [`may_be`](js-api-effects.rofl.md#may_be)(R, VK, V);
2. if all of:
   - [`host_src`](#host_src)(C, What, something);
   - [`host_makes_object`](#host_makes_object)(What);
   - VK is `node`;
   - V is C.

<a id="member_plain"></a>The plain member Key of a node C is a node V if all of:
  - [`host_src`](#host_src)(C, What, something);
  - [`host_makes_object`](#host_makes_object)(What);
  - [the member](#member_value) Key of C holds V.

> what the function it calls back returns: an array of them (`map`), or one (`reduce`, a promise's `then`)

<a id="host_result"></a>`host_result`(C, E) if all of:
  - [`host_src`](#host_src)(C, What, something);
  - [`host_gives_result`](#host_gives_result)(What);
  - a call C [calls back](js-callgraph.rofl.md#calls_back) F some when;
  - F [returns](#returns) a node E.

`elem_somewhere`(C, E) if [`host_src`](#host_src)(C, `results`, something) and [`host_result`](#host_result)(C, E).

> `Promise.allSettled(xs)`: an outcome per value, whose `value` is the value

`elem_somewhere`(C, outcome(C)) if [`host_src`](#host_src)(C, `outcomes`, something).

`may_be`(outcome(C), `node`, outcome(C)) if [`host_src`](#host_src)(C, `outcomes`, something).

The plain member "value" of outcome(C) is a node E if [`host_src`](#host_src)(C, `outcomes`, R) and a node R [has an element](#iter_elem) E.

> `new Promise(executor)` settles to what the executor hands its first parameter

<a id="settles_with"></a>`settles_with`(X, Y) if all of:
  - a call X [calls back](js-callgraph.rofl.md#calls_back) F `at_once_caught`;
  - F [takes](#param_of) Name at 0;
  - F [uses](#param_use) Name at a node U;
  - [`callee`](#callee)(C, U);
  - an invocation C [passes](#arg_at) a node Y at 0.

`may_be`(X, VK, V) either:

1. if [`settles_with`](#settles_with)(X, Y) and [`may_be`](js-api-effects.rofl.md#may_be)(Y, VK, V);
2. if all of:
   - [`host_src`](#host_src)(X, `result`, something);
   - [`host_result`](#host_result)(X, E);
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, V).

<a id="member_value"></a>The member Key of a node C holds a node V either:

1. if [`host_on`](#host_on)(C, `inherits`, P) and [the member](#member_value) Key of a node P holds V;
2. if all of:
   - [`host_on`](#host_on)(C, `from_entries`, X);
   - [`elem_any`](#elem_any)(X, E);
   - [`node_of`](#node_of)(E, Pair);
   - [`pair_kv`](#pair_kv)(Pair, Key, V).

> `[k, v]` with a literal k: the pair an entries list holds. Only an array an entries list holds is asked:
> any array's first element times its second is keys times values (`path.join(...paths)` over vscode, 2 M rows)

<a id="entry_pair"></a>`entry_pair`(Pair) either:

1. if all of:
   - [`host_on`](#host_on)(something, `from_entries`, X);
   - [`elem_any`](#elem_any)(X, E);
   - [`data_of`](#data_of)(E, Pair);
2. if [`keyed_made_elem`](#keyed_made_elem)(E, something) and [`node_of`](#node_of)(E, Pair).

<a id="pair_key"></a>`pair_key`(Pair, K) if all of:
  - [`entry_pair`](#entry_pair)(Pair);
  - [`array_elem`](#array_elem)(Pair, 0, KE);
  - [`lit_of`](#lit_of)(KE, K).

<a id="pair_kv"></a>`pair_kv`(Pair, K, V) if [`pair_key`](#pair_key)(Pair, K) and [`array_elem`](#array_elem)(Pair, 1, V).

> `Object.defineProperty(o, k, { value: v })` puts v at k
> (the few calls' arguments first, each its own relation: a node_of read after them is a lookup by a key of a few,
> where one read first walked back from every new node_of row to find no call; vscode/src/vs/base 100 M steps)

<a id="define_on_arg"></a>`define_on_arg`(R, C) if [`host_call_on`](#host_call_on)(C, "Object", "defineProperty", R).

<a id="define_desc_arg"></a>`define_desc_arg`(D, C) if [`host_call_on`](#host_call_on)(C, "Object", "defineProperty", something) and an invocation C [passes](#arg_at) a node D at 2.

<a id="define_on"></a>`define_on`(C, O) if [`define_on_arg`](#define_on_arg)(R, C) and [`data_of`](#data_of)(R, O).

<a id="define_desc"></a>`define_desc`(C, DO) if [`define_desc_arg`](#define_desc_arg)(D, C) and [`data_of`](#data_of)(D, DO).

The member Key of a node O holds a node V if all of:
  - [`define_on`](#define_on)(C, O);
  - an invocation C [passes](#arg_at) a node K at 1;
  - [`lit_of`](#lit_of)(K, Key);
  - [`define_desc`](#define_desc)(C, DO);
  - [the plain member](#member_plain) "value" of a node DO is V.

> what a host member puts into its receiver (`xs.push(x)`, `s.add(x)`), and what `new Set(xs)` is made with

`elem_somewhere`(Y, X) if [`puts_on`](#puts_on)(C, Y) and an invocation C [passes](#arg_at) a node X at some index.

<a id="puts_on"></a>`puts_on`(C, X) if all of:
  - [`host_call_on`](#host_call_on)(C, O, Key, R);
  - [`host_puts`](#host_puts)(O, Key);
  - [`data_of`](#data_of)(R, X).

`elem_somewhere`(X, E) if [`set_from`](#set_from)(X, Arr) and [`elem_any`](#elem_any)(Arr, E).

<a id="set_from"></a>`set_from`(X, Arr) if all of:
  - an invocation X [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
  - X [passes](#arg_at) a node Y at 0;
  - [`data_of`](#data_of)(Y, Arr).

> `{ [k]: v }`: a computed key whose value is known

The member Key of a node O holds a node V if all of:
  - [`obj_prop`](#obj_prop)(O, P, V);
  - [`key_expr`](#key_expr)(P, E);
  - [`lit_of`](#lit_of)(E, Key);
  - `string` is type_of(Key).

`may_be`(E, `node`, N) if all of:
  - D [takes its value from](#decl_value) a node Init;
  - [`bare_data`](#bare_data)(Init, X);
  - [`array_elem`](#array_elem)(X, Index, V);
  - D [destructures](#destructures_at) Local at Index in File;
  - [`own_node`](#own_node)(V, N);
  - [`binder_read`](#binder_read)(D, Local, File, E).

> A defaulted parameter has an index (the `left` of its `assignment_pattern`)
> and a default that reaches the body.

In the code:

<a id="param_wrap"></a>`param_wrap`(F, I, W, L) if all of:
  - [`param`](#param)(F, I, L);
  - [`parent`](#parent)(F, W);
  - [`assign`](#assign)(W, L, something);
  - [`parent`](#parent)(W, L).

In the flow:

<a id="param_of"></a>F takes Name at an index I if [`param_node`](#param_node)(F, I, Name, something).

In the execution:

<a id="fallback"></a>A [function](js-callgraph.rofl.md#fn_node) defaults Name to a node Init if all of:
  - [`param_wrap`](#param_wrap)(it, something, P, L);
  - [`binds`](#binds)(L, Name);
  - [`assign`](#assign)(P, L, Init).

In the flow:

`may_be`(U, VK, V) if all of:
  - F [defaults](#fallback) Name to a node Init;
  - [`may_be`](js-api-effects.rofl.md#may_be)(Init, VK, V);
  - F [uses](#param_use) Name at a node U;
  - unless [`entry_misses`](#entry_misses)(F, Name, U).

> a read the parameter's own value does not reach: a write of the body comes first

<a id="entry_misses"></a>`entry_misses`(F, Name, U) if [`param_node`](#param_node)(F, something, Name, P) and [`write_misses`](#write_misses)(P, U).

> A parameter that is a pattern, `({ port, host }) =>`, alone or with a default for the whole object, binds each name
> to a member of the argument at its index; `param_bound` is the union every scope rule reads.

`param_bound` of A and B is read through its rules and never stored.

<a id="param_bound"></a>`param_bound`(F, Name) if F [takes](#param_of) Name at some index.

In the code:

<a id="param_local"></a>`param_local`(F, Local, T) if all of:
  - [`param`](#param)(F, something, R);
  - [`pat_in`](#pat_in)(R, something, T);
  - [`binds`](#binds)(T, Local).

In the flow:

`param_bound`(F, Name) if [`param_local`](#param_local)(F, Name, something).

`may_be`(U, VK, V) if all of:
  - [`param_local`](#param_local)(F, Local, T);
  - [`may_be`](js-api-effects.rofl.md#may_be)(T, VK, V);
  - F [uses](#param_use) Local at a node U.

> A rest binds a FRESH value with no node of its own, so its target stands for it, wherever its pattern stands: a
> declarator or a parameter, at the top or nested. Its source is what the pattern takes apart: a declarator's value,
> or the pattern itself below it. An object rest holds every key EXCEPT the ones the pattern took — the exclusion is
> the whole content; it is `member_plain` (no `static` anywhere), as a module namespace is. An array rest at I holds
> the elements from I on.

In the code:

<a id="pattern_takes"></a>P takes the key Key either:

1. if [`pattern_prop`](#pattern_prop)(P, Key, something);
2. if all of:
   - [`key_expr`](#key_expr)(Q, E);
   - [`parent`](#parent)(P, Q);
   - a node E [is the well known symbol](#symbol_ref) Key.

<a id="pattern_source"></a>The pattern source of a node P is a node Init if [`declarator_id`](#declarator_id)(D, P) and D [takes its value from](#decl_value) Init.

<a id="rest_at"></a>`rest_at`(P, R) either:

1. if [`rest_props`](#rest_props)(P, R);
2. if [`rest_elems`](#rest_elems)(P, something, R).

<a id="rest_src"></a>A pattern P takes apart a node Init either:

1. if [`rest_at`](#rest_at)(P, something) and [the pattern source](#pattern_source) of P is Init;
2. if [`rest_at`](#rest_at)(P, R), [`pat_in`](#pat_in)(Root, P, R), Root differs from P, and Init is P;
3. if [`rest_at`](#rest_at)(P, something), [`param`](#param)(something, something, P), and Init is P;
4. if [`rest_at`](#rest_at)(P, something), [`decl`](#decl)(P, `catch`), and Init is P;
5. if [`rest_at`](#rest_at)(P, something) and some assignment [takes apart on the left](#assign_pat) P the Init.

<a id="obj_rest"></a>A pattern holds the object rest R taken from a node Src if all of:
  - [`rest_props`](#rest_props)(it, R);
  - [`pat_in`](#pat_in)(something, it, R);
  - it [takes apart](#rest_src) Src.

<a id="arr_rest"></a>An index I holds the array rest R taken from a node Src if all of:
  - [`rest_elems`](#rest_elems)(P, I, R);
  - [`pat_in`](#pat_in)(something, P, R);
  - a pattern P [takes apart](#rest_src) Src.

In the flow:

`may_be`(R, N, E) either:

1. if some pattern [holds the object rest](#obj_rest) R taken from some node, N is `node`, and E is R;
2. if some index [holds the array rest](#arr_rest) R taken from some node, N is `node`, and E is R.

> the object a rest reads, kept: a new member is matched by its object in one read, not through every `node_of` of it

<a id="rest_obj"></a>`rest_obj`(P, R, Obj) if a pattern P [holds the object rest](#obj_rest) R taken from a node Src and [`data_of`](#data_of)(Src, Obj).

The member Key of a node R holds a node V if all of:
  - [`rest_obj`](#rest_obj)(P, R, Obj);
  - [the member](#member_value) Key of a node Obj holds V;
  - unless P [takes the key](#pattern_takes) Key.

The plain member Key of a node R is a node V if some pattern [holds the object rest](#obj_rest) R taken from some node and [the member](#member_value) Key of R holds V.

`array_elem`(R, K, E) if all of:
  - an index I [holds the array rest](#arr_rest) R taken from a node Src;
  - [`data_of`](#data_of)(Src, X);
  - [`array_elem`](#array_elem)(X, J, E);
  - J >= I;
  - K is J - I.

> Spread copies the source's keys. `{ ...o, k: v }` keeps both `k`s — the safe
> direction; narrowing needs an order this layer has not got.

In the code:

<a id="spread_of"></a>`spread_of`(O, X) if [`obj_lit`](#obj_lit)(O) and [`spread_props`](#spread_props)(O, something, X).

In the flow:

<a id="spread_src"></a>`spread_src`(O, Src) if [`spread_of`](#spread_of)(O, X) and [`data_of`](#data_of)(X, Src).

The member Key of a node O holds a node V if all of:
  - [`spread_of`](#spread_of)(O, X);
  - [`data_of`](#data_of)(X, Src);
  - [the member](#member_value) Key of a node Src holds V;
  - unless [`spread_hidden`](#spread_hidden)(O, X, Key).

> `{ ...o, k: 'b' }`: a property after the spread puts its own value at k

In the code:

<a id="spread_hidden"></a>`spread_hidden`(O, X, Key) if all of:
  - [`spread_of`](#spread_of)(O, X);
  - [`nth`](#nth)(O, J, X);
  - [`nth`](#nth)(O, I, P);
  - I > J;
  - a node P [spells](js-structure.rofl.md#key_name) Key.

`valued` of E is read through its rules and never stored.

In the flow:

<a id="valued"></a>A node E is valued either:

1. if [`has_lit`](#has_lit)(E);
2. if [`node_of`](#node_of)(E, something).

## 7. Across a call

`call_like` of A is read through its rules and never stored.

In the code:

<a id="call_like"></a>`call_like`(C) either:

1. if [`call`](#call)(C);
2. if [`construct`](#construct)(C).

> ONE function relation for every book: `fn_node[code]` from domains/cs/software/code/js/rules/js-callgraph.rofl
> (`fn_kind` is its set). The value layer's own copy, `fn_node_v[flow]` over
> `fn_kind_v`, was the same six kinds defined twice, and js-controlflow read both.

> Nearest enclosing function over ANY node: walked on the role tree, never stored.
> domains/cs/software/code/js/rules/js-callgraph.rofl keeps `nearest_fn` over sites only; a mutant anchors on that copy.

`nearest_v` in the `flow` of F and X holds where F is the nearest ancestor of X along `parent` in the `tree` that `fn_node` in the `code` holds of.

> A CALL UNDER AN ENTRY GUARD IS NOT PART OF THE PROGRAM A LIBRARY IS. Code under
> `if (!module.parent)` or `if (require.main === module)` runs when the file is
> the one node was started on, and the other arm of the same test (`else`, or
> `if (module.parent)`) when it was required. The values such a site hands a
> callee (a test port, a CLI default) are not what the program passes, so the
> site gives `arg_at` nothing: the callee is still resolved, the arguments are
> not read. `dead_site` is syntax alone, as it must be: `arg_at` is under the
> fixpoint and a call-graph reading of "only called from the guard" would negate
> what `arg_at` feeds. A function whose every mention is under a guard (`main`)
> is dead by name in its file, so its own calls are dead too; a mention anywhere
> else (`module.exports = main`, a call from a live site) makes it live.
> Reading the file as the library is the default VIEW: a world that asks about
> one file as the script node runs says `runs_as_script("path/of/it.js")`, and
> nothing in that file is dead; `reads_the_file_as(script)` says it of every file.
> An exported function is reached from outside, so it is never dead by name.

In the main:

<a id="read_as_script"></a>`read_as_script`() if `script` [is read as the](#reads_the_file_as).

In the code:

<a id="entry_test"></a>`entry_test`(T) either:

1. if [`unary`](#unary)(T, "!", M) and [`module_member`](#module_member)(M, "parent");
2. if [`main_is_module`](#main_is_module)(T, "===" or "==").

<a id="imported_test"></a>`imported_test`(T) either:

1. if [`module_member`](#module_member)(T, "parent");
2. if [`main_is_module`](#main_is_module)(T, "!==" or "!=").

<a id="module_member"></a>`module_member`(M, Key) if [`prop_name`](js-structure.rofl.md#prop_name)(M, O, Key) and a node O [refers to the free](#free_global) "module" in some file.

<a id="main_is_module"></a>`main_is_module`(T, Op) either:

1. if all of:
   - [`bin_op`](#bin_op)(T, Op, L, R);
   - [`at`](#at)(T, File, something);
   - [`require_main`](#require_main)(L);
   - a node R [refers to the free](#free_global) "module" in File;
2. if all of:
   - [`bin_op`](#bin_op)(T, Op, L, R);
   - [`at`](#at)(T, File, something);
   - [`require_main`](#require_main)(R);
   - a node L [refers to the free](#free_global) "module" in File.

<a id="require_main"></a>`require_main`(M) if [`prop_name`](js-structure.rofl.md#prop_name)(M, O, "main") and a node O [refers to the free](#free_global) "require" in some file.

<a id="arm_under"></a>`arm_under`(Y, T, How) either:

1. if all of:
   - [`executes_if`](#executes_if)(Y, T, How);
   - [`parent`](#parent)(S, T);
   - [`parent`](#parent)(S, Y);
   - unless [`arm_first`](js-controlflow.rofl.md#arm_first)(S, Y, T);
2. if all of:
   - [`executes_if`](#executes_if)(X, T, How);
   - [`parent`](#parent)(S, T);
   - [`parent`](#parent)(S, Y);
   - [`inside`](#inside)(Y, X);
   - unless [`arm_first`](js-controlflow.rofl.md#arm_first)(S, Y, T).

<a id="dead_arm"></a>`dead_arm`(X) either:

1. if all of:
   - [`entry_test`](#entry_test)(T);
   - [`arm_under`](#arm_under)(X, T, `truthy`);
   - [`at`](#at)(X, File, something);
   - unless [`read_as_script`](#read_as_script)();
   - unless File [runs as the script](#runs_as_script);
2. if all of:
   - [`imported_test`](#imported_test)(T);
   - [`arm_under`](#arm_under)(X, T, `falsy`);
   - [`at`](#at)(X, File, something);
   - unless [`read_as_script`](#read_as_script)();
   - unless File [runs as the script](#runs_as_script);
3. if all of:
   - [`entry_test`](#entry_test)(T);
   - [`logical`](#logical)(S, "&&", T, X);
   - [`at`](#at)(S, File, something);
   - unless [`read_as_script`](#read_as_script)();
   - unless File [runs as the script](#runs_as_script);
4. if all of:
   - [`imported_test`](#imported_test)(T);
   - [`logical`](#logical)(S, "||", T, X);
   - [`at`](#at)(S, File, something);
   - unless [`read_as_script`](#read_as_script)();
   - unless File [runs as the script](#runs_as_script).

Declared as facts:

- <a id="reads_the_file_as"></a>A view V is read as the — no rows: declared so a rule may read it
- <a id="runs_as_script"></a>A file File runs as the script — no rows: declared so a rule may read it

> A TEST A RUNTIME ASSUMPTION DECIDES. A world may say what a value is when the program runs, as base facts of
> their own book: `assumed_env[assume]("NODE_ENV", "production")` is what `process.env.NODE_ENV` reads,
> `assumed_export[assume]("src/vs/base/common/platform.ts", "isWindows", false)` what a file exports under a
> name, read through an import of it or of the file's namespace. The facts are flat: a premise matching a compound
> term is read as leaving its file, and would lift `arg_at` and the flow out of the per-file levels. A test that
> reads one, alone, negated, joined by `&&` / `||` or compared with a literal by `===` / `!==`, is decided, and the
> arm it does not take is dead as an entry guard's arm is. A value no assumption states decides nothing: both arms
> stay. Excising the fact brings the arm back.

`imports` lists:

| book | book |
|---|---|
| `code` | `assume` |

<a id="falsy_value"></a>`falsy_value` includes `false`, "", 0, `null`, `undefined`.

<a id="truth_not"></a>`truth_not` lists:

| arg 1 | arg 2 |
|---|---|
| `true` | `false` |
| `false` | `true` |

<a id="strict_eq"></a>`strict_eq` lists:

| arg 1 | arg 2 |
|---|---|
| "===" | `true` |
| "!==" | `false` |

<a id="assumed_read"></a>`assumed_read`(E, V) either:

1. if all of:
   - [`assumed_env`](#assumed_env)(Name, V);
   - [`prop_name`](js-structure.rofl.md#prop_name)(E, O, Name);
   - [`prop_name`](js-structure.rofl.md#prop_name)(O, P, "env");
   - a node P [refers to the free](#free_global) "process" in some file;
2. if all of:
   - [`assumed_export`](#assumed_export)(T, Name, V);
   - a site D [means the file](js-modules.rofl.md#module_target) T;
   - Local [imports](#imports_name) Name at D in File;
   - E [is read at the top of](#top_read) Local and File;
3. if all of:
   - [`assumed_export`](#assumed_export)(T, Name, V);
   - a site D [means the file](js-modules.rofl.md#module_target) T;
   - Local [imports the namespace](#imports_ns) at D in File;
   - a node O [is read at the top of](#top_read) Local and File;
   - [`prop_name`](js-structure.rofl.md#prop_name)(E, O, Name).

<a id="decided"></a>`decided`(E, `false`) if [`assumed_read`](#assumed_read)(E, V) and [`falsy_value`](#falsy_value)(V).

Declared as facts:

- <a id="assumed_env"></a>`assumed_env` — no rows: declared so a rule may read it
- <a id="assumed_export"></a>`assumed_export` — no rows: declared so a rule may read it

> ...and a test that is a literal (`if (false)`, `while (0)`, `false && f()`) decides itself

`decided`(E, N) either:

1. if [`lit_test`](#lit_test)(E, V), [`falsy_value`](#falsy_value)(V), and N is `false`;
2. if [`lit_test`](#lit_test)(E, V) and N is `true`, unless [`falsy_value`](#falsy_value)(V).

<a id="lit_test"></a>`lit_test`(E, V) if all of:
  - [`executes_if`](#executes_if)(something, E, How);
  - [`literal`](#literal)(E, V);
  - [`lit_how`](#lit_how)(How).

<a id="lit_how"></a>`lit_how` includes `truthy`, `falsy`.

`decided`(E, N) either:

1. if [`assumed_read`](#assumed_read)(E, V) and N is `true`, unless [`falsy_value`](#falsy_value)(V);
2. if [`un_op`](#un_op)(E, "!", X), [`decided`](#decided)(X, C), and [`truth_not`](#truth_not)(C, N);
3. if all of:
   - [`bin_op`](#bin_op)(E, Op, L, R);
   - [`strict_eq`](#strict_eq)(Op, N);
   - [`assumed_read`](#assumed_read)(L, V);
   - [`literal`](#literal)(R, V);
4. if all of:
   - [`bin_op`](#bin_op)(E, Op, L, R);
   - [`strict_eq`](#strict_eq)(Op, N);
   - [`assumed_read`](#assumed_read)(R, V);
   - [`literal`](#literal)(L, V);
5. if all of:
   - [`bin_op`](#bin_op)(E, Op, L, R);
   - [`strict_eq`](#strict_eq)(Op, C);
   - [`assumed_read`](#assumed_read)(L, V);
   - [`literal`](#literal)(R, W);
   - V differs from W;
   - [`truth_not`](#truth_not)(C, N);
6. if all of:
   - [`bin_op`](#bin_op)(E, Op, L, R);
   - [`strict_eq`](#strict_eq)(Op, C);
   - [`assumed_read`](#assumed_read)(R, V);
   - [`literal`](#literal)(L, W);
   - V differs from W;
   - [`truth_not`](#truth_not)(C, N);
7. if all of:
   - [`logic_op`](#logic_op)(E, "&&", L, something);
   - [`decided`](#decided)(L, `false`);
   - N is `false`;
8. if all of:
   - [`logic_op`](#logic_op)(E, "&&", something, R);
   - [`decided`](#decided)(R, `false`);
   - N is `false`;
9. if all of:
   - [`logic_op`](#logic_op)(E, "&&", L, R);
   - [`decided`](#decided)(L, `true`);
   - [`decided`](#decided)(R, N);
10. if [`logic_op`](#logic_op)(E, "||", L, something), [`decided`](#decided)(L, `true`), and N is `true`;
11. if [`logic_op`](#logic_op)(E, "||", something, R), [`decided`](#decided)(R, `true`), and N is `true`;
12. if all of:
   - [`logic_op`](#logic_op)(E, "||", L, R);
   - [`decided`](#decided)(L, `false`);
   - [`decided`](#decided)(R, N).

`dead_arm`(X) either:

1. if [`decided`](#decided)(T, `false`) and [`arm_under`](#arm_under)(X, T, `truthy`);
2. if [`decided`](#decided)(T, `true`) and [`arm_under`](#arm_under)(X, T, `falsy`);
3. if [`decided`](#decided)(T, `false`) and [`logical`](#logical)(something, "&&", T, X);
4. if [`decided`](#decided)(T, `true`) and [`logical`](#logical)(something, "||", T, X).

<a id="dead_in"></a>`dead_in`(X, C) if [`dead_arm`](#dead_arm)(X) and [`inside`](#inside)(X, C).

<a id="dead_site"></a>`dead_site`(C) either:

1. if [`dead_in`](#dead_in)(something, C) and [`call_like`](#call_like)(C);
2. if [`dead_arm`](#dead_arm)(C) and [`call_like`](#call_like)(C).

<a id="mention"></a>`mention`(F, E) either:

1. if all of:
   - E [sees the declaration](#sees_decl) F;
   - [`hoisted`](#hoisted)(F, something);
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`target`](#target)(F, I);
   - E differs from I;
2. if all of:
   - E [sees](#sees_binder) D;
   - D [binds](#binder) some name to F in some file;
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`assign`](#assign)(D, I, F);
   - E differs from I.

<a id="live_mention"></a>`live_mention`(F) either:

1. if [`mention`](#mention)(F, E), unless [`dead_in`](#dead_in)(something, E);
2. if all of:
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`target`](#target)(F, I);
   - [`has`](#has)(something, I);
3. if F is a [function](js-callgraph.rofl.md#fn_node) and [the default declaration](js-modules.rofl.md#default_declaration) of some node is F.

<a id="dead_fn"></a>`dead_fn`(F) if [`mention`](#mention)(F, something), unless [`live_mention`](#live_mention)(F).

`dead_site`(C) if [`call_like`](#call_like)(C), [`inside`](#inside)(F, C), and [`dead_fn`](#dead_fn)(F).

> Argument into parameter by INDEX. A spread destroys the correspondence for
> everything after it, and a may-set may be silent but not wrong, so `arg_at`
> stops at the first spread; a spread of an array this layer can see (a
> literal, or a rest parameter) contributes element K at position J + K.

<a id="after_spread"></a>An invocation is past a spread at an index I if all of:
  - it [has a spread](#spread_arg) at an index J;
  - [`argument_at`](js-structure.rofl.md#argument_at)(it, I, something);
  - J < I.

> `o.p = v` calls the setter of p with v

In the flow:

<a id="arg_at"></a>An invocation N passes a node V at an index X either:

1. if all of:
   - N [reads through the accessor](js-controlflow.rofl.md#accessor_read) some node;
   - N [is written](js-controlflow.rofl.md#written_member);
   - [`assign`](#assign)(Y, N, V);
   - Y [is plain](#plain_assign);
   - X is 0;
2. if all of:
   - [`argument_at`](js-structure.rofl.md#argument_at)(N, X, V);
   - unless [`dead_site`](#dead_site)(N);
   - unless [`spread_args`](#spread_args)(N, X, something);
   - unless N [is past a spread](#after_spread) at X;
3. if all of:
   - [`spread_args`](#spread_args)(N, J, Y);
   - [the element](#elem_at) K of a node Y is V;
   - X is J + K;
   - unless N [is past a spread](#after_spread) at an index J;
   - unless [`dead_site`](#dead_site)(N).

A [function](js-callgraph.rofl.md#fn_node) takes Name at an index I if all of:
  - [`param`](#param)(it, I, X);
  - [`parent`](#parent)(P, X);
  - [`parent`](#parent)(it, P);
  - [`has`](#has)(something, P);
  - [`binds`](#binds)(X, Name).

> A rest parameter is an array of the arguments from its index on: element K
> of `...args` at J is the argument at J + K of every call of the function,
> so `inner(...args)` hands them on through the spread rule above. The caller
> knows its arguments and publishes them (sx_rest_elem, domains/cs/software/code/js/rules/js-surface.rofl).

In the code:

<a id="param_rest"></a>A [function](js-callgraph.rofl.md#fn_node) has the rest parameter at an index J a node L and Name if [`rest_params`](#rest_params)(it, J, L) and [`binds`](#binds)(L, Name).

In the flow:

`param_bound`(F, Name) if F [has the rest parameter](#param_rest) at some index some node and Name.

`may_be`(U, `node`, R) if F [has the rest parameter](#param_rest) at some index a node R and Name, and F [uses](#param_use) Name at a node U.

> Where a parameter is read: every identifier whose lookup stops at the
> function (section 3a). A declarator whose region is the function itself
> (`function f(x) { var x }`) is the same binding, read there too.

<a id="param_use"></a>F uses Name at a node U if U [finds its name in](#name_scope) Name in some file F and [`param_bound`](#param_bound)(F, Name).

> A read of a parameter is the function's INPUT, not its callers' values: the body says what it does with
> `param(F, I)` once, whoever calls it. What the input may be is what the callers hand it (domains/cs/software/code/js/rules/js-surface.rofl),
> and that is what `may_be_node` and `may_be_lit` read inside the body.

<a id="input_param"></a>`input_param`(N, F, I) either:

1. if F [takes](#param_of) some name at an index I and N is param(F, I);
2. if [`param`](#param)(F, I, R), [`pat_in`](#pat_in)(R, something, something), and N is param(F, I).

`may_be`(U, `input`, S) if all of:
  - [`input_param`](#input_param)(S, F, I);
  - F [takes](#param_of) Name at an index I;
  - F [uses](#param_use) Name at a node U;
  - unless [`entry_misses`](#entry_misses)(F, Name, U).

<a id="input_of"></a>`input_of`(S, F) either:

1. if [`input_param`](#input_param)(S, F, something);
2. if [`input_this`](#input_this)(S, F).

<a id="input_node"></a>`input_node`(S, N) if [`input_param`](#input_param)(S, F, I) and [`sx_arg_node`](js-surface.rofl.md#sx_arg_node)(F, I, N).

<a id="input_lit"></a>`input_lit`(S, V) if [`sx_arg_lit`](js-surface.rofl.md#sx_arg_lit)(F, I, V) and [`input_param`](#input_param)(S, F, I).

> what a host hands the function it calls back (domains/cs/software/code/js/facts/js-host.rofl `host_passes`): an element
> of the receiver, its index, the receiver itself, what the receiving promise settles to, or an argument of
> the call (`setTimeout(f, ms, x)`); a promise is read as the value it settles to, as `await` reads it

<a id="callback_recv"></a>An invocation calls back on a receiver R if all of:
  - it [calls back](js-callgraph.rofl.md#calls_back) some function some when;
  - [the callee](js-callgraph.rofl.md#callee_of) of it is a node M;
  - [`object_of`](js-structure.rofl.md#object_of)(M, R).

<a id="host_hands"></a>The host hands F and E at an index I either:

1. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F some when;
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
   - [`host_passes`](#host_passes)(O, Key, I, `element`);
   - C [calls back on](#callback_recv) a receiver R;
   - [`node_of`](#node_of)(R, X);
   - [`elem_any`](#elem_any)(X, E);
2. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F some when;
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
   - [`host_passes`](#host_passes)(O, Key, I, `receiver` or `settled`);
   - C [calls back on](#callback_recv) E;
3. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F some when;
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
   - [`host_passes`](#host_passes)(O, Key, I, arg(K));
   - C [passes](#arg_at) E at an index K.

<a id="host_index"></a>`host_index`(F, I, K) if all of:
  - a call C [calls back](js-callgraph.rofl.md#calls_back) F some when;
  - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
  - [`host_passes`](#host_passes)(O, Key, I, `index`);
  - C [calls back on](#callback_recv) a receiver R;
  - [`node_of`](#node_of)(R, X);
  - [`array_elem`](#array_elem)(X, K, something).

`input_node`(S, N) if all of:
  - [`input_param`](#input_param)(S, F, I);
  - [the host hands](#host_hands) F and E at an index I;
  - [`node_of`](#node_of)(E, N).

`input_lit`(S, V) either:

1. if all of:
   - [`input_param`](#input_param)(S, F, I);
   - [the host hands](#host_hands) F and E at an index I;
   - [`lit_of`](#lit_of)(E, V);
2. if [`input_param`](#input_param)(S, F, I) and [`host_index`](#host_index)(F, I, V).

> A call is its function's summary applied to THIS call: what the function returns of its own, and what it
> returns of an input, here this call's argument or receiver (`sx_ret_own`, `sx_ret_input`, `sx_ret_this`,
> domains/cs/software/code/js/rules/js-surface.rofl). An input of an enclosing function is not this call's to give: the summary holds its values.

<a id="returns"></a>F returns a node E either:

1. if all of:
   - [`exits`](#exits)(R, `return`);
   - [`returns`](#returns)(R, E) in the value;
   - F [is nearest to](#nearest_v) a node R;
2. if F is a [function](js-callgraph.rofl.md#fn_node) and [`returns`](#returns)(F, E) in the value.

`may_be`(C, `lit`, V) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(F, `lit`, V);
  - unless [`this_call`](#this_call)(C, something, something).

> AN OBJECT BORN IN A FUNCTION AND HANDED OUT IS A TEMPLATE, AND A CALL IS AN INSTANCE OF IT, as a `new` is of a
> class (`made`, section 12). What the call gets is `via(C, O)`: the O that THIS call handed out. The label is one
> call, the one the holder sees; what stands behind it (a wrapper over a wrapper, a recursion) is the called
> function's summary of the object it hands out, in its own terms (`sx_holds`, section 8), so nothing bounds a depth.
> The label is carried where a value of any kind is (the rules over `VK`); a reader that wants the object reads
> `may_be_node`, and one that passes it on by kind hands the object on without its label, which is the general case.

In the code:

<a id="born_tmpl"></a>`born_tmpl`(O) either:

1. if [`obj_lit`](#obj_lit)(O) and a node O [is inside a function](js-controlflow.rofl.md#in_fn);
2. if [`array`](#array)(O) and a node O [is inside a function](js-controlflow.rofl.md#in_fn).

In the flow:

`may_be`(C, N, E) either:

1. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(F, `node`, O);
   - [`born_tmpl`](#born_tmpl)(O);
   - N is `inst`;
   - E is via(C, O);
   - unless [`this_call`](#this_call)(C, something, something);
2. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(F, `node`, M);
   - [`made_of`](#made_of)(M, something);
   - N is `inst`;
   - E is via(C, M);
   - unless [`this_call`](#this_call)(C, something, something);
3. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(F, `node`, inst(CD));
   - N is `node`;
   - E is inst(CD);
   - unless [`this_call`](#this_call)(C, something, something);
4. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(F, `node`, E);
   - [`at`](#at)(E, something, something);
   - N is `node`;
   - unless [`born_tmpl`](#born_tmpl)(E);
   - unless [`this_call`](#this_call)(C, something, something);
5. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_input`](js-surface.rofl.md#sx_ret_input)(F, I);
   - C [passes](#arg_at) a node X at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, N, E).

> `Promise.resolve(x)` is read as x, as an async call is read as what it returns and `await` as what it awaits

`may_be`(C, VK, V) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - [`object_of`](js-structure.rofl.md#object_of)(M, P);
  - a node P [refers to the free](#free_global) "Promise" in some file;
  - M [selects](#selects) "resolve";
  - C [passes](#arg_at) a node X at 0;
  - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V).

> `this` is the receiver where the call names one, and only the instances `this` may be in the function at all

In the code:

<a id="recv_call"></a>`recv_call`(C, R) if all of:
  - [`call`](#call)(C);
  - [`callee`](#callee)(C, N);
  - [`member`](#member)(N, something, something);
  - [`object_of`](js-structure.rofl.md#object_of)(N, R);
  - unless [`super`](#super)(R).

In the flow:

`may_be`(C, `node`, I) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_self`](js-surface.rofl.md#sx_ret_self)(F);
  - [`recv_key`](#recv_key)(C, R, Key);
  - [`own_node`](#own_node)(R, I);
  - [`isa`](#isa)(I, CD);
  - [`sx_lookup`](#sx_lookup)(CD, Key, F).

<a id="self_recv"></a>`self_recv`(C, R) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_self`](js-surface.rofl.md#sx_ret_self)(F);
  - [`recv_call`](#recv_call)(C, R).

`may_be`(C, N, T) either:

1. if all of:
   - [`self_recv`](#self_recv)(C, R);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - N is `input`;
2. if all of:
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_this`](js-surface.rofl.md#sx_ret_this)(F, T);
   - N is `node`;
   - unless [`recv_call`](#recv_call)(C, something).

## 7b. LIBRARY CALLS THAT MOVE A VALUE, by the contract of the library member

> the callee IS, found through the value layer (`const assign = Object.assign`,
> `const assign = require('object-assign')`) and never by the method's name.
> 
> A conversion keeps its argument's value as written: `parseInt("8080", 10)` and
> `Number("8080")` are the literal "8080", which is what a reader asking which
> port reaches a call wants and not the number V8 holds; the digits are the same.
> A string that is no number is also kept, where V8 has NaN: a may-set that is
> wrong only for a value the program does not use as a number.

`keeps_argument` includes "parseInt", "parseFloat", "Number".

`keeps_argument_static` lists:

| arg 1 | arg 2 |
|---|---|
| "Number" | "parseInt" |
| "Number" | "parseFloat" |

<a id="converts"></a>`converts`(C) either:

1. if all of:
   - [`keeps_argument`](#keeps_argument)(Name);
   - a node G [refers to the free](#free_global) Name in some file;
   - [`callee`](#callee)(C, G);
   - [`call`](#call)(C);
2. if all of:
   - [`keeps_argument_static`](#keeps_argument_static)(Owner, Key);
   - C [calls the static](js-globals.rofl.md#es_static_call) Key of Owner from some release;
   - [`call`](#call)(C).

`may_be`(C, `lit`, V) if all of:
  - [`converts`](#converts)(C);
  - an invocation C [passes](#arg_at) a node X at 0;
  - [`lit_of`](#lit_of)(X, V).

Declared as facts:

- <a id="keeps_argument"></a>`keeps_argument` — rows in this file
- <a id="keeps_argument_static"></a>`keeps_argument_static` — rows in this file

> `Object.assign(target, ...sources)` copies the sources' members onto the target
> and evaluates to the target itself. Its function value is the member read
> `Object.assign` (a free global `Object`), or the module `object-assign`.

`merges_into_first` lists:

| arg 1 | arg 2 |
|---|---|
| "Object" | "assign" |

`merges_into_first_module` includes "object-assign".

<a id="merge_member"></a>`merge_member`(M) if [`merges_into_first`](#merges_into_first)(Owner, Key) and M [selects the static](js-globals.rofl.md#es_static) Key of Owner from some release.

`may_be`(M, `node`, M) if [`merge_member`](#merge_member)(M).

<a id="merge_fn"></a>`merge_fn`(M) either:

1. if [`merge_member`](#merge_member)(M);
2. if [`merges_into_first_module`](#merges_into_first_module)(M) and M [comes out of](#external_value) M.

<a id="merge_call"></a>`merge_call`(C) if all of:
  - [`merge_fn`](#merge_fn)(X);
  - [`node_of`](#node_of)(G, X);
  - [`callee`](#callee)(C, G);
  - [`call`](#call)(C).

`may_be`(C, N, O) either:

1. if all of:
   - [`merge_call`](#merge_call)(C);
   - an invocation C [passes](#arg_at) a node T at 0;
   - [`own_node`](#own_node)(T, O);
   - N is `node`;
2. if all of:
   - [`merge_call`](#merge_call)(C);
   - an invocation C [passes](#arg_at) a node T at 0;
   - [`may_be`](js-api-effects.rofl.md#may_be)(T, `input`, O);
   - N is `input`.

<a id="merge_to_arg"></a>`merge_to_arg`(T, C) if [`merge_call`](#merge_call)(C) and an invocation C [passes](#arg_at) a node T at 0.

<a id="merge_from_arg"></a>`merge_from_arg`(S, C) if all of:
  - [`merge_call`](#merge_call)(C);
  - an invocation C [passes](#arg_at) a node S at an index I;
  - I > 0.

<a id="merge_to"></a>`merge_to`(C, O) if [`merge_to_arg`](#merge_to_arg)(T, C) and [`node_of`](#node_of)(T, O).

<a id="merge_src"></a>`merge_src`(O, Src) if all of:
  - [`merge_to`](#merge_to)(C, O);
  - [`merge_from_arg`](#merge_from_arg)(S, C);
  - [`node_of`](#node_of)(S, Src).

`sx_mwrite`(O, Key, V) if [`merge_src`](#merge_src)(O, Src) and [the member](#member_value) Key of a node Src holds a node V.

Declared as facts:

- <a id="merges_into_first"></a>`merges_into_first` — rows in this file
- <a id="merges_into_first_module"></a>`merges_into_first_module` — rows in this file

## 7c. KEYED COLLECTIONS. A collection keeps a value under a key: `m.set(k, v)`

> puts v under k on the collection m may be, `m.get(k)` is what was put under k
> there, and for-of over it (`for (const [k, v] of m)`) and its `forEach((v, k)
> => ...)` see every key and value a get would. Which collections and which methods is a
> table keyed by the RECEIVER's type, `keyed_store(Type, Put, Get)`, never by the
> method's name: `other.set(k, v)` on a plain object moves nothing. The collection
> is the site that made it: `new Map()` (`keyed_obj`), and an express app
> (domains/cs/software/web/js/rules/express.rofl). A key is matched by its value, however it got there
> (`const K = 'port'; m.get(K)`); a key with no known value matches nothing, and
> the call is named in `keyed_key_unknown[audit]`: we do not know which. A read
> sees every put but those the order below rules out. `m.keys()`, `m.values()` and
> `m.entries()` are not read.

`keyed_store` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `map` | "set" | "get" |
| `weakmap` | "set" | "get" |

<a id="keyed_obj"></a>`keyed_obj`(X, P) if all of:
  - X [is an instance](js-globals.rofl.md#es_instance) of Name from some release;
  - Name [has the prototype](#lib_global_prototype) P;
  - [`keyed_store`](#keyed_store)(P, something, something).

<a id="keyed_on"></a>`keyed_on`(C, X, P, Key) if all of:
  - [`keyed_obj`](#keyed_obj)(X, P);
  - [`node_of`](#node_of)(O, X);
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`callee`](#callee)(C, N);
  - [`call`](#call)(C);
  - N [selects](#selects) Key.

<a id="sx_kput"></a>`sx_kput`(X, K, V) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Put);
  - [`keyed_store`](#keyed_store)(P, Put, something);
  - an invocation C [passes](#arg_at) a node Y at 0;
  - [`lit_of`](#lit_of)(Y, K);
  - C [passes](#arg_at) a node V at 1.

<a id="keyed_put"></a>`keyed_put`(X, K, V) if [`sx_kput`](#sx_kput)(X, K, V).

Declared as facts:

- <a id="keyed_store"></a>`keyed_store` — rows in this file

> `new Map([[k, v], ...])` puts each pair it is made with

<a id="keyed_made_arg"></a>`keyed_made_arg`(Y, X) if [`keyed_obj`](#keyed_obj)(X, something) and an invocation X [passes](#arg_at) a node Y at 0.

<a id="keyed_made_elem"></a>`keyed_made_elem`(E, X) if all of:
  - [`keyed_made_arg`](#keyed_made_arg)(Y, X);
  - [`node_of`](#node_of)(Y, Arr);
  - [`elem_any`](#elem_any)(Arr, E).

`keyed_put`(X, K, V) if all of:
  - [`keyed_made_elem`](#keyed_made_elem)(E, X);
  - [`node_of`](#node_of)(E, Pair);
  - [`pair_kv`](#pair_kv)(Pair, K, V).

<a id="keyed_get"></a>`keyed_get`(C, X, K) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Get);
  - [`keyed_store`](#keyed_store)(P, something, Get);
  - an invocation C [passes](#arg_at) a node Y at 0;
  - [`lit_of`](#lit_of)(Y, K);
  - unless [`argument_at`](js-structure.rofl.md#argument_at)(C, 1, something).

`may_be`(C, `lit`, `undefined`) if [`keyed_on`](#keyed_on)(C, something, P, Get) and [`keyed_store`](#keyed_store)(P, something, Get).

> code outside the model runs at a site nothing resolves, unless it is a
> method of a collection that calls nothing back (all but `forEach`)

In the code:

<a id="keyed_quiet"></a>`keyed_quiet`(Q) if [`keyed_on`](#keyed_on)(Q, something, something, Meth) and Meth differs from "forEach".

<a id="runs_unknown"></a>`runs_unknown`(Q) if all of:
  - a node Q [is a site](js-callgraph.rofl.md#site);
  - unless Q [is resolved](js-callgraph.rofl.md#resolved_site);
  - unless [`keyed_quiet`](#keyed_quiet)(Q).

In the flow:

<a id="keyed_key_at"></a>`keyed_key_at`(C, X) either:

1. if all of:
   - [`keyed_on`](#keyed_on)(C, something, P, Put);
   - [`keyed_store`](#keyed_store)(P, Put, something);
   - an invocation C [passes](#arg_at) a node X at 0;
2. if all of:
   - [`keyed_on`](#keyed_on)(C, something, P, Get);
   - [`keyed_store`](#keyed_store)(P, something, Get);
   - an invocation C [passes](#arg_at) a node X at 0.

<a id="keyed_key_known"></a>`keyed_key_known`(C) if [`keyed_key_at`](#keyed_key_at)(C, X) and [`lit_of`](#lit_of)(X, something).

In the audit:

<a id="keyed_key_unknown"></a>`keyed_key_unknown`(C) if [`keyed_key_at`](#keyed_key_at)(C, something), unless [`keyed_key_known`](#keyed_key_known)(C).

> WHAT IS IN IT AT THE READ. A collection has a HOLDER whose reads and writes
> can be put in order: a `const` that binds a new one (one collection per run
> of the declaration's statement list), or a field of a class written once,
> `this.m = new Map()` in the constructor or `m = new Map()` as a
> field (one per instance; in a method `this.m` is the instance's for the whole
> run). A read, a get, a `forEach` or a for-of over it, in a statement of an
> ORDERED LIST (the declaration's list; for a field, the body of any method of
> the class), outside any function written there, has an order with each put:
>   - in the list that MAKES the collection (the declaration's, the
>     constructor's body), a put that runs only in later statements has not
>     run yet: one written in a later statement, also inside a function written
>     there (it does not exist before it), and one in a function that only
>     later statements call, by its name or as `this.#f()` or a TypeScript
>     `private` method, however deep the calls go. A hoisted function
>     declaration is ordered by its calls only.
>   - a put in an earlier statement of the same list has run, unless a put of
>     the same key, a delete of it or a clear, in a statement of its own between
>     them, took it out. The same key is one literal for certain (the flow
>     gives one value and nothing outside it reaches the key), one `const`, or
>     one parameter nothing assigns. On a field, outside the constructor, a
>     call between them that may run the method again puts the value back.
> Every other put may have run before the read or not (a public method, a
> callback, an await, another file, a loop around the declaration): it is
> kept, as `keyed_read_unordered`, and a proof says so.

In the code:

<a id="keyed_new"></a>`keyed_new`(X, P) if all of:
  - X [constructs the global](js-globals.rofl.md#es_global_construct) Name of some release;
  - Name [has the prototype](#lib_global_prototype) P;
  - [`keyed_store`](#keyed_store)(P, something, something).

<a id="keyed_const"></a>`keyed_const`(D, P, B) if all of:
  - [`keyed_new`](#keyed_new)(X, P);
  - [`assign`](#assign)(D, something, X);
  - [`decl`](#decl)(D, `const`);
  - [`parent`](#parent)(V, D);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, something, V);
  - unless [`repeats`](#repeats)(B, something).

<a id="keyed_holder"></a>`keyed_holder`(D, P) if [`keyed_const`](#keyed_const)(D, P, something).

<a id="keyed_born"></a>`keyed_born`(D, B) if [`keyed_const`](#keyed_const)(D, something, B).

<a id="keyed_ref"></a>`keyed_ref`(O, D) if [`keyed_const`](#keyed_const)(D, something, something) and a node O [sees](#sees_binder) D.

<a id="keyed_ctor"></a>`keyed_ctor`(CD, Body) if all of:
  - M [is a constructor](js-callgraph.rofl.md#ctor_method);
  - [`has`](#has)(CD, M);
  - [`body`](#body)(M, Body).

<a id="keyed_this_member"></a>`keyed_this_member`(L, T, Fld) if [`prop_name`](js-structure.rofl.md#prop_name)(L, T, Fld) and [`this`](#this)(T).

<a id="keyed_field"></a>`keyed_field`(Y, P, CB, Fld) either:

1. if all of:
   - [`keyed_new`](#keyed_new)(X, P);
   - [`assign_op`](js-structure.rofl.md#assign_op)(Y, L, X);
   - [`keyed_this_member`](#keyed_this_member)(L, something, Fld);
   - [`nth`](#nth)(Body, something, Y);
   - [`keyed_ctor`](#keyed_ctor)(CB, Body);
2. if all of:
   - [`keyed_new`](#keyed_new)(X, P);
   - [`value`](#value)(Y, X);
   - [`key`](#key)(Y, Fld);
   - [`class`](#class)(CB);
   - [`has`](#has)(CB, Y);
   - unless [`body`](#body)(Y, something);
   - unless [`static`](#static)(Y).

> written again on any object: no holder. In any file, unless TypeScript keeps
> the field to its class (`private`, `readonly`): then in its own file only.

<a id="keyed_field_closed"></a>`keyed_field_closed`(H) either:

1. if all of:
   - [`keyed_field`](#keyed_field)(H, something, CB, Fld);
   - [`has`](#has)(CB, Q);
   - [`key`](#key)(Q, Fld);
   - [`access`](#access)(Q, `own`);
   - unless [`body`](#body)(Q, something);
2. if all of:
   - [`keyed_field`](#keyed_field)(H, something, CB, Fld);
   - [`has`](#has)(CB, Q);
   - [`key`](#key)(Q, Fld);
   - [`frozen`](#frozen)(Q);
   - unless [`body`](#body)(Q, something).

<a id="keyed_field_set"></a>`keyed_field_set`(H, X, File) if all of:
  - [`keyed_field`](#keyed_field)(H, something, something, Fld);
  - [`member`](#member)(L, something, Fld);
  - [`assign_op`](js-structure.rofl.md#assign_op)(X, L, something);
  - [`at`](#at)(X, File, something);
  - X differs from H.

<a id="keyed_field_reset"></a>`keyed_field_reset`(H) either:

1. if [`keyed_field_set`](#keyed_field_set)(H, something, something), unless [`keyed_field_closed`](#keyed_field_closed)(H);
2. if [`keyed_field_set`](#keyed_field_set)(H, something, File) and [`at`](#at)(H, File, something).

<a id="keyed_field_ok"></a>`keyed_field_ok`(H, CB, Fld) if [`keyed_field`](#keyed_field)(H, something, CB, Fld), unless [`keyed_field_reset`](#keyed_field_reset)(H).

`keyed_holder`(H, P) if [`keyed_field`](#keyed_field)(H, P, something, something) and [`keyed_field_ok`](#keyed_field_ok)(H, something, something).

`keyed_born`(H, Body) if [`keyed_field_ok`](#keyed_field_ok)(H, CB, something) and [`keyed_ctor`](#keyed_ctor)(CB, Body).

<a id="keyed_method"></a>`keyed_method`(H, a [function](js-callgraph.rofl.md#fn_node) M) if all of:
  - [`keyed_field_ok`](#keyed_field_ok)(H, CB, something);
  - [`has`](#has)(CB, M);
  - unless [`static`](#static)(M).

<a id="keyed_list"></a>`keyed_list`(H, B) either:

1. if [`keyed_born`](#keyed_born)(H, B);
2. if [`keyed_method`](#keyed_method)(H, M) and [`body`](#body)(M, B).

> `this` in a method is the instance only where no nearer function binds it

`keyed_ref`(L, H) if all of:
  - [`keyed_method`](#keyed_method)(H, M);
  - a node M [hosts](#this_host) T;
  - [`keyed_this_member`](#keyed_this_member)(L, T, Fld);
  - [`keyed_field_ok`](#keyed_field_ok)(H, something, Fld).

> every call on a holder in a statement of an ordered list

<a id="keyed_seen"></a>`keyed_seen`(C, H, Meth, S, B, I) if all of:
  - [`keyed_ref`](#keyed_ref)(O, H);
  - [`prop_name`](js-structure.rofl.md#prop_name)(N, O, Meth);
  - [`callee`](#callee)(C, N);
  - [`call`](#call)(C);
  - [`keyed_in`](#keyed_in)(S, C);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, S);
  - [`keyed_list`](#keyed_list)(H, B).

> a call is in the step that is the call itself, or in the step that holds it

<a id="keyed_in"></a>`keyed_in`(S, C) either:

1. if [`call`](#call)(C) and [`inside`](#inside)(S, C);
2. if [`call`](#call)(S), [`discards`](#discards)(something, S), and C is S.

<a id="keyed_fn_between"></a>`keyed_fn_between`(S, C) either:

1. if all of:
   - [`keyed_seen`](#keyed_seen)(C, something, something, S, something, something);
   - [`inside`](#inside)(a [function](js-callgraph.rofl.md#fn_node) G, C);
   - [`inside`](#inside)(S, G);
2. if [`keyed_seen`](#keyed_seen)(C, something, something, S, something, something) and S is a [function](js-callgraph.rofl.md#fn_node).

<a id="keyed_call"></a>`keyed_call`(C, H, Meth, B, I) if [`keyed_seen`](#keyed_seen)(C, H, Meth, S, B, I), unless [`keyed_fn_between`](#keyed_fn_between)(S, C).

<a id="keyed_hoisted"></a>`keyed_hoisted`(S) either:

1. if [`keyed_seen`](#keyed_seen)(something, something, something, S, something, something) and S is a [function](js-callgraph.rofl.md#fn_node);
2. if [`keyed_seen`](#keyed_seen)(something, something, something, S, something, something) and [`parent`](#parent)(S, a [function](js-callgraph.rofl.md#fn_node) G).

<a id="keyed_later"></a>`keyed_later`(C, H, Meth, B, I) if all of:
  - [`keyed_seen`](#keyed_seen)(C, H, Meth, S, B, I);
  - [`keyed_born`](#keyed_born)(H, B);
  - unless [`keyed_hoisted`](#keyed_hoisted)(S).

> a statement that is nothing but the call: it runs whenever the list gets past it

<a id="keyed_step"></a>`keyed_step`(C, H, Meth, B, I) if [`keyed_seen`](#keyed_seen)(C, H, Meth, C, B, I) and [`discards`](#discards)(B, C).

> THE SAME KEY: two calls name one key when each key is one literal for
> certain, or both read one binding that holds one value for a run (one
> `const`, one parameter nothing assigns). A key is a literal for certain when
> the flow gives it that one value and nothing outside the flow reaches it:
> back through its sources (a binding's initialiser and assignments, a
> parameter's arguments where every call of its function is known, the parts
> of `+` and of a template, what a call's functions in this file return) every
> leaf is a literal (`keyed_open` otherwise). A function of another file is
> open: its returns are not published as closed (no `may_be_open` surface).
> a key that is a name, a text, a number, an operation or a call; any other form is open

<a id="keyed_shut"></a>`keyed_shut`(E) either:

1. if [`ref`](#ref)(E, something);
2. if [`literal`](#literal)(E, V) and `string` is type_of(V);
3. if [`literal`](#literal)(E, V) and `int` is type_of(V);
4. if [`literal`](#literal)(E, float(something));
5. if [`template`](#template)(E);
6. if [`binary`](#binary)(E, something, something, something) in the value, unless [`assign`](#assign)(E, something, something);
7. if [`call`](#call)(E), unless [`construct`](#construct)(E), unless [`optional`](#optional)(E).

<a id="keyed_key_arg"></a>`keyed_key_arg`(C, X) either:

1. if [`keyed_seen`](#keyed_seen)(C, something, something, something, something, something) and [`arg_node`](js-structure.rofl.md#arg_node)(C, 0, X);
2. if [`keyed_drop`](#keyed_drop)(C, something) and [`arg_node`](js-structure.rofl.md#arg_node)(C, 0, X).

<a id="keyed_want"></a>`keyed_want`(X) either:

1. if [`keyed_remover`](#keyed_remover)(R, something, something, something) and [`keyed_key_arg`](#keyed_key_arg)(R, X);
2. if all of:
   - [`keyed_remover`](#keyed_remover)(something, C, K, something);
   - [`keyed_read_site`](#keyed_read_site)(C, H, B, something);
   - [`keyed_put_site`](#keyed_put_site)(P, H, something, B, J);
   - J < K;
   - [`keyed_key_arg`](#keyed_key_arg)(P, X);
3. if [`keyed_want`](#keyed_want)(E) and [`keyed_src`](#keyed_src)(E, X).

<a id="keyed_param"></a>`keyed_param`(U, G, Pos) if all of:
  - [`keyed_want`](#keyed_want)(U);
  - [`ref`](#ref)(U, something);
  - G [uses](#param_use) Name at a node U;
  - G [takes](#param_of) Name at Pos.

<a id="keyed_bound"></a>`keyed_bound`(E) either:

1. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - a node E [sees](#sees_binder) D;
   - D [binds](#binder) some name to some node in some file;
2. if [`keyed_param`](#keyed_param)(E, something, something).

<a id="keyed_src"></a>`keyed_src`(E, I) either:

1. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - [`ref`](#ref)(E, something);
   - a node E [sees](#sees_binder) D;
   - D [binds](#binder) some name to a node I in some file;
2. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - [`ref`](#ref)(E, something);
   - a node E [sees](#sees_binder) D;
   - X [is written into](#assign_binder) D;
   - [`assigned`](#assigned)(X, something, something, I, something);
3. if all of:
   - [`keyed_param`](#keyed_param)(E, G, something);
   - G [uses](#param_use) Name at a node E;
   - X [is written into a parameter of](#assign_param) G;
   - [`assigned`](#assigned)(X, something, Name, I, something).

<a id="keyed_arg"></a>`keyed_arg`(U, Q, Pos, X) if all of:
  - [`keyed_param`](#keyed_param)(U, G, Pos);
  - [`keyed_called`](#keyed_called)(G, Q);
  - [`argument_at`](js-structure.rofl.md#argument_at)(Q, Pos, X);
  - unless [`spread_args`](#spread_args)(Q, Pos, something).

`keyed_src`(U, Y) either:

1. if [`keyed_arg`](#keyed_arg)(U, something, something, Y);
2. if [`keyed_want`](#keyed_want)(U) and [`bin_op`](#bin_op)(U, "+", Y, something);
3. if [`keyed_want`](#keyed_want)(U) and [`bin_op`](#bin_op)(U, "+", something, Y);
4. if [`keyed_want`](#keyed_want)(U), [`template`](#template)(U), and [`nth`](#nth)(U, something, Y).

> a call is what the functions it calls return: open where one of them is not
> followed (`keyed_ret_known`), has an open return (`keyed_ret_open`), returns
> a parameter the call leaves out or hands an open argument, or is async or a
> generator (the call is a promise or an iterator). Followed are the functions
> that return one value; one another file calls left its file, and its own
> volume publishes what it found.

<a id="keyed_rets_many"></a>`keyed_rets_many`(a [function](js-callgraph.rofl.md#fn_node) F) if N is the number of V such that ([`sx_ret_lit`](js-surface.rofl.md#sx_ret_lit)(F, V)) and N > 1.

<a id="keyed_ret_need"></a>`keyed_ret_need`(a [function](js-callgraph.rofl.md#fn_node) F) if [`sx_ret_lit`](js-surface.rofl.md#sx_ret_lit)(F, something), unless [`keyed_rets_many`](#keyed_rets_many)(F).

`keyed_want`(R) if [`keyed_ret_need`](#keyed_ret_need)(F) and [`ret_plain`](js-surface.rofl.md#ret_plain)(F, R).

<a id="keyed_ret_known"></a>`keyed_ret_known`(F) if [`keyed_ret_need`](#keyed_ret_need)(F).

<a id="keyed_ret_open"></a>`keyed_ret_open`(F) either:

1. if all of:
   - [`keyed_ret_need`](#keyed_ret_need)(F);
   - [`ret_plain`](js-surface.rofl.md#ret_plain)(F, R);
   - [`keyed_open`](#keyed_open)(R);
2. if [`keyed_ret_need`](#keyed_ret_need)(F) and [`async`](#async)(F);
3. if [`keyed_ret_need`](#keyed_ret_need)(F) and [`generator`](#generator)(F).

<a id="keyed_open"></a>`keyed_open`(C) either:

1. if all of:
   - [`keyed_want`](#keyed_want)(C);
   - [`call`](#call)(C);
   - unless a node C [is resolved](js-callgraph.rofl.md#resolved_site);
2. if all of:
   - [`keyed_want`](#keyed_want)(C);
   - [`call`](#call)(C);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - unless [`keyed_ret_known`](#keyed_ret_known)(F);
3. if all of:
   - [`keyed_want`](#keyed_want)(C);
   - [`call`](#call)(C);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`keyed_ret_open`](#keyed_ret_open)(F);
4. if [`keyed_want`](#keyed_want)(C) and [the callee](js-callgraph.rofl.md#callee_of) of a call C [comes out of](#external_value) some module;
5. if all of:
   - [`keyed_want`](#keyed_want)(C);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_param`](js-surface.rofl.md#sx_ret_param)(F, I);
   - unless [`argument_at`](js-structure.rofl.md#argument_at)(C, I, something).

`keyed_src`(C, X) if all of:
  - [`keyed_want`](#keyed_want)(C);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_param`](js-surface.rofl.md#sx_ret_param)(F, I);
  - [`arg_node`](js-structure.rofl.md#arg_node)(C, I, X).

<a id="keyed_fn_need"></a>`keyed_fn_need`(G) if [`keyed_param`](#keyed_param)(something, G, something).

`keyed_open`(E) either:

1. if [`keyed_want`](#keyed_want)(E), unless [`keyed_shut`](#keyed_shut)(E);
2. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - [`bin_op`](#bin_op)(E, Op, something, something);
   - Op differs from "+";
3. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - [`ref`](#ref)(E, something);
   - unless [`keyed_bound`](#keyed_bound)(E);
4. if [`keyed_param`](#keyed_param)(E, G, something) and [`keyed_escapes`](#keyed_escapes)(G);
5. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - E [sees](#sees_binder) D;
   - a node L [sees](#sees_binder) D;
   - [`unary`](#unary)(U, something, L);
   - [`assign`](#assign)(U, L, U);
6. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - E [sees](#sees_binder) D;
   - a node L [sees](#sees_binder) D;
   - [`compound_write`](js-structure.rofl.md#compound_write)(something, L);
7. if [`keyed_src`](#keyed_src)(E, S) and [`keyed_open`](#keyed_open)(S).

> a source that reaches itself builds its value in a loop

`keyed_upstream` holds of each node and every node a path of `keyed_src` leads to.

`keyed_open`(E) if [`keyed_upstream`](#keyed_upstream)(E, E).

> (counted over the wanted keys' own literals: a count over `lit_of` itself made the view store every row of it)

<a id="keyed_lit"></a>`keyed_lit`(X, L) if [`keyed_want`](#keyed_want)(X) and [`lit_of`](#lit_of)(X, L).

<a id="keyed_lits"></a>`keyed_lits`(X) if all of:
  - [`keyed_want`](#keyed_want)(X);
  - N is the number of L such that ([`keyed_lit`](#keyed_lit)(X, L));
  - N > 1.

<a id="keyed_key"></a>`keyed_key`(C, Key) if all of:
  - [`keyed_key_arg`](#keyed_key_arg)(C, X);
  - [`keyed_want`](#keyed_want)(X);
  - [`lit_of`](#lit_of)(X, Key);
  - unless [`keyed_lits`](#keyed_lits)(X);
  - unless [`keyed_open`](#keyed_open)(X).

<a id="keyed_const_name"></a>`keyed_const_name`(C, Dk) if all of:
  - [`keyed_key_arg`](#keyed_key_arg)(C, X);
  - [`ref`](#ref)(X, something);
  - a node X [sees](#sees_binder) Dk;
  - [`decl`](#decl)(Dk, `const`).

<a id="keyed_param_name"></a>`keyed_param_name`(C, G, Name) if all of:
  - [`keyed_key_arg`](#keyed_key_arg)(C, X);
  - [`ref`](#ref)(X, Name);
  - a node X [finds its name in](#name_scope) Name in some file G;
  - [`param`](#param)(G, something, Pa);
  - [`parent`](#parent)(G, Pa);
  - [`binds`](#binds)(Pa, Name).

<a id="keyed_param_set"></a>`keyed_param_set`(G, Name) either:

1. if all of:
   - [`keyed_param_name`](#keyed_param_name)(something, G, Name);
   - [`assigned`](#assigned)(something, L, Name, something, something);
   - a node L [finds its name in](#name_scope) Name in some file G;
2. if all of:
   - [`keyed_param_name`](#keyed_param_name)(something, G, Name);
   - [`ref`](#ref)(L, Name);
   - a node L [finds its name in](#name_scope) Name in some file G;
   - [`assign`](#assign)(U, L, U);
   - [`unary`](#unary)(U, something, L).

<a id="keyed_same_name"></a>`keyed_same_name`(P, R) either:

1. if [`keyed_const_name`](#keyed_const_name)(P, Dk) and [`keyed_const_name`](#keyed_const_name)(R, Dk);
2. if all of:
   - [`keyed_param_name`](#keyed_param_name)(P, G, Name);
   - [`keyed_param_name`](#keyed_param_name)(R, G, Name);
   - unless [`keyed_param_set`](#keyed_param_set)(G, Name).

> the reads and the puts

<a id="keyed_read_site"></a>`keyed_read_site`(C, H, B, I) either:

1. if all of:
   - [`keyed_call`](#keyed_call)(C, H, Get, B, I);
   - [`keyed_holder`](#keyed_holder)(H, P);
   - [`keyed_store`](#keyed_store)(P, something, Get);
2. if [`keyed_call`](#keyed_call)(C, H, "forEach", B, I);
3. if all of:
   - [`keyed_ref`](#keyed_ref)(R, H);
   - [`iterates`](#iterates)(C, something, R);
   - [`for_of`](js-structure.rofl.md#for_of)(C);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, C);
   - [`keyed_list`](#keyed_list)(H, B).

<a id="keyed_put_of"></a>`keyed_put_of`(C, H, V) if all of:
  - [`keyed_seen`](#keyed_seen)(C, H, Put, something, something, something);
  - [`keyed_holder`](#keyed_holder)(H, P);
  - [`keyed_store`](#keyed_store)(P, Put, something);
  - [`arg_node`](js-structure.rofl.md#arg_node)(C, 1, V).

<a id="keyed_put_site"></a>`keyed_put_site`(C, H, V, B, J) if [`keyed_call`](#keyed_call)(C, H, something, B, J) and [`keyed_put_of`](#keyed_put_of)(C, H, V).

<a id="keyed_put_later"></a>`keyed_put_later`(C, H, V, B, J) if [`keyed_later`](#keyed_later)(C, H, something, B, J) and [`keyed_put_of`](#keyed_put_of)(C, H, V).

> WHERE A PUT RUNS, in the list that makes the collection: in the statement
> it sits in, or, inside a function only ever called, wherever those calls run

<a id="keyed_hop"></a>`keyed_hop`(X, H) either:

1. if [`keyed_put_of`](#keyed_put_of)(X, H, something);
2. if [`keyed_hop_fn`](#keyed_hop_fn)(G, H) and [`keyed_called`](#keyed_called)(G, X).

> a function the collection's own list or class holds; the function around
> the list is no hop, its callers make a new collection

<a id="keyed_hop_fn"></a>`keyed_hop_fn`(G, H) either:

1. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - [`keyed_born`](#keyed_born)(H, B);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, something, S);
   - [`step_in`](js-structure.rofl.md#step_in)(S, G);
2. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - [`keyed_born`](#keyed_born)(H, B);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, something, G);
3. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - [`keyed_method`](#keyed_method)(H, M);
   - [`inside`](#inside)(M, G);
   - unless M [is a constructor](js-callgraph.rofl.md#ctor_method);
4. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - [`keyed_method`](#keyed_method)(H, G);
   - unless G [is a constructor](js-callgraph.rofl.md#ctor_method).

`keyed_fn_need`(G) if [`keyed_hop_fn`](#keyed_hop_fn)(G, something).

<a id="keyed_named_fn"></a>`keyed_named_fn`(G, E) if all of:
  - [`keyed_fn_need`](#keyed_fn_need)(G);
  - [`hoisted`](#hoisted)(G, something);
  - E [sees the declaration](#sees_decl) G;
  - unless [`keyed_exported`](#keyed_exported)(G);
  - unless [`target`](#target)(G, E).

> a declaration the module exports is reached by name from outside

<a id="keyed_exported"></a>`keyed_exported`(G) either:

1. if [`declares_export`](js-controlflow.rofl.md#declares_export)(G);
2. if [`hoisted`](#hoisted)(G, something) and [`value`](#value)(something, G).

`keyed_named_fn`(G, E) either:

1. if all of:
   - [`keyed_fn_need`](#keyed_fn_need)(G);
   - [`assign`](#assign)(D, something, G);
   - [`decl`](#decl)(D, `const`);
   - a node E [sees](#sees_binder) D;
   - unless [`keyed_exported`](#keyed_exported)(D);
   - unless [`assign`](#assign)(D, E, G);
2. if all of:
   - [`keyed_fn_need`](#keyed_fn_need)(G);
   - E [binds privately to](#private_binds) G;
   - [`private_method`](#private_method)(G);
3. if all of:
   - [`keyed_fn_need`](#keyed_fn_need)(G);
   - [`access`](#access)(G, `own`);
   - [`key`](#key)(G, Name);
   - [`has`](#has)(CB, G);
   - [`member`](#member)(E, something, Name);
   - [`inside`](#inside)(CB, E).

> tsc lets two ways past `private`: `x['f']` and a cast to any. The model
> keeps to `private` and says where a member of that name is reached so: by
> a string anywhere, by a name outside the class in its file

<a id="keyed_private_name"></a>`keyed_private_name`(G, CB, Name) if all of:
  - [`keyed_hop_fn`](#keyed_hop_fn)(G, something);
  - [`access`](#access)(G, `own`);
  - [`key`](#key)(G, Name);
  - [`has`](#has)(CB, G).

In the audit:

<a id="keyed_private_reached"></a>A node N reaches the private G either:

1. if all of:
   - [`keyed_private_name`](#keyed_private_name)(G, CB, Name);
   - [`member_expr`](#member_expr)(N, something, Lit);
   - [`literal`](#literal)(Lit, Name);
   - `string` is type_of(Name);
2. if all of:
   - [`keyed_private_name`](#keyed_private_name)(G, CB, Name);
   - [`member`](#member)(N, something, Name);
   - [`at`](#at)(N, File, something);
   - [`at`](#at)(G, File, something);
   - unless [`inside`](#inside)(CB, N).

In the code:

<a id="keyed_has_name"></a>`keyed_has_name`(G) if [`keyed_named_fn`](#keyed_named_fn)(G, something).

<a id="keyed_called"></a>`keyed_called`(G, Q) if [`keyed_named_fn`](#keyed_named_fn)(G, E), [`callee`](#callee)(Q, E), and [`call`](#call)(Q).

<a id="keyed_by_this"></a>`keyed_by_this`(E) either:

1. if all of:
   - [`keyed_named_fn`](#keyed_named_fn)(G, E);
   - some class [has the method](#class_method_of) G;
   - [`object_of`](js-structure.rofl.md#object_of)(E, T);
   - [`this`](#this)(T);
2. if [`keyed_named_fn`](#keyed_named_fn)(something, E) and [`ref`](#ref)(E, something).

<a id="keyed_escapes"></a>`keyed_escapes`(G) either:

1. if [`keyed_fn_need`](#keyed_fn_need)(G), unless [`keyed_has_name`](#keyed_has_name)(G);
2. if [`keyed_named_fn`](#keyed_named_fn)(G, E), unless [`keyed_callee`](#keyed_callee)(E);
3. if [`keyed_named_fn`](#keyed_named_fn)(G, E), unless [`keyed_by_this`](#keyed_by_this)(E).

<a id="keyed_callee"></a>`keyed_callee`(E) if [`keyed_called`](#keyed_called)(something, Q) and [`callee`](#callee)(Q, E).

<a id="keyed_in_fn"></a>`keyed_in_fn`(X, S) either:

1. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - [`keyed_born`](#keyed_born)(H, B);
   - [`step_in`](js-structure.rofl.md#step_in)(S, X);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, something, S);
   - G [is nearest to](#nearest_v) a node X;
   - [`step_in`](js-structure.rofl.md#step_in)(S, G);
2. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - [`keyed_born`](#keyed_born)(H, B);
   - [`step_in`](js-structure.rofl.md#step_in)(S, X);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, something, S);
   - S [is nearest to](#nearest_v) a node X.

<a id="keyed_direct"></a>`keyed_direct`(X, H, J) if all of:
  - [`keyed_hop`](#keyed_hop)(X, H);
  - [`keyed_born`](#keyed_born)(H, B);
  - [`step_in`](js-structure.rofl.md#step_in)(S, X);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, J, S);
  - unless [`keyed_in_fn`](#keyed_in_fn)(X, S).

<a id="keyed_is_direct"></a>`keyed_is_direct`(X, H) if [`keyed_direct`](#keyed_direct)(X, H, something).

<a id="keyed_runs"></a>`keyed_runs`(X, H, J) either:

1. if [`keyed_direct`](#keyed_direct)(X, H, J);
2. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) X;
   - [`keyed_called`](#keyed_called)(G, Q);
   - [`keyed_runs`](#keyed_runs)(Q, H, J);
   - unless [`keyed_is_direct`](#keyed_is_direct)(X, H);
   - unless [`keyed_escapes`](#keyed_escapes)(G).

<a id="keyed_elsewhere"></a>`keyed_elsewhere`(X, H) either:

1. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - [`keyed_escapes`](#keyed_escapes)(G);
   - unless [`keyed_is_direct`](#keyed_is_direct)(X, H);
2. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - [`keyed_called`](#keyed_called)(G, Q);
   - [`keyed_elsewhere`](#keyed_elsewhere)(Q, H);
   - unless [`keyed_is_direct`](#keyed_is_direct)(X, H);
3. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - G [is nearest to](#nearest_v) a node X;
   - unless [`keyed_is_direct`](#keyed_is_direct)(X, H);
   - unless [`keyed_hop_fn`](#keyed_hop_fn)(G, H);
4. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - unless [`keyed_is_direct`](#keyed_is_direct)(X, H);
   - unless some function [is nearest to](#nearest_v) a node X.

> AFTER: in the list that makes it, every run of the put is later

<a id="keyed_born_read"></a>`keyed_born_read`(C, H, I) if [`keyed_read_site`](#keyed_read_site)(C, H, B, I) and [`keyed_born`](#keyed_born)(H, B).

<a id="keyed_runs_by"></a>`keyed_runs_by`(P, C) if all of:
  - [`keyed_born_read`](#keyed_born_read)(C, H, I);
  - [`keyed_put_of`](#keyed_put_of)(P, H, something);
  - [`keyed_runs`](#keyed_runs)(P, H, J);
  - J <= I.

<a id="keyed_put_after"></a>A node V is put after a call C either:

1. if all of:
   - [`keyed_born_read`](#keyed_born_read)(C, H, I);
   - [`keyed_put_later`](#keyed_put_later)(something, H, V, B, J);
   - [`keyed_born`](#keyed_born)(H, B);
   - I < J;
2. if all of:
   - [`keyed_born_read`](#keyed_born_read)(C, H, I);
   - [`keyed_put_of`](#keyed_put_of)(P, H, V);
   - [`keyed_runs`](#keyed_runs)(P, H, J);
   - I < J;
   - unless [`keyed_runs_by`](#keyed_runs_by)(P, C);
   - unless [`keyed_elsewhere`](#keyed_elsewhere)(P, H).

> BEFORE: in an earlier statement of the same list, or called from one

<a id="keyed_put_before"></a>A node V is put before a call C either:

1. if all of:
   - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
   - [`keyed_put_site`](#keyed_put_site)(something, H, V, B, J);
   - J < I;
2. if all of:
   - [`keyed_born_read`](#keyed_born_read)(C, H, I);
   - [`keyed_put_of`](#keyed_put_of)(P, H, V);
   - [`keyed_runs`](#keyed_runs)(P, H, J);
   - J < I.

> TAKEN OUT between the put and the read. On a field outside the constructor
> the method may run again between them and put the value back (`keyed_noisy`):
> a call there runs what it resolves to and all that calls; code outside the
> model (a call nothing resolves, or one that reaches such a call,
> `runs_outside`) reaches the method only through what it was handed or what
> left the file: the instance, a function that runs the method, an entry.

<a id="keyed_remover"></a>`keyed_remover`(R, C, K, Meth) either:

1. if all of:
   - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
   - [`keyed_step`](#keyed_step)(R, H, Meth, B, K);
   - K < I;
   - [`keyed_holder`](#keyed_holder)(H, P);
   - [`keyed_remove`](#keyed_remove)(P, Meth);
2. if all of:
   - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
   - [`keyed_step`](#keyed_step)(R, H, Meth, B, K);
   - K < I;
   - [`keyed_holder`](#keyed_holder)(H, P);
   - [`keyed_store`](#keyed_store)(P, Meth, something).

`keyed_remove` lists:

| arg 1 | arg 2 |
|---|---|
| `map` | "delete" |
| `map` | "clear" |
| `weakmap` | "delete" |

<a id="keyed_shared"></a>`keyed_shared`(C, H) if all of:
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, something);
  - [`keyed_field_ok`](#keyed_field_ok)(H, something, something);
  - unless [`keyed_born`](#keyed_born)(H, B).

<a id="keyed_get_call"></a>`keyed_get_call`(C) if all of:
  - [`keyed_shared`](#keyed_shared)(C, H);
  - [`keyed_call`](#keyed_call)(C, H, Get, something, something);
  - [`keyed_holder`](#keyed_holder)(H, P);
  - [`keyed_store`](#keyed_store)(P, something, Get).

<a id="keyed_again"></a>`keyed_again`(C, K, M) if all of:
  - [`keyed_shared`](#keyed_shared)(C, H);
  - [`keyed_remover`](#keyed_remover)(something, C, K, something);
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, something);
  - [`body`](#body)(M, B).

Declared as facts:

- <a id="keyed_remove"></a>`keyed_remove` — rows in this file

> what runs between: the method's own code in the statements between, and in
> the read's statement up to the read; a walk runs its body between entries

<a id="keyed_between"></a>`keyed_between`(C, K, Q) either:

1. if all of:
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_read_site`](#keyed_read_site)(C, something, B, I);
   - M [is nearest to](#nearest_v) a node Q;
   - [`step_in`](js-structure.rofl.md#step_in)(S, Q);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
   - K < L;
   - L <= I;
   - Q differs from C;
   - unless [`inside`](#inside)(Q, C);
2. if all of:
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_read_site`](#keyed_read_site)(C, something, B, I);
   - M [is nearest to](#nearest_v) a node Q;
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, Q);
   - K < L;
   - L <= I;
   - Q differs from C;
   - unless [`inside`](#inside)(Q, C);
3. if all of:
   - [`keyed_again`](#keyed_again)(C, K, something);
   - [`keyed_read_site`](#keyed_read_site)(C, something, B, I);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, Q);
   - K < L;
   - L < I;
4. if all of:
   - [`keyed_again`](#keyed_again)(C, K, something);
   - [`inside`](#inside)(C, Q);
   - unless [`keyed_get_call`](#keyed_get_call)(C).

<a id="keyed_target"></a>`keyed_target`(M) if [`keyed_again`](#keyed_again)(something, something, M).

<a id="keyed_runs_m"></a>`keyed_runs_m`(M, M) if [`keyed_target`](#keyed_target)(M).

> what a call may run, asked backwards from the functions in question along
> the call graph (`eff_reaches` is reach inside its cycles only); another
> file's function brings its answer with it (`sx_keyed_runs`, `sx_runs_out`)

`keyed_runs_m`(F, M) if a node F [reaches by calling](#eff_reaches) a node M and [`keyed_target`](#keyed_target)(M).

<a id="keyed_runs_out"></a>`keyed_runs_out`(F) either:

1. if [`runs_outside`](js-callgraph.rofl.md#runs_outside)(F);
2. if F [has a call to](js-effects.rofl.md#eff_calls) G and [`keyed_runs_out`](#keyed_runs_out)(G).

`keyed_calls_out` of F is read through its rules and never stored.

<a id="keyed_calls_out"></a>`keyed_calls_out`(F) if all of:
  - a node F [has a call to](js-effects.rofl.md#eff_calls) G;
  - [`at`](#at)(F, File, something);
  - unless [`at`](#at)(G, File, something).

<a id="keyed_crosses"></a>`keyed_crosses`(F) either:

1. if [`keyed_calls_out`](#keyed_calls_out)(F);
2. if F [has a call to](js-effects.rofl.md#eff_calls) G and [`keyed_crosses`](#keyed_crosses)(G).

<a id="keyed_hand_need"></a>`keyed_hand_need`(G) if [`keyed_runs_m`](#keyed_runs_m)(G, something).

`keyed_hand_need`(G) if [`keyed_once_need`](#keyed_once_need)(G).

`keyed_hand_need`(I) if all of:
  - [`keyed_once_need`](#keyed_once_need)(G);
  - a class CD [has the method](#class_method_of) G;
  - a node I [stands for an instance of](#inst_of) CD.

`keyed_hand_need`(I) if all of:
  - [`keyed_runs_m`](#keyed_runs_m)(G, something);
  - a class CD [has the method](#class_method_of) G;
  - a node I [stands for an instance of](#inst_of) CD.

<a id="keyed_handed"></a>`keyed_handed`(V) either:

1. if [`keyed_hand_need`](#keyed_hand_need)(V) and [`sx_esc`](js-surface.rofl.md#sx_esc)(V);
2. if all of:
   - [`keyed_hand_need`](#keyed_hand_need)(V);
   - [`node_of`](#node_of)(X, V);
   - an invocation Q [passes](#arg_at) a node X at some index;
   - [`runs_unknown`](#runs_unknown)(Q);
3. if all of:
   - [`keyed_hand_need`](#keyed_hand_need)(V);
   - [`node_of`](#node_of)(O, V);
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
   - [the callee](js-callgraph.rofl.md#callee_of) of a call Q is a node N;
   - [`runs_unknown`](#runs_unknown)(Q).

<a id="keyed_open_to"></a>`keyed_open_to`(M) either:

1. if [`keyed_runs_m`](#keyed_runs_m)(G, M) and [`keyed_handed`](#keyed_handed)(G);
2. if all of:
   - [`keyed_runs_m`](#keyed_runs_m)(G, M);
   - G [is an entry point](js-controlflow.rofl.md#entry_point);
   - unless some class [has the method](#class_method_of) G;
3. if all of:
   - [`keyed_runs_m`](#keyed_runs_m)(G, M);
   - a class CD [has the method](#class_method_of) G;
   - a node I [stands for an instance of](#inst_of) CD;
   - [`keyed_handed`](#keyed_handed)(I);
   - unless [`access`](#access)(G, `own`).

<a id="keyed_noisy"></a>`keyed_noisy`(C, K) either:

1. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) M;
2. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`keyed_runs_m`](#keyed_runs_m)(G, M).

> An `await` or a `yield` hands the turn to whatever is queued; only another
> run of the method puts its own put back. At an `await` that run must have
> started while this one waits (`keyed_overlap`): a call of the method nobody
> waited for (`await m()`) and another call after it, or such a call run more
> than once, or a caller whose own runs overlap, or a call nobody knows. Runs
> one after another, each awaited, do not overlap. A generator's runs live
> until they are exhausted, which the model does not follow, so at a `yield`
> any second run counts (`keyed_many`).

`keyed_noisy`(C, K) either:

1. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, `later`) in the value;
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_overlap`](#keyed_overlap)(M);
2. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, `next`) in the value;
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_many`](#keyed_many)(M).

<a id="keyed_once_need"></a>`keyed_once_need`(M) either:

1. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, something) in the value;
   - [`keyed_again`](#keyed_again)(C, K, M);
2. if [`keyed_caller`](#keyed_caller)(something, something, M).

<a id="keyed_caller"></a>`keyed_caller`(G, Q, F) if [`keyed_called_at`](#keyed_called_at)(G, Q) and F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node Q.

<a id="keyed_called_at"></a>`keyed_called_at`(G, Q) if [`keyed_once_need`](#keyed_once_need)(G) and a call Q [resolves to](js-callgraph.rofl.md#resolves) G.

<a id="keyed_looped"></a>`keyed_looped`(Q) either:

1. if all of:
   - [`keyed_called_at`](#keyed_called_at)(something, Q);
   - [`inside`](#inside)(Lp, Q);
   - [`eff_loop`](js-effects.rofl.md#eff_loop)(Lp);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node Q;
   - [`inside`](#inside)(F, Lp);
2. if all of:
   - [`keyed_called_at`](#keyed_called_at)(something, Q);
   - [`inside`](#inside)(Lp, Q);
   - [`eff_loop`](js-effects.rofl.md#eff_loop)(Lp);
   - unless a node Q [is inside a function](js-controlflow.rofl.md#in_fn).

<a id="keyed_many"></a>`keyed_many`(G) either:

1. if all of:
   - [`keyed_called_at`](#keyed_called_at)(G, Q1);
   - [`keyed_called_at`](#keyed_called_at)(G, Q2);
   - Q1 differs from Q2;
2. if [`keyed_called_at`](#keyed_called_at)(G, Q) and [`keyed_looped`](#keyed_looped)(Q);
3. if [`keyed_caller`](#keyed_caller)(G, something, F) and [`keyed_many`](#keyed_many)(F);
4. if [`keyed_overlap`](#keyed_overlap)(G).

<a id="keyed_unknown_call"></a>`keyed_unknown_call`(G) either:

1. if [`keyed_once_need`](#keyed_once_need)(G) and [`keyed_handed`](#keyed_handed)(G);
2. if all of:
   - [`keyed_once_need`](#keyed_once_need)(G);
   - G [is an entry point](js-controlflow.rofl.md#entry_point);
   - unless some class [has the method](#class_method_of) G;
3. if all of:
   - [`keyed_once_need`](#keyed_once_need)(G);
   - a class CD [has the method](#class_method_of) G;
   - a node I [stands for an instance of](#inst_of) CD;
   - [`keyed_handed`](#keyed_handed)(I);
   - unless [`access`](#access)(G, `own`).

<a id="keyed_awaited"></a>`keyed_awaited`(Q) if [`keyed_called_at`](#keyed_called_at)(something, Q) and [`awaits`](#awaits)(something, Q).

<a id="keyed_left"></a>`keyed_left`(G, Q) if [`keyed_called_at`](#keyed_called_at)(G, Q), unless [`keyed_awaited`](#keyed_awaited)(Q).

<a id="keyed_overlap"></a>`keyed_overlap`(G) either:

1. if [`keyed_unknown_call`](#keyed_unknown_call)(G);
2. if all of:
   - [`keyed_left`](#keyed_left)(G, Q1);
   - [`keyed_called_at`](#keyed_called_at)(G, Q2);
   - Q1 differs from Q2;
3. if [`keyed_left`](#keyed_left)(G, Q) and [`keyed_looped`](#keyed_looped)(Q);
4. if all of:
   - [`keyed_left`](#keyed_left)(G, Q);
   - [`keyed_caller`](#keyed_caller)(G, Q, F);
   - [`keyed_many`](#keyed_many)(F);
5. if [`keyed_caller`](#keyed_caller)(G, something, F) and [`keyed_overlap`](#keyed_overlap)(F);
6. if [`keyed_once_need`](#keyed_once_need)(G) and G [reaches by calling](#eff_reaches) G.

`keyed_noisy`(C, K) either:

1. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`runs_unknown`](#runs_unknown)(Q);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_open_to`](#keyed_open_to)(M);
2. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`keyed_runs_out`](#keyed_runs_out)(G);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_open_to`](#keyed_open_to)(M).

<a id="keyed_out"></a>`keyed_out`(V, C, P, R, K, Meth) if all of:
  - a node V [is put before](#keyed_put_before) a call C;
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
  - [`keyed_put_site`](#keyed_put_site)(P, H, V, B, J);
  - [`keyed_remover`](#keyed_remover)(R, C, K, Meth);
  - J < K.

<a id="keyed_taken_out"></a>A node V is taken out before a call C by a call R either:

1. if [`keyed_out`](#keyed_out)(V, C, something, R, K, "clear"), unless [`keyed_noisy`](#keyed_noisy)(C, K);
2. if all of:
   - [`keyed_out`](#keyed_out)(V, C, P, R, K, something);
   - [`keyed_key`](#keyed_key)(P, Key);
   - [`keyed_key`](#keyed_key)(R, Key);
   - unless [`keyed_noisy`](#keyed_noisy)(C, K);
3. if all of:
   - [`keyed_out`](#keyed_out)(V, C, P, R, K, something);
   - [`keyed_same_name`](#keyed_same_name)(P, R);
   - [`keyed_same_name`](#keyed_same_name)(P, C);
   - unless [`keyed_noisy`](#keyed_noisy)(C, K).

> TAKEN OUT BY A CALL between the put and the read: a statement that is a call
> of one function that removes the key (or clears) whenever it runs takes the
> put out; a call that may run a removal of a key that may be the same, or an
> await or a yield where one exists, leaves the put in an order not known.

<a id="keyed_dsure_at"></a>`keyed_dsure_at`(G, H, D, K) either:

1. if [`keyed_body_stmt`](#keyed_body_stmt)(G, K, D) and [`keyed_drop`](#keyed_drop)(D, H);
2. if all of:
   - [`keyed_body_stmt`](#keyed_body_stmt)(G, K, Q);
   - [`keyed_one_target`](#keyed_one_target)(Q, G2);
   - [`keyed_dsure`](#keyed_dsure)(G2, H, D).

<a id="keyed_dsure"></a>`keyed_dsure`(G, H, D) if [`keyed_dsure_at`](#keyed_dsure_at)(G, H, D, K), unless [`keyed_early`](#keyed_early)(G, K).

<a id="keyed_vspan"></a>`keyed_vspan`(V, C, P, S, M) either:

1. if all of:
   - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
   - [`keyed_put_site`](#keyed_put_site)(P, H, V, B, J);
   - J < I;
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
   - J < L;
   - L < I;
   - M [is nearest to](#nearest_v) a node B;
2. if all of:
   - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
   - [`keyed_put_site`](#keyed_put_site)(P, H, V, B, J);
   - J < I;
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
   - J < L;
   - L < I;
   - M is `top`;
   - unless a node B [is inside a function](js-controlflow.rofl.md#in_fn).

<a id="keyed_vbetween"></a>`keyed_vbetween`(V, C, P, Q) either:

1. if all of:
   - [`keyed_vspan`](#keyed_vspan)(V, C, P, S, M);
   - M [is nearest to](#nearest_v) a node Q;
   - [`inside`](#inside)(S, Q);
2. if all of:
   - [`keyed_vspan`](#keyed_vspan)(V, C, P, S, `top`);
   - [`inside`](#inside)(S, Q);
   - unless a node Q [is inside a function](js-controlflow.rofl.md#in_fn);
3. if [`keyed_vspan`](#keyed_vspan)(V, C, P, Q, M) and M [is nearest to](#nearest_v) a node Q;
4. if [`keyed_vspan`](#keyed_vspan)(V, C, P, Q, `top`), unless a node Q [is inside a function](js-controlflow.rofl.md#in_fn).

<a id="keyed_vdiffers"></a>`keyed_vdiffers`(D, P) if all of:
  - [`keyed_vdrop_cand`](#keyed_vdrop_cand)(D, P);
  - [`keyed_key`](#keyed_key)(D, K1);
  - [`keyed_key`](#keyed_key)(P, K2);
  - K1 differs from K2.

<a id="keyed_vdrop_cand"></a>`keyed_vdrop_cand`(D, P) if all of:
  - [`keyed_vbetween`](#keyed_vbetween)(something, C, P, something);
  - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
  - [`keyed_drop`](#keyed_drop)(D, H).

<a id="keyed_vdrop_at"></a>`keyed_vdrop_at`(V, C, Q, D) if all of:
  - [`keyed_vbetween`](#keyed_vbetween)(V, C, P, Q);
  - [`keyed_vdrop_cand`](#keyed_vdrop_cand)(D, P);
  - unless [`keyed_vdiffers`](#keyed_vdiffers)(D, P).

<a id="keyed_vdrop_may"></a>`keyed_vdrop_may`(V, C) either:

1. if all of:
   - [`keyed_vdrop_at`](#keyed_vdrop_at)(V, C, Q, D);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - G2 [is nearest to](#nearest_v) a node D;
   - [`dwalk_v`](#dwalk_v)(G, G2);
   - unless [`keyed_vsure_out`](#keyed_vsure_out)(V, C, Q);
2. if [`keyed_vdrop_at`](#keyed_vdrop_at)(V, C, Q, something) and [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, something) in the value.

<a id="keyed_vsure_out"></a>`keyed_vsure_out`(V, C, Q) if all of:
  - [`keyed_vbetween`](#keyed_vbetween)(V, C, P, Q);
  - [`nth`](#nth)(B, something, Q);
  - [`discards`](#discards)(B, Q);
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, something);
  - [`keyed_one_target`](#keyed_one_target)(Q, G);
  - [`keyed_dsure`](#keyed_dsure)(G, H, D);
  - [`keyed_dsure_key`](#keyed_dsure_key)(D, P).

<a id="keyed_dsure_key"></a>`keyed_dsure_key`(D, P) either:

1. if [`keyed_on`](#keyed_on)(D, something, something, "clear") and [`keyed_vdrop_cand`](#keyed_vdrop_cand)(D, P);
2. if all of:
   - [`keyed_vdrop_cand`](#keyed_vdrop_cand)(D, P);
   - [`keyed_key`](#keyed_key)(D, K);
   - [`keyed_key`](#keyed_key)(P, K).

A node is taken out before a call C by a call Q if [`keyed_vsure_out`](#keyed_vsure_out)(it, C, Q), unless [`keyed_noisy_at`](#keyed_noisy_at)(C, Q).

<a id="keyed_noisy_at"></a>`keyed_noisy_at`(C, Q) if all of:
  - [`keyed_vsure_out`](#keyed_vsure_out)(something, C, Q);
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, something);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
  - [`step_in`](js-structure.rofl.md#step_in)(S, Q);
  - [`keyed_noisy`](#keyed_noisy)(C, L).

> PRESENT AT A GET: a put of the same key for certain, in a statement of its
> own earlier in the list, ran; nothing between them may have taken it out (a
> delete or a clear of the collection by any name whose key may be the same,
> `keyed_drop`): none written in the statements between, none in a function a
> call between may run, none run by code outside the model that was handed the
> collection or such a function, none queued behind an `await`, and on a field
> no other run of the method (`keyed_noisy` over the same span). Elsewhere a
> get may find no entry and read `undefined`.

<a id="keyed_fill_cand"></a>`keyed_fill_cand`(C, P, J) if all of:
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
  - [`keyed_call`](#keyed_call)(C, H, Get, something, something);
  - [`keyed_holder`](#keyed_holder)(H, Pk);
  - [`keyed_store`](#keyed_store)(Pk, Put, Get);
  - [`keyed_step`](#keyed_step)(P, H, Put, B, J);
  - J < I.

`keyed_want`(X) either:

1. if [`keyed_drop`](#keyed_drop)(D, something) and [`keyed_key_arg`](#keyed_key_arg)(D, X);
2. if [`keyed_put_of`](#keyed_put_of)(P, something, something) and [`keyed_key_arg`](#keyed_key_arg)(P, X);
3. if [`keyed_read_site`](#keyed_read_site)(C, something, something, something) and [`keyed_key_arg`](#keyed_key_arg)(C, X).

<a id="keyed_fill"></a>`keyed_fill`(C, J) if all of:
  - [`keyed_fill_cand`](#keyed_fill_cand)(C, P, J);
  - [`keyed_key`](#keyed_key)(P, K);
  - [`keyed_key`](#keyed_key)(C, K).

> or a statement that is nothing but a call of one function that puts it for
> certain whenever it runs (`keyed_sure`): the put, or such a call, is a
> statement of its body with no `return` in a statement before it, and nothing
> the function runs removes from the collection. A method is called on `this`.

<a id="keyed_stmt_need"></a>`keyed_stmt_need`(G) either:

1. if [`keyed_fn_need`](#keyed_fn_need)(G);
2. if [`drops_any`](#drops_any)(G).

<a id="keyed_body_stmt"></a>`keyed_body_stmt`(G, K, X) if all of:
  - [`keyed_stmt_need`](#keyed_stmt_need)(G);
  - [`body`](#body)(G, Gb);
  - [`nth`](#nth)(Gb, K, X);
  - [`discards`](#discards)(Gb, X).

<a id="keyed_early"></a>`keyed_early`(G, K) either:

1. if all of:
   - [`keyed_body_stmt`](#keyed_body_stmt)(G, K, something);
   - G [is nearest to](#nearest_v) a node R;
   - [`exits`](#exits)(R, `return`);
   - [`body`](#body)(G, Gb);
   - [`seq_at`](js-structure.rofl.md#seq_at)(Gb, L, S);
   - L < K;
   - [`step_in`](js-structure.rofl.md#step_in)(S, R);
2. if all of:
   - [`keyed_body_stmt`](#keyed_body_stmt)(G, K, something);
   - [`body`](#body)(G, Gb);
   - [`seq_at`](js-structure.rofl.md#seq_at)(Gb, L, R);
   - L < K;
   - [`exits`](#exits)(R, `return`).

<a id="keyed_two_targets"></a>`keyed_two_targets`(Q) if all of:
  - a call Q [resolves to](js-callgraph.rofl.md#resolves) X;
  - Q [resolves to](js-callgraph.rofl.md#resolves) B;
  - X differs from B.

> a call of a function of another file reaches the collection only where it left
> its file, and there `keyed_lost` holds whatever the call does

<a id="keyed_local_call"></a>`keyed_local_call`(Q, G) if all of:
  - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
  - [`at`](#at)(Q, F, something);
  - [`at`](#at)(G, F, something);
  - unless [`keyed_two_targets`](#keyed_two_targets)(Q).

<a id="keyed_this_call"></a>`keyed_this_call`(Q) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call Q is a node N;
  - [`object_of`](js-structure.rofl.md#object_of)(N, T);
  - [`this`](#this)(T).

<a id="keyed_one_target"></a>`keyed_one_target`(Q, G) either:

1. if all of:
   - [`keyed_local_call`](#keyed_local_call)(Q, G);
   - unless some class [has the method](#class_method_of) G;
   - unless [`async`](#async)(G);
   - unless [`generator`](#generator)(G);
2. if all of:
   - [`keyed_local_call`](#keyed_local_call)(Q, G);
   - some class [has the method](#class_method_of) G;
   - [`keyed_this_call`](#keyed_this_call)(Q);
   - unless [`async`](#async)(G);
   - unless [`generator`](#generator)(G);
3. if all of:
   - [`keyed_local_call`](#keyed_local_call)(Q, G);
   - [`private_method`](#private_method)(G);
   - [`keyed_this_call`](#keyed_this_call)(Q);
   - unless [`async`](#async)(G);
   - unless [`generator`](#generator)(G).

<a id="keyed_sure_at"></a>`keyed_sure_at`(G, H, P, K) either:

1. if [`keyed_body_stmt`](#keyed_body_stmt)(G, K, P) and [`keyed_put_of`](#keyed_put_of)(P, H, something);
2. if all of:
   - [`keyed_body_stmt`](#keyed_body_stmt)(G, K, Q);
   - [`keyed_one_target`](#keyed_one_target)(Q, G2);
   - [`keyed_sure`](#keyed_sure)(G2, H, P).

<a id="keyed_g_drops"></a>`keyed_g_drops`(G, H) either:

1. if all of:
   - [`keyed_hop_fn`](#keyed_hop_fn)(G, H);
   - [`keyed_drop`](#keyed_drop)(D, H);
   - G [is nearest to](#nearest_v) a node D;
2. if all of:
   - [`keyed_hop_fn`](#keyed_hop_fn)(G, H);
   - [`keyed_drop`](#keyed_drop)(D, H);
   - G2 [is nearest to](#nearest_v) a node D;
   - [`dwalk_hop`](#dwalk_hop)(G, G2).

> What a run may remove from a collection is asked of a few functions; the calls are walked down from those alone,
> and only into a function that may remove anything (`drops_any`, one row a function): the pairs of every function
> with every function it reaches grew with the square of the corpus.

<a id="keyed_dropper"></a>`keyed_dropper`(G) if [`keyed_drop`](#keyed_drop)(D, something) and G [is nearest to](#nearest_v) a node D.

<a id="drops_any"></a>`drops_any`(G) either:

1. if [`keyed_dropper`](#keyed_dropper)(G);
2. if G [has a call to](js-effects.rofl.md#eff_calls) H and [`drops_any`](#drops_any)(H).

<a id="dcall"></a>`dcall`(F, H) if a node F [has a call to](js-effects.rofl.md#eff_calls) H and [`drops_any`](#drops_any)(H).

> the walks are answered from the graph of those calls, cycles and all: no pair of them is stored

`dreach` holds of each node and every node a path of `dcall` leads to.

`dwalk_hop` of S and Y is read through its rules and never stored.

`dwalk_v` of S and Y is read through its rules and never stored.

`dwalk_p` of S and Y is read through its rules and never stored.

<a id="dwalk_hop"></a>`dwalk_hop`(G, N) either:

1. if [`keyed_hop_fn`](#keyed_hop_fn)(G, something), [`drops_any`](#drops_any)(G), and N is G;
2. if all of:
   - [`keyed_hop_fn`](#keyed_hop_fn)(G, something);
   - [`drops_any`](#drops_any)(G);
   - [`dreach`](#dreach)(G, N).

<a id="dwalk_v"></a>`dwalk_v`(G, N) either:

1. if all of:
   - [`keyed_vdrop_at`](#keyed_vdrop_at)(something, something, Q, something);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`drops_any`](#drops_any)(G);
   - N is G;
2. if all of:
   - [`keyed_vdrop_at`](#keyed_vdrop_at)(something, something, Q, something);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`drops_any`](#drops_any)(G);
   - [`dreach`](#dreach)(G, N).

<a id="dwalk_p"></a>`dwalk_p`(F, N) either:

1. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, something);
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`drops_any`](#drops_any)(F);
   - N is F;
2. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, something);
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`drops_any`](#drops_any)(F);
   - [`dreach`](#dreach)(F, N).

<a id="keyed_sure"></a>`keyed_sure`(G, H, P) if all of:
  - [`keyed_sure_at`](#keyed_sure_at)(G, H, P, K);
  - unless [`keyed_early`](#keyed_early)(G, K);
  - unless [`keyed_g_drops`](#keyed_g_drops)(G, H).

<a id="keyed_fill_call"></a>`keyed_fill_call`(C, P, J) if all of:
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, I);
  - [`keyed_call`](#keyed_call)(C, H, something, something, something);
  - [`nth`](#nth)(B, J, Q);
  - [`discards`](#discards)(B, Q);
  - J < I;
  - [`keyed_one_target`](#keyed_one_target)(Q, G);
  - [`keyed_sure`](#keyed_sure)(G, H, P).

`keyed_fill`(C, J) if all of:
  - [`keyed_fill_call`](#keyed_fill_call)(C, P, J);
  - [`keyed_key`](#keyed_key)(P, K);
  - [`keyed_key`](#keyed_key)(C, K).

> on a field, a method reads what the constructor put for certain: every
> instance ran it first. Unless a removal of the key may run anywhere else
> (methods run in any order), the method may run in the constructor before the
> put, or the collection left the model.

<a id="keyed_ctor_put"></a>`keyed_ctor_put`(C, P, J) either:

1. if all of:
   - [`keyed_shared`](#keyed_shared)(C, H);
   - [`keyed_call`](#keyed_call)(C, H, Get, something, something);
   - [`keyed_holder`](#keyed_holder)(H, Pk);
   - [`keyed_store`](#keyed_store)(Pk, Put, Get);
   - [`keyed_born`](#keyed_born)(H, Body);
   - [`keyed_step`](#keyed_step)(P, H, Put, Body, J);
2. if all of:
   - [`keyed_shared`](#keyed_shared)(C, H);
   - [`keyed_call`](#keyed_call)(C, H, something, something, something);
   - [`keyed_born`](#keyed_born)(H, Body);
   - [`nth`](#nth)(Body, J, Q);
   - [`discards`](#discards)(Body, Q);
   - [`keyed_one_target`](#keyed_one_target)(Q, G);
   - [`keyed_sure`](#keyed_sure)(G, H, P).

<a id="keyed_fill_ctor"></a>`keyed_fill_ctor`(C, J) if all of:
  - [`keyed_ctor_put`](#keyed_ctor_put)(C, P, J);
  - [`keyed_key`](#keyed_key)(P, K);
  - [`keyed_key`](#keyed_key)(C, K).

<a id="keyed_pair"></a>`keyed_pair`(C, D) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, something);
  - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
  - [`keyed_drop`](#keyed_drop)(D, H).

<a id="keyed_before_put"></a>`keyed_before_put`(C, J, Q) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J);
  - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
  - [`keyed_born`](#keyed_born)(H, Body);
  - [`body`](#body)(Ct, Body);
  - [`seq_at`](js-structure.rofl.md#seq_at)(Body, L, S);
  - L < J;
  - Ct [is nearest to](#nearest_v) a node Q;
  - [`step_in`](js-structure.rofl.md#step_in)(S, Q).

<a id="keyed_lost_ctor"></a>`keyed_lost_ctor`(C, J) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J);
  - [`keyed_pair`](#keyed_pair)(C, D);
  - unless [`keyed_differs`](#keyed_differs)(D, C);
  - unless [`keyed_drop_early`](#keyed_drop_early)(C, J, D);
  - unless [`keyed_healed`](#keyed_healed)(C, D).

<a id="keyed_drop_early"></a>`keyed_drop_early`(C, J, D) if [`keyed_before_put`](#keyed_before_put)(C, J, D).

`keyed_target`(M) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, something);
  - [`keyed_read_site`](#keyed_read_site)(C, something, B, something);
  - [`body`](#body)(M, B).

`keyed_lost_ctor`(C, J) either:

1. if all of:
   - [`keyed_before_put`](#keyed_before_put)(C, J, Q);
   - [`keyed_read_site`](#keyed_read_site)(C, something, B, something);
   - [`body`](#body)(M, B);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`keyed_runs_m`](#keyed_runs_m)(G, M);
2. if all of:
   - [`keyed_before_put`](#keyed_before_put)(C, J, Q);
   - [`keyed_read_site`](#keyed_read_site)(C, something, B, something);
   - [`body`](#body)(M, B);
   - [`runs_unknown`](#runs_unknown)(Q);
   - [`keyed_open_to`](#keyed_open_to)(M);
3. if all of:
   - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J);
   - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
   - [`keyed_made`](#keyed_made)(H, X);
   - [`keyed_handed`](#keyed_handed)(X).

<a id="keyed_present"></a>`keyed_present`(C) if [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J), unless [`keyed_lost_ctor`](#keyed_lost_ctor)(C, J).

<a id="keyed_filled"></a>`keyed_filled`(H) if [`keyed_holder`](#keyed_holder)(H, something).

<a id="keyed_made"></a>`keyed_made`(H, X) either:

1. if [`keyed_filled`](#keyed_filled)(H), [`assign`](#assign)(H, something, X), and X differs from H;
2. if [`keyed_filled`](#keyed_filled)(H) and [`value`](#value)(H, X).

> a removal in another file is not followed: where the collection left its
> file, a call between that reaches another file may remove anything

<a id="keyed_drop"></a>`keyed_drop`(D, H) if all of:
  - [`keyed_made`](#keyed_made)(H, X);
  - [`keyed_on`](#keyed_on)(D, X, P, Meth);
  - [`keyed_remove`](#keyed_remove)(P, Meth);
  - [`at`](#at)(H, File, something);
  - [`at`](#at)(D, File, something).

`keyed_pair`(C, D) if all of:
  - [`keyed_fill`](#keyed_fill)(C, something);
  - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
  - [`keyed_drop`](#keyed_drop)(D, H).

<a id="keyed_differs"></a>`keyed_differs`(D, C) if all of:
  - [`keyed_pair`](#keyed_pair)(C, D);
  - [`keyed_key`](#keyed_key)(D, K1);
  - [`keyed_key`](#keyed_key)(C, K2);
  - K1 differs from K2.

<a id="keyed_drop_may"></a>`keyed_drop_may`(C, J, D) if all of:
  - [`keyed_fill`](#keyed_fill)(C, J);
  - [`keyed_pair`](#keyed_pair)(C, D);
  - unless [`keyed_differs`](#keyed_differs)(D, C);
  - unless [`keyed_healed`](#keyed_healed)(C, D).

<a id="keyed_drop_fn"></a>`keyed_drop_fn`(G) if all of:
  - [`keyed_pair`](#keyed_pair)(C, D);
  - G [is nearest to](#nearest_v) a node D;
  - unless [`keyed_differs`](#keyed_differs)(D, C).

> a removal its own function undoes: a later statement of that function puts
> the read's key back for certain, and nothing from the removal's statement to
> that put may run the read (the read itself, a call that reaches its
> function, code outside the model handed it, an await or a yield). Whenever
> the function returns, the entry is there.

<a id="keyed_heal_at"></a>`keyed_heal_at`(C, D, G, L, K) if all of:
  - [`keyed_pair`](#keyed_pair)(C, D);
  - G [is nearest to](#nearest_v) a node D;
  - [`body`](#body)(G, Gb);
  - [`seq_at`](js-structure.rofl.md#seq_at)(Gb, L, S);
  - [`step_in`](js-structure.rofl.md#step_in)(S, D);
  - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
  - [`keyed_sure_at`](#keyed_sure_at)(G, H, P, K);
  - L < K;
  - [`keyed_key`](#keyed_key)(P, Kk);
  - [`keyed_key`](#keyed_key)(C, Kk);
  - unless [`keyed_early`](#keyed_early)(G, K).

<a id="keyed_heal_fn"></a>`keyed_heal_fn`(C, F) if [`keyed_heal_at`](#keyed_heal_at)(C, something, something, something, something) and F [is nearest to](#nearest_v) a node C.

`keyed_target`(F) if [`keyed_heal_fn`](#keyed_heal_fn)(something, F).

<a id="keyed_heal_span"></a>`keyed_heal_span`(C, D, Q) if all of:
  - [`keyed_heal_at`](#keyed_heal_at)(C, D, G, L, K);
  - G [is nearest to](#nearest_v) a node Q;
  - [`body`](#body)(G, Gb);
  - [`seq_at`](js-structure.rofl.md#seq_at)(Gb, J, S);
  - L <= J;
  - J <= K;
  - [`step_in`](js-structure.rofl.md#step_in)(S, Q).

<a id="keyed_heal_broken"></a>`keyed_heal_broken`(C, D) either:

1. if [`keyed_heal_span`](#keyed_heal_span)(C, D, C);
2. if all of:
   - [`keyed_heal_span`](#keyed_heal_span)(C, D, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`keyed_heal_fn`](#keyed_heal_fn)(C, F);
   - [`keyed_runs_m`](#keyed_runs_m)(G, F);
3. if all of:
   - [`keyed_heal_span`](#keyed_heal_span)(C, D, Q);
   - [`runs_unknown`](#runs_unknown)(Q);
   - [`keyed_heal_fn`](#keyed_heal_fn)(C, F);
   - [`keyed_open_to`](#keyed_open_to)(F);
4. if [`keyed_heal_span`](#keyed_heal_span)(C, D, Q) and [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, something) in the value.

<a id="keyed_healed"></a>`keyed_healed`(C, D) if [`keyed_heal_at`](#keyed_heal_at)(C, D, something, something, something), unless [`keyed_heal_broken`](#keyed_heal_broken)(C, D).

`keyed_target`(G) if [`keyed_drop_fn`](#keyed_drop_fn)(G).

`keyed_hand_need`(X) if [`keyed_made`](#keyed_made)(something, X).

> the span's own code: the statements after the put up to the read, outside
> any function written there

<a id="keyed_pspan"></a>`keyed_pspan`(C, J, S, M) if all of:
  - [`keyed_fill`](#keyed_fill)(C, J);
  - [`keyed_read_site`](#keyed_read_site)(C, something, B, I);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
  - J < L;
  - L <= I;
  - M [is nearest to](#nearest_v) a node B.

<a id="keyed_pspan_top"></a>`keyed_pspan_top`(C, J, S) if all of:
  - [`keyed_fill`](#keyed_fill)(C, J);
  - [`keyed_read_site`](#keyed_read_site)(C, something, B, I);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
  - J < L;
  - L <= I;
  - unless a node B [is inside a function](js-controlflow.rofl.md#in_fn).

<a id="keyed_pbetween"></a>`keyed_pbetween`(C, J, Q) either:

1. if all of:
   - [`keyed_pspan`](#keyed_pspan)(C, J, S, M);
   - M [is nearest to](#nearest_v) a node Q;
   - [`inside`](#inside)(S, Q);
   - Q differs from C;
   - unless [`inside`](#inside)(Q, C);
2. if all of:
   - [`keyed_pspan_top`](#keyed_pspan_top)(C, J, S);
   - [`inside`](#inside)(S, Q);
   - Q differs from C;
   - unless a node Q [is inside a function](js-controlflow.rofl.md#in_fn);
   - unless [`inside`](#inside)(Q, C).

<a id="keyed_lost"></a>`keyed_lost`(C, J) either:

1. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - [`keyed_read_site`](#keyed_read_site)(C, something, B, I);
   - [`step_in`](js-structure.rofl.md#step_in)(S, D);
   - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, S);
   - J < L;
   - L <= I;
2. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
3. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`dwalk_p`](#dwalk_p)(F, G);
4. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, something) in the value.

<a id="keyed_outside_at"></a>`keyed_outside_at`(C, J) either:

1. if [`keyed_pbetween`](#keyed_pbetween)(C, J, Q) and [`runs_unknown`](#runs_unknown)(Q);
2. if all of:
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`keyed_runs_out`](#keyed_runs_out)(G).

`keyed_lost`(C, J) if all of:
  - [`keyed_outside_at`](#keyed_outside_at)(C, J);
  - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
  - [`keyed_made`](#keyed_made)(H, X);
  - [`keyed_handed`](#keyed_handed)(X).

<a id="keyed_leaves"></a>`keyed_leaves`(C, J) either:

1. if all of:
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`at`](#at)(C, File, something);
   - unless [`at`](#at)(G, File, something);
2. if all of:
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - a call Q [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`at`](#at)(C, File, something);
   - [`at`](#at)(G, File, something);
   - [`keyed_crosses`](#keyed_crosses)(G).

`keyed_lost`(C, J) either:

1. if all of:
   - [`keyed_leaves`](#keyed_leaves)(C, J);
   - [`keyed_read_site`](#keyed_read_site)(C, H, something, something);
   - [`keyed_made`](#keyed_made)(H, X);
   - [`sx_esc`](js-surface.rofl.md#sx_esc)(X);
2. if all of:
   - [`keyed_outside_at`](#keyed_outside_at)(C, J);
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_open_to`](#keyed_open_to)(G).

`keyed_again`(C, J, M) if all of:
  - [`keyed_fill`](#keyed_fill)(C, J);
  - [`keyed_shared`](#keyed_shared)(C, H);
  - [`keyed_read_site`](#keyed_read_site)(C, H, B, something);
  - [`body`](#body)(M, B).

`keyed_lost`(C, J) if [`keyed_fill`](#keyed_fill)(C, J) and [`keyed_noisy`](#keyed_noisy)(C, J).

`keyed_present`(C) if [`keyed_fill`](#keyed_fill)(C, J), unless [`keyed_lost`](#keyed_lost)(C, J).

> THE FLOW READS A COLLECTION WHOLE: a get, a walk, a forEach see every put of
> a key of the value they read. The order above judges the flow (which calls
> reach what, which keys are one), so what it rules out cannot feed the flow
> back; it is a view over it, `read_holds_lit` / `read_holds_node` below.

In the flow:

<a id="keyed_read"></a>`keyed_read`(C, V) if [`keyed_get`](#keyed_get)(C, X, K) and [`keyed_put`](#keyed_put)(X, K, V).

> a key that is an object (`wm.set(el, v)`, `wm.get(el)`) is the object itself

<a id="keyed_put_obj"></a>`keyed_put_obj`(X, N, V) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Put);
  - [`keyed_store`](#keyed_store)(P, Put, something);
  - an invocation C [passes](#arg_at) a node Y at 0;
  - [`node_of`](#node_of)(Y, N);
  - C [passes](#arg_at) a node V at 1.

`keyed_read`(C, V) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Get);
  - [`keyed_store`](#keyed_store)(P, something, Get);
  - an invocation C [passes](#arg_at) a node Y at 0;
  - [`node_of`](#node_of)(Y, N);
  - [`keyed_put_obj`](#keyed_put_obj)(X, N, V);
  - unless [`argument_at`](js-structure.rofl.md#argument_at)(C, 1, something).

`may_be`(C, VK, Val) if [`keyed_read`](#keyed_read)(C, V) and [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val).

> the walks: position 0 of the head's pattern is a key, position 1 a value;
> forEach's callback takes (value, key)

<a id="keyed_walk"></a>`keyed_walk`(S, D, X) if all of:
  - [`iterates`](#iterates)(S, H, R);
  - [`for_of`](js-structure.rofl.md#for_of)(S);
  - [`parent`](#parent)(H, D);
  - [`decl`](#decl)(D, something);
  - [`node_of`](#node_of)(R, X);
  - [`keyed_obj`](#keyed_obj)(X, something).

<a id="keyed_walk_at"></a>`keyed_walk_at`(E, D, Pos) if all of:
  - [`keyed_walk`](#keyed_walk)(something, D, something);
  - D [destructures](#destructures_at) Local at Pos in File;
  - [`binder_read`](#binder_read)(D, Local, File, E).

`may_be`(E, VK, Val) either:

1. if all of:
   - [`keyed_walk`](#keyed_walk)(something, D, X);
   - [`keyed_put`](#keyed_put)(X, something, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
   - [`keyed_walk_at`](#keyed_walk_at)(E, D, 1);
2. if all of:
   - [`keyed_walk`](#keyed_walk)(something, D, X);
   - [`keyed_put`](#keyed_put)(X, Val, something);
   - [`keyed_walk_at`](#keyed_walk_at)(E, D, 0);
   - VK is `lit`;
3. if all of:
   - [`keyed_walk`](#keyed_walk)(something, D, X);
   - [`keyed_put_obj`](#keyed_put_obj)(X, something, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
   - [`keyed_walk_at`](#keyed_walk_at)(E, D, 1);
4. if all of:
   - [`keyed_walk`](#keyed_walk)(something, D, X);
   - [`keyed_put_obj`](#keyed_put_obj)(X, Val, something);
   - [`keyed_walk_at`](#keyed_walk_at)(E, D, 0);
   - VK is `node`.

<a id="sx_keach"></a>`sx_keach`(C, F, X) if all of:
  - [`keyed_on`](#keyed_on)(C, X, something, "forEach");
  - an invocation C [passes](#arg_at) a node Y at 0;
  - [`node_of`](#node_of)(Y, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

<a id="keyed_each_at"></a>`keyed_each_at`(U, C, X, Pos) if all of:
  - [`sx_keach`](#sx_keach)(C, F, X);
  - F [takes](#param_of) Name at Pos;
  - F [uses](#param_use) Name at a node U.

`may_be`(U, VK, Val) either:

1. if all of:
   - [`keyed_each_at`](#keyed_each_at)(U, something, X, 0);
   - [`keyed_put`](#keyed_put)(X, something, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
2. if all of:
   - [`keyed_each_at`](#keyed_each_at)(U, something, X, 1);
   - [`keyed_put`](#keyed_put)(X, Val, something);
   - VK is `lit`;
3. if all of:
   - [`keyed_each_at`](#keyed_each_at)(U, something, X, 0);
   - [`keyed_put_obj`](#keyed_put_obj)(X, something, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
4. if all of:
   - [`keyed_each_at`](#keyed_each_at)(U, something, X, 1);
   - [`keyed_put_obj`](#keyed_put_obj)(X, Val, something);
   - VK is `node`.

> WHAT A READ HOLDS AT ITS MOMENT: the flow's value, but at a read of a
> collection only the puts the order leaves it.

<a id="keyed_read_ordered"></a>A call reads back the value put before it V if all of:
  - [`keyed_read`](#keyed_read)(it, V);
  - V [is put before](#keyed_put_before) it;
  - unless [`keyed_vdrop_may`](#keyed_vdrop_may)(V, it);
  - unless V [is taken out before](#keyed_taken_out) it by some call.

<a id="keyed_read_unordered"></a>A call C may read back the value put in an order not known V either:

1. if all of:
   - [`keyed_read`](#keyed_read)(C, V);
   - V [is put before](#keyed_put_before) C;
   - [`keyed_vdrop_may`](#keyed_vdrop_may)(V, C);
   - unless V [is taken out before](#keyed_taken_out) C by some call;
2. if [`keyed_read`](#keyed_read)(C, V) and V neither [is put before](#keyed_put_before) C nor [is put after](#keyed_put_after) C.

<a id="keyed_holds"></a>`keyed_holds`(C, V) if a call C [reads back](#keyed_read_ordered) the value put before it V.

`keyed_holds`(C, V) if a call C [may read back](#keyed_read_unordered) the value put in an order not known V.

`keyed_holds`(E, V) if all of:
  - [`keyed_walk_at`](#keyed_walk_at)(E, D, 1);
  - [`keyed_walk`](#keyed_walk)(S, D, X);
  - [`keyed_put`](#keyed_put)(X, something, V);
  - unless a node V [is put after](#keyed_put_after) a call S or V [is taken out before](#keyed_taken_out) S by some call.

`keyed_holds`(U, V) if all of:
  - [`keyed_each_at`](#keyed_each_at)(U, C, X, 0);
  - [`keyed_put`](#keyed_put)(X, something, V);
  - unless a node V [is put after](#keyed_put_after) a call C or V [is taken out before](#keyed_taken_out) C by some call.

<a id="keyed_holds_key"></a>`keyed_holds_key`(E, K) either:

1. if all of:
   - [`keyed_walk_at`](#keyed_walk_at)(E, D, 0);
   - [`keyed_walk`](#keyed_walk)(S, D, X);
   - [`keyed_put`](#keyed_put)(X, K, V);
   - unless a node V [is put after](#keyed_put_after) a call S or V [is taken out before](#keyed_taken_out) S by some call;
2. if all of:
   - [`keyed_each_at`](#keyed_each_at)(E, C, X, 1);
   - [`keyed_put`](#keyed_put)(X, K, V);
   - unless a node V [is put after](#keyed_put_after) a call C or V [is taken out before](#keyed_taken_out) C by some call.

<a id="keyed_viewed"></a>`keyed_viewed`(C) either:

1. if [`keyed_read`](#keyed_read)(C, something);
2. if [`keyed_walk_at`](#keyed_walk_at)(C, something, something);
3. if [`keyed_each_at`](#keyed_each_at)(C, something, something, something).

`read_holds_node` of E and N is read through its rules and never stored.

`read_holds_lit` of E and L is read through its rules and never stored.

<a id="read_holds_node"></a>`read_holds_node`(E, N) either:

1. if [`node_of`](#node_of)(E, N), unless [`keyed_viewed`](#keyed_viewed)(E);
2. if [`keyed_holds`](#keyed_holds)(E, V) and [`node_of`](#node_of)(V, N).

<a id="read_holds_lit"></a>`read_holds_lit`(E, L) either:

1. if all of:
   - [`lit_of`](#lit_of)(E, L);
   - unless [`keyed_viewed`](#keyed_viewed)(E);
   - unless [`member_viewed`](#member_viewed)(E);
2. if [`member_viewed`](#member_viewed)(E), [`lit_of`](#lit_of)(E, L), and L differs from `undefined`;
3. if [`member_may_lack`](#member_may_lack)(E) and L is `undefined`;
4. if all of:
   - [`member_unset`](#member_unset)(E, O, Key);
   - [the member](#member_value) Key of a node O holds a node V;
   - [`lit_of`](#lit_of)(V, `undefined`);
   - L is `undefined`;
5. if [`keyed_holds`](#keyed_holds)(E, V) and [`lit_of`](#lit_of)(V, L);
6. if [`keyed_holds_key`](#keyed_holds_key)(E, L);
7. if all of:
   - [`keyed_read`](#keyed_read)(E, something);
   - L is `undefined`;
   - unless [`keyed_present`](#keyed_present)(E).

## 8. Reading a property off a value

> An object literal and a class are identical to the question "can it answer
> `.k`". `member_value` names the node a member HOLDS and judges nothing about
> it; what that node may be is `may_be_lit`/`may_be_node`, one step later.

In the code:

<a id="obj_lit"></a>`obj_lit`(O) if [`object`](#object)(O), unless [`decl`](#decl)(O, `enum`).

> the members of an object literal: a property holds a value, a method is itself a function

<a id="obj_prop"></a>`obj_prop`(O, P, V) if [`obj_lit`](#obj_lit)(O), [`has`](#has)(O, P), and [`value`](#value)(P, V).

<a id="obj_method"></a>`obj_method`(O, a [function](js-callgraph.rofl.md#fn_node) M) if [`obj_lit`](#obj_lit)(O) and [`has`](#has)(O, M).

In the flow:

<a id="obj_like"></a>A node O is object like either:

1. if [`obj_lit`](#obj_lit)(O);
2. if [`class`](#class)(O).

> An INSTANCE is not its class. The class node is the class object (`C`, and
> `this` in a static member); `made(E, C)` is the instance the `new` at E makes
> (section 12), `inst(C)` the one code outside the model makes; each answers the
> prototype half and whatever is written onto it.

The member Key of a node I holds a node V if [`isa`](#isa)(I, CD) and [the instance member](#class_member_proto) Key of a class CD is V.

> `arguments[I]` in a function is what its calls hand it at I

<a id="args_read"></a>`args_read`(N, F, I) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`ref`](#ref)(O, "arguments");
  - a node N [selects](#selects) I;
  - `int` is type_of(I);
  - F [is nearest to](#nearest_v) N.

`may_be`(N, VK, V) if all of:
  - [`args_read`](#args_read)(N, F, I);
  - [`applies`](#applies)(C, F);
  - an invocation C [passes](#arg_at) a node X at an index I;
  - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V).

> `super.m` in an instance method is m of the base class's prototype
> (the read and the base class joined once, by the key: from each new member of a class, the reads were walked again)

<a id="super_read"></a>`super_read`(N, B, Key) if all of:
  - [`super`](#super)(S);
  - [`object_of`](js-structure.rofl.md#object_of)(N, S);
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](#class_method_of) M;
  - [the super](#super_of) of CD is a class B;
  - N [selects](#selects) Key;
  - unless [`static`](#static)(M).

`may_be`(N, `node`, V) if [`super_read`](#super_read)(N, B, Key) and [the instance member](#class_member_proto) Key of a class B is a node V.

The plain member Key of a node I is a node V if [`isa`](#isa)(I, something) and [the member](#member_value) Key of I holds V.

The member Key of a node O holds a node V either:

1. if all of:
   - [`obj_method`](#obj_method)(O, M);
   - a node M [spells](js-structure.rofl.md#key_name) Key;
   - V is M;
2. if [`obj_prop`](#obj_prop)(O, P, V) and a node P [spells](js-structure.rofl.md#key_name) Key;
3. if [`class_method`](#class_method)(O, V) and V [spells](js-structure.rofl.md#key_name) Key.

> A member written is a member read, flow-insensitively — `assigns` one step
> over. `plain_assign` is load-bearing: `+=` evaluates to a sum. The object may be
> another file's: the write is published for it (domains/cs/software/code/js/rules/js-surface.rofl) and read back.

<a id="mwrite_at"></a>`mwrite_at`(Obj, Key, V) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
  - L [selects](#selects) Key;
  - [`assign`](#assign)(X, L, V);
  - X [is plain](#plain_assign);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(X);
  - unless [`entry_write`](#entry_write)(L, something).

> `o.k ||= v` (and `&&=`, `??=`) may write v; `[o.k] = xs`, `({ a: o.k } = src)`, `for (o.k of xs)` write what the
> model does not follow: the member may be open

`mwrite_at`(Obj, Key, R) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
  - L [selects](#selects) Key;
  - [`logical`](#logical)(X, something, L, R);
  - [`assign`](#assign)(X, L, something).

In the code:

<a id="mwrite_odd"></a>`mwrite_odd`(N) if all of:
  - [`written_target`](#written_target)(N);
  - [`object_of`](js-structure.rofl.md#object_of)(N, something);
  - unless [`assign_op`](js-structure.rofl.md#assign_op)(something, N, something).

In the flow:

`mwrite_at`(Obj, Key, N) if all of:
  - [`mwrite_odd`](#mwrite_odd)(N);
  - [`object_of`](js-structure.rofl.md#object_of)(N, Obj);
  - N [selects](#selects) Key.

`may_be`(N, `open`, `open`) if [`mwrite_odd`](#mwrite_odd)(N).

`sx_mwrite`(O, Key, V) if [`mwrite_at`](#mwrite_at)(Obj, Key, V) and [`own_node`](#own_node)(Obj, O).

The member Key of a node O holds a node V if [`sx_mwrite`](js-concat.rofl.md#sx_mwrite)(O, Key, V).

> A write onto an INPUT (`this.x = v`, `o.x = v` with `o` a parameter) is the function's summary: it lands on what
> the input is at each call, the receiver or the argument, and nowhere else. A value that is the function's own
> input is named apart (`sx_wsum_in`) and becomes this call's argument; a write onto the caller's input is the
> caller's summary in turn, so a summary composes through its callees and a recursion is a fixpoint.

<a id="sx_wsum"></a>`sx_wsum`(G, S, Key, `node`, X) if all of:
  - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
  - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj);
  - [`may_be`](js-api-effects.rofl.md#may_be)(V, `node`, X).

> an instance a call made is written with its label: kept in a field it is still that call's instance

`sx_wsum`(G, S, Key, N, X) either:

1. if all of:
   - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `inst`, X);
   - N is `inst`;
2. if all of:
   - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `lit`, X);
   - N is `lit`;
3. if all of:
   - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, X);
   - N is `input`;
   - unless [`input_of`](#input_of)(X, G).

<a id="sx_wsum_in"></a>`sx_wsum_in`(G, S, Key, X) if all of:
  - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
  - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj);
  - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, X);
  - [`input_of`](#input_of)(X, G).

> A KEY THE CODE COMPUTES is kept as the key, not as each literal it may be. A parameter (`target[key] =
> clone(source[key])`) is the caller's to say: the summary keeps it (`sx_wk`), a value read off an input at the same
> key stays paired with it (`sx_wkp`), and each call writes the keys it hands, each the value under that key. Any other
> (`source[keys[k]]`) is `kx(P)`, read as one value, `pfield(S, kx(P))`, which says what the input holds at any key P
> may be. Read as every literal, each key took every value: Chart.js's clone and _merger wrote 125 x 125 per target.

In the code:

<a id="key_by_param"></a>`key_by_param`(N, P, KV) if all of:
  - [`computed_key`](#computed_key)(N, P);
  - F [uses](#param_use) Name at a node P;
  - F [takes](#param_of) Name at an index I;
  - [`input_param`](#input_param)(KV, F, I).

In the flow:

<a id="key_param"></a>`key_param`(N, KV) if [`key_by_param`](#key_by_param)(N, something, KV).

> any other key the code computes is any key it may be (`kx(P)`), one value for the read and not one for each key

`key_param`(N, kx(P)) if all of:
  - [`computed_key`](#computed_key)(N, P);
  - unless [`literal`](#literal)(P, something);
  - unless [`key_by_param`](#key_by_param)(N, P, something);
  - unless [`symbol_key`](#symbol_key)(P, something).

<a id="keylit"></a>`keylit`(KV, K) if [`key_by_param`](#key_by_param)(something, something, KV) and [`input_lit`](#input_lit)(KV, K).

<a id="kxlit"></a>`kxlit`(P, K) if all of:
  - [`computed_key`](#computed_key)(something, P);
  - [`lit_key`](#lit_key)(P, K);
  - unless [`literal`](#literal)(P, something).

<a id="kxkey"></a>`kxkey`(kx(P), K) if [`kxlit`](#kxlit)(P, K).

`keylit`(KT, K) if [`kxkey`](#kxkey)(KT, K).

<a id="sel_sum"></a>`sel_sum`(N, Key) if N [selects](#selects) Key, unless [`key_param`](#key_param)(N, something).

> the selection paired with its key's param first: a new `may_be(P, lit, Key)` then reads it by (P, Key)

<a id="sel_param"></a>`sel_param`(N, P, Key) if [`key_by_param`](#key_by_param)(N, P, something) and N [selects](#selects) Key.

`sel_sum`(N, Key) if [`sel_param`](#sel_param)(N, P, Key) and [`may_be`](js-api-effects.rofl.md#may_be)(P, `lit`, Key).

<a id="mwrite_sum"></a>`mwrite_sum`(Obj, Key, V) either:

1. if all of:
   - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
   - [`sel_sum`](#sel_sum)(L, Key);
   - [`assign`](#assign)(X, L, V);
   - X [is plain](#plain_assign);
   - unless [`store_sym`](js-surface.rofl.md#store_sym)(X);
   - unless [`entry_write`](#entry_write)(L, something);
2. if all of:
   - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
   - [`sel_sum`](#sel_sum)(L, Key);
   - [`open_write`](js-structure.rofl.md#open_write)(V, L).

<a id="mwrite_k"></a>`mwrite_k`(Obj, KV, V) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
  - [`key_param`](#key_param)(L, KV);
  - [`assign`](#assign)(X, L, V);
  - X [is plain](#plain_assign);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(X);
  - unless [`entry_write`](#entry_write)(L, something).

> the value read off a parameter at the key parameter: what `sx_wkp` keeps paired with the key

<a id="pf_keyed"></a>`pf_keyed`(pfield(S, KV)) if all of:
  - [`key_param`](#key_param)(N, KV);
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - F [uses](#param_use) Name at a node O;
  - F [takes](#param_of) Name at an index I;
  - [`input_param`](#input_param)(S, F, I).

<a id="sx_wk"></a>`sx_wk`(G, S, KV, N, X) either:

1. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`own_node`](#own_node)(V, X);
   - N is `node`;
2. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `lit`, X);
   - N is `lit`.

> the value written, an input of another function: a parameter, a `this`, a field, a hop; or what an input holds at
> a key, but not an input read at this key, whose literal reads it already stands for

`sx_wk`(G, S, KV, N, E) either:

1. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, param(F, I));
   - N is `input`;
   - E is param(F, I);
   - unless [`input_of`](#input_of)(param(F, I), G);
2. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, this(M));
   - N is `input`;
   - E is this(M);
   - unless [`input_of`](#input_of)(this(M), G);
3. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, field(M, K));
   - N is `input`;
   - E is field(M, K);
   - unless [`input_of`](#input_of)(field(M, K), G);
4. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, hop(A, B, D));
   - N is `input`;
   - E is hop(A, B, D);
5. if all of:
   - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, pfield(Src, K));
   - N is `input`;
   - E is pfield(Src, K);
   - unless [`kread_src`](#kread_src)(Src, KV).

<a id="kread_src"></a>`kread_src`(Src, KV) if [`pf_keyed`](#pf_keyed)(pfield(Src, KV)).

<a id="sx_wkp"></a>`sx_wkp`(G, S, KV, Src) if all of:
  - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
  - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj);
  - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, pfield(Src, KV)).

<a id="sx_wk_in"></a>`sx_wk_in`(G, S, KV, X) if all of:
  - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
  - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, S);
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj);
  - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, X);
  - [`input_of`](#input_of)(X, G).

<a id="winput"></a>`winput`(G, S) either:

1. if [`sx_wk`](#sx_wk)(G, S, something, something, something);
2. if [`sx_wk`](#sx_wk)(G, something, S, something, something) and [`input_param`](#input_param)(S, something, something);
3. if [`sx_wkp`](#sx_wkp)(G, S, something, something);
4. if [`sx_wkp`](#sx_wkp)(G, something, S, something) and [`input_param`](#input_param)(S, something, something);
5. if [`sx_wk_in`](#sx_wk_in)(G, S, something, something);
6. if [`sx_wk_in`](#sx_wk_in)(G, something, S, something) and [`input_param`](#input_param)(S, something, something);
7. if [`sx_wk_in`](#sx_wk_in)(G, something, something, S).

> the key at the call: a literal the argument holds, or, where the argument is the caller's input, each literal it may be

<a id="key_at"></a>`key_at`(C, KV, K) either:

1. if [`at_call`](#at_call)(C, KV, `lit`, K);
2. if [`at_call`](#at_call)(C, KV, `input`, T) and [`input_lit`](#input_lit)(T, K).

> a key of the function's own making, or a parameter of a function inside it (`methods.forEach((m) => { this[m] =
> ... })`), is each literal it may be, whatever the call

<a id="key_own"></a>`key_own`(G, KV) either:

1. if [`sx_wk`](#sx_wk)(G, something, KV, something, something), unless [`input_param`](#input_param)(KV, G, something);
2. if [`sx_wkp`](#sx_wkp)(G, something, KV, something), unless [`input_param`](#input_param)(KV, G, something);
3. if [`sx_wk_in`](#sx_wk_in)(G, something, KV, something), unless [`input_param`](#input_param)(KV, G, something).

`key_at`(C, KV, K) if [`applies`](#applies)(C, G), [`key_own`](#key_own)(G, KV), and [`keylit`](#keylit)(KV, K).

<a id="wput"></a>`wput`(C, S, K, VK, X) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_wk`](#sx_wk)(G, S, KV, VK, X);
  - [`key_at`](#key_at)(C, KV, K).

<a id="wkp_at"></a>`wkp_at`(C, S, Src, K) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_wkp`](#sx_wkp)(G, S, KV, Src);
  - [`key_at`](#key_at)(C, KV, K).

`wput`(C, S, K, `input`, pfield(Src, K)) if [`wkp_at`](#wkp_at)(C, S, Src, K).

<a id="pkey"></a>`pkey`(Src, K) if [`wkp_at`](#wkp_at)(something, something, Src, K).

`wput`(C, S, K, VK, X) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_wk_in`](#sx_wk_in)(G, S, KV, Y);
  - [`key_at`](#key_at)(C, KV, K);
  - [`at_call`](#at_call)(C, Y, VK, X).

<a id="sx_wkey"></a>`sx_wkey`(G, S, K) either:

1. if [`sx_wk`](#sx_wk)(G, S, KV, something, something) and [`keylit`](#keylit)(KV, K);
2. if [`sx_wkp`](#sx_wkp)(G, S, KV, something) and [`keylit`](#keylit)(KV, K);
3. if [`sx_wk_in`](#sx_wk_in)(G, S, KV, something) and [`keylit`](#keylit)(KV, K).

`winput`(G, S) either:

1. if [`sx_wsum`](#sx_wsum)(G, S, something, something, something);
2. if [`sx_wsum_in`](#sx_wsum_in)(G, S, something, something);
3. if [`sx_wsum_in`](#sx_wsum_in)(G, something, something, S);
4. if [`sx_wcls`](#sx_wcls)(G, S, something, something, something, something);
5. if [`sx_wcls_in`](#sx_wcls_in)(G, S, something, something, something);
6. if [`sx_wcls_in`](#sx_wcls_in)(G, something, something, something, S);
7. if [`sx_runs`](#sx_runs)(G, S, something, something);
8. if [`on_in`](#on_in)(G, S, something).

<a id="sx_wparam"></a>`sx_wparam`(G, S, I) if [`winput`](#winput)(G, S) and [`input_param`](#input_param)(S, G, I).

<a id="sx_wthis"></a>`sx_wthis`(G, S) if [`winput`](#winput)(G, S) and [`input_this`](#input_this)(S, G).

`sx_wkey`(G, S, Key) either:

1. if [`sx_wsum`](#sx_wsum)(G, S, Key, something, something);
2. if [`sx_wsum_in`](#sx_wsum_in)(G, S, Key, something);
3. if [`sx_wcls`](#sx_wcls)(G, S, something, Key, something, something);
4. if [`sx_wcls_in`](#sx_wcls_in)(G, S, something, Key, something);
5. if [`sx_runs`](#sx_runs)(G, S, M, SM) and [`sx_wsum`](#sx_wsum)(M, SM, Key, something, something);
6. if [`on_in`](#on_in)(G, S, MKey) and [`key_runs`](#key_runs)(MKey, Key).

> What the callee's input is at THIS call: the argument; the instance a `new` makes; the caller's own `this` for
> `super`; at a call on a receiver (`r.m()`, a getter), each instance `r` may be whose class finds the callee under
> the key (`lookup`): which method runs is the instance's to decide, not the call's.

In the code:

<a id="super_recv"></a>`super_recv`(C) either:

1. if [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node N and [`super`](#super)(N);
2. if all of:
   - [`call`](#call)(C);
   - [`callee`](#callee)(C, N);
   - [`member`](#member)(N, something, something);
   - [`object_of`](js-structure.rofl.md#object_of)(N, R);
   - [`super`](#super)(R).

In the flow:

<a id="recv_key"></a>`recv_key`(C, R, Key) either:

1. if [`recv_call`](#recv_call)(C, R), [`callee`](#callee)(C, N), and N [selects](#selects) Key;
2. if all of:
   - C [reads through the accessor](js-controlflow.rofl.md#accessor_read) some node;
   - [`object_of`](js-structure.rofl.md#object_of)(C, R);
   - C [selects](#selects) Key.

<a id="sx_lookup"></a>`sx_lookup`(CD, Key, G) if all of:
  - [the instance member](#class_member_proto) Key of a class CD is a node V;
  - CD [is a class](#class_like);
  - [`own_node`](#own_node)(V, G).

<a id="applies"></a>`applies`(C, G) either:

1. if a call C [resolves to](js-callgraph.rofl.md#resolves) G;
2. if [`new_of`](js-callgraph.rofl.md#new_of)(C, CD) in the flow and [the constructor](#ctor_of) of a class CD is G.

<a id="at_call"></a>`at_call`(C, S, VK, X) either:

1. if all of:
   - [`applies`](#applies)(C, G);
   - [`sx_wparam`](#sx_wparam)(G, S, I);
   - an invocation C [passes](#arg_at) a node Y at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Y, VK, X);
2. if all of:
   - [`applies`](#applies)(C, G);
   - [`sx_wthis`](#sx_wthis)(G, S);
   - [`recv_key`](#recv_key)(C, R, Key);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `node`, X);
   - [`isa`](#isa)(X, CD);
   - [`sx_lookup`](#sx_lookup)(CD, Key, G);
   - VK is `node`;
3. if all of:
   - [`applies`](#applies)(C, G);
   - [`sx_wthis`](#sx_wthis)(G, S);
   - [`recv_key`](#recv_key)(C, R, Key);
   - [`recv_lab`](#recv_lab)(R, C2, O);
   - [`isa`](#isa)(O, CD);
   - [`sx_lookup`](#sx_lookup)(CD, Key, G);
   - VK is `inst`;
   - X is via(C2, O).

`recv_lab` of A, B and C is read through its rules and never stored.

<a id="recv_lab"></a>`recv_lab`(R, C, O) if [`may_be`](js-api-effects.rofl.md#may_be)(R, `inst`, via(C, O)).

`at_call`(C, S, `node`, made(C, CD)) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_wthis`](#sx_wthis)(G, S);
  - [`new_of`](js-callgraph.rofl.md#new_of)(C, CD) in the flow.

> what a callee writes onto an instance handed to it lands on the object the label names; a value it writes is the
> instance with its label (`at_call`, `at_tgt` the object), not every instance of the object: `new Box(a)` keeping `a` as the plain object
> made `this.o.get()` read every derived (f_a_read_through_a_parameter_waits_for_its_caller)

<a id="at_tgt"></a>`at_tgt`(C, S, I) either:

1. if [`at_call`](#at_call)(C, S, `node`, I);
2. if [`at_call`](#at_call)(C, S, `inst`, via(something, I)).

`at_call`(C, S, `input`, T) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_wthis`](#sx_wthis)(G, S);
  - [`super_recv`](#super_recv)(C);
  - H [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
  - [`input_this`](#input_this)(T, H).

> a summary at the call, in the caller's terms; `wputc` holds only for an instance of class CD

`wput`(C, S, Key, N, X) either:

1. if [`applies`](#applies)(C, G), [`sx_wsum`](#sx_wsum)(G, S, Key, `input`, X), and N is `input`;
2. if all of:
   - [`applies`](#applies)(C, G);
   - [`sx_wsum_in`](#sx_wsum_in)(G, S, Key, Y);
   - [`at_call`](#at_call)(C, Y, N, X).

<a id="wputc"></a>`wputc`(C, S, CD, Key, `input`, X) if [`applies`](#applies)(C, G) and [`sx_wcls`](#sx_wcls)(G, S, CD, Key, `input`, X).

<a id="wputm"></a>`wputm`(C, S, CD, Key, VK, X) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_wcls_in`](#sx_wcls_in)(G, S, CD, Key, Y);
  - [`at_call`](#at_call)(C, Y, VK, X).

`wputc`(C, S, CD, Key, VK, X) if [`wputm`](#wputm)(C, S, CD, Key, VK, X).

> a write onto an instance a call made lands on that call's label (`lset`), read where the label is
> (`via_holds`), not on the object every such call made: `o.set(v)` on vscode's one `new ObservableValue` made
> every observable hold every value any was set to; a value that is the callee's input stays on the object

<a id="sx_mset"></a>`sx_mset`(I, Key, VK, X) either:

1. if [`wput`](#wput)(C, S, Key, VK, X) and [`at_call`](#at_call)(C, S, `node`, I);
2. if all of:
   - [`wput`](#wput)(C, S, Key, `input`, X);
   - [`at_call`](#at_call)(C, S, `inst`, via(something, I));
   - VK is `input`;
   - unless [`input_param`](#input_param)(X, something, something).

> a value the writer was handed: on the label too, read off the argument of each call of the writer, and of its
> callers' where they hand on what they were handed (`this.state.set(x)` in `update(x)`)

<a id="lset_in"></a>`lset_in`(C2, O, Key, F, I) if all of:
  - [`wput`](#wput)(C, S, Key, `input`, X);
  - [`at_call`](#at_call)(C, S, `inst`, via(C2, O));
  - [`input_param`](#input_param)(X, F, I).

`lset_in`(C2, O, Key, F2, J) if all of:
  - [`lset_at`](#lset_at)(C3, I, C2, O, Key);
  - an invocation C3 [passes](#arg_at) a node Y at an index I;
  - [`may_be`](js-api-effects.rofl.md#may_be)(Y, `input`, T);
  - [`input_param`](#input_param)(T, F2, J).

<a id="lset_at"></a>`lset_at`(C3, I, C2, O, Key) if [`lset_in`](#lset_in)(C2, O, Key, F, I) and [`applies`](#applies)(C3, F).

<a id="lset"></a>`lset`(C2, O, Key, VK, V) either:

1. if all of:
   - [`lset_at`](#lset_at)(C3, I, C2, O, Key);
   - an invocation C3 [passes](#arg_at) a node Y at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Y, VK, V);
   - VK differs from `input`;
2. if all of:
   - [`wput`](#wput)(C, S, Key, VK, V);
   - VK differs from `input`;
   - [`at_call`](#at_call)(C, S, `inst`, via(C2, O)).

<a id="via_holds"></a>`via_holds`(C, O, Key, VK, X) if [`lset`](#lset)(C, O, Key, VK, X).

`sx_mset`(I, Key, VK, X) if [`wputc`](#wputc)(C, S, CD, Key, VK, X) and [`at_call_isa`](#at_call_isa)(C, S, I, CD).

<a id="at_call_isa"></a>`at_call_isa`(C, S, I, CD) if [`at_call`](#at_call)(C, S, `node`, I) and [`isa`](#isa)(I, CD).

`sx_mset`(O, Key, `input`, X) if all of:
  - [`wputc`](#wputc)(C, S, CD, Key, `input`, X);
  - [`at_call`](#at_call)(C, S, `inst`, via(something, O));
  - [`isa`](#isa)(O, CD);
  - unless [`input_param`](#input_param)(X, something, something).

`lset`(C2, O, Key, VK, X) if all of:
  - [`wputc`](#wputc)(C, S, CD, Key, VK, X);
  - VK differs from `input`;
  - [`at_call`](#at_call)(C, S, `inst`, via(C2, O));
  - [`isa`](#isa)(O, CD).

`lset_in`(C2, O, Key, F, I) if all of:
  - [`wputc`](#wputc)(C, S, CD, Key, `input`, X);
  - [`at_call`](#at_call)(C, S, `inst`, via(C2, O));
  - [`isa`](#isa)(O, CD);
  - [`input_param`](#input_param)(X, F, I).

<a id="lands_isa"></a>`lands_isa`(I, M, SM, CD) if [`lands`](#lands)(I, M, SM) and [`isa`](#isa)(I, CD).

> What a callee writes that its inputs do not decide (a node or a literal of its own) is not copied into the caller:
> the caller's summary says which function's own writes land on which of its inputs (`sx_runs`; where a
> call on the input decides the method, the key in `on_in` and the class in `cls_runs`), and an instance reads them where they were written.

<a id="sx_wconst"></a>`sx_wconst`(G, S) if [`sx_wsum`](#sx_wsum)(G, S, something, `node` or `inst` or `lit`, something).

<a id="sx_runs"></a>`sx_runs`(G, S, G, S) if [`sx_wconst`](#sx_wconst)(G, S).

`sx_wconst`(G, S) if [`sx_wcls`](#sx_wcls)(G, S, something, something, `node` or `lit` or `input`, something).

`sx_runs`(H, T, M, SM) if all of:
  - [`applies`](#applies)(C, G);
  - [`sx_runs`](#sx_runs)(G, S, M, SM);
  - [`at_call`](#at_call)(C, S, `input`, T);
  - [`input_of`](#input_of)(T, H).

> Where a call on the input decides the method, the input says only the key it is called with (`on_in`), and the
> class says what its method under that key runs (`cls_runs`); the two meet where an instance lands. Said per class
> in every function that hands the input on, `dispose` of every class reached every helper that disposes an
> argument: over the whole of vscode/src/vs the world did not converge (f_runs_by_class_were_copied_into_every_caller).

<a id="on_in"></a>`on_in`(H, T, MKey) either:

1. if all of:
   - [`recv_key`](#recv_key)(C, R, MKey);
   - [`runs_key`](#runs_key)(MKey);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`input_of`](#input_of)(T, H);
2. if all of:
   - [`applies`](#applies)(C, G);
   - [`on_in`](#on_in)(G, S, MKey);
   - [`at_call`](#at_call)(C, S, `input`, T);
   - [`input_of`](#input_of)(T, H).

<a id="cls_runs"></a>`cls_runs`(CD, MKey, M, SM) either:

1. if all of:
   - [`sx_lookup`](#sx_lookup)(CD, MKey, G);
   - [`input_this`](#input_this)(S, G);
   - [`sx_runs`](#sx_runs)(G, S, M, SM);
2. if all of:
   - [`sx_lookup`](#sx_lookup)(CD, MKey, G);
   - [`input_this`](#input_this)(S, G);
   - [`on_in`](#on_in)(G, S, K);
   - [`cls_runs`](#cls_runs)(CD, K, M, SM).

<a id="runs_key"></a>`runs_key`(MKey) if [`cls_runs`](#cls_runs)(something, MKey, something, something).

<a id="key_runs"></a>`key_runs`(MKey, Key) if [`cls_runs`](#cls_runs)(something, MKey, M, SM) and [`sx_wsum`](#sx_wsum)(M, SM, Key, something, something).

<a id="lands"></a>`lands`(I, M, SM) if [`applies`](#applies)(C, G), [`sx_runs`](#sx_runs)(G, S, M, SM), and [`at_tgt`](#at_tgt)(C, S, I).

`lands`(I, M, SM) if all of:
  - [`applies`](#applies)(C, G);
  - [`on_in`](#on_in)(G, S, MKey);
  - [`at_call_isa`](#at_call_isa)(C, S, I, CD);
  - [`cls_runs`](#cls_runs)(CD, MKey, M, SM).

`lands`(I, M2, SM2) if all of:
  - [`meth_on`](#meth_on)(I, something, M);
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`sx_runs`](#sx_runs)(M, S, M2, SM2).

`lands`(I, M2, SM2) if all of:
  - [`meth_on`](#meth_on)(I, C, M);
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`on_in`](#on_in)(M, S, MKey);
  - [`cls_runs`](#cls_runs)(C, MKey, M2, SM2).

`sx_mset`(I, Key, N, X) either:

1. if [`lands`](#lands)(I, M, SM), [`sx_wsum`](#sx_wsum)(M, SM, Key, `node`, X), and N is `node`;
2. if [`lands`](#lands)(I, M, SM), [`sx_wsum`](#sx_wsum)(M, SM, Key, `inst`, X), and N is `inst`;
3. if [`lands`](#lands)(I, M, SM), [`sx_wsum`](#sx_wsum)(M, SM, Key, `lit`, X), and N is `lit`;
4. if all of:
   - [`lands_isa`](#lands_isa)(I, M, SM, CD);
   - [`sx_wcls`](#sx_wcls)(M, SM, CD, Key, `node`, X);
   - N is `node`;
5. if all of:
   - [`lands_isa`](#lands_isa)(I, M, SM, CD);
   - [`sx_wcls`](#sx_wcls)(M, SM, CD, Key, `lit`, X);
   - N is `lit`;
6. if all of:
   - [`lands_isa`](#lands_isa)(I, M, SM, CD);
   - [`sx_wcls`](#sx_wcls)(M, SM, CD, Key, `input`, X);
   - N is `input`;
   - unless [`input_param`](#input_param)(X, something, something).

> onto the caller's input: the caller's summary

`sx_wsum`(H, T, Key, N, X) either:

1. if all of:
   - [`wput`](#wput)(C, S, Key, `node`, X);
   - [`at_call`](#at_call)(C, S, `input`, T);
   - [`input_of`](#input_of)(T, H);
   - N is `node`;
2. if all of:
   - [`wput`](#wput)(C, S, Key, `inst`, X);
   - [`at_call`](#at_call)(C, S, `input`, T);
   - [`input_of`](#input_of)(T, H);
   - N is `inst`;
3. if all of:
   - [`wput`](#wput)(C, S, Key, `lit`, X);
   - [`at_call`](#at_call)(C, S, `input`, T);
   - [`input_of`](#input_of)(T, H);
   - N is `lit`;
4. if all of:
   - [`wput`](#wput)(C, S, Key, `input`, X);
   - [`at_call`](#at_call)(C, S, `input`, T);
   - [`input_of`](#input_of)(T, H);
   - N is `input`;
   - unless [`input_of`](#input_of)(X, H).

`sx_wsum_in`(H, T, Key, X) if all of:
  - [`wput`](#wput)(C, S, Key, `input`, X);
  - [`at_call`](#at_call)(C, S, `input`, T);
  - [`input_of`](#input_of)(T, H);
  - [`input_of`](#input_of)(X, H).

> a call on the caller's input `t.m()`: what runs depends on the class of t, so the summary is the caller's for each
> class that finds the callee under the key

<a id="dput"></a>`dput`(C, T, CD, Key, VK, X) either:

1. if all of:
   - [`recv_key`](#recv_key)(C, R, MKey);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`applies`](#applies)(C, G);
   - [`sx_wthis`](#sx_wthis)(G, S);
   - [`wput`](#wput)(C, S, Key, VK, X);
   - [`sx_lookup`](#sx_lookup)(CD, MKey, G);
2. if all of:
   - [`recv_key`](#recv_key)(C, R, MKey);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`applies`](#applies)(C, G);
   - [`sx_wthis`](#sx_wthis)(G, S);
   - [`wputm`](#wputm)(C, S, CD, Key, VK, X);
   - [`sx_lookup`](#sx_lookup)(CD, MKey, G).

> a value the callee's own write decides (not one the call hands it, `wputm`) is not copied into the caller: it runs
> from where it was written (`sx_runs`) and lands where an instance is (`lands_isa`); copied, each write of a
> symbolic value (`this.x`, a read through a parameter) went into every function above it, per call

<a id="cput"></a>`cput`(C, T, CD, Key, VK, X) either:

1. if [`dput`](#dput)(C, T, CD, Key, VK, X);
2. if [`wputm`](#wputm)(C, S, CD, Key, VK, X) and [`at_call`](#at_call)(C, S, `input`, T).

<a id="sx_wcls"></a>`sx_wcls`(H, T, CD, Key, N, X) either:

1. if [`cput`](#cput)(something, T, CD, Key, `node`, X), [`input_of`](#input_of)(T, H), and N is `node`;
2. if [`cput`](#cput)(something, T, CD, Key, `lit`, X), [`input_of`](#input_of)(T, H), and N is `lit`;
3. if all of:
   - [`cput`](#cput)(something, T, CD, Key, `input`, X);
   - [`input_of`](#input_of)(T, H);
   - N is `input`;
   - unless [`input_of`](#input_of)(X, H).

<a id="sx_wcls_in"></a>`sx_wcls_in`(H, T, CD, Key, X) if all of:
  - [`cput`](#cput)(something, T, CD, Key, `input`, X);
  - [`input_of`](#input_of)(T, H);
  - [`input_of`](#input_of)(X, H).

> read back where a member is read at all (`member_plain`, `class_member_static`): not an array's index

<a id="holds_members"></a>`holds_members`(O) either:

1. if [`obj_lit`](#obj_lit)(O);
2. if O [is the module object of](#module_object) some file;
3. if [`isa`](#isa)(O, something);
4. if O [is a class](#class_like);
5. if O [comes out of](#external_value) some module.

`may_be`(N, VK, X) if all of:
  - [`member_at_out`](#member_at_out)(N, I, Key);
  - [`sx_mset`](#sx_mset)(I, Key, VK, X);
  - [`holds_members`](#holds_members)(I).

> a read of a member not through `this`, joined once: from a new member value, the reads by `this` were each read to be dropped

<a id="member_at_out"></a>`member_at_out`(N, I, Key) if [`member_cp`](#member_cp)(N, I, Key), unless [`this_reads`](#this_reads)(N).

> `inst(CD)` is an instance of CD in general, `this` in its methods' bodies: what any run of its methods, its
> ancestors' and its constructor may write on it (an argument as the input, whatever any caller hands), and what is
> written onto each instance. An instance a `new` made, `made(E, CD)`, holds only what the calls made on it write.

<a id="sx_meth"></a>`sx_meth`(C, M) if a class C [has the method](#class_method_of) M, unless [`static`](#static)(M).

<a id="meth_on"></a>`meth_on`(I, C, M) either:

1. if a node I [stands for an instance of](#inst_of) a class C and [`sx_meth`](#sx_meth)(C, M);
2. if all of:
   - [`sub_inst`](#sub_inst)(SD, I);
   - a node I [stands for an instance of](#inst_of) a class C;
   - [`sx_meth`](#sx_meth)(SD, M).

`sx_mset`(I, Key, `input`, X) if all of:
  - [`meth_on`](#meth_on)(I, something, M);
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`sx_wsum`](#sx_wsum)(M, S, Key, `input`, X).

`sx_mset`(I, Key, `input`, P) if all of:
  - [`meth_on`](#meth_on)(I, something, M);
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`sx_wsum_in`](#sx_wsum_in)(M, S, Key, P).

`sx_mset`(I, Key, `input`, X) if all of:
  - [`meth_on`](#meth_on)(I, C, M);
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`sx_wcls`](#sx_wcls)(M, S, C, Key, `input`, X).

`sx_mset`(I, Key, `input`, P) if all of:
  - [`meth_on`](#meth_on)(I, C, M);
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`sx_wcls_in`](#sx_wcls_in)(M, S, C, Key, P).

`sx_mset`(J, Key, VK, X) if all of:
  - [`sx_mset`](#sx_mset)(I, Key, VK, X);
  - [`made_of`](#made_of)(I, CD);
  - a node J [stands for an instance of](#inst_of) a class CD.

The member Key of a node J holds a node V if all of:
  - [`sx_mwrite`](js-concat.rofl.md#sx_mwrite)(I, Key, V);
  - [`made_of`](#made_of)(I, CD);
  - J [stands for an instance of](#inst_of) a class CD.

> A run of a method the model does not see writes nothing; every instance of its class says instead that the
> member may be changed there (`changed_outside`, with where): the method is handed to code outside the model
> (`sx_cb`, the module), no call in the model reaches it (`uncalled`), or a call reaches it on a receiver the model
> does not know (the call). A class handed to a call nothing resolves may be constructed there: `inst(CD)` says so
> for what its constructor writes of its arguments.

<a id="sx_cwrites"></a>`sx_cwrites`(CD, Key, M) if all of:
  - a class CD [has the method](#class_method_of) M;
  - [`input_this`](#input_this)(S, M);
  - [`sx_wkey`](#sx_wkey)(M, S, Key);
  - unless M [is a constructor](js-callgraph.rofl.md#ctor_method).

<a id="this_bound"></a>`this_bound`(C, M) either:

1. if [`at_call`](#at_call)(C, S, something, something) and [`sx_wthis`](#sx_wthis)(M, S);
2. if all of:
   - [`applies`](#applies)(C, M);
   - [`recv_key`](#recv_key)(C, R, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, something).

<a id="sx_ran_out"></a>`sx_ran_out`(M, Spec) if [`sx_cb`](js-surface.rofl.md#sx_cb)(M, Spec) and [`sx_wthis`](#sx_wthis)(M, something).

<a id="writes_this"></a>`writes_this`(M) if [`sx_cwrites`](#sx_cwrites)(something, something, M).

`sx_ran_out`(M, N) either:

1. if all of:
   - [`writes_this`](#writes_this)(M);
   - N is `uncalled`;
   - unless [`sx_called`](js-surface.rofl.md#sx_called)(M);
2. if all of:
   - [`applies`](#applies)(N, M);
   - [`sx_wthis`](#sx_wthis)(M, something);
   - unless [`this_bound`](#this_bound)(N, M);
   - unless [`super_recv`](#super_recv)(N);
   - unless [`new_of`](js-callgraph.rofl.md#new_of)(N, something) in the flow.

<a id="sx_made_out"></a>`sx_made_out`(CD, C) if all of:
  - a call C [is unresolved](js-callgraph.rofl.md#unresolved_call) with some shape;
  - C [passes](#arg_at) a node X at some index;
  - [`node_of`](#node_of)(X, CD);
  - inst(a class CD) [stands for an instance of](#inst_of) CD.

<a id="sx_out_inst"></a>`sx_out_inst`(inst(CD), Key, M, C) if all of:
  - [`sx_made_out`](#sx_made_out)(CD, C);
  - [the constructor](#ctor_of) of a class CD is M;
  - [`sx_wthis`](#sx_wthis)(M, S);
  - [`sx_wsum_in`](#sx_wsum_in)(M, S, Key, something).

<a id="changed_outside"></a>`changed_outside`(N, Key, M, Where) if all of:
  - [`member_any`](#member_any)(N, something, I, Key);
  - [`made_of`](#made_of)(I, CD);
  - [`sx_ancestor`](#sx_ancestor)(CD, AD);
  - [`sx_cwrites`](#sx_cwrites)(AD, Key, M);
  - [`sx_ran_out`](#sx_ran_out)(M, Where).

<a id="sx_ancestor"></a>`sx_ancestor`(CD, N) either:

1. if a node CD [is a class](#class_like) and N is CD;
2. if [`sub_inst`](#sub_inst)(N, I) and a node I [stands for an instance of](#inst_of) a class CD.

`changed_outside`(N, Key, M, Where) if [`sx_out_inst`](#sx_out_inst)(I, Key, M, Where) and [`member_any`](#member_any)(N, something, I, Key).

> Inheritance walks `super_of`, and `not own_key` makes it a LOOKUP rather
> than a union: a subclass declaring `hold` answers with its own. `own_key`
> reads the class body only, so the negation is stratified; it leads with
> `key_name` because that relation is derived and a leading kind scan re-ran
> every round. The negation is written last: until 2026-09-05 the evaluator
> read it with `Key` unbound as "no own key at all"; the kernel now defers a
> negation until its variables are bound, and the order is kept for the reader.

<a id="own_key"></a>A class owns the key Key if a node M [spells](js-structure.rofl.md#key_name) Key and [`class_method`](#class_method)(it, M).

The member Key of a node CD holds a node V if all of:
  - [the super](#super_of) of CD is a class SD;
  - [the member](#member_value) Key of SD holds V;
  - unless CD [owns the key](#own_key) Key.

> The key an expression selects. Static and computed collapse here:
> `may_be_lit` closes the distance for `o[k]`.

`member_node_v` of A is read through its rules and never stored.

<a id="selects"></a>N selects Key if [`prop_name`](js-structure.rofl.md#prop_name)(N, something, Key).

In the code:

<a id="computed_key"></a>`computed_key`(N, P) if [`member_expr`](#member_expr)(N, something, P).

`computed_key`(T, E) if [`pat_in`](#pat_in)(something, P, T) and [`pat_computed`](#pat_computed)(P, T, E).

In the flow:

N selects Key if [`selects_c`](#selects_c)(N, Key).

> the keys a computed key may select (`o[k]`)

<a id="selects_c"></a>`selects_c`(N, Key) if [`computed_key`](#computed_key)(N, P) and [`lit_key`](#lit_key)(P, Key).

> the key a value computed as a key names (js-structure.rofl, key_index): a digit string is the index, `true` and
> `null` their names, a number that is not an integer and a bigint the property their text names

<a id="lit_key"></a>`lit_key`(P, Key) either:

1. if all of:
   - [`lit_of`](#lit_of)(P, Key);
   - [`computed_key`](#computed_key)(something, P);
   - `int` is type_of(Key);
2. if all of:
   - [`lit_of`](#lit_of)(P, Key);
   - [`computed_key`](#computed_key)(something, P);
   - `string` is type_of(Key);
   - unless [`key_index`](js-structure.rofl.md#key_index)(Key, something);
3. if all of:
   - [`lit_of`](#lit_of)(P, S);
   - [`computed_key`](#computed_key)(something, P);
   - [`key_index`](js-structure.rofl.md#key_index)(S, Key);
4. if all of:
   - [`lit_of`](#lit_of)(P, X);
   - [`computed_key`](#computed_key)(something, P);
   - [`key_word`](js-structure.rofl.md#key_word)(X, Key);
5. if all of:
   - [`lit_of`](#lit_of)(P, Key);
   - [`computed_key`](#computed_key)(something, P);
   - `atom` is type_of(Key);
   - unless [`key_word`](js-structure.rofl.md#key_word)(Key, something);
6. if [`lit_of`](#lit_of)(P, float(Key)) and [`computed_key`](#computed_key)(something, P);
7. if [`neg_key`](#neg_key)(P, Key) and [`computed_key`](#computed_key)(something, P);
8. if all of:
   - [`lit_of`](#lit_of)(P, bigint(Key));
   - [`computed_key`](#computed_key)(something, P);
   - unless [`key_index`](js-structure.rofl.md#key_index)(Key, something);
9. if all of:
   - [`lit_of`](#lit_of)(P, B);
   - [`computed_key`](#computed_key)(something, P);
   - [`big_index`](#big_index)(B, Key).

In the code:

<a id="big_index"></a>`big_index`(B, I) if [`key_index`](js-structure.rofl.md#key_index)(S, I) and B is bigint(S).

In the flow:

`selects_c`(N, Key) if a node P [is the well known symbol](#symbol_ref) Key and [`computed_key`](#computed_key)(N, P).

> a symbol of the program's own (`const kRec = Symbol('rec')`, then `this[kRec]`): the key is the call that made it, the
> same value wherever it flows and no other key

In the code:

<a id="own_symbol"></a>`own_symbol`(S) if all of:
  - [`call`](#call)(S);
  - [`callee`](#callee)(S, G);
  - a node G [refers to the free](#free_global) "Symbol" in some file.

<a id="symbol_key"></a>`symbol_key`(P, S) if all of:
  - a node P [sees](#sees_binder) D;
  - [`assign`](#assign)(D, something, S);
  - [`own_symbol`](#own_symbol)(S).

In the flow:

`selects_c`(N, S) if [`computed_key`](#computed_key)(N, P) and [`symbol_key`](#symbol_key)(P, S).

> WHAT AN OBJECT LACKS: an object literal with no spread and no computed key
> shows every key it is made with. Read at a key it was not made with and
> `Object.prototype` lacks, through whatever reaches it (a `const`, an alias, a
> parameter, a return), it may be `undefined`. A literal of another file is
> not followed: its keys reach this file only through the flow, and a negation
> over them would close a cycle with the flow that carries the object here.
> A class field with no initialiser is published with its class, so an
> instance of a class of any file reads it `undefined`. A write of the key onto
> the object (`member_value`) may run before the read or after it: writes onto
> an object are not ordered, so such a read is `member_unset_written`.

In the code:

<a id="obj_open_own"></a>`obj_open_own`(O) either:

1. if [`obj_lit`](#obj_lit)(O) and [`spread_props`](#spread_props)(O, something, something);
2. if [`obj_lit`](#obj_lit)(O), [`has`](#has)(O, P), and [`key_expr`](#key_expr)(P, something).

<a id="obj_own_key"></a>`obj_own_key`(O, Key) if all of:
  - a node P [spells](js-structure.rofl.md#key_name) Key;
  - [`has`](#has)(O, P);
  - [`obj_lit`](#obj_lit)(O).

<a id="written_target"></a>`written_target`(N) either:

1. if [`assign_op`](js-structure.rofl.md#assign_op)(something, N, something);
2. if [`pattern_target`](js-structure.rofl.md#pattern_target)(N) and [`member`](#member)(N, something, something);
3. if [`pattern_target`](js-structure.rofl.md#pattern_target)(N) and [`member_expr`](#member_expr)(N, something, something);
4. if [`iterates`](#iterates)(S, N, something) and [`for_of`](js-structure.rofl.md#for_of)(S);
5. if [`enumerates`](#enumerates)(something, N, something).

In the flow:

<a id="member_unset"></a>`member_unset`(N, O, Key) if all of:
  - [`obj_lit`](#obj_lit)(O);
  - [`at`](#at)(O, F, something);
  - [`member_obj_any`](#member_obj_any)(N, something, O);
  - [`at`](#at)(N, F, something);
  - N [selects](#selects) Key;
  - Key differs from "__proto__";
  - unless [`written_target`](#written_target)(N);
  - unless [`obj_open_own`](#obj_open_own)(O);
  - unless [`obj_own_key`](#obj_own_key)(O, Key);
  - unless `object` [has the member](#lib_member) Key since some release.

> a field the class declares without a value: it exists, and is undefined until something writes it

<a id="class_unset_field"></a>`class_unset_field`(CD, Key) if all of:
  - a node CD [is a class](#class_like);
  - [`has`](#has)(CD, Q);
  - [`key`](#key)(Q, Key);
  - unless [`body`](#body)(Q, something);
  - unless [`value`](#value)(Q, something);
  - unless [`static`](#static)(Q);
  - unless [`private`](#private)(Q);
  - unless [`assign`](#assign)(Q, Q, something).

`member_unset`(N, I, Key) if all of:
  - [`class_unset_field`](#class_unset_field)(CD, Key);
  - [`isa`](#isa)(I, CD);
  - [`member_any`](#member_any)(N, something, I, Key);
  - unless [`written_target`](#written_target)(N).

`may_be`(N, `lit`, `undefined`) if all of:
  - [`member_unset`](#member_unset)(N, something, something);
  - unless [`pat_default`](#pat_default)(N);
  - unless [`mx_set`](#mx_set)(N).

> a target with a default takes the default where the member is missing

In the code:

<a id="pat_default"></a>`pat_default`(W) if some pattern [places](#pat_place) a target W and [`assign`](#assign)(W, something, something).

In the flow:

<a id="member_unset_written"></a>`member_unset_written`(N) if [`member_unset`](#member_unset)(N, O, Key) and [the member](#member_value) Key of a node O holds some node.

> WHEN A WRITE ONTO AN OBJECT HAS RUN (a view, like a Map's order): a key the
> object is not made with is there for certain where a write of it ran before
> the read and no `delete` of it may run on that object anywhere.
>   On a field, the constructor writes `this.k = v` in a statement of its own
>   body with no `return` before it; every instance ran it, so a read is after
>   it unless the read is constructor code before it, or the constructor runs
>   the read's function before it (a call that reaches it, `super()` among
>   them), or hands the instance or a function made there to code outside the
>   model before it (`member_ctor_open`).
>   On a `const` object literal, `o.k = v` is a statement of the list that
>   binds it, before the read's statement, and the read is in the same function
>   (a nested function may run anywhere, a declaration even before it).

In the code:

<a id="member_assign"></a>`member_assign`(X, T, Key) if all of:
  - [`assign`](#assign)(X, L, R);
  - [`gives`](#gives)(X, R);
  - [`prop_name`](js-structure.rofl.md#prop_name)(L, T, Key).

In the flow:

<a id="member_dropped"></a>`member_dropped`(O, Key) if [`unary`](#unary)(U, "delete", N) and [`member_any`](#member_any)(N, something, O, Key).

In the code:

<a id="member_ctor_set"></a>`member_ctor_set`(Body, Key, J) if all of:
  - [`class_unset_field`](#class_unset_field)(CD, Key);
  - [`keyed_ctor`](#keyed_ctor)(CD, Body);
  - [`nth`](#nth)(Body, J, X);
  - [`member_assign`](#member_assign)(X, T, Key);
  - [`this`](#this)(T).

<a id="member_ctor_early"></a>`member_ctor_early`(Body, J) if all of:
  - [`member_ctor_set`](#member_ctor_set)(Body, something, J);
  - [`body`](#body)(Ct, Body);
  - Ct [is nearest to](#nearest_v) a node R;
  - [`exits`](#exits)(R, `return`);
  - [`seq_at`](js-structure.rofl.md#seq_at)(Body, L, S);
  - L < J;
  - [`step_in`](js-structure.rofl.md#step_in)(S, R).

<a id="member_ctor_before"></a>`member_ctor_before`(Body, J, X) if all of:
  - [`member_ctor_set`](#member_ctor_set)(Body, something, J);
  - [`seq_at`](js-structure.rofl.md#seq_at)(Body, L, S);
  - L <= J;
  - [`step_in`](js-structure.rofl.md#step_in)(S, X).

<a id="member_ctor_this"></a>`member_ctor_this`(Body, J) either:

1. if all of:
   - [`member_ctor_before`](#member_ctor_before)(Body, J, T);
   - [`this`](#this)(T);
   - unless [`object_of`](js-structure.rofl.md#object_of)(something, T);
2. if all of:
   - [`member_ctor_before`](#member_ctor_before)(Body, J, T);
   - [`this`](#this)(T);
   - G [is nearest to](#nearest_v) a node T;
   - unless [`body`](#body)(G, Body);
3. if [`member_ctor_before`](#member_ctor_before)(Body, J, S) and [`super`](#super)(S).

<a id="member_ctor_open"></a>`member_ctor_open`(Body, J) if all of:
  - [`member_ctor_this`](#member_ctor_this)(Body, J);
  - [`member_ctor_before`](#member_ctor_before)(Body, J, Q);
  - [`runs_unknown`](#runs_unknown)(Q).

> what the class publishes: the field is set at J for certain, and which
> functions run before J (`super()` among them, and through it the parent's
> `this.m()`, which reaches the class's override).

In the flow:

<a id="member_field_sure"></a>`member_field_sure`(CD, Key, J) if all of:
  - [`member_ctor_set`](#member_ctor_set)(Body, Key, J);
  - [`keyed_ctor`](#keyed_ctor)(CD, Body);
  - unless [`member_ctor_early`](#member_ctor_early)(Body, J);
  - unless [`member_ctor_open`](#member_ctor_open)(Body, J).

<a id="member_field_runs"></a>`member_field_runs`(CD, Key, J, G) if all of:
  - [`member_field_sure`](#member_field_sure)(CD, Key, J);
  - [`keyed_ctor`](#keyed_ctor)(CD, Body);
  - [`member_ctor_before`](#member_ctor_before)(Body, J, Q);
  - a call Q [resolves to](js-callgraph.rofl.md#resolves) G.

<a id="member_ctor_inside"></a>`member_ctor_inside`(CD, Key, J, N) if all of:
  - [`member_field_sure`](#member_field_sure)(CD, Key, J);
  - [`keyed_ctor`](#keyed_ctor)(CD, Body);
  - [`member_ctor_before`](#member_ctor_before)(Body, J, N).

> the reader: after the write unless it is constructor code before it, or a
> function that runs before it reaches the read's function

<a id="member_ctor_read"></a>`member_ctor_read`(N, I, Key, CD, J) if all of:
  - [`member_unset`](#member_unset)(N, I, Key);
  - [`isa`](#isa)(I, CD);
  - [`member_field_sure`](#member_field_sure)(CD, Key, J).

<a id="member_read_fn"></a>`member_read_fn`(N, F) if [`member_ctor_read`](#member_ctor_read)(N, something, something, something, something) and F [is nearest to](#nearest_v) a node N.

In the code:

`keyed_target`(F) if [`member_read_fn`](#member_read_fn)(something, F).

In the flow:

<a id="member_ctor_late"></a>`member_ctor_late`(N, CD, J) either:

1. if [`member_ctor_read`](#member_ctor_read)(N, something, Key, CD, J) and [`member_ctor_inside`](#member_ctor_inside)(CD, Key, J, N);
2. if all of:
   - [`member_ctor_read`](#member_ctor_read)(N, something, Key, CD, J);
   - [`member_field_runs`](#member_field_runs)(CD, Key, J, G);
   - [`member_read_fn`](#member_read_fn)(N, F);
   - [`keyed_runs_m`](#keyed_runs_m)(G, F).

<a id="member_set_sure"></a>`member_set_sure`(N, I, Key) if all of:
  - [`member_ctor_read`](#member_ctor_read)(N, I, Key, CD, J);
  - unless [`member_ctor_late`](#member_ctor_late)(N, CD, J);
  - unless [`member_dropped`](#member_dropped)(I, Key).

In the code:

<a id="member_const_set"></a>`member_const_set`(O, Key, B, J) if all of:
  - D [binds](#binder) some name to a node O in some file;
  - [`obj_lit`](#obj_lit)(O);
  - [`decl`](#decl)(D, `const`);
  - [`parent`](#parent)(V, D);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, L, V);
  - [`nth`](#nth)(B, J, X);
  - L < J;
  - [`member_assign`](#member_assign)(X, T, Key);
  - a node T [sees](#sees_binder) D;
  - unless [`repeats`](#repeats)(B, something).

In the flow:

<a id="member_const_read"></a>`member_const_read`(N, O, Key, W) if all of:
  - [`member_unset`](#member_unset)(N, O, Key);
  - [`member_const_set`](#member_const_set)(O, Key, B, J);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, I, S);
  - J < I;
  - [`step_in`](js-structure.rofl.md#step_in)(S, N);
  - [`seq_at`](js-structure.rofl.md#seq_at)(B, J, W).

`member_set_sure`(N, O, Key) either:

1. if all of:
   - [`member_const_read`](#member_const_read)(N, O, Key, W);
   - G [is nearest to](#nearest_v) a node W;
   - G [is nearest to](#nearest_v) a node N;
   - unless [`member_dropped`](#member_dropped)(O, Key);
2. if all of:
   - [`member_const_read`](#member_const_read)(N, O, Key, W);
   - unless a node W [is inside a function](js-controlflow.rofl.md#in_fn);
   - unless a node N [is inside a function](js-controlflow.rofl.md#in_fn);
   - unless [`member_dropped`](#member_dropped)(O, Key).

`member_viewed` of A is read through its rules and never stored.

<a id="member_viewed"></a>`member_viewed`(N) if [`member_unset`](#member_unset)(N, something, something).

<a id="member_may_lack"></a>`member_may_lack`(N) if [`member_unset`](#member_unset)(N, O, Key), unless [`member_set_sure`](#member_set_sure)(N, O, Key).

> The receiver decides which half of a class it sees: `Vat.poured()` and
> `new Vat().tapped()` are both TypeErrors and both resolved until the `static`
> attribute — emitted for every method, read by nothing — was read. The class
> object answers the static half and what is written onto it; an object
> literal, a module namespace and an instance answer `member_plain`.

<a id="class_member_static"></a>The static member Key of a class CD is a node M if [the member](#member_value) Key of CD holds M and [`static`](#static)(M).

<a id="proto_holder"></a>`proto_holder`(CD) either:

1. if a node CD [is a class](#class_like);
2. if a node CD [stands for an instance of](#inst_of) some class.

<a id="class_member_proto"></a>The instance member Key of a class CD is a node M if all of:
  - [the member](#member_value) Key of CD holds M;
  - [`proto_holder`](#proto_holder)(CD);
  - [`class_method`](#class_method)(something, M);
  - unless [`static`](#static)(M).

The plain member Key of a node O is a node V if [`obj_lit`](#obj_lit)(O) and [the member](#member_value) Key of O holds V.

> an array is an object too: `a[1] = v` and `a.k = v` are members of it, beside the elements it was made with

The plain member Key of a node X is a node V either:

1. if [`array`](#array)(X) and [the member](#member_value) Key of X holds V;
2. if X [is the module object of](#module_object) some file and [the member](#member_value) Key of X holds V.

The static member Key of a class CD is a node V if CD [is a class](#class_like) and [`sx_mwrite`](js-concat.rofl.md#sx_mwrite)(CD, Key, V).

<a id="member_obj"></a>`member_obj`(N, O, Obj) either:

1. if all of:
   - [`bare_node`](#bare_node)(O, Obj);
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
   - N is a [member access](#member_node_v);
2. if all of:
   - [`may_be`](js-api-effects.rofl.md#may_be)(O, `input`, S);
   - [`input_data`](#input_data)(S, Obj);
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
   - N is a [member access](#member_node_v).

> stored for a named key; where the key is computed, every object the receiver may hold by every key the expression may select was
> stored (objects.ts:158 `one[oneKeys[i]]` in vscode's equals: 5.8 K objects by 3.6 K keys, 42 of 44 M rows at 2405
> files); a reader asks it by the object and the key it holds

`member_at` of A, B, C and D is read through its rules and never stored.

<a id="member_at"></a>`member_at`(N, O, Obj, Key) either:

1. if [`member_at_s`](#member_at_s)(N, O, Obj, Key);
2. if [`selects_c`](#selects_c)(N, Key) and [`member_obj`](#member_obj)(N, O, Obj).

<a id="member_at_s"></a>`member_at_s`(N, O, Obj, Key) if [`member_obj`](#member_obj)(N, O, Obj) and [`prop_name`](js-structure.rofl.md#prop_name)(N, something, Key).

`may_be`(N, VK, Val) either:

1. if all of:
   - [`member_cp`](#member_cp)(N, Obj, Key);
   - [the static member](#class_member_static) Key of a class Obj is a node V;
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
2. if all of:
   - [`member_via`](#member_via)(N, something, something, Obj, Key);
   - [the static member](#class_member_static) Key of a class Obj is a node V;
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
3. if all of:
   - [`member_cp`](#member_cp)(N, Obj, Key);
   - [the plain member](#member_plain) Key of a node Obj is a node V;
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val);
   - unless [`this_reads`](#this_reads)(N);
   - unless [`getter`](#getter)(V, V);
   - unless [`setter`](#setter)(V, V);
   - unless [`mem_misses`](#mem_misses)(V, N).

> A READ OFF AN INSTANCE. `member_at` is the object where the receiver holds it bare (`bare_node`: itself, or
> through its input), and what a member holds is read off it as above. Where the receiver holds an instance,
> `member_via`, it is read through the label: the summary of the function the label's call ran, with that
> call's own argument where the summary says a parameter. The instance stores nothing. What asks of the object
> itself (is the member set, changed outside, written) reads both: `member_any`, `member_obj_any`.

<a id="bare_node"></a>`bare_node`(E, N) either:

1. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `node`, N);
2. if all of:
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_node`](#input_node)(S, N);
   - [`code_node`](#code_node)(N);
3. if all of:
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_node`](#input_node)(S, N);
   - unless [`at`](#at)(N, something, something);
4. if all of:
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_node`](#input_node)(S, N);
   - N [imports from outside](#external_import) some name from some module in some file;
5. if all of:
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_node`](#input_node)(S, N);
   - [`fn_value`](js-surface.rofl.md#fn_value)(N).

> What a parameter is handed stays the parameter's (`input`) in `node_of`, but for code (a function, a class, a
> module) and a value that is no node of the tree (an instance): a helper every package calls is handed thousands
> of values, and each expression reading the parameter took them all (f_node_of_is_kept_not_unfolded). A reader that walks the data itself (its elements, its keys) asks `data_of`,
> which unfolds them where it asks.

In the code:

<a id="code_node"></a>`code_node`(N) either:

1. if N is a [function](js-callgraph.rofl.md#fn_node);
2. if [`class`](#class)(N);
3. if [`program`](#program)(N, something);
4. if N [is an external module](#external_module);
5. if N [imports from outside](#external_import) some name from some module in some file.

`data_of` of A and B is read through its rules and never stored.

> the same without what a call's label holds (`via_node`): a template's own contents are its inputs, which a call
> maps to its arguments only through the label (`key_on`)

`bare_data` of A and B is read through its rules and never stored.

In the flow:

<a id="bare_data"></a>`bare_data`(E, N) either:

1. if [`bare_node`](#bare_node)(E, N);
2. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S) and [`input_data`](#input_data)(S, N).

<a id="data_of"></a>`data_of`(E, N) either:

1. if [`node_of`](#node_of)(E, N);
2. if [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S) and [`input_data`](#input_data)(S, N).

<a id="input_data"></a>`input_data`(S, N) if all of:
  - [`input_node`](#input_node)(S, N);
  - [`at`](#at)(N, something, something);
  - unless [`code_node`](#code_node)(N).

> A READ OFF A PARAMETER IS THE FUNCTION'S INPUT TOO: `pfield(S, Key)`, the Key of what the parameter S is handed.
> In the body it is the general case, what any caller's object holds under Key, said once for the parameter and
> the Key (`pval`) and not copied into every read of it: the read holds the input, and a rule that asks what it
> holds reads `input_lit` and `input_node` as for any input. Where the read's object is the function's own, or an
> input of another kind, the member is copied as before (`member_cp`).

<a id="member_ob"></a>`member_ob`(N, Obj) either:

1. if all of:
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
   - [`may_be`](js-api-effects.rofl.md#may_be)(O, `node`, Obj);
   - N is a [member access](#member_node_v);
2. if all of:
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
   - [`may_be`](js-api-effects.rofl.md#may_be)(O, `input`, S);
   - [`input_node`](#input_node)(S, Obj);
   - N is a [member access](#member_node_v);
   - unless [`input_param`](#input_param)(S, something, something).

> a named key is read off every object the receiver holds; a computed one only at the keys each object has (`has_key`), which is
> all a reader of the copy joins: `one[oneKeys[i]]` in vscode's equals (objects.ts:158) was every object by every key
> of every object compared, 21 M rows each at 2405 files (f_a_computed_key_stored_every_object_by_every_key)

<a id="member_cp"></a>`member_cp`(N, Obj, Key) either:

1. if [`member_ob`](#member_ob)(N, Obj) and [`prop_name`](js-structure.rofl.md#prop_name)(N, something, Key);
2. if all of:
   - [`member_ob`](#member_ob)(N, Obj);
   - [`has_key`](#has_key)(Obj, Key);
   - [`selects_c`](#selects_c)(N, Key).

<a id="pread"></a>`pread`(a [member access](#member_node_v) N, S, Key) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`may_be`](js-api-effects.rofl.md#may_be)(O, `input`, S);
  - [`input_param`](#input_param)(S, something, something);
  - [`sel_sum`](#sel_sum)(N, Key);
  - unless [`this_reads`](#this_reads)(N).

> read at a key that is a parameter: `pfield(S, KV)`, what the input holds at any key KV may be, where a rule asks

<a id="preadk"></a>`preadk`(a [member access](#member_node_v) N, S, KV) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`may_be`](js-api-effects.rofl.md#may_be)(O, `input`, S);
  - [`input_param`](#input_param)(S, something, something);
  - [`key_param`](#key_param)(N, KV);
  - unless [`this_reads`](#this_reads)(N).

`may_be`(N, `input`, pfield(S, KV)) if [`preadk`](#preadk)(N, S, KV).

`pkey`(S, K) if [`preadk`](#preadk)(something, S, KV) and [`keylit`](#keylit)(KV, K).

<a id="pval"></a>`pval`(S, KV, VK, X) if all of:
  - [`preadk`](#preadk)(something, S, KV);
  - [`keylit`](#keylit)(KV, K);
  - [`pval`](#pval)(S, K, VK, X).

`may_be`(N, `input`, pfield(S, Key)) if [`pread`](#pread)(N, S, Key).

`pkey`(S, Key) if [`pread`](#pread)(something, S, Key).

> what a handed object holds under the key is the object's (`key_of`, asked once for the object and the key), not
> the parameter's: kept for each parameter, key and object, every helper along a chain of calls kept the same
> objects again (over vscode/src/vs 2 M a round, f_a_parameter_kept_every_object_for_every_key_it_reads)

<a id="key_ask"></a>`key_ask`(I, Key) either:

1. if [`pkey`](#pkey)(S, Key), [`input_node`](#input_node)(S, I), and [`has_key`](#has_key)(I, Key);
2. if [`pkey`](#pkey)(S, Key), `int` is type_of(Key), and [`input_node`](#input_node)(S, I).

`pval`(S, Key, VK, X) if all of:
  - [`pkey`](#pkey)(S, Key);
  - [`input_node`](#input_node)(S, I);
  - [`key_of`](#key_of)(I, Key, VK, X).

`input_lit`(N, V) either:

1. if [`pval`](#pval)(S, Key, `lit`, V) and N is pfield(S, Key);
2. if [`pval`](#pval)(S, Key, `input`, T), [`input_lit`](#input_lit)(T, V), and N is pfield(S, Key).

<a id="pnode"></a>`pnode`(N, X) either:

1. if [`pval`](#pval)(S, Key, `node`, X) and N is pfield(S, Key);
2. if [`pval`](#pval)(S, Key, `inst`, via(something, X)) and N is pfield(S, Key);
3. if [`pval`](#pval)(S, Key, `input`, T), [`input_node`](#input_node)(T, X), and N is pfield(S, Key).

`input_node`(T, X) if [`pnode`](#pnode)(T, X).

> what the read holds that is no value to name: an open one is said once, from the input; an instance, a global
> and another input are the read's own

`may_be`(N, E, Y) either:

1. if all of:
   - [`pread`](#pread)(N, S, Key);
   - [`pval`](#pval)(S, Key, `open`, something);
   - E is `open`;
   - Y is `open`;
2. if all of:
   - [`pread`](#pread)(N, S, Key);
   - [`pval`](#pval)(S, Key, E, Y);
   - E differs from `lit`;
   - E differs from `node`;
   - E differs from `open`;
   - E differs from `input`.

> A READ OFF `this` IS THE METHOD'S INPUT TOO: `field(M, Key)`, the Key of the object the method was called on. In
> the body it is what any instance holds (`this_val`, the general case, behind `input_lit` and `input_node` as a
> parameter's is); a method that hands it out says so in its summary (`sx_ret_field`, rules/js-surface.rofl) and
> the call reads the Key off its own receiver (`key_on`): the instance stores nothing. `this_read` is the read
> by its form, `this.key`; a computed key or `this` under another name is read as before.

In the code:

<a id="this_read"></a>`this_read`(N, M, Key) either:

1. if all of:
   - a node M [hosts](#this_host) T;
   - [`object_of`](js-structure.rofl.md#object_of)(N, T);
   - [`prop_name`](js-structure.rofl.md#prop_name)(N, something, Key);
   - [`method_fn`](#method_fn)(M);
   - unless [`static`](#static)(M);
2. if all of:
   - a node M [hosts](#this_host) T;
   - [`object_of`](js-structure.rofl.md#object_of)(N, T);
   - [`computed_key`](#computed_key)(N, P);
   - [`symbol_key`](#symbol_key)(P, Key);
   - [`method_fn`](#method_fn)(M);
   - unless [`static`](#static)(M).

<a id="this_reads"></a>`this_reads`(N) if [`this_read`](#this_read)(N, something, something).

In the flow:

`may_be`(N, `input`, field(M, Key)) if [`this_read`](#this_read)(N, M, Key).

`input_of`(field(M, Key), M) if [`this_read`](#this_read)(something, M, Key).

<a id="this_key"></a>`this_key`(M, Key) if [`this_read`](#this_read)(something, M, Key).

<a id="key_this"></a>`key_this`(R, Key, M) if all of:
  - [`key_wanted`](#key_wanted)(R, Key);
  - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, S);
  - [`input_this`](#input_this)(S, M).

`this_key`(M, Key) if [`key_this`](#key_this)(something, Key, M).

<a id="this_val"></a>`this_val`(M, Key, VK, X) if all of:
  - [`this_key`](#this_key)(M, Key);
  - [`input_this`](#input_this)(S, M);
  - [`input_node`](#input_node)(S, I);
  - [`key_of`](#key_of)(I, Key, VK, X).

`input_lit`(field(M, Key), V) if [`this_val`](#this_val)(M, Key, `lit`, V).

<a id="field_node"></a>`field_node`(T, X) either:

1. if [`field_plain`](#field_plain)(T, X);
2. if [`field_lab`](#field_lab)(T, something, X).

`input_node`(T, X) if [`field_node`](#field_node)(T, X).

> what is done to the object `this.key` holds is done to every object the key may hold, the general case: a
> write onto it, a method run on it, and a callee's write onto it where it is handed on

`sx_mwrite`(O, Key, V) if all of:
  - [`mwrite_at`](#mwrite_at)(Obj, Key, V);
  - [`may_be`](js-api-effects.rofl.md#may_be)(Obj, `input`, T);
  - [`field_node`](#field_node)(T, O).

`at_call`(C, S, N, I) either:

1. if all of:
   - [`applies`](#applies)(C, G);
   - [`sx_wthis`](#sx_wthis)(G, S);
   - [`recv_key`](#recv_key)(C, R, Key);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`field_plain`](#field_plain)(T, I);
   - [`isa`](#isa)(I, CD);
   - [`sx_lookup`](#sx_lookup)(CD, Key, G);
   - N is `node`;
2. if all of:
   - [`applies`](#applies)(C, G);
   - [`sx_wthis`](#sx_wthis)(G, S);
   - [`recv_key`](#recv_key)(C, R, Key);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T);
   - [`field_lab`](#field_lab)(T, C2, O);
   - [`isa`](#isa)(O, CD);
   - [`sx_lookup`](#sx_lookup)(CD, Key, G);
   - N is `inst`;
   - I is via(C2, O).

> what a field holds, the plain objects apart from the instances a call made, kept with their labels: a write through
> `this.state.set(v)` lands on the label of the call that made what `state` holds (`lset`)

<a id="field_plain"></a>`field_plain`(N, X) either:

1. if [`this_val`](#this_val)(M, Key, `node`, X) and N is field(M, Key);
2. if all of:
   - [`this_val`](#this_val)(M, Key, `input`, T);
   - [`input_node`](#input_node)(T, X);
   - N is field(M, Key).

<a id="field_lab"></a>`field_lab`(field(M, Key), C, O) if [`this_val`](#this_val)(M, Key, `inst`, via(C, O)).

`sx_mset`(I, Key, VK, X) either:

1. if all of:
   - [`wput`](#wput)(C, S, Key, VK, X);
   - [`at_call`](#at_call)(C, S, `input`, T);
   - [`field_node`](#field_node)(T, I);
2. if [`wputc`](#wputc)(C, S, CD, Key, VK, X) and [`at_field_isa`](#at_field_isa)(C, S, I, CD).

<a id="at_field_isa"></a>`at_field_isa`(C, S, I, CD) if all of:
  - [`at_call`](#at_call)(C, S, `input`, T);
  - [`field_node`](#field_node)(T, I);
  - [`isa`](#isa)(I, CD).

`input_lit`(field(M, Key), V) if [`this_val`](#this_val)(M, Key, `input`, T) and [`input_lit`](#input_lit)(T, V).

> the call of a method that hands out a Key of its `this`: the Key read off this call's receiver

<a id="recv_of"></a>`recv_of`(C, R) either:

1. if [`recv_call`](#recv_call)(C, R);
2. if C [reads through the accessor](js-controlflow.rofl.md#accessor_read) some node and [`object_of`](js-structure.rofl.md#object_of)(C, R).

<a id="key_call"></a>`key_call`(C, R, Key) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(F, Key);
  - [`recv_of`](#recv_of)(C, R).

`key_wanted`(R, Key) if [`key_call`](#key_call)(something, R, Key).

> the call of a function that hands out a Key of its parameter: the Key read off this call's argument

`key_wanted`(X, Key) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_pfield`](js-surface.rofl.md#sx_ret_pfield)(F, I, Key);
  - C [passes](#arg_at) a node X at an index I.

`may_be`(C, VK, X) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_pfield`](js-surface.rofl.md#sx_ret_pfield)(F, I, Key);
  - C [passes](#arg_at) a node Y at an index I;
  - [`key_on`](#key_on)(Y, Key, VK, X).

> `get(o, key)` returning `o[key]`: the key this call hands

<a id="ret_key_at"></a>`ret_key_at`(C, I, X, K) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_pfield`](js-surface.rofl.md#sx_ret_pfield)(F, I, KV);
  - [`input_param`](#input_param)(KV, F, J);
  - C [passes](#arg_at) a node B at an index J;
  - [`lit_of`](#lit_of)(B, K);
  - C [passes](#arg_at) a node X at an index I.

<a id="ret_kx"></a>`ret_kx`(F, I, K) if [`sx_ret_pfield`](js-surface.rofl.md#sx_ret_pfield)(F, I, KT) and [`kxkey`](#kxkey)(KT, K).

`ret_key_at`(C, I, X, K) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`ret_kx`](#ret_kx)(F, I, K);
  - C [passes](#arg_at) a node X at an index I.

`key_wanted`(X, K) if [`ret_key_at`](#ret_key_at)(something, something, X, K).

`may_be`(C, VK, X) either:

1. if [`ret_key_at`](#ret_key_at)(C, something, Y, K) and [`key_on`](#key_on)(Y, K, VK, X);
2. if [`key_call`](#key_call)(C, R, Key) and [`key_on`](#key_on)(R, Key, VK, X).

In the code:

<a id="has_recv"></a>`has_recv`(C) either:

1. if [`recv_call`](#recv_call)(C, something);
2. if C is a [member access](#member_node_v).

In the flow:

`may_be`(C, VK, X) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(F, Key);
  - [`this_val`](#this_val)(F, Key, VK, X);
  - unless [`has_recv`](#has_recv)(C).

> what an object holds under a Key, where somebody asks (`key_ask`): what was written onto it, what it holds
> plain, and where the Key is a getter there, what the getter hands out, read off the same object
> the objects a receiver is, where the call is to say which: its own, and what callers hand a parameter

`recv_obj` of A and B is read through its rules and never stored.

`recv_own` of A and B is read through its rules and never stored.

<a id="recv_own"></a>`recv_own`(R, I) either:

1. if [`may_be`](js-api-effects.rofl.md#may_be)(R, `node`, I);
2. if [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T) and [`hop_node`](#hop_node)(T, I);
3. if [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, T) and [`pnode`](#pnode)(T, I).

<a id="recv_obj"></a>`recv_obj`(R, I) either:

1. if [`recv_own`](#recv_own)(R, I);
2. if all of:
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, S);
   - [`input_param`](#input_param)(S, something, something);
   - [`input_node`](#input_node)(S, I).

> a Key read off what a parameter is handed, through a method or a function that hands it out, is the function's
> input as a read of the parameter is (`pfield`): the caller reads it off its own argument, through the label of
> the call that made it. Read as every object any caller hands, one helper over observables made every `.get()`
> of vscode the value of every derived (f_an_instance_keeps_its_label_through_a_field_but_not_through_a_parameter)

<a id="recv_param"></a>`recv_param`(R, S) if [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, S) and [`input_param`](#input_param)(S, something, something).

`pread`(C, S, Key) either:

1. if [`key_call`](#key_call)(C, R, Key) and [`recv_param`](#recv_param)(R, S);
2. if all of:
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_pfield`](js-surface.rofl.md#sx_ret_pfield)(F, I, Key);
   - C [passes](#arg_at) a node X at an index I;
   - [`recv_param`](#recv_param)(X, S);
3. if [`ret_key_at`](#ret_key_at)(C, something, X, Key) and [`recv_param`](#recv_param)(X, S).

`key_ask`(I, Key) either:

1. if [`key_wanted`](#key_wanted)(R, Key) and [`recv_obj`](#recv_obj)(R, I);
2. if all of:
   - [`this_key`](#this_key)(M, Key);
   - [`input_this`](#input_this)(S, M);
   - [`input_node`](#input_node)(S, I);
   - [`has_key`](#has_key)(I, Key);
3. if all of:
   - [`this_key`](#this_key)(M, Key);
   - `int` is type_of(Key);
   - [`input_this`](#input_this)(S, M);
   - [`input_node`](#input_node)(S, I).

> the keys an object has, for an ask that would otherwise be made of every object for every key a reader reads

<a id="has_key"></a>`has_key`(I, Key) either:

1. if [the member](#member_value) Key of a node I holds some node;
2. if [the static member](#class_member_static) Key of a class I is some node;
3. if [`sx_mset`](#sx_mset)(I, Key, something, something);
4. if [`array_elem`](#array_elem)(I, Key, something).

<a id="key_of"></a>`key_of`(I, Key, VK, X) either:

1. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - [`sx_mset`](#sx_mset)(I, Key, VK, X);
   - [`holds_members`](#holds_members)(I);
2. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - [the plain member](#member_plain) Key of I is a node V;
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, X);
   - unless [`getter`](#getter)(V, V);
   - unless [`setter`](#setter)(V, V).

<a id="key_getter"></a>`key_getter`(I, Key, G) if all of:
  - [`key_ask`](#key_ask)(I, Key);
  - [the member](#member_value) Key of a node I holds a node G;
  - [`getter`](#getter)(G, G).

`key_of`(I, Key, VK, X) either:

1. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - [the static member](#class_member_static) Key of a class I is a node V;
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, X);
2. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - [`array_elem`](#array_elem)(I, Key, E);
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, X);
3. if [`key_ask`](#key_ask)(I, Key), `int` is type_of(Key), and [`elem_value`](#elem_value)(I, VK, X);
4. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - `int` is type_of(Key);
   - [`lit_somewhere`](#lit_somewhere)(I, X);
   - VK is `lit`.

`indexed`(I) if [`key_ask`](#key_ask)(I, Key) and `int` is type_of(Key).

`key_of`(I, Key, VK, X) if [`key_getter`](#key_getter)(I, Key, G) and [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(G, VK, X).

`key_ask`(I, K2) if [`key_getter`](#key_getter)(I, something, G) and [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(G, K2).

`key_of`(I, Key, VK, X) if all of:
  - [`key_getter`](#key_getter)(I, Key, G);
  - [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(G, K2);
  - [`key_of`](#key_of)(I, K2, VK, X).

> met by the object and the key, as `wanted_inst` is: a key an object comes to hold is not met with every expression
> that holds the object and then checked against the keys each wants

<a id="wanted_own"></a>`wanted_own`(I, Key, R) if [`key_wanted`](#key_wanted)(R, Key) and [`recv_own`](#recv_own)(R, I).

> `key_val` is what an object the receiver holds has under the key; `key_on` adds the field of `this`

`key_val` of A, B, C and D is read through its rules and never stored.

<a id="key_val"></a>`key_val`(R, Key, VK, X) if [`wanted_own`](#wanted_own)(I, Key, R) and [`key_of`](#key_of)(I, Key, VK, X).

<a id="key_on"></a>`key_on`(R, Key, VK, X) if [`key_val`](#key_val)(R, Key, VK, X).

> A METHOD RUN ON THE OBJECT A FIELD HOLDS (`this.inner.get()`) is the method's input too: `hop(M, K, M2)`, what M2
> hands out when run on the object M's own K holds. Which object that is, is the call's to say: a RUN of a method
> on an object (`run(I, M)`), asked by a call on an object and by a run that hands on to the object in a field.
> Only the runs somebody asks; a chain of objects is walked object by object, a fixpoint with no depth to bound.

<a id="recv_field"></a>`recv_field`(R, M, K) if [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, field(M, K)).

<a id="hop_at"></a>`hop_at`(C, M, K, M2) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) M2;
  - [`sx_ret_inst`](js-surface.rofl.md#sx_ret_inst)(M2);
  - [`recv_of`](#recv_of)(C, R);
  - [`recv_field`](#recv_field)(R, M, K).

`hop_at`(C, M, K, M3) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) M2;
  - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M2, K, M3);
  - [`recv_of`](#recv_of)(C, R);
  - [`may_be`](js-api-effects.rofl.md#may_be)(R, `input`, S);
  - [`input_this`](#input_this)(S, M).

`may_be`(C, `input`, hop(M, K, M2)) if [`hop_at`](#hop_at)(C, M, K, M2).

`this_key`(M, K) if [`hop_at`](#hop_at)(something, M, K, something).

<a id="hop_call"></a>`hop_call`(C, R, M) either:

1. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) M;
   - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, something, something);
   - [`recv_of`](#recv_of)(C, R);
2. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`sx_ret_phop`](#sx_ret_phop)(F, I, M);
   - C [passes](#arg_at) R at an index I.

<a id="run"></a>`run`(I, M) if [`hop_call`](#hop_call)(something, R, M) and [`recv_obj`](#recv_obj)(R, I).

<a id="lrun"></a>`lrun`(C, O, M) if [`hop_call`](#hop_call)(something, R, M) and [`may_be`](js-api-effects.rofl.md#may_be)(R, `inst`, via(C, O)).

`run`(I2, M2) either:

1. if all of:
   - [`run`](#run)(I, M);
   - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, M2);
   - [`key_node`](#key_node)(I, K, I2);
2. if [`hop_at`](#hop_at)(something, M, K, M2) and [`field_holds`](#field_holds)(M, K, I2).

`key_ask`(I, K) either:

1. if [`run`](#run)(I, M) and [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, something);
2. if [`run`](#run)(I, M) and [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(M, K).

<a id="key_node"></a>`key_node`(I, K, I2) if [`key_of`](#key_of)(I, K, `node`, I2).

> an instance a call made, kept in a field, is run under the label of that call (`lrun`), not as the object every
> such call made: `this.obs.get()` read Derived's `_value` as every derived of vscode
> (f_a_function_an_instance_holds_is_called_per_instance)

`lrun`(C, O, M2) if all of:
  - [`run`](#run)(I, M);
  - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, M2);
  - [`key_of`](#key_of)(I, K, `inst`, via(C, O)).

`lrun`(C2, O2, M3) if all of:
  - [`lrun`](#lrun)(C, O, M2);
  - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M2, K, M3);
  - [`via_holds`](#via_holds)(C, O, K, `inst`, via(C2, O2)).

`run`(I, M3) if all of:
  - [`lrun`](#lrun)(C, O, M2);
  - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M2, K, M3);
  - [`via_holds`](#via_holds)(C, O, K, `node`, I).

<a id="wants"></a>`wants`(C, O, Key) either:

1. if [`lrun`](#lrun)(C, O, M) and [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(M, Key);
2. if [`lrun`](#lrun)(C, O, M) and [`sx_ret_fcall`](#sx_ret_fcall)(M, Key);
3. if [`lrun`](#lrun)(C, O, M) and [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, Key, something).

<a id="lfn"></a>`lfn`(C, O, K, G) either:

1. if all of:
   - [`lrun`](#lrun)(C, O, M);
   - [`sx_ret_fcall`](#sx_ret_fcall)(M, K);
   - [`via_holds`](#via_holds)(C, O, K, `node`, G);
2. if all of:
   - [`lrun`](#lrun)(C, O, M);
   - [`sx_ret_fcall`](#sx_ret_fcall)(M, K);
   - [`via_holds`](#via_holds)(C, O, K, `input`, T);
   - [`input_node`](#input_node)(T, G).

<a id="lret"></a>`lret`(C, O, M, VK, X) either:

1. if all of:
   - [`lrun`](#lrun)(C, O, M);
   - [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(M, Key);
   - [`via_holds`](#via_holds)(C, O, Key, VK, X);
2. if all of:
   - [`lrun`](#lrun)(C, O, M);
   - [`sx_ret_fcall`](#sx_ret_fcall)(M, K);
   - [`lfn`](#lfn)(C, O, K, G);
   - [`fcall_ret`](#fcall_ret)(G, VK, X);
3. if all of:
   - [`lrun`](#lrun)(C, O, M);
   - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, M2);
   - [`via_holds`](#via_holds)(C, O, K, `inst`, via(C2, O2));
   - [`lret`](#lret)(C2, O2, M2, VK, X);
4. if all of:
   - [`lrun`](#lrun)(C, O, M);
   - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, M2);
   - [`via_holds`](#via_holds)(C, O, K, `node`, I);
   - [`ret_of`](#ret_of)(I, M2, VK, X).

<a id="ret_of"></a>`ret_of`(I, M, VK, X) if all of:
  - [`run`](#run)(I, M);
  - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, M2);
  - [`key_of`](#key_of)(I, K, `inst`, via(C, O));
  - [`lret`](#lret)(C, O, M2, VK, X).

`key_node`(I, K, I2) if [`key_of`](#key_of)(I, K, `input`, T) and [`input_node`](#input_node)(T, I2).

`ret_of`(I, M, VK, X) either:

1. if all of:
   - [`run`](#run)(I, M);
   - [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(M, Key);
   - [`key_of`](#key_of)(I, Key, VK, X);
2. if all of:
   - [`run`](#run)(I, M);
   - [`sx_ret_hop`](js-surface.rofl.md#sx_ret_hop)(M, K, M2);
   - [`key_node`](#key_node)(I, K, I2);
   - [`ret_of`](#ret_of)(I2, M2, VK, X).

`may_be`(C, VK, X) either:

1. if all of:
   - [`hop_call`](#hop_call)(C, R, M);
   - [`recv_own`](#recv_own)(R, I);
   - [`ret_of`](#ret_of)(I, M, VK, X);
2. if all of:
   - [`hop_call`](#hop_call)(C, R, M);
   - [`may_be`](js-api-effects.rofl.md#may_be)(R, `inst`, via(C2, O));
   - [`lret`](#lret)(C2, O, M, VK, X).

> run on what a parameter is handed: `phop(S, M)`, what M hands out run on it, said once for the parameter in the
> body and read at the caller off its own argument

<a id="phop_at"></a>`phop_at`(C, S, M) if [`hop_call`](#hop_call)(C, R, M) and [`recv_param`](#recv_param)(R, S).

`may_be`(C, `input`, phop(S, M)) if [`phop_at`](#phop_at)(C, S, M).

<a id="phop_val"></a>`phop_val`(S, M, VK, X) if all of:
  - [`phop_at`](#phop_at)(something, S, M);
  - [`input_node`](#input_node)(S, I);
  - [`ret_of`](#ret_of)(I, M, VK, X).

`input_lit`(N, V) either:

1. if [`phop_val`](#phop_val)(S, M, `lit`, V) and N is phop(S, M);
2. if [`phop_val`](#phop_val)(S, M, `input`, T), [`input_lit`](#input_lit)(T, V), and N is phop(S, M).

`input_node`(N, X) either:

1. if [`phop_val`](#phop_val)(S, M, `node`, X) and N is phop(S, M);
2. if [`phop_val`](#phop_val)(S, M, `inst`, via(something, X)) and N is phop(S, M);
3. if [`phop_val`](#phop_val)(S, M, `input`, T), [`input_node`](#input_node)(T, X), and N is phop(S, M).

<a id="sx_ret_phop"></a>`sx_ret_phop`(F, I, M) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, phop(S, M));
  - [`input_param`](#input_param)(S, F, I).

> in the body it is the general case: any object the field may hold

<a id="field_holds"></a>`field_holds`(M, K, I) if [`field_node`](#field_node)(field(M, K), I).

<a id="hop_val"></a>`hop_val`(M, K, M2, VK, X) if all of:
  - [`hop_at`](#hop_at)(something, M, K, M2);
  - [`field_holds`](#field_holds)(M, K, I2);
  - [`ret_of`](#ret_of)(I2, M2, VK, X).

`input_lit`(N, V) either:

1. if [`hop_val`](#hop_val)(M, K, M2, `lit`, V) and N is hop(M, K, M2);
2. if all of:
   - [`hop_val`](#hop_val)(M, K, M2, `input`, T);
   - [`input_lit`](#input_lit)(T, V);
   - N is hop(M, K, M2).

<a id="hop_node"></a>`hop_node`(N, X) either:

1. if [`hop_val`](#hop_val)(M, K, M2, `node`, X) and N is hop(M, K, M2);
2. if [`hop_val`](#hop_val)(M, K, M2, `inst`, via(something, X)) and N is hop(M, K, M2);
3. if all of:
   - [`hop_val`](#hop_val)(M, K, M2, `input`, T);
   - [`input_node`](#input_node)(T, X);
   - N is hop(M, K, M2).

`input_node`(T, X) if [`hop_node`](#hop_node)(T, X).

> A CALL OF A FUNCTION `this` HOLDS (`this._computeFn(this)`) is the method's input too: `fcall(M, K)`, what the
> function the instance's K holds returns. Which function that is, is the instance's to say: read off the receiver
> of a call of M (`key_on`), off an instance M's writes land on (`key_of`), or off the label of the call that made
> it (`via_holds`). Read as every function any instance holds, one `new Derived` in derived() held the values of
> every derived of vscode, and the whole of src/vs did not converge
> (f_one_new_in_a_shared_factory_holds_every_callers_values). In the body it is the general case, as `field` is.

In the code:

<a id="this_call"></a>`this_call`(C, M, K) if [`call`](#call)(C), [`callee`](#callee)(C, N), and [`this_read`](#this_read)(N, M, K).

In the flow:

`may_be`(C, `input`, fcall(M, K)) if [`this_call`](#this_call)(C, M, K).

<a id="fcall_ret"></a>`fcall_ret`(G, N, V) either:

1. if [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(G, `lit`, V) and N is `lit`;
2. if [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(G, `node`, V) and N is `node`.

<a id="fcall_fn"></a>`fcall_fn`(M, K, G) if [`this_call`](#this_call)(something, M, K) and [`this_val`](#this_val)(M, K, `node`, G).

`input_lit`(fcall(M, K), V) if [`fcall_fn`](#fcall_fn)(M, K, G) and [`fcall_ret`](#fcall_ret)(G, `lit`, V).

`input_node`(fcall(M, K), X) if [`fcall_fn`](#fcall_fn)(M, K, G) and [`fcall_ret`](#fcall_ret)(G, `node`, X).

<a id="sx_ret_fcall"></a>`sx_ret_fcall`(F, K) if F [returns to its call](js-surface.rofl.md#call_returns) E and [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, fcall(F, K)).

<a id="fcall_call"></a>`fcall_call`(C, R, K) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_fcall`](#sx_ret_fcall)(F, K);
  - [`recv_of`](#recv_of)(C, R).

`key_wanted`(R, K) if [`fcall_call`](#fcall_call)(something, R, K).

<a id="fcall_on"></a>`fcall_on`(C, G) either:

1. if [`fcall_call`](#fcall_call)(C, R, K) and [`key_val`](#key_val)(R, K, `node`, G);
2. if all of:
   - [`fcall_call`](#fcall_call)(C, R, K);
   - [`key_val`](#key_val)(R, K, `input`, T);
   - [`input_node`](#input_node)(T, G).

`may_be`(C, VK, X) if [`fcall_on`](#fcall_on)(C, G) and [`fcall_ret`](#fcall_ret)(G, VK, X).

> where the receiver is `this` (`reader.readObservable(this)` reaching `observable.get()`, a get that calls
> `this._computeFn`), the call is the enclosing method's input, as `this.K()` written there is: read as every function
> any instance holds, BaseObservable.read returned the values of every observable of vscode to every `.read()`

<a id="fcall_this"></a>`fcall_this`(C, M, K) if [`fcall_call`](#fcall_call)(C, R, K) and [`key_this`](#key_this)(R, K, M).

`may_be`(C, `input`, fcall(M, K)) if [`fcall_this`](#fcall_this)(C, M, K).

`fcall_fn`(M, K, G) if [`fcall_this`](#fcall_this)(something, M, K) and [`this_val`](#this_val)(M, K, `node`, G).

> the same called on what a parameter is handed (`o.read()`): `pfcall(S, K)`, read at the caller off its argument

`fcall_call`(C, X, K) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`sx_ret_pfcall`](#sx_ret_pfcall)(F, I, K);
  - C [passes](#arg_at) a node X at an index I.

<a id="pfcall_at"></a>`pfcall_at`(C, S, K) if [`fcall_call`](#fcall_call)(C, R, K) and [`recv_param`](#recv_param)(R, S).

`may_be`(C, `input`, pfcall(S, K)) if [`pfcall_at`](#pfcall_at)(C, S, K).

`pkey`(S, K) if [`pfcall_at`](#pfcall_at)(something, S, K).

<a id="pfcall_fn"></a>`pfcall_fn`(S, K, G) either:

1. if [`pfcall_at`](#pfcall_at)(something, S, K) and [`pval`](#pval)(S, K, `node`, G);
2. if all of:
   - [`pfcall_at`](#pfcall_at)(something, S, K);
   - [`pval`](#pval)(S, K, `input`, T);
   - [`input_node`](#input_node)(T, G).

`input_lit`(pfcall(S, K), V) if [`pfcall_fn`](#pfcall_fn)(S, K, G) and [`fcall_ret`](#fcall_ret)(G, `lit`, V).

`input_node`(pfcall(S, K), X) if [`pfcall_fn`](#pfcall_fn)(S, K, G) and [`fcall_ret`](#fcall_ret)(G, `node`, X).

<a id="sx_ret_pfcall"></a>`sx_ret_pfcall`(F, I, K) if all of:
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, pfcall(S, K));
  - [`input_param`](#input_param)(S, F, I).

<a id="fcall_k"></a>`fcall_k`(I, K) if [`key_of`](#key_of)(I, something, `input`, fcall(something, K)).

`key_ask`(I, K) if [`fcall_k`](#fcall_k)(I, K).

<a id="fcall_held"></a>`fcall_held`(I, K, G) either:

1. if [`fcall_k`](#fcall_k)(I, K) and [`key_of`](#key_of)(I, K, `node`, G);
2. if all of:
   - [`fcall_k`](#fcall_k)(I, K);
   - [`key_of`](#key_of)(I, K, `input`, T);
   - [`input_node`](#input_node)(T, G).

`key_of`(I, Key, VK, X) if all of:
  - [`key_of`](#key_of)(I, Key, `input`, fcall(something, K));
  - [`fcall_held`](#fcall_held)(I, K, G);
  - [`fcall_ret`](#fcall_ret)(G, VK, X).

<a id="via_fkey"></a>`via_fkey`(C, O, K, Key, M) if [`via_sum`](#via_sum)(C, O, Key, `input`, fcall(M, K)).

<a id="via_fk"></a>`via_fk`(C, O, K) if [`via_fkey`](#via_fkey)(C, O, K, something, something).

`wants`(C, O, K) if [`via_fk`](#via_fk)(C, O, K).

<a id="via_fn"></a>`via_fn`(C, O, K, G) either:

1. if [`via_fk`](#via_fk)(C, O, K) and [`via_holds`](#via_holds)(C, O, K, `node`, G);
2. if all of:
   - [`via_fk`](#via_fk)(C, O, K);
   - [`via_holds`](#via_holds)(C, O, K, `input`, T);
   - [`input_node`](#input_node)(T, G);
   - unless [`input_param`](#input_param)(T, something, something).

> where the function is what an enclosing function was handed (`derived(fn)` making `new Derived(fn)`), the result
> waits for that function's caller, as the function does: read here it was every function any caller hands, so every
> derived of vscode held the value of every other

<a id="via_fpk"></a>`via_fpk`(C, O, K) if all of:
  - [`via_fk`](#via_fk)(C, O, K);
  - [`via_holds`](#via_holds)(C, O, K, `input`, T);
  - [`input_param`](#input_param)(T, something, something).

`via_holds`(C, O, Key, N, E) either:

1. if all of:
   - [`via_fpk`](#via_fpk)(C, O, K);
   - [`via_fkey`](#via_fkey)(C, O, K, Key, M);
   - N is `input`;
   - E is fcall(M, K);
2. if all of:
   - [`via_fn`](#via_fn)(C, O, K, G);
   - [`via_fkey`](#via_fkey)(C, O, K, Key, something);
   - [`fcall_ret`](#fcall_ret)(G, N, E).

`sx_mset`(I, Key, `input`, fcall(M, K)) if [`lands`](#lands)(I, M, SM) and [`sx_wsum`](#sx_wsum)(M, SM, Key, `input`, fcall(M, K)).

`key_on`(R, Key, `input`, field(M, Key)) if [`key_this`](#key_this)(R, Key, M).

> (an instance is held by every expression that reads it: a key the instance holds is met with the expressions that
> want that key by an index on the key, not with every holder of the instance and then a check of the key,
> f_key_on_met_every_holder_of_an_instance)

<a id="wanted_inst"></a>`wanted_inst`(R, C, O, Key) if [`key_wanted`](#key_wanted)(R, Key) and [`may_be`](js-api-effects.rofl.md#may_be)(R, `inst`, via(C, O)).

`key_val`(R, Key, VK, X) if [`wanted_inst`](#wanted_inst)(R, C, O, Key) and [`via_holds`](#via_holds)(C, O, Key, VK, X).

<a id="via_obj"></a>`via_obj`(a [member access](#member_node_v) N, O, C, Obj) if [`may_be`](js-api-effects.rofl.md#may_be)(O, `inst`, via(C, Obj)) and [`object_of`](js-structure.rofl.md#object_of)(N, O).

<a id="member_via"></a>`member_via`(N, O, C, Obj, Key) if [`via_obj`](#via_obj)(N, O, C, Obj) and N [selects](#selects) Key.

`may_be`(N, VK, X) if [`member_via`](#member_via)(N, something, C, Obj, Key) and [`via_holds`](#via_holds)(C, Obj, Key, VK, X).

`member_obj_any` of A, B and C is read through its rules and never stored.

<a id="member_obj_any"></a>`member_obj_any`(N, O, Obj) either:

1. if [`member_obj`](#member_obj)(N, O, Obj);
2. if [`via_obj`](#via_obj)(N, O, something, Obj).

`member_any` of A, B, C and D is read through its rules and never stored.

<a id="member_any"></a>`member_any`(N, O, Obj, Key) either:

1. if [`member_at`](#member_at)(N, O, Obj, Key);
2. if [`member_via`](#member_via)(N, O, something, Obj, Key).

> Only what a read asks: `wants(C, O, Key)` is a read of Key through the label of C, and through the labels behind it.

`wants`(C, O, Key) if [`member_via`](#member_via)(something, something, C, O, Key).

`wants`(C, O, Key) if [`key_wanted`](#key_wanted)(R, Key) and [`may_be`](js-api-effects.rofl.md#may_be)(R, `inst`, via(C, O)).

`wants`(B, O, Key) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`wants`](#wants)(C, O, Key);
  - [`ret_via`](#ret_via)(F, B, O).

> Asked only of an F that hands O out, bare or through a call: what sx_holds reads it beside. Kept, not a view: as a
> view every call F hands O out through was a row of its own, met by every key wanted of O
> (f_asked_met_every_call_o_came_through).

<a id="ret_holds"></a>`ret_holds`(F, O) either:

1. if [`ret_bare`](#ret_bare)(F, O);
2. if [`ret_via`](#ret_via)(F, something, O).

<a id="asked"></a>`asked`(F, O, Key) if all of:
  - [`wants`](#wants)(C, O, Key);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`ret_holds`](#ret_holds)(F, O).

> sx_holds(F, O, Key, VK, X): the O that F hands out holds (VK, X) under Key, in F's terms. Where F returns the
> object itself, what its members hold; where F returns what a call handed it, that call's view of it.
> Returned bare is every way `sx_ret_own` names an object but through a label (rules/js-surface.rofl): the
> expression holds it, or holds an enclosing function's input that does. Asked of templates alone.

<a id="ret_node"></a>`ret_node`(F, O) either:

1. if F [returns to its call](js-surface.rofl.md#call_returns) E and [`may_be`](js-api-effects.rofl.md#may_be)(E, `node`, O);
2. if all of:
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `input`, S);
   - [`input_of`](#input_of)(S, G);
   - G differs from F;
   - [`input_node`](#input_node)(S, O).

<a id="ret_bare"></a>`ret_bare`(F, O) either:

1. if [`ret_node`](#ret_node)(F, O) and [`born_tmpl`](#born_tmpl)(O);
2. if [`ret_node`](#ret_node)(F, O) and [`made_of`](#made_of)(O, something).

<a id="ret_via"></a>`ret_via`(F, C, O) if F [returns to its call](js-surface.rofl.md#call_returns) E and [`may_be`](js-api-effects.rofl.md#may_be)(E, `inst`, via(C, O)).

<a id="sx_holds"></a>`sx_holds`(F, O, Key, VK, X) either:

1. if all of:
   - [`asked`](#asked)(F, O, Key);
   - [`ret_bare`](#ret_bare)(F, O);
   - [the plain member](#member_plain) Key of a node O is a node V;
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, X);
2. if all of:
   - [`asked`](#asked)(F, O, Key);
   - [`ret_bare`](#ret_bare)(F, O);
   - [`array_elem`](#array_elem)(O, Key, V);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, X);
3. if all of:
   - [`asked`](#asked)(F, O, Key);
   - [`ret_bare`](#ret_bare)(F, O);
   - [`sx_mset`](#sx_mset)(O, Key, VK, X);
   - [`holds_members`](#holds_members)(O);
4. if all of:
   - [`ret_via`](#ret_via)(F, C, O);
   - [`asked`](#asked)(F, O, Key);
   - [`via_holds`](#via_holds)(C, O, Key, VK, X).

> via_holds(C, O, Key, VK, X): the summary seen through the call C. An input that is not this call's to give (the
> callee's `this`, an enclosing function's parameter) stays an input, and reads as whatever any caller hands it.

<a id="via_sum"></a>`via_sum`(C, O, Key, VK, X) if all of:
  - [`wants`](#wants)(C, O, Key);
  - [`sx_holds`](#sx_holds)(F, O, Key, VK, X);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F.

`via_holds`(C, O, Key, N, X) either:

1. if [`via_sum`](#via_sum)(C, O, Key, `lit`, X) and N is `lit`;
2. if [`via_sum`](#via_sum)(C, O, Key, `node`, X) and N is `node`;
3. if [`via_sum`](#via_sum)(C, O, Key, `inst`, X) and N is `inst`;
4. if all of:
   - [`via_sum`](#via_sum)(C, O, Key, `input`, param(F, I));
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](#arg_at) a node Y at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Y, N, X);
5. if all of:
   - [`via_sum`](#via_sum)(C, O, Key, `input`, X);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`input_this`](#input_this)(X, F);
   - N is `input`;
6. if [`via_sum`](#via_sum)(C, O, Key, `input`, pfield(P, K)), N is `input`, and X is pfield(P, K);
7. if all of:
   - [`via_sum`](#via_sum)(C, O, Key, `input`, X);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`input_of`](#input_of)(X, H);
   - H differs from F;
   - N is `input`.

> A method is a value; a declared function is reached by its name, looked up
> as any name is.

`may_be`(M, N, Y) either:

1. if [`obj_method`](#obj_method)(something, M), N is `node`, and Y is M;
2. if some class [has the method](#class_method_of) M, N is `node`, and Y is M;
3. if all of:
   - [`hoisted`](#hoisted)(M, something);
   - M is a [function](js-callgraph.rofl.md#fn_node);
   - N is `node`;
   - Y is M;
4. if all of:
   - M [sees the declaration](#sees_decl) Y;
   - [`hoisted`](#hoisted)(Y, something);
   - Y is a [function](js-callgraph.rofl.md#fn_node);
   - N is `node`;
5. if all of:
   - [`has`](#has)(O, M);
   - [`obj_lit`](#obj_lit)(O);
   - [`value`](#value)(M, X);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, N, Y).

In the code:

<a id="pattern_entry"></a>`pattern_entry`(P, T) either:

1. if all of:
   - [`pattern_prop`](#pattern_prop)(Q, something, T);
   - [`object_pat`](js-structure.rofl.md#object_pat)(Q);
   - [`parent`](#parent)(Q, P);
   - [`parent`](#parent)(P, T);
   - unless [`assign`](#assign)(P, something, something);
2. if all of:
   - [`pat_computed`](#pat_computed)(Q, T, something);
   - [`pat_in`](#pat_in)(something, Q, T);
   - [`parent`](#parent)(Q, P);
   - [`parent`](#parent)(P, T);
   - unless [`assign`](#assign)(P, something, something).

In the flow:

`may_be`(P, VK, V) if [`pattern_entry`](#pattern_entry)(P, T) and [`may_be`](js-api-effects.rofl.md#may_be)(T, VK, V).

## 9. `this` — bound by the nearest enclosing function that is NOT an arrow (an

> ordinary nested function rebinds it), by a field initialiser (the instance)
> and by a static block (the class); a private method binds it too. `this_over`
> binds T first: a handful of nodes, then their ancestors.

<a id="this_binder"></a>A node F binds this either:

1. if [`binds`](#binds)(F, "this"), unless [`decl`](#decl)(F, `param`);
2. if all of:
   - [`class`](#class)(C);
   - [`has`](#has)(C, F);
   - [`value`](#value)(F, something);
   - unless [`decl`](#decl)(F, `param`);
3. if [`static_block`](#static_block)(something, F).

<a id="this_over"></a>A node is over T if [`this`](#this)(T), [`inside`](#inside)(it, T), and it [binds this](#this_binder).

<a id="this_nearer"></a>F is outdone for T if all of:
  - F [is over](#this_over) T;
  - G [is over](#this_over) T;
  - [`inside`](#inside)(F, G);
  - F differs from G.

<a id="this_host"></a>A node hosts T if it [is over](#this_over) T, unless it [is outdone for](#this_nearer) T.

In the code:

<a id="class_slot"></a>`class_slot`(CD, M) if [`class`](#class)(CD) and [`has`](#has)(CD, M).

<a id="class_method"></a>`class_method`(CD, a [function](js-callgraph.rofl.md#fn_node) M) if [`class_slot`](#class_slot)(CD, M), unless [`private`](#private)(M).

In the flow:

<a id="class_method_of"></a>A class has the method M if [`class_method`](#class_method)(it, M).

`method_fn` of A is read through its rules and never stored.

<a id="method_fn"></a>`method_fn`(M) if some class [has the method](#class_method_of) M.

<a id="input_this"></a>`input_this`(this(M), M) if [`method_fn`](#method_fn)(M), unless [`static`](#static)(M).

`may_be`(T, `input`, S) if [`input_this`](#input_this)(S, M) and a node M [hosts](#this_host) T.

> `f.call(t)`, `f.apply(t)`, `f.bind(t)`: t is `this` in f

<a id="this_given"></a>`this_given`(F, X) if all of:
  - [`call_on`](js-callgraph.rofl.md#call_on)(C, F, Key);
  - [`this_giver`](#this_giver)(Key);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - an invocation C [passes](#arg_at) a node X at 0.

`input_this`(this(a [function](js-callgraph.rofl.md#fn_node) F), F) if F [hosts](#this_host) some this, unless [`method_fn`](#method_fn)(F).

`input_node`(this(F), N) if [`this_given`](#this_given)(F, X) and [`node_of`](#node_of)(X, N).

> `f.call(t)` and `f.apply(t)` run f (`runs`) and give what f returns of its own, and the members of t it returns

<a id="invoked"></a>`invoked`(C, F) if all of:
  - [`call_on`](js-callgraph.rofl.md#call_on)(C, F, Key);
  - [`fn_invoker`](#fn_invoker)(Key);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

`may_be`(C, N, V) either:

1. if all of:
   - [`invoked`](#invoked)(C, F);
   - [`sx_ret_own`](js-surface.rofl.md#sx_ret_own)(F, `lit`, V);
   - N is `lit`;
2. if all of:
   - [`invoked`](#invoked)(C, F);
   - [`sx_ret_field`](js-surface.rofl.md#sx_ret_field)(F, Key);
   - [`this_val`](#this_val)(F, Key, N, V).

> `this` in the body is any instance of the class, `inst(CD)`, which holds what any of them holds; a call on
> a receiver names the instance itself (section 7)

`input_node`(S, inst(CD)) if [`input_this`](#input_this)(S, M) and a class CD [has the method](#class_method_of) M.

> an instance of a subclass runs the parent's methods and constructor with
> itself as `this`, so `this.m()` there reaches the subclass's override; a
> subclass of another file's class tells that file (`sx_sub_inst`)

<a id="sub_inst"></a>`sub_inst`(SD, I) either:

1. if [the super](#super_of) of a class CD is a class SD and a node I [stands for an instance of](#inst_of) CD;
2. if [the super](#super_of) of a class MD is a class SD and [`sub_inst`](#sub_inst)(MD, I).

`input_node`(S, I) if all of:
  - [`input_this`](#input_this)(S, M);
  - a class SD [has the method](#class_method_of) M;
  - [`sub_inst`](#sub_inst)(SD, I).

> a static method's `this` is its class, or a subclass it is called on (`Sub.make()`)

<a id="class_under"></a>`class_under`(CD, N) either:

1. if a node CD [is a class](#class_like) and N is CD;
2. if [the super](#super_of) of a class CD is a class MD and [`class_under`](#class_under)(MD, N).

`may_be`(T, `node`, SD) if all of:
  - a class CD [has the method](#class_method_of) M;
  - [`static`](#static)(M);
  - M [hosts](#this_host) T;
  - [`class_under`](#class_under)(SD, CD).

## 10. Es2022 class syntax

> A field is a member holding its initialiser. The `static` flag sits on the
> PROPERTY node, not on the value, so fields need their own receiver arms and
> an inherited field needs `inherited_field` (a method carries its own flag
> through `super_of`). An auto-accessor is a field on this layer's question. A
> field with no initialiser is no row: the layer has no `undefined`.

<a id="field_of"></a>A class has the field Key at a node P holding a node V if all of:
  - P [spells](js-structure.rofl.md#key_name) Key;
  - [`class_slot`](#class_slot)(it, P);
  - [`value`](#value)(P, V).

The member Key of a node CD holds a node V if CD [has the field](#field_of) Key at some node holding V.

A class owns the key Key if it [has the field](#field_of) Key at some node holding some node.

The static/instance member Key of a class CD is a node V if CD [has the field](#field_of) Key at a node P holding V and/unless [`static`](#static)(P).

> Walks FIELDS and not members: written over `class_member_proto` it inherited
> methods a second way and silently disarmed the mutant guarding the method arm.

<a id="field_at"></a>A class CD has a field own or inherited Key holding a node V a static N either:

1. if CD [has the field](#field_of) Key at a node P holding V, [`static`](#static)(P), and N is `true`;
2. if all of:
   - CD [has the field](#field_of) Key at a node P holding V;
   - N is `false`;
   - unless [`static`](#static)(P).

A class

- <a id="inherited_field"></a>inherits the field Key holding a node V a static S if [the super](#super_of) of it [has a field own or inherited](#field_at) Key holding V S, unless it [owns the key](#own_key) Key.
- has a field own or inherited Key holding a node V a static S if it [inherits the field](#inherited_field) Key holding V S.

The instance/static member Key of a class CD is a node V if CD [inherits the field](#inherited_field) Key holding V `false`/`true`.

> A private name is LEXICAL, not a lookup: bound by the declaring class body,
> never inherited, computed or reached from outside, so these rules never ask
> the receiver and are exact. It is a separate namespace — `rim` and `#rim` are
> two members of one class, `{ '#edge': … }` is a legal string key — so
> `key_name` gets no arm for `private_name` and `selects` stays empty on a
> private read. `private_inner` is the shadowing test for nested classes.

In the code:

<a id="private_member"></a>A class has the private member Name at a node M if all of:
  - it [is object like](#obj_like);
  - [`has`](#has)(it, M);
  - [`private`](#private)(M);
  - [`key`](#key)(M, Name).

<a id="private_ref"></a>N refers privately to Name if [`member`](#member)(N, something, Name) and [`private`](#private)(N).

<a id="private_inner"></a>N has an inner class inside CD if all of:
  - N [refers privately to](#private_ref) Name;
  - CD [has the private member](#private_member) Name at some node;
  - [`inside`](#inside)(CD, N);
  - a class CD2 [has the private member](#private_member) Name at some node;
  - [`inside`](#inside)(CD, CD2);
  - [`inside`](#inside)(CD2, N).

<a id="private_binds"></a>N binds privately to a node M if all of:
  - N [refers privately to](#private_ref) Name;
  - a class CD [has the private member](#private_member) Name at M;
  - [`inside`](#inside)(CD, N);
  - unless N [has an inner class inside](#private_inner) CD.

<a id="private_method"></a>`private_method`(a [function](js-callgraph.rofl.md#fn_node) M) if [`private`](#private)(M).

In the flow:

`may_be`(M, `node`, M) if [`private_method`](#private_method)(M).

`may_be`(N, `node`, M) if N [binds privately to](#private_binds) a node M and [`private_method`](#private_method)(M).

`may_be`(N, VK, Val) if all of:
  - N [binds privately to](#private_binds) a node M;
  - [`value`](#value)(M, V);
  - [`may_be`](js-api-effects.rofl.md#may_be)(V, VK, Val).

> ...and what the class's own code writes to it (`this.#map = new Map()` in the constructor)

In the code:

<a id="private_written"></a>`private_written`(M, R) if all of:
  - [`assign`](#assign)(X, L, R);
  - [`gives`](#gives)(X, R);
  - L [binds privately to](#private_binds) a node M.

In the flow:

`may_be`(N, VK, Val) if all of:
  - N [binds privately to](#private_binds) a node M;
  - [`private_written`](#private_written)(M, R);
  - [`may_be`](js-api-effects.rofl.md#may_be)(R, VK, Val).

A class has the method M if [`class_slot`](#class_slot)(it, M) and [`private_method`](#private_method)(M).

<a id="class_field_this"></a>A class CD has the field site P either:

1. if CD [has the field](#field_of) some key at P holding some node;
2. if CD [has the private member](#private_member) some name at P, unless P is a [function](js-callgraph.rofl.md#fn_node).

`may_be`(T, N, E) either:

1. if all of:
   - a class CD [has the field site](#class_field_this) P;
   - P [hosts](#this_host) T;
   - N is `node`;
   - E is inst(CD);
   - unless [`static`](#static)(P);
2. if all of:
   - a class SD [has the field site](#class_field_this) P;
   - P [hosts](#this_host) T;
   - [`sub_inst`](#sub_inst)(SD, E);
   - N is `node`;
   - unless [`static`](#static)(P);
3. if all of:
   - E [has the field site](#class_field_this) P;
   - [`static`](#static)(P);
   - P [hosts](#this_host) T;
   - N is `node`.

> a static member is inherited by the subclass's constructor, a field as a method is

The static member Key of a class CD is a node V if all of:
  - [the super](#super_of) of CD is a class SD;
  - [the static member](#class_member_static) Key of SD is V;
  - unless CD [owns the key](#own_key) Key.

`may_be`(T, `node`, CD) if a class CD [has the static block](#static_block_of) SB and SB [hosts](#this_host) T.

## 11. THE MODULE BOUNDARY, AS VALUE FACTS: an imported name may be what the

> other module exports under it. Which file a site names is the modules
> layer's `module_target` (domains/cs/software/code/js/rules/js-modules.rofl), keyed by the SITE: one
> specifier names different files from different directories.

In the code:

<a id="imports_name"></a>Local imports Name at a site D in File if all of:
  - D [binds the name](js-modules.rofl.md#binding) Local to Name at a specifier Sp;
  - [`import_ident_key`](js-modules.rofl.md#import_ident_key)(Sp, Name);
  - Name differs from "default";
  - Name differs from "*";
  - [`at`](#at)(D, File, something).

> one row per file, from `program`; `ast_node(_, _, File)` would enumerate
> the corpus to learn three strings

> an export of the module itself, not one inside a TypeScript namespace

<a id="exports_name"></a>F is exported as Name from File either:

1. if all of:
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`target`](#target)(F, I);
   - [`binds`](#binds)(I, Name);
   - [`has`](#has)(P, I);
   - [`program`](#program)(P, File);
2. if all of:
   - [`class_or_namespace`](#class_or_namespace)(F);
   - F [carries its own name](#own_name) Name and File and `around`;
   - [`target`](#target)(F, I);
   - [`has`](#has)(P, I);
   - [`program`](#program)(P, File).

<a id="class_or_namespace"></a>`class_or_namespace`(D) either:

1. if [`decl`](#decl)(D, `class` or `enum`), and a node D [carries its own name](#own_name) some name and some file and `around`;
2. if [`ts_namespace`](#ts_namespace)(D).

> `export * from` re-exports every NAME (not the default), recursively. The
> kind guard is not redundant with `module_site`, which holds of imports too.

A node is exported as Name from File if all of:
  - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
  - [`at`](#at)(E, File, something);
  - E [means the file](js-modules.rofl.md#module_target) Target;
  - it [is exported as](#exports_name) Name from Target.

> `export { a as b } from './m'` offers m's `a`, or m's default when `a` is `default`.

A node F is exported as Ext from File either:

1. if File [reexports](js-modules.rofl.md#reexport_offers) Int of a file T as Ext and F [is exported as](#exports_name) Int from T;
2. if File [reexports](js-modules.rofl.md#reexport_offers) "default" of a file T as Ext and F [is the default export of](#exports_default) T.

> `export { a as b }`: the `local` child is an identifier of this file and
> resolves through `may_be_node`; under a declaration WITH a `source` it names
> a binding of the OTHER module and has no value here, and a type-only one is
> a member of the types: the roles give `value` to the local export of a value alone.

A node

- <a id="export_local"></a>is exported locally as Ext from File if all of:
  - a node E [has the export specifier](js-modules.rofl.md#export_spec) Sp;
  - [`value`](#value)(Sp, it);
  - [`key`](#key)(Sp, Ext);
  - [`at`](#at)(E, File, something).
- is exported as Ext from File if a node L [is exported locally as](#export_local) Ext from File and [`node_of`](#node_of)(L, it).

> `export * as ns from` exports the other module's OBJECT — its `program` node —
> so `ns.f()` is an ordinary member lookup.

<a id="export_ns_name"></a>Name is a namespace export at a site E from File if all of:
  - [`module_ref`](#module_ref)(Src, something);
  - [`value`](#value)(X, Src);
  - [`key`](#key)(X, Name);
  - [`parent`](#parent)(E, Src);
  - [`at`](#at)(E, File, something);
  - unless [`literal`](#literal)(X, something).

A node is exported as Name from File if all of:
  - Name [is a namespace export](#export_ns_name) at a site E from File;
  - E [means the file](js-modules.rofl.md#module_target) Target;
  - [`sx_module`](js-surface.rofl.md#sx_module)(Target, it).

In the flow:

`may_be`(E, `node`, F) if all of:
  - Local [imports](#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - a node F [is exported as](#exports_name) Name from Target;
  - a node E [is read at the top of](#top_read) Local and File.

> `export const X = init`: the name offers what the initialiser may be, a node through `exports_name` and a
> literal through `exports_value`, which also carries `export { x }` and the re-exports, so a constant written
> in one file reaches a use in another (vscode's channel names and ports, w_next_version_cutoff).

In the code:

<a id="export_var"></a>`export_var`(Init, Name, File) if all of:
  - D [binds](#binder) Name to a node Init in File;
  - [`assign`](#assign)(D, I, something);
  - [`has`](#has)(P, I);
  - [`program`](#program)(P, File).

A node is exported as Name from File if [`export_var`](#export_var)(Init, Name, File) and [`node_of`](#node_of)(Init, it).

<a id="exports_value"></a>`exports_value`(Init, Name, File) either:

1. if [`export_var`](#export_var)(Init, Name, File);
2. if Init [is exported locally as](#export_local) Name from File.

> an exported `let` is a live binding: what the module later writes to it is exported too

`exports_value`(R, Name, File) either:

1. if all of:
   - [`export_var`](#export_var)(Init, Name, File);
   - D [binds](#binder) Name to a node Init in File;
   - [`binder_read`](#binder_read)(D, Name, File, L);
   - [`assign`](#assign)(Y, L, R);
   - Y [is plain](#plain_assign);
2. if all of:
   - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
   - [`at`](#at)(E, File, something);
   - E [means the file](js-modules.rofl.md#module_target) Target;
   - [`exports_value`](#exports_value)(R, Name, Target);
3. if File [reexports](js-modules.rofl.md#reexport_offers) Int of a file T as Name and [`exports_value`](#exports_value)(R, Int, T).

In the flow:

`may_be`(E, `lit`, V) if all of:
  - Local [imports](#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`sx_export_lit`](js-surface.rofl.md#sx_export_lit)(Target, Name, V);
  - a node E [is read at the top of](#top_read) Local and File.

The member Name of a node P holds a node X if P [is the module object of](#module_object) Target and [`exports_value`](#exports_value)(X, Name, Target).

> A namespace import binds the module object. A default import binds the one
> unnamed export, whose syntactic name is NOT the importer's name.

In the code:

<a id="imports_ns"></a>Local imports the namespace at a site D in File if all of:
  - a node Sp [imports the name](js-modules.rofl.md#spec_imported) "*";
  - [`target`](#target)(Sp, L);
  - [`binds`](#binds)(L, Local) in the type;
  - [`parent`](#parent)(D, Sp);
  - [`at`](#at)(D, File, something).

In the flow:

`may_be`(E, `node`, P) if all of:
  - Local [imports the namespace](#imports_ns) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`sx_module`](js-surface.rofl.md#sx_module)(Target, P);
  - a node E [is read at the top of](#top_read) Local and File.

> `import('./m')` settles to the module object, as a namespace import binds it (a promise is read as its value)

`may_be`(I, `node`, P) if all of:
  - a node I [is an import site](js-modules.rofl.md#import_site) of `dynamic_import`;
  - I [means the file](js-modules.rofl.md#module_target) Target;
  - [`sx_module`](js-surface.rofl.md#sx_module)(Target, P).

The member Name of a node P holds a node F if P [is the module object of](#module_object) Target and F [is exported as](#exports_name) Name from Target.

In the code:

<a id="imports_default"></a>Local imports the default at a site D in File if D [binds the name](js-modules.rofl.md#binding) Local to "default" at a specifier Sp and [`at`](#at)(D, File, something).

<a id="exports_default"></a>F is the default export of File either:

1. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is F;
   - [`at`](#at)(E, File, something);
   - F is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is F;
   - [`at`](#at)(E, File, something);
   - [`class_or_namespace`](#class_or_namespace)(F).

> `export default g;` and `export default C;`: the function or the class the name stands for

F is the default export of File either:

1. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is a node X;
   - [`at`](#at)(E, File, something);
   - [`node_of`](#node_of)(X, F);
   - F is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is a node X;
   - [`at`](#at)(E, File, something);
   - [`node_of`](#node_of)(X, F);
   - [`class_or_namespace`](#class_or_namespace)(F).

In the flow:

`may_be`(E, `node`, F) if all of:
  - Local [imports the default](#imports_default) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - a node F [is the default export of](#exports_default) Target;
  - a node E [is read at the top of](#top_read) Local and File.

> CommonJS. `require(S)` is what the target's `module.exports` may be: first
> the module's own object — its `program` node, as for a namespace — then
> whatever `module.exports = X` puts there. Both stay in the may-set, so
> `module.exports = f; module.exports.g = h` answers `.g`, and `exports.a = f`
> is an ordinary member write (section 8) on the first.

In the code:

<a id="cjs_module_exports"></a>A node is module exports in File if a node O [refers to the free](#free_global) "module" in File and [`prop_name`](js-structure.rofl.md#prop_name)(it, O, "exports").

In the flow:

<a id="cjs_exports"></a>File exports by commonjs a node P either:

1. if P [is the module object of](#module_object) File;
2. if all of:
   - a node L [is module exports in](#cjs_module_exports) File;
   - [`assign`](#assign)(X, L, R);
   - X [is plain](#plain_assign);
   - [`node_of`](#node_of)(R, P).

`may_be`(M, N, V) either:

1. if all of:
   - a node M [is module exports in](#cjs_module_exports) File;
   - File [exports by commonjs](#cjs_exports) a node V;
   - N is `node`;
2. if all of:
   - a node M [refers to the free](#free_global) "exports" in File;
   - a node V [is the module object of](#module_object) File;
   - N is `node`;
3. if all of:
   - a node M [is a require site](js-modules.rofl.md#require_site);
   - M [means the file](js-modules.rofl.md#module_target) T;
   - T [exports by commonjs](#cjs_exports) a node V;
   - N is `node`.

> The frontier: a module this corpus does not contain, one row per module.

In the audit:

<a id="import_outside_corpus"></a>Src is outside the corpus from File if all of:
  - [the source text](js-modules.rofl.md#site_source) of a site N is Src;
  - N [sits in](js-modules.rofl.md#site_file) File;
  - unless N [means the file](js-modules.rofl.md#module_target) some file.

> `this` in an object literal's own method is that object.

In the flow:

`may_be`(T, `node`, O) if [`obj_method`](#obj_method)(O, M) and a node M [hosts](#this_host) T.

## 11b. EXTERNAL VALUES: a value with no source in the corpus is still an

> object. `express()`, anything an npm package or a builtin module hands back,
> has no node here to be the identity `may_be_node` names — and without an
> identity there is no member write to read back, no `.set`/`.get` on the
> SAME object, no receiver two functions can share. So the model gives such a
> value an identity of its own, and says where it came from.
> 
> `external_value(N, Spec)`: N is a value that came out of module Spec, which
> the corpus does not contain; N is also what `may_be_node` points at.
>   the module itself   N is the specifier text. One module, one object — the
>                       require cache — whoever asks and from whichever file.
>   a call or `new`     N is the call SITE, as a literal in a loop is its own
>   of an external      object each time round.
>   a member read of    N is the access site. Two reads of `app.locals` are
>   an external         two values: a member write through one is not read
>                       back through the other, which loses a row and never
>                       invents one.
>   an import binding   `import { Router } from 'm'` is the specifier node;
>   or a pattern        `const { Router } = require('m')` the pattern property.
>   a callback's        a function handed to an external call is called by
>   parameter           code the corpus cannot see, with values it cannot see.
> 
> FOUNDED ON A STRUCTURAL SIGNAL, NOT ON THE CALL GRAPH. A site is external
> when its specifier is bare or a builtin and `module_target` is empty, which
> is a fact about the file system and the string. `unresolved_call` would be
> the obvious source and cannot be: it is `not resolved_site`, `resolved_site`
> is `resolves`, and `resolves` reads `may_be_node` — an external value would
> be defined by its own absence, a negation cycle the program is refused for.
> Everything below is positive recursion through `may_be_node`.
> 
> A MAY-SET, like its neighbours: what the module hands back may be a string
> or a function, and a row says "an object may be here". It claims no member.

In the code:

<a id="external_site"></a>A node I is an external site of a module Spec either:

1. if all of:
   - I [is a require site](js-modules.rofl.md#require_site);
   - [the source text](js-modules.rofl.md#site_source) of I is Spec;
   - [the site shape](js-modules.rofl.md#site_shape) of I is a shape Sh;
   - [`external_shape`](#external_shape)(Sh);
   - unless I [means the file](js-modules.rofl.md#module_target) some file;
2. if all of:
   - I [is an import site](js-modules.rofl.md#import_site) of some form;
   - [the source text](js-modules.rofl.md#site_source) of I is Spec;
   - [the site shape](js-modules.rofl.md#site_shape) of I is a shape Sh;
   - [`external_shape`](#external_shape)(Sh);
   - I neither [means the file](js-modules.rofl.md#module_target) some file nor [is type only](js-modules.rofl.md#type_only_site).

In the flow:

<a id="external_value"></a>A node comes out of it if it [is an external module](#external_module).

Declared as facts:

- <a id="external_shape"></a>`external_shape` — rows in Words

> `require('m')` and `import('m')` evaluate to the module; so do the names a
> default or namespace import binds.

`may_be`(I, N, Spec) either:

1. if all of:
   - a node I [is an external site](#external_site) of a module Spec;
   - I [is a require site](js-modules.rofl.md#require_site);
   - N is `node`;
2. if all of:
   - [`module_ref`](#module_ref)(I, Spec);
   - a node I [is an external site](#external_site) of a module Spec;
   - N is `node`;
3. if all of:
   - Local [imports the default](#imports_default) at a site D in File;
   - D [is an external site](#external_site) of a module Spec;
   - a node I [is read at the top of](#top_read) Local and File;
   - N is `node`;
4. if all of:
   - Local [imports the namespace](#imports_ns) at a site D in File;
   - D [is an external site](#external_site) of a module Spec;
   - a node I [is read at the top of](#top_read) Local and File;
   - N is `node`.

In the code:

<a id="external_import"></a>A node imports from outside Local from a module Spec in File if all of:
  - a node D [is an external site](#external_site) of Spec;
  - D [binds a value](js-modules.rofl.md#value_binding) at it;
  - it [binds locally](js-modules.rofl.md#spec_local) Local;
  - it [imports the name](js-modules.rofl.md#spec_imported) K;
  - K differs from "default";
  - K differs from "*";
  - [`at`](#at)(D, File, something).

In the flow:

A node comes out of a module Spec if it [imports from outside](#external_import) some name from Spec in some file.

`may_be`(E, `node`, Sp) if a node Sp [imports from outside](#external_import) Local from some module in File, and a node E [is read at the top of](#top_read) Local and File.

> Calling, constructing or reading a member off an external value gives
> another one. A callee that is also a corpus function keeps both rows. The
> external value leads each body: it is the small relation, and the site is
> found from it rather than the other way round. The call and the member hop
> each find their site ONCE, in `ext_call` and `ext_member`, and both heads
> read it. Written as one body per head the pair re-scanned every member node
> twice a round; the helper costs a round a hop (rounds +2 %) and, since the
> engine fires a rule from its news (w_cmp_delta_first), nothing re-fires on it:
> the model's probes fell 1.2 % sealed / 0.8 % default, the heads' time 7-12 %.
> Under the engine that fired in written order they ROSE 2.5 %.

<a id="ext_call"></a>An invocation is an external call of a module Spec if all of:
  - a node X [comes out of](#external_value) Spec;
  - [`node_of`](#node_of)(F, X);
  - [`callee`](#callee)(it, F);
  - [`call_like`](#call_like)(it).

A node comes out of a module Spec if it [is an external call of](#ext_call) Spec.

`may_be`(C, `node`, C) if an invocation C [is an external call of](#ext_call) some module.

<a id="ext_member"></a>A [member access](#member_node_v) is an external member of a module Spec if all of:
  - a node X [comes out of](#external_value) Spec;
  - [`node_of`](#node_of)(O, X);
  - [`object_of`](js-structure.rofl.md#object_of)(it, O).

A node comes out of a module Spec if it [is an external member of](#ext_member) Spec.

`may_be`(M, `node`, M) if M [is an external member of](#ext_member) some module.

> An external value a parameter (any input) is handed stays the input's: what is called or read off the input is
> external of the same origin, said once for each origin (`input_ext`) and not for each value. Copied into every
> read of a helper's parameter, every SDK object and call result agentHost hands base's helpers was taken by every
> read in them: vscode base+platform did not converge (f_external_values_were_copied_into_every_read_of_a_parameter).

<a id="input_ext"></a>`input_ext`(S, Spec) if [`input_node`](#input_node)(S, N) and a node N [comes out of](#external_value) a module Spec.

An invocation is an external call of a module Spec if all of:
  - [`input_ext`](#input_ext)(S, Spec);
  - [`may_be`](js-api-effects.rofl.md#may_be)(F, `input`, S);
  - [`callee`](#callee)(it, F);
  - [`call_like`](#call_like)(it).

A [member access](#member_node_v) is an external member of a module Spec if all of:
  - [`input_ext`](#input_ext)(S, Spec);
  - [`may_be`](js-api-effects.rofl.md#may_be)(O, `input`, S);
  - [`object_of`](js-structure.rofl.md#object_of)(it, O).

> The corpus writes members onto an external value (`app.handler = f`) and
> reads them back like any plain object's.

The plain member Key of a node X is a node V if X [comes out of](#external_value) some module and [the member](#member_value) Key of X holds V.

> A pattern off an external value: each name is a member of it (ext_member), the rest is
> another object of the same origin.

A node R comes out of a module Spec either:

1. if all of:
   - some pattern [holds the object rest](#obj_rest) R taken from a node Src;
   - [`node_of`](#node_of)(Src, X);
   - a node X [comes out of](#external_value) Spec;
2. if all of:
   - some pattern [holds the object rest](#obj_rest) R taken from a node Src;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Src, `input`, S);
   - [`input_ext`](#input_ext)(S, Spec).

> WHICH PACKAGE an external value came from: a bare specifier's first segment,
> its first two for a scoped one (`@scope/pkg/sub` is `@scope/pkg`), and a
> builtin by node's canonical name; the origin says which. A relative import
> of a file the slice left out is no package: it is `dangling_import`
> (domains/cs/software/code/js/rules/js-modules.rofl), it gives no value, and nothing read off it is
> external. `external_value(N, Spec)` joins this on Spec.

In the code:

<a id="external_package"></a>`external_package`(Spec, Pkg, E) either:

1. if all of:
   - a node I [is an external site](#external_site) of a module Spec;
   - [the site shape](js-modules.rofl.md#site_shape) of I is `bare`;
   - Spec [starts with](js-modules.rofl.md#str_char0) a text C;
   - C differs from "@";
   - [`str_seg`](js-modules.rofl.md#str_seg)(Spec, 0, Pkg);
   - E is `npm`;
2. if all of:
   - a node I [is an external site](#external_site) of a module Spec;
   - [the site shape](js-modules.rofl.md#site_shape) of I is `bare`;
   - Spec [starts with](js-modules.rofl.md#str_char0) "@";
   - [`str_seg`](js-modules.rofl.md#str_seg)(Spec, 0, X);
   - [`str_seg`](js-modules.rofl.md#str_seg)(Spec, 1, B);
   - LA is the length of X;
   - LB is the length of B;
   - N is LA + LB + 1;
   - Pkg is the substring of Spec from 0 of length N;
   - E is `npm`;
3. if all of:
   - a node I [is an external site](#external_site) of a module Spec;
   - [the site shape](js-modules.rofl.md#site_shape) of I is `node_builtin`;
   - [the canonical builtin](js-modules.rofl.md#builtin_canonical) of Spec is Pkg;
   - E is `node_builtin`.

> A LIBRARY CONTRACT, declared as a row of the package rather than read off a
> method's name: `runs_coroutine(Pkg, Key, I)` runs the generator function at
> argument I as a coroutine, so a `yield p` in it is p's value, as an `await`
> is, and the call is what the generator returns; `returns_argument(Pkg, Key,
> I)` is the argument I itself. Key `call` is the package called as it is,
> another a member of it, read off it or imported by name. A package used on
> one site only (a company's runner) gets its rows there, in the world that
> loads it.

`runs_coroutine` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "co" | `call` | 0 |

In the main:

<a id="contract_key"></a>`contract_key`(Pkg, Key) either:

1. if [`runs_coroutine`](#runs_coroutine)(Pkg, Key, something);
2. if [`returns_argument`](#returns_argument)(Pkg, Key, something).

In the flow:

<a id="sx_contract_pkg"></a>`sx_contract_pkg`(Spec, Pkg) if [`external_package`](#external_package)(Spec, Pkg, something) and [`contract_key`](#contract_key)(Pkg, something).

<a id="contract_fn"></a>`contract_fn`(Spec, Pkg, `call`) if all of:
  - [`sx_contract_pkg`](#sx_contract_pkg)(Spec, Pkg);
  - [`contract_key`](#contract_key)(Pkg, `call`);
  - a node Spec [comes out of](#external_value) Spec.

`contract_fn`(a [member access](#member_node_v) M, Pkg, Key) if all of:
  - [`sx_contract_pkg`](#sx_contract_pkg)(Spec, Pkg);
  - a node Spec [comes out of](#external_value) Spec;
  - [`node_of`](#node_of)(O, Spec);
  - [`object_of`](js-structure.rofl.md#object_of)(M, O);
  - M [selects](#selects) Key;
  - [`contract_key`](#contract_key)(Pkg, Key).

`contract_fn`(Sp, Pkg, Key) if all of:
  - a node Sp [imports from outside](#external_import) some name from a module Spec in some file;
  - [`sx_contract_pkg`](#sx_contract_pkg)(Spec, Pkg);
  - [`import_ident_key`](js-modules.rofl.md#import_ident_key)(Sp, Key);
  - [`contract_key`](#contract_key)(Pkg, Key).

<a id="contract_call"></a>`contract_call`(C, Pkg, Key) if all of:
  - [`contract_fn`](#contract_fn)(X, Pkg, Key);
  - [`node_of`](#node_of)(G, X);
  - [`callee`](#callee)(C, G);
  - [`call`](#call)(C).

<a id="coroutine_of"></a>`coroutine_of`(C, F) if all of:
  - [`contract_call`](#contract_call)(C, Pkg, Key);
  - [`runs_coroutine`](#runs_coroutine)(Pkg, Key, I);
  - an invocation C [passes](#arg_at) a node X at an index I;
  - [`node_of`](#node_of)(X, F);
  - F [is a generator function](#gen_fn).

<a id="coroutine_yield"></a>`coroutine_yield`(Y, X) if all of:
  - [`coroutine_of`](#coroutine_of)(something, F);
  - F [is nearest to](#nearest_v) a node Y;
  - [`yields`](#yields)(Y, X) in the value.

`may_be`(Y, VK, V) either:

1. if [`coroutine_yield`](#coroutine_yield)(Y, X) and [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V);
2. if all of:
   - [`coroutine_of`](#coroutine_of)(Y, F);
   - [`sx_gen_ret`](js-surface.rofl.md#sx_gen_ret)(F, V);
   - VK is `node`;
3. if all of:
   - [`coroutine_of`](#coroutine_of)(Y, F);
   - [`sx_gen_rlit`](js-surface.rofl.md#sx_gen_rlit)(F, V);
   - VK is `lit`;
4. if all of:
   - [`contract_call`](#contract_call)(Y, Pkg, Key);
   - [`returns_argument`](#returns_argument)(Pkg, Key, I);
   - Y [passes](#arg_at) a node X at an index I;
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V).

Declared as facts:

- <a id="runs_coroutine"></a>`runs_coroutine` — rows in this file
- <a id="returns_argument"></a>`returns_argument` — no rows: declared so a rule may read it

> A function handed to an external call as an argument is called back with
> values the corpus does not build: each plain parameter is an external value
> of the callee's origin, read wherever the parameter is.

A node

- <a id="callback_param"></a>is called back with in F from a module Spec if all of:
  - [`sx_cb`](js-surface.rofl.md#sx_cb)(F, Spec);
  - [`param`](#param)(F, something, it);
  - [`parent`](#parent)(F, it);
  - [`binds`](#binds)(it, something).
- comes out of a module Spec if it [is called back with](#callback_param) in some function from Spec.

`may_be`(U, `node`, P) if all of:
  - a node P [is called back with](#callback_param) in F from some module;
  - [`binds`](#binds)(P, Name);
  - F [uses](#param_use) Name at a node U.

> A TypeScript namespace is an object made at run time (not a `declare`d one):
> reached by its name, holding what its body exports.

In the code:

<a id="ts_namespace"></a>`ts_namespace`(NS) if [`decl`](#decl)(NS, `namespace`), unless [`ambient`](#ambient)(NS).

In the flow:

`may_be`(E, `node`, NS) if E [sees the declaration](#sees_decl) NS and [`ts_namespace`](#ts_namespace)(NS).

The plain member Key of a node NS is a node V if [`ts_namespace`](#ts_namespace)(NS) and [the member](#member_value) Key of NS holds V.

> A TypeScript enum is an object of its members, reached by its name; a member with an initialiser holds it

`may_be`(E, `node`, D) if E [sees the declaration](#sees_decl) D and [`decl`](#decl)(D, `enum`).

The plain member Key of a node D is a node V if all of:
  - [`decl`](#decl)(D, `enum`);
  - [`has`](#has)(D, M);
  - [`key`](#key)(M, Key);
  - [`value`](#value)(M, V).

> an enum with no initialiser at all numbers its members from 0

In the code:

<a id="enum_valued"></a>`enum_valued`(D) if [`decl`](#decl)(D, `enum`), [`has`](#has)(D, M), and [`value`](#value)(M, something).

In the flow:

The plain member Key of a node D is a node M if all of:
  - [`decl`](#decl)(D, `enum`);
  - [`has`](#has)(D, M);
  - [`key`](#key)(M, Key);
  - unless [`enum_valued`](#enum_valued)(D).

`may_be`(M, `lit`, K) if [`decl`](#decl)(D, `enum`) and [`nth`](#nth)(D, K, M), unless [`enum_valued`](#enum_valued)(D).

The member Name of a node NS holds a node D if all of:
  - [`ts_namespace`](#ts_namespace)(NS);
  - [`namespace`](#namespace)(NS, B);
  - [`has`](#has)(B, I);
  - [`target`](#target)(D, I);
  - D [carries its own name](#own_name) Name and some file and `around`;
  - unless [`bodiless`](js-callgraph.rofl.md#bodiless)(D).

The member Name of a node NS holds a node Init if all of:
  - [`ts_namespace`](#ts_namespace)(NS);
  - [`namespace`](#namespace)(NS, B);
  - [`has`](#has)(B, I);
  - [`assign`](#assign)(D, I, something);
  - D [binds](#binder) Name to Init in some file.

The member Name of a node NS holds a node In if all of:
  - [`ts_namespace`](#ts_namespace)(NS);
  - [`parent`](#parent)(NS, In);
  - In [carries its own name](#own_name) Name and some file and `around`.

## 12. Construction

> A class declaration is reached by its name, looked up as any name is.

`may_be`(E, `node`, CD) if E [sees the declaration](#sees_decl) CD and [`decl`](#decl)(CD, `class`).

> `new X()` is an instance of whichever class its callee may be, by value:
> `new ns.Foo()` and an imported class are reached as a call's callee is.
> Each `new` site makes an instance of its own, `made(E, CD)`; `inst(CD)` is an instance of CD in general.
> `isa` is either, by its class.

`new_of`(E, CD), in the flow if all of:
  - [`construct`](#construct)(E);
  - [`callee`](#callee)(E, CE);
  - [`node_of`](#node_of)(CE, CD);
  - some node [stands for an instance of](#inst_of) a class CD.

<a id="made_of"></a>`made_of`(made(E, CD), CD) if [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow.

<a id="isa"></a>`isa`(I, CD) either:

1. if a node I [stands for an instance of](#inst_of) a class CD;
2. if [`made_of`](#made_of)(I, CD).

`may_be`(E, `node`, made(E, CD)) if [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow.

> `new f()` of a plain function is the object it makes, or an object f returns: open. What f returns is not carried:
> three.js calls one such function from thousands of places, and their values met in it (past ten minutes)

<a id="new_fn"></a>`new_fn`(E, a [function](js-callgraph.rofl.md#fn_node) F) if [`construct`](#construct)(E), [`callee`](#callee)(E, CE), and [`node_of`](#node_of)(CE, F).

`may_be`(E, `open`, `open`) if [`new_fn`](#new_fn)(E, something).

> a parameter property (`constructor(private name: string)`) is a member each `new` sets to its argument

<a id="param_member"></a>`param_member`(CD, Key, I) if all of:
  - [`has`](#has)(CD, FP);
  - [`key`](#key)(FP, Key);
  - [`assign`](#assign)(FP, FP, X);
  - a class CD [has its own constructor](#own_ctor) M;
  - [`param`](#param)(M, I, X).

The member Key of a node N holds a node X either:

1. if all of:
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
   - [`param_member`](#param_member)(CD, Key, I);
   - an invocation E [passes](#arg_at) X at an index I;
   - N is made(E, CD);
2. if all of:
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
   - [`param_member`](#param_member)(CD, Key, I);
   - an invocation E [passes](#arg_at) X at an index I;
   - N is inst(CD);
3. if all of:
   - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
   - [`param_member`](#param_member)(CD, Key, I);
   - a class CD [has its own constructor](#own_ctor) M;
   - [`param_wrap`](#param_wrap)(M, I, W, L);
   - [`assign`](#assign)(W, L, X);
   - N is made(E, CD).

> `super` denotes the class its `extends` expression may be.

<a id="super_of"></a>The super of a class CD is a class SD if all of:
  - CD [is a class](#class_like);
  - [`extends`](#extends)(CD, SC);
  - [`node_of`](#node_of)(SC, SD);
  - some node [stands for an instance of](#inst_of) SD.

> A class with no constructor answers with its nearest ancestor's. Measured on
> V8: `super()` inside C reports `C -> A`, skipping the synthesised B frame.
> The `new` rule in js-callgraph deliberately does NOT use this walk: there V8
> creates the synthesised frame and makes it the caller.

<a id="own_ctor"></a>A class has its own constructor M if it [has the method](#class_method_of) M and M [is a constructor](js-callgraph.rofl.md#ctor_method).

<a id="ctor_of"></a>The constructor of a class CD is M either:

1. if CD [has its own constructor](#own_ctor) M;
2. if all of:
   - [the super](#super_of) of CD is a class SD;
   - [the constructor](#ctor_of) of SD is M;
   - unless CD [has its own constructor](#has_own_ctor).

`may_be`(S, `node`, SD) if all of:
  - [`super`](#super)(S);
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](#class_method_of) M;
  - [the super](#super_of) of CD is a class SD.

## 13. EXPRESSION FORMS. A sequence is its LAST element: the maximum index of

> its expressions, over base data, so it stratifies below the flow. A
> conditional and a logical operator (`||`, `&&`, `??`) are both operands.
> `await` is transparent: `await v` is `v`, `await f()` is f's returns; a
> promise constructed and awaited later reaches the Promise class, which no
> corpus here declares. A plain assignment is its right-hand side; `+=` is a sum.

`may_be`(E, VK, V) if all of:
  - [`gives`](#gives)(E, X);
  - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V);
  - unless [`assign`](#assign)(E, something, something);
  - unless [`logic_op`](#logic_op)(E, something, X, something);
  - unless [`dead_right`](#dead_right)(E, X).

> the right of `||` is never the value where the left is truthy as written, of `&&` where it is falsy, of `??` where
> it is neither null nor undefined: a function, a class, an object or array literal, a regexp, a literal, or a `const`
> or `let` never written again whose initialiser is one of these

In the code:

<a id="dead_right"></a>`dead_right`(E, R) either:

1. if [`logic_op`](#logic_op)(E, "||" or "??", L, R) and [`truth_of`](#truth_of)(L, `truthy`);
2. if [`logic_op`](#logic_op)(E, "&&", L, R) and [`truth_of`](#truth_of)(L, `falsy`);
3. if all of:
   - [`logic_op`](#logic_op)(E, "??", L, R);
   - [`truth_of`](#truth_of)(L, `falsy`);
   - unless [`truth_of`](#truth_of)(L, `nullish`).

<a id="truth_of"></a>`truth_of`(X, N) either:

1. if X is a [function](js-callgraph.rofl.md#fn_node) and N is `truthy`;
2. if [`class`](#class)(X) and N is `truthy`;
3. if [`obj_lit`](#obj_lit)(X) and N is `truthy`;
4. if [`array`](#array)(X) and N is `truthy`;
5. if [`regexp`](#regexp)(X) and N is `truthy`;
6. if [`literal`](#literal)(X, V) and N is `truthy`, unless [`falsy_lit`](#falsy_lit)(V);
7. if [`literal`](#literal)(X, V), [`falsy_lit`](#falsy_lit)(V), and N is `falsy`;
8. if X [refers to the free](#free_global) "undefined" in some file and N is `falsy`;
9. if [`literal`](#literal)(X, `null`) and N is `nullish`;
10. if X [refers to the free](#free_global) "undefined" in some file and N is `nullish`;
11. if [`passes`](js-fields.rofl.md#passes)(X, Y) in the value and [`truth_of`](#truth_of)(Y, N);
12. if [`fixed_read`](#fixed_read)(X, Init) and [`truth_of`](#truth_of)(Init, N).

> a read of a `const` or `let` that nothing writes again: its initialiser (a read before it throws)

<a id="fixed_read"></a>`fixed_read`(X, Init) if all of:
  - D [binds](#binder) some name to a node Init in some file;
  - [`decl`](#decl)(D, K);
  - K differs from `var`;
  - [`binder_read`](#binder_read)(D, something, something, X);
  - unless some assignment [is written into](#assign_binder) D;
  - unless [`cw_binder`](#cw_binder)(something, D);
  - unless [`declarator_id`](#declarator_id)(D, X).

> the left of `||` is the value only where it is truthy, of `&&` only where falsy, of `??` only where it is neither
> null nor undefined: a literal the operator passes over is not its value

In the flow:

`may_be`(E, VK, V) either:

1. if all of:
   - [`logic_op`](#logic_op)(E, something, X, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V);
   - VK differs from `lit`;
2. if all of:
   - [`logic_op`](#logic_op)(E, "||", X, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, `lit`, V);
   - VK is `lit`;
   - unless [`falsy_lit`](#falsy_lit)(V);
3. if all of:
   - [`logic_op`](#logic_op)(E, "&&", X, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, `lit`, V);
   - [`falsy_lit`](#falsy_lit)(V);
   - VK is `lit`;
4. if all of:
   - [`logic_op`](#logic_op)(E, "??", X, something);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, `lit`, V);
   - V differs from `null`;
   - V differs from `undefined`;
   - VK is `lit`.

`falsy_lit` includes `undefined`, `null`, `false`, 0, "", bigint("0").

`may_be`(E, VK, V) if [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V) and [`awaits`](#awaits)(E, X).

Declared as facts:

- <a id="falsy_lit"></a>`falsy_lit` — rows in this file

## 14. GENERATORS. Calling a generator function makes a generator OBJECT, the

> call site's own value (`gen_of`), as `new` makes an instance; what the
> function yields is what `for-of` walks, and the value a `yield` RECEIVES is
> what the consumer hands `.next(v)`, through `yield*` too. The delegating
> expression itself is the inner generator's return.

<a id="yields"></a>F yields a node E either:

1. if [`yields`](#yields)(Y, E) in the value and F [is nearest to](#nearest_v) a node Y;
2. if [`delegates`](#delegates)(Y, E) in the value and F [is nearest to](#nearest_v) a node Y.

<a id="gen_of"></a>A call makes a generator of F if it [resolves to](js-callgraph.rofl.md#resolves) F and F [is a generator function](#gen_fn).

`may_be`(C, `node`, C) if a call C [makes a generator of](#gen_of) some function.

<a id="next_send"></a>G is sent a node V if all of:
  - a node N [selects](#selects) "next";
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is N;
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`node_of`](#node_of)(O, GC);
  - a call GC [makes a generator of](#gen_of) G;
  - [`arg_node`](js-structure.rofl.md#arg_node)(C, 0, V).

<a id="delegates"></a>Outer delegates to Inner if all of:
  - [`delegates`](#delegates)(Y, X) in the value;
  - Outer [is nearest to](#nearest_v) a node Y;
  - a call X [resolves to](js-callgraph.rofl.md#resolves) Inner.

Inner is sent a node V if Outer [is sent](#next_send) V and Outer [delegates to](#delegates) Inner.

> a yield that hands a value out or none (a bare `yield` has no child); `yield*` answers with the inner iterator's

In the code:

<a id="yield_back"></a>`yield_back`(Y) either:

1. if [`yields`](#yields)(Y, something) in the value;
2. if all of:
   - [`suspends`](js-controlflow.rofl.md#suspends)(Y, something, `next`) in the value;
   - unless [`yields`](#yields)(Y, something) in the value;
   - unless [`delegates`](#delegates)(Y, something) in the value.

In the flow:

`may_be`(Y, N, X) either:

1. if all of:
   - G [is sent](#next_send) a node V;
   - G [is nearest to](#nearest_v) a node Y;
   - [`yield_back`](#yield_back)(Y);
   - [`own_node`](#own_node)(V, X);
   - N is `node`;
2. if all of:
   - G [is sent](#next_send) a node V;
   - G [is nearest to](#nearest_v) a node Y;
   - [`yield_back`](#yield_back)(Y);
   - [`may_be`](js-api-effects.rofl.md#may_be)(V, `input`, X);
   - N is `input`;
3. if all of:
   - [`delegates`](#delegates)(Y, Z) in the value;
   - a call Z [resolves to](js-callgraph.rofl.md#resolves) Inner;
   - [`ret_node_any`](js-surface.rofl.md#ret_node_any)(Inner, X);
   - N is `node`.

> what `g.next()` gives: a step whose `value` is what the generator yields or returns

<a id="gen_step"></a>`gen_step`(C, G) if all of:
  - a node N [selects](#selects) "next";
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is N;
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`node_of`](#node_of)(O, GC);
  - a call GC [makes a generator of](#gen_of) G.

`may_be`(C, `node`, step(C)) if [`gen_step`](#gen_step)(C, something).

`may_be`(step(C), `node`, step(C)) if [`gen_step`](#gen_step)(C, something).

The plain member X of a node N is a node E either:

1. if [`gen_step`](#gen_step)(C, G), G [yields](#yields) E, N is step(C), and X is "value";
2. if [`gen_step`](#gen_step)(C, G), G [returns](#returns) E, N is step(C), and X is "value".

> FOR-OF: the head is a declarator like any other, whose value is each
> element walked. An array is a VALUE (through `may_be_node`); a generator is
> a CALL, read at the site, because its returns are not what for-of walks.
> only what is walked: every alias of a large array taking each of its elements was a product of the two (tailwindcss)

<a id="walked"></a>`walked`(X) either:

1. if [`iterates`](#iterates)(S, something, X) and [`for_of`](js-structure.rofl.md#for_of)(S);
2. if [`spread_elems`](#spread_elems)(something, something, X);
3. if [`host_src`](#host_src)(something, `elements` or `outcomes`, X).

<a id="iter_elem"></a>A node X has an element E either:

1. if all of:
   - [`walked`](#walked)(X);
   - [`data_of`](#data_of)(X, Y);
   - [`array_elem`](#array_elem)(Y, something, E);
2. if [`walks`](#walks)(X, Y) and [`elem_somewhere`](#elem_somewhere)(Y, E).

<a id="walks"></a>`walks`(X, Y) if [`walked`](#walked)(X) and [`data_of`](#data_of)(X, Y).

A node has an element E if all of:
  - [`walked`](#walked)(it);
  - [`node_of`](#node_of)(it, GC);
  - a call GC [makes a generator of](#gen_of) F;
  - F [yields](#yields) E.

> an object of the program that is iterable by a generator at `[Symbol.iterator]`

A node has an element E if all of:
  - [`walked`](#walked)(it);
  - [`node_of`](#node_of)(it, O);
  - [the member](#member_value) `symbol_iterator` of a node O holds a node M;
  - M [is a generator function](#gen_fn);
  - M [yields](#yields) E.

D takes its value from a node E if all of:
  - [`iterates`](#iterates)(S, V, X);
  - [`for_of`](js-structure.rofl.md#for_of)(S);
  - [`nth`](#nth)(V, 0, D);
  - a node X [has an element](#iter_elem) E.

`may_be`(U, VK, V) if all of:
  - D [declares without a value](#bare_binder) Name in File;
  - D [takes its value from](#decl_value) a node E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, VK, V);
  - [`binder_read`](#binder_read)(D, Name, File, U).

> FOR-IN: the head takes the keys of the object

<a id="enum_obj"></a>`enum_obj`(D, O) if all of:
  - [`enumerates`](#enumerates)(something, V, X);
  - [`nth`](#nth)(V, 0, D);
  - [`node_of`](#node_of)(X, O).

<a id="key_walk"></a>`key_walk`(D, K) if all of:
  - [`enum_obj`](#enum_obj)(D, O);
  - [the member](#member_value) K of a node O holds some node;
  - `string` is type_of(K).

> a key used as a key again (`dst[k] = src[k]`) is each key with its own member, which a may-set does not keep
> together: read so, every key would take every member; there it is an open key

`may_be`(U, N, K) either:

1. if all of:
   - D [declares without a value](#bare_binder) Name in File;
   - [`key_walk`](#key_walk)(D, K);
   - [`binder_read`](#binder_read)(D, Name, File, U);
   - N is `lit`;
   - unless [`computed_key`](#computed_key)(something, U);
2. if all of:
   - D [declares without a value](#bare_binder) Name in File;
   - [`nth`](#nth)(V, 0, D);
   - [`enumerates`](#enumerates)(something, V, something);
   - [`binder_read`](#binder_read)(D, Name, File, U);
   - [`computed_key`](#computed_key)(something, U);
   - N is `open`;
   - K is `open`.

<a id="plain_assign"></a>E is plain if [`assign`](#assign)(E, something, R) and [`gives`](#gives)(E, R).

> an operator written between operands, not an assignment with an operator

In the code:

<a id="bin_op"></a>`bin_op`(E, Op, L, R) if [`binary`](#binary)(E, Op, L, R) in the value, unless [`assign`](#assign)(E, something, something).

<a id="logic_op"></a>`logic_op`(E, Op, L, R) if [`logical`](#logical)(E, Op, L, R), unless [`assign`](#assign)(E, something, something).

<a id="un_op"></a>`un_op`(E, Op, X) if [`unary`](#unary)(E, Op, X), unless [`assign`](#assign)(E, something, something).

In the flow:

`may_be`(E, VK, V) if all of:
  - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V);
  - [`assign`](#assign)(E, something, X);
  - E [is plain](#plain_assign).

> The crossings this layer performs: the scanner's tree, the unperspectived
> kind tables, and the kernel's `edb` reflection.

`imports` lists:

| book | book |
|---|---|
| `flow` | `code` |
| `flow` | `main` |
| `flow` | `$kernel` |
| `code` | `flow` |
| `flow` | `code` |

## 15. THE EXCEPTION PATH. A catch parameter may be what the guarded BLOCK

> throws — the block, not the handler or the finalizer. A throw in a nested
> try is offered to the outer handler too (safe direction). A catch with no
> lexical throw is three things: sourced through a call edge (`caught_value`
> names it), sourced by the HOST — nothing the model sees can throw, which is
> `w_env_api_surface`'s question — or a dead handler with no call at all, the
> one row that is an audit.

<a id="catch_of"></a>The catch of T is H if [`tries`](#tries)(T, B) and [`executes_if`](#executes_if)(H, B, `thrown`).

<a id="catch_param"></a>The param of H is a node P if [`decl`](#decl)(P, `catch`) and [`parent`](#parent)(H, P).

<a id="try_block"></a>The block of T is a node B either:

1. if [`tries`](#tries)(T, B);
2. if [`try_unhandled`](#try_unhandled)(T, B).

<a id="try_unhandled"></a>`try_unhandled`(T, B) if all of:
  - [`finalizes`](#finalizes)(Fin, B);
  - [`parent`](#parent)(T, Fin);
  - unless [`tries`](#tries)(T, something).

> a throw in a function the try only defines is not thrown by the try

<a id="thrown_in"></a>A node T throws a node V either:

1. if all of:
   - [`throws`](#throws)(Th, V);
   - [`inside`](#inside)(B, Th);
   - [the block](#try_block) of T is a node B;
   - G [is nearest to](#nearest_v) a node Th;
   - G [is nearest to](#nearest_v) T;
2. if all of:
   - [`throws`](#throws)(Th, V);
   - [`inside`](#inside)(B, Th);
   - [the block](#try_block) of T is a node B;
   - unless a statement Th [throws inside a function](#throw_in_fn).

<a id="throw_in_fn"></a>A statement throws inside a function if [`exits`](#exits)(it, `throw`) and some function [is nearest to](#nearest_v) it.

A node catches a node V if all of:
  - [the catch](#catch_of) of T is H;
  - [the param](#catch_param) of H is it;
  - T [throws](#thrown_in) V.

`may_be`(P, `node`, V) if a node P [catches](js-controlflow.rofl.md#caught_value) a node V.

> a read of a catch name is what its target holds: the thrown value, or a part of it

`may_be`(U, VK, V) if all of:
  - a clause H [declares its caught name](#catch_names) Name in File;
  - H [catches into](#catch_local) Name and T;
  - [`may_be`](js-api-effects.rofl.md#may_be)(T, VK, V);
  - a node U [finds its name in](#name_scope) Name in File H.

<a id="call_in_try"></a>T calls if all of:
  - [the block](#try_block) of T is a node B;
  - [`inside`](#inside)(B, C);
  - a call C [is a call site](js-callgraph.rofl.md#call_site) in some file.

A node

- <a id="catch_from_call"></a>catches from a call if all of:
  - [the catch](#catch_of) of T is H;
  - [the param](#catch_param) of H is it;
  - T [calls](#call_in_try);
  - unless T [throws](#thrown_in) some node.
- <a id="catch_from_host"></a>catches from the host if it [catches from a call](#catch_from_call), unless it [catches](js-controlflow.rofl.md#caught_value) some node.

In the audit:

<a id="catch_unsourced"></a>A node catches from nowhere if all of:
  - [the catch](#catch_of) of T is H;
  - [the param](#catch_param) of H is it;
  - T neither [throws](#thrown_in) some node nor [calls](#call_in_try).

## 16. A DECORATOR REPLACES ITS TARGET. The class name evaluates to what the

> decorator RETURNED, added beside the class rather than replacing it
> (`@decoOnce` returns its argument). A decorated method is a member holding
> the replacement, its `static` flag read off the METHOD. No `own_key` arm: the
> draft had one and the program became unstratifiable — `own_key` must not
> depend on `member_value`. No `member_value` arm: deleting it moved rows and
> no edge, every consumer reads the receiver halves directly. No arm for a
> decorated field or auto-accessor: those decorators return a transformer or a
> `{get, set, init}` triple, not the member's value. The `class_method`
> literal is redundant today (a private key never reaches `key_name`) and kept
> so the rule does not depend silently on another relation's blindness.

In the flow:

<a id="decorated_by"></a>A node is replaced by its decorator with a node N if it [is decorated by](js-callgraph.rofl.md#decorates) a node D and [`node_of`](#node_of)(D, N).

`may_be`(E, X, N) either:

1. if all of:
   - a node CD [is replaced by its decorator with](#decorated_by) a node N;
   - E [sees the declaration](#sees_decl) CD;
   - X is `node`;
2. if all of:
   - E [is replaced by its decorator with](#decorated_by) a node N;
   - [`class`](#class)(E);
   - X is `node`;
   - unless [`hoisted`](#hoisted)(E, something).

<a id="decorated_member"></a>A class has the decorated member Key at a node M replaced with a node N if all of:
  - M [is replaced by its decorator with](#decorated_by) N;
  - [`class_method`](#class_method)(it, M);
  - M [spells](js-structure.rofl.md#key_name) Key.

The static/instance member Key of a class CD is a node N if CD [has the decorated member](#decorated_member) Key at M replaced with N and/unless [`static`](#static)(M).

> 17. A VALUE THE MODEL CANNOT NAME IS OPEN. An operator's result (`a * b`, `-x`, `` `t${x}` ``, `x += v`, `x++`)
> and what a host member returns where no table says what (`Math.random()`, `s.toUpperCase()`, `JSON.parse(s)`)
> are `may_be(E, open, open)`: E may be a value the model does not compute. It goes where a value goes, as any kind
> does, so a read whose may-set holds an open value says it may be more than the values it names, instead of
> silently fewer. A member of an open value, and what calling one returns, is open too. The row is one per place,
> not one per place it came from: where it came from is asked (`rofl why --all`), not kept for every read.

`may_be`(E, N, X) either:

1. if [`bin_op`](#bin_op)(E, something, something, something), N is `open`, and X is `open`;
2. if [`un_op`](#un_op)(E, Op, something), Op differs from "void", N is `open`, and X is `open`;
3. if [`template_part`](#template_part)(E, 1, something), N is `open`, and X is `open`;
4. if [`open_write`](js-structure.rofl.md#open_write)(E, something), N is `open`, and X is `open`.

> a Proxy answers every read by its handler, which the model does not run

`may_be`(C, E, X) either:

1. if all of:
   - [`callee`](#callee)(C, N);
   - a node N [refers to the free](#free_global) "Proxy" in some file;
   - E is `open`;
   - X is `open`;
2. if all of:
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
   - [`call`](#call)(C);
   - E is `open`;
   - X is `open`;
   - unless [`host_valued`](#host_valued)(O, Key);
3. if all of:
   - [`object_of`](js-structure.rofl.md#object_of)(C, O);
   - [`may_be`](js-api-effects.rofl.md#may_be)(O, `open`, something);
   - E is `open`;
   - X is `open`;
4. if all of:
   - [`callee`](#callee)(C, N);
   - [`may_be`](js-api-effects.rofl.md#may_be)(N, `open`, something);
   - E is `open`;
   - X is `open`.

> a function handed in as a parameter returns what the model does not see, whoever hands it

`may_be`(C, `open`, `open`) if all of:
  - [`callee`](#callee)(C, N);
  - [`may_be`](js-api-effects.rofl.md#may_be)(N, `input`, something);
  - [`call`](#call)(C).

In the code:

<a id="host_valued"></a>`host_valued`(O, Key) either:

1. if [`host_returns`](#host_returns)(O, Key, something);
2. if [`keyed_store`](#keyed_store)(O, something, Key);
3. if [`keeps_argument_static`](#keeps_argument_static)(O, Key);
4. if [`keeps_argument`](#keeps_argument)(O) and Key is `itself`;
5. if [`merges_into_first`](#merges_into_first)(O, Key).

`host_valued` lists:

| arg 1 | arg 2 |
|---|---|
| "Promise" | "resolve" |

> a member read at a key the model cannot name reads every element of an array, and may be any member: open

In the flow:

<a id="open_key"></a>`open_key`(N, Obj) if all of:
  - [`computed_key`](#computed_key)(N, P);
  - [`may_be`](js-api-effects.rofl.md#may_be)(P, `open` or `input`, something);
  - [`member_obj`](#member_obj)(N, something, Obj).

`may_be`(N, VK, V) either:

1. if [`open_key`](#open_key)(N, X) and [`any_value`](#any_value)(X, VK, V);
2. if [`open_key`](#open_key)(N, O), VK is `open`, and V is `open`, unless [`array`](#array)(O).

`mwrite_at`(Obj, Key, X) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(L, Obj);
  - L [selects](#selects) Key;
  - [`open_write`](js-structure.rofl.md#open_write)(X, L).

`may_be`(E, N, X) either:

1. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(Y, L);
   - [`ref`](#ref)(L, Name);
   - a node L [sees](#sees_binder) D;
   - D [introduces](#binds_name) Name in File;
   - [`binder_read`](#binder_read)(D, Name, File, E);
   - N is `open`;
   - X is `open`;
   - unless [`write_misses`](#write_misses)(Y, E);
2. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(Y, L);
   - [`ref`](#ref)(L, Name);
   - F [uses](#param_use) Name at a node L;
   - F [uses](#param_use) Name at E;
   - N is `open`;
   - X is `open`;
   - unless [`write_misses`](#write_misses)(Y, E).

> what a call returns that is open, and a pattern over an open value

`may_be`(C, N, X) either:

1. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - [`may_be`](js-api-effects.rofl.md#may_be)(E, `open`, something);
   - N is `open`;
   - X is `open`;
2. if all of:
   - [`declarator_id`](#declarator_id)(D, C);
   - [`pat_in`](#pat_in)(C, something, something);
   - D [takes its value from](#decl_value) a node Init;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Init, `open`, something);
   - N is `open`;
   - X is `open`;
3. if all of:
   - some assignment [takes apart on the left](#assign_pat) C the Src;
   - [`may_be`](js-api-effects.rofl.md#may_be)(Src, `open`, something);
   - N is `open`;
   - X is `open`.

> a name nothing declares is the environment's: the global by that name (`Object`, `process`, `require`); a member of it
> no table values, and a call of one the environment alone defines, are open

`may_be`(E, `global`, Name) if all of:
  - a node E [refers to the free](#free_global) Name in some file;
  - Name differs from "undefined";
  - Name differs from "exports".

`may_be`(N, `open`, `open`) if all of:
  - [`object_of`](js-structure.rofl.md#object_of)(N, G);
  - [`may_be`](js-api-effects.rofl.md#may_be)(G, `global`, Name);
  - N [selects](#selects) Key;
  - unless [`host_valued`](#host_valued)(Name, Key).

`may_be`(C, `open`, `open`) if all of:
  - [`callee`](#callee)(C, N);
  - a node N [refers to the free](#free_global) Name in some file;
  - unless Name [is a global](#lib_global) since some release with some form or a node C [is a require site](js-modules.rofl.md#require_site).

`may_be`(C, `open`, `open`) if a node C [is a require site](js-modules.rofl.md#require_site) and C neither [means the file](js-modules.rofl.md#module_target) some file nor [is an external site](#external_site) of some module.

`host_valued` lists:

| arg 1 | arg 2 |
|---|---|
| "module" | "exports" |

> a member of a value whose members the model does not keep, a parameter's or a literal's, is open

<a id="opaque"></a>`opaque`(O) if [`may_be`](js-api-effects.rofl.md#may_be)(O, `input` or `lit`, something).

`may_be`(N, `open`, `open`) if [`object_of`](js-structure.rofl.md#object_of)(N, O) and [`opaque`](#opaque)(O).

> a pattern takes apart a global or a literal as it does any value: its targets are members of it

<a id="pat_src"></a>`pat_src`(R, X) either:

1. if all of:
   - [`declarator_id`](#declarator_id)(D, R);
   - [`pattern_root`](#pattern_root)(R);
   - D [takes its value from](#decl_value) a node X;
2. if some assignment [takes apart on the left](#assign_pat) R the X.

In the code:

<a id="pattern_root"></a>`pattern_root`(R) if [`pat_in`](#pat_in)(R, R, something).

In the flow:

`may_be`(R, N, G) either:

1. if all of:
   - [`pat_src`](#pat_src)(R, X);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, `global`, G);
   - N is `global`;
2. if all of:
   - [`pat_src`](#pat_src)(R, X);
   - [`may_be`](js-api-effects.rofl.md#may_be)(X, `lit`, G);
   - N is `lit`;
3. if all of:
   - [`pattern_elem`](#pattern_elem)(P, something, R);
   - [`pat_in`](#pat_in)(something, P, R);
   - [`may_be`](js-api-effects.rofl.md#may_be)(P, `open`, something);
   - N is `open`;
   - G is `open`;
4. if all of:
   - [`pattern_elem`](#pattern_elem)(P, something, R);
   - [`pat_in`](#pat_in)(something, P, R);
   - [`opaque`](#opaque)(P);
   - N is `open`;
   - G is `open`.

> a for-of over what the model does not keep the elements of walks values it does not name

<a id="has_open"></a>`has_open`(X) if [`may_be`](js-api-effects.rofl.md#may_be)(X, `open`, something).

<a id="walks_unknown"></a>`walks_unknown`(D) either:

1. if all of:
   - [`iterates`](#iterates)(S, V, X);
   - [`for_of`](js-structure.rofl.md#for_of)(S);
   - [`nth`](#nth)(V, 0, D);
   - [`opaque`](#opaque)(X);
2. if all of:
   - [`iterates`](#iterates)(S, V, X);
   - [`for_of`](js-structure.rofl.md#for_of)(S);
   - [`nth`](#nth)(V, 0, D);
   - [`has_open`](#has_open)(X);
3. if [`enumerates`](#enumerates)(something, V, X), [`nth`](#nth)(V, 0, D), and [`opaque`](#opaque)(X);
4. if all of:
   - [`enumerates`](#enumerates)(something, V, X);
   - [`nth`](#nth)(V, 0, D);
   - [`has_open`](#has_open)(X).

> a length is a number the model does not count

`may_be`(N, E, X) either:

1. if all of:
   - [`object_of`](js-structure.rofl.md#object_of)(N, something);
   - N [selects](#selects) "length";
   - E is `open`;
   - X is `open`;
2. if all of:
   - [`walks_unknown`](#walks_unknown)(D);
   - D [declares without a value](#bare_binder) Name in File;
   - N [reads](#ident_in) Name in File;
   - N [sees](#sees_binder) D;
   - E is `open`;
   - X is `open`;
3. if all of:
   - [`walks_unknown`](#walks_unknown)(D);
   - [`declarator_id`](#declarator_id)(D, N);
   - [`pattern_root`](#pattern_root)(N);
   - E is `open`;
   - X is `open`.

> what a function returns that is a global is the global where it is called

`may_be`(C, `global`, G) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - [`may_be`](js-api-effects.rofl.md#may_be)(E, `global`, G).

> what a try catches from a call is what the call throws, which the model does not follow; `arguments` is what the
> caller handed, read whole

`may_be`(P, N, X) either:

1. if all of:
   - [the catch](#catch_of) of T is H;
   - [the param](#catch_param) of H is a node P;
   - T [calls](#call_in_try);
   - N is `open`;
   - X is `open`;
2. if all of:
   - F [declares](#scope_declares) "arguments" in File;
   - a node P [finds its name in](#name_scope) "arguments" in File F;
   - N is `open`;
   - X is `open`.

> an import of a module the corpus neither holds nor names as a package (`#internal/x`, a path alias, a file left
> out) binds what the model does not see

In the code:

<a id="unseen_module"></a>`unseen_module`(D) if all of:
  - a node D [is an import site](js-modules.rofl.md#import_site) of `static_import`;
  - [the site shape](js-modules.rofl.md#site_shape) of D is a shape Sh;
  - unless D [means the file](js-modules.rofl.md#module_target) some file;
  - unless [`external_shape`](#external_shape)(Sh).

<a id="import_local"></a>`import_local`(Local, D, File) either:

1. if Local [imports](#imports_name) some name at a site D in File;
2. if Local [imports the default](#imports_default) at a site D in File;
3. if Local [imports the namespace](#imports_ns) at a site D in File.

In the flow:

`may_be`(E, `open`, `open`) if all of:
  - [`import_local`](#import_local)(Local, D, File);
  - [`unseen_module`](#unseen_module)(D);
  - a node E [is read at the top of](#top_read) Local and File.

> a default import is what the other module exports as default, a name what it exports under the name, open or not

In the code:

<a id="default_value"></a>`default_value`(X, File) if [the default declaration](js-modules.rofl.md#default_declaration) of a node E is a node X and [`at`](#at)(E, File, something).

In the flow:

`may_be`(E, VK, V) if all of:
  - [`default_import`](#default_import)(E, X);
  - [`may_be`](js-api-effects.rofl.md#may_be)(X, VK, V);
  - VK differs from `node`.

> an object exported as default, a literal or an instance (`export default new Registry()`), is read at its members where
> it is imported (`utils.isFunction(x)` calls the function the object holds); handed on whole it is open. Read so, the
> registry's calls reached `merge`, which took Chart.js from 8 s to 49 s until a read at a computed key became one value
> (`key_param`); a function or a class is carried whole (exports_default) (f_a_default_object_is_read_at_its_members)

<a id="default_object"></a>`default_object`(E, D) if all of:
  - [`default_import`](#default_import)(E, X);
  - [`node_of`](#node_of)(X, D);
  - unless D is a [function](js-callgraph.rofl.md#fn_node);
  - unless [`class_or_namespace`](#class_or_namespace)(D).

`member_ob`(a [member access](#member_node_v) N, D) if [`object_of`](js-structure.rofl.md#object_of)(N, E) and [`default_object`](#default_object)(E, D).

`may_be`(E, `open`, `open`) if [`default_object`](#default_object)(E, something).

<a id="default_import"></a>`default_import`(E, X) if all of:
  - Local [imports the default](#imports_default) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`default_value`](#default_value)(X, Target);
  - a node E [is read at the top of](#top_read) Local and File.

`may_be`(E, `open`, `open`) if all of:
  - Local [imports](#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`exports_value`](#exports_value)(X, Name, Target);
  - [`may_be`](js-api-effects.rofl.md#may_be)(X, `open`, something);
  - a node E [is read at the top of](#top_read) Local and File.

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

