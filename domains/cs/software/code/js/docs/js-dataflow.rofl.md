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
- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run), [walked](js-answers.rofl.md#walked)
- from js-api-effects: [may_be](js-api-effects.rofl.md#may_be), [value_asked](js-api-effects.rofl.md#value_asked)
- from js-callgraph, in the code: [bodiless](js-callgraph.rofl.md#bodiless), [call_site](js-callgraph.rofl.md#call_site), [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back), [ctor_method](js-callgraph.rofl.md#ctor_method), [decorates](js-callgraph.rofl.md#decorates), [fn_file](js-callgraph.rofl.md#fn_file), [fn_node](js-callgraph.rofl.md#fn_node), [member_kind_expr](js-callgraph.rofl.md#member_kind_expr), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [new_of](js-callgraph.rofl.md#new_of), [resolved_site](js-callgraph.rofl.md#resolved_site), [resolves](js-callgraph.rofl.md#resolves), [runs_outside](js-callgraph.rofl.md#runs_outside), [site](js-callgraph.rofl.md#site), [unresolved_call](js-callgraph.rofl.md#unresolved_call)
- from js-callgraph: [call_on](js-callgraph.rofl.md#call_on), [field_init](js-callgraph.rofl.md#field_init), [member_call](js-callgraph.rofl.md#member_call)
- from js-concat: [mwrite](js-concat.rofl.md#mwrite)
- from js-concurrency, in the race: [anew](js-concurrency.rofl.md#anew)
- from js-concurrency, in the task: [field_at](js-concurrency.rofl.md#field_at)
- from js-controlflow, in the code: [accessor_read](js-controlflow.rofl.md#accessor_read), [arm_first](js-controlflow.rofl.md#arm_first), [async_body](js-controlflow.rofl.md#async_body), [completes_abruptly](js-controlflow.rofl.md#completes_abruptly), [declares_export](js-controlflow.rofl.md#declares_export), [entry_point](js-controlflow.rofl.md#entry_point), [in_fn](js-controlflow.rofl.md#in_fn), [label_escaped](js-controlflow.rofl.md#label_escaped), [sync_body](js-controlflow.rofl.md#sync_body), [written_member](js-controlflow.rofl.md#written_member)
- from js-controlflow, in the execution: [suspends](js-controlflow.rofl.md#suspends)
- from js-controlflow: [caught_value](js-controlflow.rofl.md#caught_value)
- from js-effects, in the code: [eff_calls](js-effects.rofl.md#eff_calls), [eff_loop](js-effects.rofl.md#eff_loop), [eff_one](js-effects.rofl.md#eff_one), [eff_ring](js-effects.rofl.md#eff_ring), [eff_weight](js-effects.rofl.md#eff_weight)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_global_construct](js-globals.rofl.md#es_global_construct), [es_static](js-globals.rofl.md#es_static), [es_static_call](js-globals.rofl.md#es_static_call)
- from js-globals: [es_instance](js-globals.rofl.md#es_instance)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-modules, in the code: [binding](js-modules.rofl.md#binding), [builtin_canonical](js-modules.rofl.md#builtin_canonical), [default_declaration](js-modules.rofl.md#default_declaration), [export_spec](js-modules.rofl.md#export_spec), [import_ident_key](js-modules.rofl.md#import_ident_key), [import_site](js-modules.rofl.md#import_site), [module_target](js-modules.rofl.md#module_target), [reexport_offers](js-modules.rofl.md#reexport_offers), [reexport_site](js-modules.rofl.md#reexport_site), [require_site](js-modules.rofl.md#require_site), [site_file](js-modules.rofl.md#site_file), [site_shape](js-modules.rofl.md#site_shape), [site_source](js-modules.rofl.md#site_source), [spec_imported](js-modules.rofl.md#spec_imported), [spec_local](js-modules.rofl.md#spec_local), [str_char0](js-modules.rofl.md#str_char0), [str_seg](js-modules.rofl.md#str_seg), [type_only_site](js-modules.rofl.md#type_only_site), [value_binding](js-modules.rofl.md#value_binding)
- from js-named-calls, in the walk: [getter](js-named-calls.rofl.md#getter), [param](js-named-calls.rofl.md#param)
- from js-structure, in the code: [arg_node](js-structure.rofl.md#arg_node), [argument_at](js-structure.rofl.md#argument_at), [assign_op](js-structure.rofl.md#assign_op), [compound_write](js-structure.rofl.md#compound_write), [for_of](js-structure.rofl.md#for_of), [key_index](js-structure.rofl.md#key_index), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [object_pat](js-structure.rofl.md#object_pat), [open_write](js-structure.rofl.md#open_write), [pattern_target](js-structure.rofl.md#pattern_target), [prop_name](js-structure.rofl.md#prop_name), [seq_at](js-structure.rofl.md#seq_at), [step_in](js-structure.rofl.md#step_in), [value_expr](js-structure.rofl.md#value_expr), [value_write](js-structure.rofl.md#value_write)
- from js-structure, in the main: [key_word](js-structure.rofl.md#key_word)
- from js-surface: [call_returns](js-surface.rofl.md#call_returns), [called_fn](js-surface.rofl.md#called_fn), [cb_fn](js-surface.rofl.md#cb_fn), [export_lit](js-surface.rofl.md#export_lit), [fn_value](js-surface.rofl.md#fn_value), [gen_ret](js-surface.rofl.md#gen_ret), [gen_rlit](js-surface.rofl.md#gen_rlit), [handed_out](js-surface.rofl.md#handed_out), [module_value](js-surface.rofl.md#module_value), [ret_node_any](js-surface.rofl.md#ret_node_any), [store_sym](js-surface.rofl.md#store_sym)
- from js-text, in the walk: [setter](js-text.rofl.md#setter)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language, in the main: [strict](js-walk-language.rofl.md#strict)
- from js-walk-values: [lit_at](js-walk-values.rofl.md#lit_at)
- from outside these files, in the code:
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
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
  - <a id="program"></a>`program`
  - <a id="span"></a>`span`
- from outside these files, in the type:
  - <a id="access"></a>`access`
  - <a id="frozen"></a>`frozen`
- from outside these files, in the value:
  - <a id="ambient"></a>`ambient`
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="async"></a>`async`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="body"></a>`body`
  - <a id="call"></a>`call`
  - <a id="class"></a>`class`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="decorated"></a>`decorated`
  - <a id="discards"></a>`discards`
  - <a id="enumerates"></a>`enumerates`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="extends"></a>`extends`
  - <a id="finalizes"></a>`finalizes`
  - <a id="generator"></a>`generator`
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
- <a id="lit_of"></a>A node holds the literal V if it [may be](js-api-effects.rofl.md#may_be) as `lit` V.
- <a id="may_be_lit"></a>A node may be the literal V if it [holds the literal](#lit_of) V.
- <a id="may_be_node"></a>A node points to a node N if it [holds the data](#data_of) N.
- <a id="named_decl"></a>A node declares the name Name in File if it [carries its own name](#own_name) Name and File and `around`.
- <a id="scoped_name"></a>Name is declared in a scope in File if some scope [declares](#scope_declares) Name in File.
- <a id="home_of"></a>A node stands in the function F if F [is nearest to](#nearest_v) it.
- <a id="is_param"></a>`is_param`(P) if [`param_node`](#param_node)(something, something, something, P).
- <a id="spread_arg"></a>An invocation has a spread at an index I if [`spread_args`](#spread_args)(it, I, something).
- <a id="class_like"></a>A node is a class if [`class`](#class)(it).
- <a id="inst_of"></a>Inst(a class CD) stands for an instance of CD if CD [is a class](#class_like).
- <a id="member_node_v"></a>A node is a member access if it [reads a key of](js-structure.rofl.md#object_of) some node.
- <a id="data_of"></a>A node holds the data N if it [holds the node](#node_of) N.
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
   - [`binds`](js-walk.rofl.md#binds)(N, Name) in the value;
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

1. if a node E [may be](js-api-effects.rofl.md#may_be) as `node` N;
2. if [`via_node`](#via_node)(E, N).

> kept, so that a rule that knows the object and not the call finds the expressions that hold it by its key

<a id="via_node"></a>`via_node`(E, N) if a node E [may be](js-api-effects.rofl.md#may_be) as `inst` via(something, N).

> what an expression may be as a literal: its own, and an input's as the input holds them, read where a rule asks
> (`lit_of`) and not copied to every expression that holds the input; `may_be_lit` is the answer to a question

`lit_of` of A and B is read through its rules and never stored.

<a id="has_lit"></a>`has_lit`(E) if a node E [holds the literal](#lit_of) some literal.

> the same for an object: `node_of`, `has_node` whether there is one, `may_be_node` the answer. `node_of` is kept,
> not a view: some hundred rules read it, and unfolded in each of them a parameter a helper of every package is
> handed (packages/math of excalidraw: 194 arrays) was joined again in every one (f_node_of_is_kept_not_unfolded)

<a id="node_of"></a>A node E holds the node N either:

1. if [`via_node`](#via_node)(E, N);
2. if [`bare_node`](#bare_node)(E, N).

<a id="has_node"></a>`has_node`(E) either:

1. if a node E [may be](js-api-effects.rofl.md#may_be) as `node` some value;
2. if [`via_node`](#via_node)(E, something).

> WHERE E IS WORTH WHAT X IS WORTH, `from_value(E, X)`: a name and what it was given, a cast and what it wraps, a member
> and what was put there. Every such way says its pair once, and the value goes over the pair in one rule: with the value
> in each of the ways, every new value was asked of all forty.

A node E may be as VK V either:

1. if [`from_value`](#from_value)(E, X) and a node X [may be](js-api-effects.rofl.md#may_be) as VK V;
2. if [`literal`](#literal)(E, V) and VK is `lit`.

> `undefined` is a value too, the atom `undefined` (the string "undefined" is
> another): the global of that name, `void`, a `let` or `var` with no
> initialiser wherever it is read, a parameter a call leaves out and a call of
> a function that may end without a value (domains/cs/software/code/js/rules/js-surface.rofl), a get that
> may find no entry (section 7c). Where an object lacks a property is not
> here: the layer does not know what an object lacks.

A node E may be as N X either:

1. if E [refers to the free](#free_global) "undefined" in some file, N is `lit`, and X is `undefined`;
2. if [`unary`](#unary)(E, "void", something), N is `lit`, and X is `undefined`.

In the code:

<a id="undef_binder"></a>`undef_binder`(D) if all of:
  - D [declares without a value](#bare_binder) some name in some file;
  - [`parent`](#parent)(V, D);
  - unless [`iterates`](#iterates)(something, V, something);
  - unless [`enumerates`](#enumerates)(something, V, something).

In the flow:

A node may be as `lit` `undefined` if all of:
  - [`undef_binder`](#undef_binder)(D);
  - it [sees](#sees_binder) D;
  - unless [`target`](#target)(D, it);
  - unless [`write_misses`](#write_misses)(D, it).

> A template with no interpolation is a string — `cooked`, which is what it
> evaluates to, not `raw`. No arm for an interpolated one: the kernel builds no
> strings and a partial answer is wrong where silence is right (w_concat_value).

In the code:

<a id="interpolated"></a>T is interpolated if [`template`](#template)(T) and [`nth`](#nth)(T, something, something).

> An object, array, function, class or regexp expression is its own node.
> `may_be_node(E, E)` names the SITE: a literal in a loop makes a new object
> each time round.

In the flow:

A node E may be as N X either:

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

<a id="var_decl"></a>D is a variable if [`var_decl_kind`](#var_decl_kind)(K) and [`decl`](#decl)(D, K).

<a id="declarator_id"></a>D binds the pattern I either:

1. if D [is a variable](#var_decl) and [`assign`](#assign)(D, I, something);
2. if D [is a variable](#var_decl) and [`target`](#target)(D, I).

`binder` has one Name, Init and File for each D.

<a id="binder"></a>D binds Name to a node Init in File if all of:
  - D [is a variable](#var_decl);
  - [`assign`](#assign)(D, I, Init);
  - [`binds`](js-walk.rofl.md#binds)(I, Name) in the value;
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
  - D [is a variable](#var_decl);
  - [`target`](#target)(D, I);
  - [`binds`](js-walk.rofl.md#binds)(I, Name) in the value;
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

A node

- <a id="binder_read"></a>is read by its name Name in File at a node E if E [sees](#sees_binder) it and E [reads](#ident_in) Name in File.
- sees D if all of:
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
3. if D [binds in its pattern](#pat_local) Name at some node in File.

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
3. if all of:
   - [`binds`](js-walk.rofl.md#binds)(S, "arguments") in the value;
   - [`at`](#at)(S, File, something);
   - Name is "arguments";
4. if D [declares the name](#named_decl) Name in File and D [is scoped to](#decl_region) S;
5. if S [declares its caught name](#catch_names) Name in File;
6. if all of:
   - [`decl`](#decl)(S, `enum`);
   - [`has`](js-jsx.rofl.md#has)(S, M) in the value;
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
   - [`binds`](js-walk.rofl.md#binds)(I, Name) in the value;
   - N is `around`;
2. if all of:
   - [`decl`](#decl)(X, `function` or `class`);
   - [`at`](#at)(X, File, something);
   - [`target`](#target)(X, I);
   - [`binds`](js-walk.rofl.md#binds)(I, Name) in the value;
   - N is `itself`;
   - unless [`named_here`](#named_here)(X).

<a id="decl_region"></a>D is scoped to R if D [declares the name](#named_decl) some name in some file and [`scope_of`](#scope_of)(R, D).

<a id="decl_at_top"></a>D is declared at the top if D [declares the name](#named_decl) some name in some file, unless D [is scoped to](#decl_region) some scope.

A clause

- <a id="catch_local"></a>catches into Name and P if all of:
  - [`decl`](#decl)(P, `catch`);
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - [`parent`](#parent)(it, P).
- catches into Name and T if all of:
  - [`decl`](#decl)(P, `catch`);
  - [`parent`](#parent)(it, P);
  - a node P [holds in its pattern](#pat_in) some pattern and T;
  - [`binds`](js-walk.rofl.md#binds)(T, Name) in the value.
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

> `(function pass(i) { ... pass(i + 1) })(0)`: a function or class expression by its own name, inside itself; a parameter or
> a `var` of that name in it is what the name says instead

A node sees the declaration X if all of:
  - X [carries its own name](#own_name) Name and File and `itself`;
  - it [finds its name in](#name_scope) Name in File X;
  - unless [`hides_itself`](#hides_itself)(X).

<a id="hides_itself"></a>`hides_itself`(X) either:

1. if a node X [carries its own name](#own_name) Name and some file and `itself`, and [`param_bound`](#param_bound)(X, Name);
2. if a node X [carries its own name](#own_name) Name and File and `itself`, and [`region_binds`](#region_binds)(X, Name, File, something).

<a id="name_cand"></a>A node may find its name in Name in File S if [`read_under`](#read_under)(it, Name, File, S) and S [declares](#scope_declares) Name in File.

> a read with each scope around it, walked up from the read: joined by the name, a scope declaring `item` met every `item`

<a id="read_under"></a>`read_under`(E, Name, File, S) if all of:
  - E [reads](#ident_in) Name in File;
  - Name [is declared in a scope](#scoped_name) in File;
  - [`inside`](#inside)(S, E);
  - [`declares_some`](#declares_some)(S).

<a id="declares_some"></a>`declares_some`(S) if S [declares](#scope_declares) some name in some file.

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
> method called `iterator` are two members. The fifteen are the language's.

`well_known_symbol` lists:

| name | key |
|---|---|
| "asyncDispose" | `symbol_async_dispose` |
| "dispose" | `symbol_dispose` |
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
  - it [names the key](js-structure.rofl.md#prop_name) of a node O a key N;
  - O [refers to the free](#free_global) "Symbol" in some file;
  - N [names the well known symbol](#well_known_symbol) Key.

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

<a id="from_value"></a>`from_value`(E, Init) if [`init_read`](#init_read)(E, Init).

<a id="init_read"></a>`init_read`(E, Init) if all of:
  - a node D [binds](#binder) Name to a node Init in File;
  - D [is read by its name](#binder_read) Name in File at a node E;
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

<a id="assigned"></a>X is written by a target L and Name value a node Src in File if all of:
  - [`value_write`](js-structure.rofl.md#value_write)(X, L, Src);
  - [`at`](#at)(X, File, something);
  - [`ref`](#ref)(L, Name).

> THE TARGET, decided three ways. (a) a declarator in scope at the target:
> closures, `var` hoisting and top-of-file binders are all `sees_binder`.
> (b) a parameter of the function that owns the target. (c) a read of a
> `let`/`const` above its declaration: it throws, nothing is assigned.

<a id="assign_binder"></a>X is written into D if all of:
  - X [is written by](#assigned) a target L and Name value some node in File;
  - D [introduces](#binds_name) Name in File;
  - L [sees](#sees_binder) D.

In the flow:

<a id="assign_param"></a>X is written into a parameter of F if X [is written by](#assigned) a target L and Name value some node in some file, and F [uses](#param_use) Name at L.

In the code:

<a id="assign_dead"></a>X is written in the dead zone if X [is written by](#assigned) a target L and some name value some node in some file, and L [is in the dead zone of](#tdz_at) some declarator.

In the flow:

<a id="assign_decided"></a>X has a decided target either:

1. if X [is written into](#assign_binder) some declarator;
2. if X [is written into a parameter of](#assign_param) some function;
3. if X [is written in the dead zone](#assign_dead).

`from_value`(E, Src) either:

1. if all of:
   - X [is written into](#assign_binder) a node D;
   - X [is written by](#assigned) some target and Name value a node Src in File;
   - D [is read by its name](#binder_read) Name in File at a node E;
   - unless [`write_misses`](#write_misses)(X, E);
2. if all of:
   - X [is written into a parameter of](#assign_param) F;
   - X [is written by](#assigned) some target and Name value a node Src in some file;
   - F [uses](#param_use) Name at a node E;
   - unless [`write_misses`](#write_misses)(X, E).

> ORDER, where the binding lives in the function that reads it. A write W of the binding D does not reach a read E
> when (a) E runs before W and nothing runs W again before E: W is on a later line than E (or E is in W's own right
> side) and no loop of that function holds both; or (b) another write A of D, a plain `=` standing as a step of a
> list, comes before the step that holds E, and W is in none of the steps from A's to E's: a list is entered at its
> first step only, so every way from W to E goes through A. A write in another function (a closure, a callee) is
> never cut: it may run between any two steps. The binding is the function's own (a call of the same function makes
> a binding of its own), so another run of the function writes another binding. The declared name itself is no read:
> it stands for the binding whatever is written to it later.

`home_of` of N and F is read through its rules and never stored.

> the binding: a declarator, or a parameter named by its identifier; either is also the write it starts with

<a id="reassigned"></a>`reassigned`(D) either:

1. if some assignment [is written into](#assign_binder) D;
2. if [`param_written`](#param_written)(D, something).

<a id="param_node"></a>`param_node`(F, I, Name, P) either:

1. if all of:
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`param_wrap`](#param_wrap)(F, I, something, P);
   - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
2. if all of:
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
   - [`parent`](#parent)(F, P);
   - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value.

> `constructor(@ILog log)`: the decorator stands on a node of its own between the function and the name

`param_node`(a [function](js-callgraph.rofl.md#fn_node) F, I, Name, P) if all of:
  - [`param`](js-named-calls.rofl.md#param)(F, I, P) in the value;
  - [`parent`](#parent)(W, P);
  - [`parent`](#parent)(F, W);
  - [`decorated`](#decorated)(W, something);
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - unless [`has`](js-jsx.rofl.md#has)(something, W) in the value.

<a id="param_written"></a>`param_written`(P, X) if all of:
  - X [is written into a parameter of](#assign_param) F;
  - X [is written by](#assigned) some target and Name value some node in some file;
  - [`param_node`](#param_node)(F, something, Name, P).

<a id="read_of"></a>A node D is read at a node E either:

1. if all of:
   - [`reassigned`](#reassigned)(D);
   - D [is read by its name](#binder_read) some name in some file at E;
   - unless D [binds the pattern](#declarator_id) E;
2. if all of:
   - [`reassigned`](#reassigned)(D);
   - [`param_node`](#param_node)(F, something, Name, D);
   - F [uses](#param_use) Name at E;
   - E differs from D.

> the function a binding lives in: a parameter's is its own function, a declarator's the nearest around it

<a id="bhome"></a>`bhome`(D, F) either:

1. if all of:
   - [`reassigned`](#reassigned)(D);
   - a node D [stands in the function](#home_of) F;
   - unless [`is_param`](#is_param)(D);
2. if [`reassigned`](#reassigned)(D) and [`param_node`](#param_node)(F, something, something, D).

<a id="own_read"></a>A node D is read by its own function at a node E either:

1. if all of:
   - D [is read at](#read_of) E;
   - [`bhome`](#bhome)(D, F);
   - E [stands in the function](#home_of) F;
   - unless [`in_field_init`](#in_field_init)(E);
2. if all of:
   - D [is read at](#read_of) E;
   - unless [`bhome`](#bhome)(D, something);
   - unless E [stands in the function](#home_of) some function;
   - unless [`in_field_init`](#in_field_init)(E).

> a field's initialiser runs when the class is constructed, whatever its line

<a id="in_field_init"></a>`in_field_init`(E) either:

1. if [`field_init`](js-callgraph.rofl.md#field_init)(something, E) in the code;
2. if [`field_init`](js-callgraph.rofl.md#field_init)(something, V) in the code and [`inside`](#inside)(V, E).

<a id="write_of"></a>A node D is written at a node X either:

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

<a id="own_write"></a>A node D is written by its own function at a node N either:

1. if [`reassigned`](#reassigned)(D) and N is D;
2. if all of:
   - D [is written at](#write_of) N;
   - [`bhome`](#bhome)(D, F);
   - N [stands in the function](#home_of) F;
3. if all of:
   - D [is written at](#write_of) N;
   - unless [`bhome`](#bhome)(D, something);
   - unless N [stands in the function](#home_of) some function.

> (a) a write later in the text than the read, with no loop of the function around both

<a id="write_misses"></a>`write_misses`(W, E) either:

1. if all of:
   - a node D [is read by its own function at](#own_read) a node E;
   - D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - [`at`](#at)(W, something, LW);
   - [`at`](#at)(E, something, LE);
   - LW > LE;
   - unless [`loop_holds`](#loop_holds)(W, E);
2. if all of:
   - a node D [is read by its own function at](#own_read) a node E;
   - D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - [`inside`](#inside)(W, E);
   - unless [`loop_holds`](#loop_holds)(W, E).

<a id="loop_holds"></a>`loop_holds`(W, E) if all of:
  - a node D [is read by its own function at](#own_read) a node E;
  - D [is written by its own function at](#own_write) a node W;
  - [`inside`](#inside)(L, E);
  - [`repeats`](#repeats)(L, something);
  - [`inside`](#inside)(L, W);
  - [`same_home`](#same_home)(L, E).

`same_home` of L and E is read through its rules and never stored.

<a id="same_home"></a>`same_home`(L, E) either:

1. if all of:
   - [`repeats`](#repeats)(L, something);
   - a node L [stands in the function](#home_of) F;
   - a node E [stands in the function](#home_of) F;
2. if all of:
   - [`repeats`](#repeats)(L, something);
   - [`inside`](#inside)(L, E);
   - unless a node L [stands in the function](#home_of) some function or a node E [stands in the function](#home_of) some function.

> (b) a step I of a list that writes the binding for certain, the read in a later step J. A write: `x = v`, `x += v`,
> `x++`, `x ||= v` (it writes v or keeps what the operator passes over, below), a pattern that takes x apart. A
> statement that, completing normally, has written it: a list whose step did (a list that completes ran every step:
> a block, a call's arguments), an `if` whose arms each write it or leave, a `try` whose block and handler both do, a
> loop's first part, run once whatever follows, a `switch` with a default whose every case writes before any `break`
> or leaves. A labelled statement, a loop and a switch end early and normally on a `break` or `continue`: they are
> no list here.

<a id="surely_base"></a>`surely_base`(D, Y) either:

1. if all of:
   - a node D [is written by its own function at](#own_write) a node Y;
   - Y differs from D;
   - [`gives`](js-walk-effects.rofl.md#gives)(Y, something) in the value;
2. if all of:
   - a node D [is written by its own function at](#own_write) a node Y;
   - Y differs from D;
   - [`open_write`](js-structure.rofl.md#open_write)(Y, something);
3. if all of:
   - a node D [is written by its own function at](#own_write) a node Y;
   - Y differs from D;
   - [`logical`](#logical)(Y, something, something, something);
4. if all of:
   - Y [takes apart on the left](#assign_pat) R the some value;
   - R [holds in its pattern](#pat_in) some pattern and T;
   - a node D [is written by its own function at](#own_write) T;
5. if [`passes`](js-fields.rofl.md#passes)(Y, X) in the value and [`surely_base`](#surely_base)(D, X).

<a id="surely"></a>`surely`(D, X) if [`surely_base`](#surely_base)(D, X).

> a call of the one function it can reach, neither async nor a generator, whose body writes the binding in a step of
> its own: the call runs that body before it returns

`surely`(D, C) if all of:
  - [`local_call`](#local_call)(C, G);
  - [`body_writes`](#body_writes)(D, G);
  - [`bhome`](#bhome)(D, F);
  - a node C [stands in the function](#home_of) F.

<a id="body_writes"></a>`body_writes`(D, G) if all of:
  - a node D [is written at](#write_of) a node X;
  - [`gives`](js-walk-effects.rofl.md#gives)(X, something) in the value;
  - X [stands in the function](#home_of) G;
  - [`body`](#body)(G, B);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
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

1. if [`callee`](js-jsx.rofl.md#callee)(C, G) in the value and G is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - [`passes`](js-fields.rofl.md#passes)(N, G) in the value;
   - G is a [function](js-callgraph.rofl.md#fn_node);
3. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - N [sees the declaration](#sees_decl) G;
   - [`decl`](#decl)(G, `function`);
   - G [carries its own name](#own_name) Name and File and some where;
   - unless [`name_rebound`](#name_rebound)(G, Name, File).

> a declared name the file writes or declares again (a later declaration wins, a block's own declaration shadows)

<a id="name_rebound"></a>`name_rebound`(G, Name, File) either:

1. if a node G [carries its own name](#own_name) Name and File and some where, and some assignment [is written by](#assigned) some target and Name value some node in File;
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
   - [`strict`](js-walk-language.rofl.md#strict)(C) in the tree;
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
  - a node D [is read by its own function at](#own_read) a node E;
  - [`surely`](#surely)(D, X);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - I < J;
  - S [runs within the step](js-structure.rofl.md#step_in) E.

`write_misses`(W, E) if all of:
  - [`overwrites`](#overwrites)(D, X, E, something, something, something);
  - a node D [is written by its own function at](#own_write) a node W;
  - W differs from X;
  - unless [`inside`](#inside)(X, W);
  - unless [`write_between`](#write_between)(W, X, E).

<a id="write_between"></a>`write_between`(W, X, E) either:

1. if all of:
   - [`overwrites`](#overwrites)(D, X, E, B, I, J);
   - a node D [is written by its own function at](#own_write) a node W;
   - a step S [runs within the step](js-structure.rofl.md#step_in) W;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index K S;
   - I < K;
   - K <= J;
2. if all of:
   - [`overwrites`](#overwrites)(D, X, E, B, I, J);
   - a node D [is written by its own function at](#own_write) a node W;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index K W;
   - I < K;
   - K <= J.

> `for (j = 0; j < n; j++)`: the first part runs once, whatever else the loop holds comes round to every read in it

`write_between`(W, X, E) if all of:
  - [`overwrites`](#overwrites)(D, X, E, L, something, something);
  - [`repeats`](#repeats)(L, something);
  - a node D [is written by its own function at](#own_write) a node W;
  - [`inside`](#inside)(L, W).

> (c) what a parameter came with, read in a function inside: `cb = once(cb); return () => cb()` never calls the cb that was
> handed in. The write is a step I of a block, the read in a function a later step of it makes; a declaration is made before the
> block runs, so it counts wherever it stands, unless a step up to I names one

`write_misses`(P, E) either:

1. if all of:
   - [`anew`](js-concurrency.rofl.md#anew)(P, B, I) in the flow;
   - [`inner_read`](#inner_read)(P, E);
   - [`nth`](#nth)(B, J, S);
   - J > I;
   - [`inside`](#inside)(S, E);
   - unless [`decl`](#decl)(S, `function`);
2. if all of:
   - [`anew`](js-concurrency.rofl.md#anew)(P, B, I) in the flow;
   - [`inner_read`](#inner_read)(P, E);
   - [`nth`](#nth)(B, something, S);
   - [`inside`](#inside)(S, E);
   - [`decl`](#decl)(S, `function`);
   - unless [`run_early`](#run_early)(B, I).

`anew`(P, B, I), in the flow if all of:
  - [`surely`](#surely)(P, X);
  - X differs from P;
  - [`is_param`](#is_param)(P);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
  - unless [`may_keep`](#may_keep)(P).

> and so of a variable of the function, the write a step of its body: `let go = a; go = wrap(go); go = (x) => ..; return () => go()`

`anew`(D, B, I), in the flow if all of:
  - [`surely`](#surely)(D, X);
  - X differs from D;
  - [`bhome`](#bhome)(D, F);
  - [`body`](#body)(F, B);
  - [`nth`](#nth)(B, I, X);
  - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
  - unless [`is_param`](#is_param)(D);
  - unless [`may_keep`](#may_keep)(D).

`write_misses`(W, E) if all of:
  - [`old_write`](#old_write)(W, D, B, I);
  - [`inner_read`](#inner_read)(D, E);
  - [`nth`](#nth)(B, J, S);
  - J > I;
  - [`inside`](#inside)(S, E);
  - unless [`decl`](#decl)(S, `function`).

<a id="old_write"></a>`old_write`(W, D, B, I) either:

1. if all of:
   - [`anew`](js-concurrency.rofl.md#anew)(D, B, I) in the flow;
   - a node D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - [`nth`](#nth)(B, K, W);
   - K < I;
2. if all of:
   - [`anew`](js-concurrency.rofl.md#anew)(D, B, I) in the flow;
   - a node D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - [`nth`](#nth)(B, K, S);
   - K < I;
   - [`inside`](#inside)(S, W).

> `inst ??= {}`: what came in may be there still

<a id="may_keep"></a>`may_keep`(P) if a node P [is written at](#write_of) a node X and [`logical`](#logical)(X, something, something, something).

<a id="inner_read"></a>`inner_read`(P, E) if all of:
  - a node P [is read at](#read_of) a node E;
  - [`bhome`](#bhome)(P, F);
  - E [stands in the function](#home_of) G;
  - G differs from F.

<a id="run_early"></a>`run_early`(B, I) if all of:
  - [`anew`](js-concurrency.rofl.md#anew)(something, B, I) in the flow;
  - [`nth`](#nth)(B, K, T);
  - K <= I;
  - [`inside`](#inside)(T, N);
  - N [sees the declaration](#sees_decl) G;
  - [`decl`](#decl)(G, `function`);
  - [`nth`](#nth)(B, something, G);
  - unless [`decl`](#decl)(T, `function`).

> (a') a write inside a function made after the read: a function expression, an arrow, a method exists only once the
> line that makes it ran, so what it writes cannot reach a read on an earlier line (no loop of the binding's function
> holding both); a function declaration is made before its body runs and is not cut so

<a id="closure_write"></a>`closure_write`(D, W, X) either:

1. if all of:
   - a node D [is written at](#write_of) a node W;
   - [`bhome`](#bhome)(D, F);
   - [`inside`](#inside)(X, W);
   - X is a [function](js-callgraph.rofl.md#fn_node);
   - X [stands in the function](#home_of) F;
   - unless [`decl`](#decl)(X, `function`);
2. if all of:
   - a node D [is written at](#write_of) a node W;
   - [`inside`](#inside)(X, W);
   - X is a [function](js-callgraph.rofl.md#fn_node);
   - unless [`bhome`](#bhome)(D, something);
   - unless X [stands in the function](#home_of) some function;
   - unless [`decl`](#decl)(X, `function`).

`write_misses`(W, E) if all of:
  - [`closure_write`](#closure_write)(D, W, X);
  - a node D [is read by its own function at](#own_read) a node E;
  - [`at`](#at)(X, something, LX);
  - [`at`](#at)(E, something, LE);
  - LX > LE;
  - unless [`closure_loop`](#closure_loop)(X, E).

<a id="closure_loop"></a>`closure_loop`(X, E) if all of:
  - [`closure_write`](#closure_write)(D, something, X);
  - a node D [is read by its own function at](#own_read) a node E;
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
  - [`gives`](js-walk-effects.rofl.md#gives)(X, R) in the value;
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
   - a node D [is read by its own function at](#own_read) a node E;
   - [`inside`](#inside)(H, E);
   - [`executes_if`](#executes_if)(H, B, `thrown`);
   - [`tries`](#tries)(T, B);
   - N is `handler`;
2. if all of:
   - a node D [is read by its own function at](#own_read) a node E;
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
   - a node D [is written by its own function at](#own_write) a node W;
   - unless [`inside`](#inside)(T, W);
2. if all of:
   - [`caught_read`](#caught_read)(D, E, T, B, `handler`);
   - a node D [is written by its own function at](#own_write) a node W;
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
   - a node D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - a step S [runs within the step](js-structure.rofl.md#step_in) W;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I S;
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K;
   - unless [`jumps_between`](#jumps_between)(B, I, K);
   - unless [`tried`](#tried)(W);
2. if all of:
   - a node D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I W;
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K;
   - unless [`jumps_between`](#jumps_between)(B, I, K);
   - unless [`tried`](#tried)(W).

<a id="jumps_between"></a>`jumps_between`(B, I, K) if all of:
  - [`returning_list`](#returning_list)(B, I, K);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index M a step S;
  - I < M;
  - M < K;
  - [`inside`](#inside)(S, X);
  - [`exits`](#exits)(X, How);
  - How differs from `return`;
  - How differs from `throw`.

<a id="returning_list"></a>`returning_list`(B, I, K) either:

1. if all of:
   - a node D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - a step S [runs within the step](js-structure.rofl.md#step_in) W;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I S;
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K;
2. if all of:
   - a node D [is written by its own function at](#own_write) a node W;
   - W differs from D;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I W;
   - [`nth`](#nth)(B, K, R);
   - [`exits`](#exits)(R, `return`);
   - I < K.

<a id="tried"></a>`tried`(W) either:

1. if all of:
   - some node [is written by its own function at](#own_write) a node W;
   - [`inside`](#inside)(Blk, W);
   - [`tries`](#tries)(something, Blk);
2. if all of:
   - some node [is written by its own function at](#own_write) a node W;
   - [`inside`](#inside)(Blk, W);
   - [`finalizes`](#finalizes)(something, Blk).

`write_misses`(W, E) if all of:
  - [`returns_after`](#returns_after)(W, B, I, K);
  - a node D [is written by its own function at](#own_write) a node W;
  - D [is read by its own function at](#own_read) a node E;
  - unless [`ret_reach`](#ret_reach)(W, E).

<a id="ret_reach"></a>`ret_reach`(W, E) if all of:
  - [`returns_after`](#returns_after)(W, B, I, K);
  - a node D [is written by its own function at](#own_write) a node W;
  - D [is read by its own function at](#own_read) a node E;
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - I <= J;
  - J <= K;
  - S [runs within the step](js-structure.rofl.md#step_in) E.

> `x ||= v`, `x &&= v`, `x ??= v` write v, or keep the old value where the operator passes over it: the old values it
> keeps are those of its target, filtered as the operator filters its left

<a id="lkeeps"></a>`lkeeps`(X, VK, V) either:

1. if all of:
   - [`logical`](#logical)(X, something, L, something);
   - [`assign`](#assign)(X, L, something);
   - a node L [may be](js-api-effects.rofl.md#may_be) as VK V;
   - VK differs from `lit`;
2. if all of:
   - [`logical`](#logical)(X, "||", L, something);
   - [`assign`](#assign)(X, L, something);
   - a node L [may be](js-api-effects.rofl.md#may_be) as `lit` V;
   - VK is `lit`;
   - unless [`falsy_lit`](#falsy_lit)(V);
3. if all of:
   - [`logical`](#logical)(X, "&&", L, something);
   - [`assign`](#assign)(X, L, something);
   - a node L [may be](js-api-effects.rofl.md#may_be) as `lit` V;
   - [`falsy_lit`](#falsy_lit)(V);
   - VK is `lit`;
4. if all of:
   - [`logical`](#logical)(X, "??", L, something);
   - [`assign`](#assign)(X, L, something);
   - a node L [may be](js-api-effects.rofl.md#may_be) as `lit` V;
   - V differs from `null`;
   - V differs from `undefined`;
   - VK is `lit`.

A node E may be as VK V either:

1. if all of:
   - [`lkeeps`](#lkeeps)(X, VK, V);
   - X [is written into](#assign_binder) a node D;
   - D [is read by its name](#binder_read) some name in some file at E;
   - unless [`write_misses`](#write_misses)(X, E);
2. if all of:
   - [`lkeeps`](#lkeeps)(X, VK, V);
   - X [is written into a parameter of](#assign_param) F;
   - X [is written by](#assigned) some target and Name value some node in some file;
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

1. if a node N [reads a key of](js-structure.rofl.md#object_of) some node and N [names the key](js-structure.rofl.md#prop_name) of some node Key;
2. if all of:
   - a node N [has the computed key](#computed_key) P;
   - [`literal`](#literal)(P, Key);
   - `int` is type_of(Key);
3. if all of:
   - a node N [has the computed key](#computed_key) P;
   - [`literal`](#literal)(P, Key);
   - `string` is type_of(Key);
   - unless [`key_index`](js-structure.rofl.md#key_index)(Key, something);
4. if all of:
   - a node N [has the computed key](#computed_key) P;
   - [`literal`](#literal)(P, S);
   - [`key_index`](js-structure.rofl.md#key_index)(S, Key);
5. if all of:
   - a node N [has the computed key](#computed_key) P;
   - [`literal`](#literal)(P, X);
   - [`key_word`](js-structure.rofl.md#key_word)(X, Key);
6. if a node N [has the computed key](#computed_key) P and [`neg_key`](#neg_key)(P, Key).

> `o[-1]` is the key -1, and `o[-0]` the key 0

<a id="neg_key"></a>`neg_key`(P, V) if [`unary`](#unary)(P, "-", X), [`literal`](#literal)(X, U), `int` is type_of(U), and V is 0 - U.

<a id="mx_held"></a>`mx_held`(D, Obj) either:

1. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - Obj [is an object literal](#obj_lit);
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
   - D [is read by its name](#binder_read) some name in some file at a node E;
   - unless D [binds the pattern](#declarator_id) E or some node [reads a key of](js-structure.rofl.md#object_of) E;
4. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - D [is read by its name](#binder_read) some name in some file at a node E;
   - a node M [reads a key of](js-structure.rofl.md#object_of) E;
   - [`callee`](js-jsx.rofl.md#callee)(something, M) in the value;
5. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`has`](js-jsx.rofl.md#has)(Obj, Q) in the value;
   - [`getter`](js-named-calls.rofl.md#getter)(Q, Q) in the value;
6. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`has`](js-jsx.rofl.md#has)(Obj, Q) in the value;
   - [`setter`](js-text.rofl.md#setter)(Q, Q) in the value;
7. if all of:
   - D [binds](#binder) some name to a node Obj in some file;
   - [`has`](js-jsx.rofl.md#has)(Obj, Q) in the value;
   - a node Q [spells](js-structure.rofl.md#key_name) "__proto__".

> a read of o.k and a write of o.k in o's own function

In the flow:

<a id="mx_read"></a>`mx_read`(N, D, Key) if all of:
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - a node D [is read by its name](#binder_read) some name in some file at O;
  - [`mx_held`](#mx_held)(D, something);
  - [`mx_key`](#mx_key)(N, Key);
  - [`bhome_any`](#bhome_any)(D, F);
  - N [stands in the function](#home_of) F;
  - unless [`written_target`](#written_target)(N).

<a id="mx_write"></a>`mx_write`(X, D, Key, V) if all of:
  - [`assign`](#assign)(X, L, V);
  - [`gives`](js-walk-effects.rofl.md#gives)(X, V) in the value;
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - a node D [is read by its name](#binder_read) some name in some file at O;
  - [`mx_held`](#mx_held)(D, something);
  - [`mx_key`](#mx_key)(L, Key);
  - [`bhome_any`](#bhome_any)(D, F);
  - a node X [stands in the function](#home_of) F.

<a id="bhome_any"></a>`bhome_any`(D, F) if [`mx_held`](#mx_held)(D, something) and a node D [stands in the function](#home_of) F.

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
  - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - I < J;
  - S [runs within the step](js-structure.rofl.md#step_in) N.

> a plain write at a key named as written (`o.k`, `o['1']`), or its `delete`; after a write the member is set

<a id="mx_sure"></a>`mx_sure`(X, D, Key) either:

1. if [`mx_write`](#mx_write)(X, D, Key, something);
2. if all of:
   - [`un_op`](#un_op)(X, "delete", L);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node O;
   - D [is read by its name](#binder_read) some name in some file at O;
   - [`mx_held`](#mx_held)(D, something);
   - [`mx_key`](#mx_key)(L, Key);
   - [`bhome_any`](#bhome_any)(D, F);
   - X [stands in the function](#home_of) F.

<a id="mx_set"></a>`mx_set`(N) if [`mx_over`](#mx_over)(something, something, X, N, something, something, something) and [`mx_write`](#mx_write)(X, something, something, something).

A node may be as `lit` `undefined` if [`mx_over`](#mx_over)(something, something, X, it, something, something, something) and [`un_op`](#un_op)(X, "delete", something).

`mem_misses`(V, N) either:

1. if all of:
   - [`mx_over`](#mx_over)(D, Key, something, N, something, something, something);
   - [`mx_held`](#mx_held)(D, Obj);
   - a node Obj [has the property](#obj_prop) P holding a node V;
   - P [spells](js-structure.rofl.md#key_name) Key;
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
  - a step S [runs within the step](js-structure.rofl.md#step_in) W;
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index K S;
  - I < K;
  - K <= J.

> A NAME `with` OR A DIRECT `eval` MAY WRITE: a read inside `with (o)` may be a member of o, and a binding whose
> region holds an `eval(...)` may be written by the string it runs. Neither is followed: the read is open.

In the code:

<a id="in_with"></a>`in_with`(E) if [`rebinds`](#rebinds)(S, something) and [`inside`](#inside)(S, E).

In the flow:

A node may be as `open` `open` if [`in_with`](#in_with)(it) and it [reads](#ident_in) some name in some file.

<a id="evals_in"></a>`evals_in`(R) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [refers to the free](#free_global) "eval" in some file;
  - [`inside`](#inside)(R, C).

A node E may be as X Y either:

1. if all of:
   - [the region](#binder_region) of a node D is a node R;
   - [`evals_in`](#evals_in)(R);
   - D [is read by its name](#binder_read) some name in some file at E;
   - X is `open`;
   - Y is `open`;
2. if all of:
   - a node N [refers to the free](#free_global) "eval" in File;
   - [`callee`](js-jsx.rofl.md#callee)(something, N) in the value;
   - a node D [introduces](#binds_name) some name in File;
   - D [is at the top](#binder_at_top);
   - D [is read by its name](#binder_read) some name in File at E;
   - X is `open`;
   - Y is `open`.

> A LOOP HEAD THAT TAKES A PATTERN APART ONTO NAMES ALREADY DECLARED, `for ([k, v] of xs)`: each name is written
> each turn with what the model does not follow (open), or its default

In the code:

<a id="head_pat"></a>`head_pat`(R) either:

1. if all of:
   - [`iterates`](#iterates)(S, R, something);
   - a node S [is a for of](js-structure.rofl.md#for_of);
   - a pattern R [places](#pat_place) some target;
2. if [`enumerates`](#enumerates)(something, R, something) and a pattern R [places](#pat_place) some target.

In the flow:

<a id="head_pat_name"></a>`head_pat_name`(L) either:

1. if all of:
   - [`head_pat`](#head_pat)(R);
   - a node R [holds in its pattern](#pat_in) some pattern and L;
   - [`ref`](#ref)(L, something);
2. if all of:
   - [`head_pat`](#head_pat)(R);
   - a node R [holds in its pattern](#pat_in) some pattern and W;
   - [`assign`](#assign)(W, L, something);
   - [`ref`](#ref)(L, something).

A node may be as `open` `open` if all of:
  - [`head_pat_name`](#head_pat_name)(L);
  - a node L [sees](#sees_binder) a node D;
  - D [is read by its name](#binder_read) some name in some file at it.

`from_value`(U, Init) if all of:
  - [`head_pat_name`](#head_pat_name)(L);
  - [`assign`](#assign)(something, L, Init);
  - a node L [sees](#sees_binder) a node D;
  - D [is read by its name](#binder_read) some name in some file at a node U.

> `arguments[i] = v` in a sloppy function writes the parameter at i, and so may anything `arguments` is handed to:
> unless every use of `arguments` is a member read (`arguments.length`, `arguments[i]`), the reads are open there

<a id="arguments_written"></a>`arguments_written`(F) if a node E [finds its name in](#name_scope) "arguments" in some file F, unless [`args_member_read`](#args_member_read)(E).

<a id="args_member_read"></a>`args_member_read`(E) if all of:
  - a node E [finds its name in](#name_scope) "arguments" in some file some scope;
  - a node M [reads a key of](js-structure.rofl.md#object_of) E;
  - unless [`written_target`](#written_target)(M);
  - unless [`compound_write`](js-structure.rofl.md#compound_write)(something, M);
  - unless [`open_write`](js-structure.rofl.md#open_write)(something, M).

A node may be as `open` `open` if all of:
  - [`arguments_written`](#arguments_written)(F);
  - F [takes](#param_of) Name at some index;
  - F [uses](#param_use) Name at it.

> A LOOP HEAD THAT NAMES A BINDING ALREADY DECLARED, `for (p of xs)`, `for (k in o)`, writes it each turn: the reads
> of that binding take the elements, or the keys, and what the model does not keep of them is open.

<a id="head_writes"></a>`head_writes`(S, T, D, X) either:

1. if all of:
   - [`iterates`](#iterates)(S, T, X);
   - a node S [is a for of](js-structure.rofl.md#for_of);
   - [`ref`](#ref)(T, something);
   - a node T [sees](#sees_binder) D;
2. if all of:
   - [`enumerates`](#enumerates)(S, T, X);
   - [`ref`](#ref)(T, something);
   - a node T [sees](#sees_binder) D.

`from_value`(U, E) if all of:
  - [`head_writes`](#head_writes)(S, T, D, X);
  - a node S [is a for of](js-structure.rofl.md#for_of);
  - a node X [has an element](#iter_elem) E;
  - a node D [is read by its name](#binder_read) some name in some file at a node U.

A node U may be as N a key K either:

1. if all of:
   - [`head_writes`](#head_writes)(S, T, D, X);
   - [`enumerates`](#enumerates)(S, something, something);
   - a node X [holds the node](#node_of) O;
   - [the member](#member_value) K of O holds some node;
   - `string` is type_of(K);
   - a node D [is read by its name](#binder_read) some name in some file at U;
   - N is `lit`;
2. if all of:
   - [`head_writes`](#head_writes)(something, something, D, X);
   - [`opaque`](#opaque)(X);
   - a node D [is read by its name](#binder_read) some name in some file at U;
   - N is `open`;
   - K is `open`;
3. if all of:
   - [`head_writes`](#head_writes)(something, something, D, X);
   - [`has_open`](#has_open)(X);
   - a node D [is read by its name](#binder_read) some name in some file at U;
   - N is `open`;
   - K is `open`.

> A TARGET NO DECLARATOR OR PARAMETER OWNS — a function or class name, a
> catch parameter, an import, an implicit global — is still a name found by
> the same lookup: it reaches the reads that find the scope it finds, or, at
> the top of the file, the reads at the top. `assign_unscoped` is the queue.

<a id="assign_unscoped"></a>X has no decided target if X [is written by](#assigned) some target and some name value some node in some file, unless X [has a decided target](#assign_decided).

<a id="assign_reaches_unscoped"></a>A node E may hold by name alone what node a Src Src either:

1. if all of:
   - X [has no decided target](#assign_unscoped);
   - X [is written by](#assigned) a target L and Name value Src in File;
   - L [finds its name in](#name_scope) Name in File S;
   - E [finds its name in](#name_scope) Name in File S;
2. if all of:
   - X [has no decided target](#assign_unscoped);
   - X [is written by](#assigned) a target L and Name value Src in File;
   - L [is read at the top of](#top_read) Name and File;
   - E [is read at the top of](#top_read) Name and File.

`from_value`(E, Src) if a node E [may hold by name alone](#assign_reaches_unscoped) what node a Src Src.

> A parenthesis, a TS cast, a non-null assertion, `satisfies` and an instantiation
> change nothing about the value (`passes`); the call graph lists them as shapes and
> this layer does not.

`from_value`(E, X) if [`passes`](js-fields.rofl.md#passes)(E, X) in the value.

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
4. if E [is an object literal](#obj_lit) and N is `object`;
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
2. if E [holds the node](#node_of) N and [`kind_proto`](#kind_proto)(N, P).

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
   - [`callee`](js-jsx.rofl.md#callee)(C, G) in the value;
   - a node G [refers to the free](#free_global) "Promise" in some file;
   - Y is `promise`;
4. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) a node G;
   - G [refers to the free](#free_global) "Promise" in some file;
   - Y is `promise`;
5. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
   - [the prototype](#prototype_of) of O is `promise`;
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

<a id="pat_in"></a>A node R holds in its pattern N and T either:

1. if some declarator [binds the pattern](#declarator_id) R, [`pat_step`](#pat_step)(R, T), and N is R;
2. if all of:
   - [`param`](js-named-calls.rofl.md#param)(something, something, R) in the value;
   - [`pat_step`](#pat_step)(R, T);
   - N is R;
3. if [`decl`](#decl)(R, `catch`), [`pat_step`](#pat_step)(R, T), and N is R;
4. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the some value;
   - [`pat_step`](#pat_step)(R, T);
   - N is R;
5. if [`head_pat`](#head_pat)(R), [`pat_step`](#pat_step)(R, T), and N is R;
6. if R [holds in its pattern](#pat_in) some pattern and N, and [`pat_step`](#pat_step)(N, T).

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

A node R may be as E N either:

1. if all of:
   - D [binds the pattern](#declarator_id) R;
   - R [holds in its pattern](#pat_in) some pattern and some target;
   - D [takes its value from](#decl_value) a node Init;
   - [`own_node`](#own_node)(Init, N);
   - E is `node`;
2. if all of:
   - D [binds the pattern](#declarator_id) R;
   - R [holds in its pattern](#pat_in) some pattern and some target;
   - D [takes its value from](#decl_value) a node Init;
   - Init [may be](js-api-effects.rofl.md#may_be) as `input` N;
   - E is `input`;
3. if all of:
   - [`input_param`](#input_param)(N, F, I);
   - [`param`](js-named-calls.rofl.md#param)(F, I, R) in the value;
   - R [holds in its pattern](#pat_in) some pattern and some target;
   - E is `input`;
4. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the Src;
   - [`own_node`](#own_node)(Src, N);
   - E is `node`;
5. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the Src;
   - Src [may be](js-api-effects.rofl.md#may_be) as `input` N;
   - E is `input`.

<a id="pat_arr"></a>`pat_arr`(T, I, X) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - some node [holds in its pattern](#pat_in) P and T;
  - [`bare_data`](#bare_data)(P, X).

> an array a call hands out is read through the call's label, its inputs mapped to the call's arguments

<a id="key_wanted"></a>`key_wanted`(P, I) if all of:
  - [`pattern_elem`](#pattern_elem)(P, I, T);
  - some node [holds in its pattern](#pat_in) P and T;
  - P [may be](js-api-effects.rofl.md#may_be) as `inst` via(something, something).

A node T may be as VK X either:

1. if all of:
   - [`pattern_elem`](#pattern_elem)(P, I, T);
   - some node [holds in its pattern](#pat_in) P and T;
   - [`key_on`](#key_on)(P, I, VK, X);
2. if all of:
   - [`pat_arr`](#pat_arr)(T, I, Y);
   - a node Y [has the element](#array_elem) at an index I a node V;
   - [`own_node`](#own_node)(V, X);
   - VK is `node`;
3. if all of:
   - [`pat_arr`](#pat_arr)(T, I, Y);
   - a node Y [has the element](#array_elem) at an index I a node V;
   - V [may be](js-api-effects.rofl.md#may_be) as `input` X;
   - VK is `input`;
4. if all of:
   - [`pat_arr`](#pat_arr)(T, I, Y);
   - a node Y [has the element](#array_elem) at an index I a node V;
   - V [may be](js-api-effects.rofl.md#may_be) as `lit` X;
   - VK is `lit`;
5. if [`pat_arr`](#pat_arr)(T, something, Y) and [`elem_value`](#elem_value)(Y, VK, X).

> an array pattern over what is not an array literal walks an iterator (a generator, a Set, a string) the model does
> not follow, and a computed key names a member it may not know: such targets are open

A node T may be as N E either:

1. if all of:
   - [`pattern_elem`](#pattern_elem)(P, something, T);
   - a node R [holds in its pattern](#pat_in) some pattern and T;
   - [`pat_src`](#pat_src)(R, Src);
   - N is `open`;
   - E is `open`;
   - unless [`array`](#array)(Src);
2. if [`pat_computed`](#pat_computed)(something, T, something), N is `open`, and E is `open`.

> the default of a target is a conditional source of it

`from_value`(T, Init) if some node [holds in its pattern](#pat_in) some pattern and T, and [`assign`](#assign)(something, T, Init).

> a name a declarator's pattern binds, and the target that binds it

In the code:

<a id="pat_local"></a>D binds in its pattern Local at a node T in File if all of:
  - D [binds the pattern](#declarator_id) R;
  - R [holds in its pattern](#pat_in) some pattern and T;
  - [`binds`](js-walk.rofl.md#binds)(T, Local) in the value;
  - [`at`](#at)(D, File, something).

D is scoped in File if D [binds in its pattern](#pat_local) some name at some node in File.

> a name the left of `=` writes through its pattern is assigned the target, as `p = o.p` assigns `o.p`

A target is written by it and Name value it in File if all of:
  - some assignment [takes apart on the left](#assign_pat) R the some value;
  - R [holds in its pattern](#pat_in) some pattern and it;
  - [`ref`](#ref)(it, Name);
  - [`at`](#at)(it, File, something).

> `[p = d] = o`: the name inside a default is assigned the element, or the default where the element is undefined

A node is written by a target L and Name value it in File if all of:
  - some assignment [takes apart on the left](#assign_pat) R the some value;
  - R [holds in its pattern](#pat_in) some pattern and it;
  - [`assign`](#assign)(it, L, something);
  - [`ref`](#ref)(L, Name);
  - [`at`](#at)(it, File, something).

In the flow:

`from_value`(W, Init) either:

1. if all of:
   - some assignment [takes apart on the left](#assign_pat) R the some value;
   - R [holds in its pattern](#pat_in) some pattern and W;
   - [`assign`](#assign)(W, L, Init);
   - [`ref`](#ref)(L, something);
2. if a node D [binds in its pattern](#pat_local) Local at Init in File and D [is read by its name](#binder_read) Local in File at a node W.

> What a declarator's pattern takes apart: its initialiser, or at the head of
> a for-of each element the loop walks (section 14).

<a id="decl_value"></a>D takes its value from a node X if D [is a variable](#var_decl) and [`assign`](#assign)(D, something, X).

In the code:

<a id="destructures_at"></a>D destructures Local at Index in File if all of:
  - D [binds the pattern](#declarator_id) R;
  - [`pattern_elem`](#pattern_elem)(R, Index, T);
  - [`binds`](js-walk.rofl.md#binds)(T, Local) in the value;
  - [`at`](#at)(D, File, something).

In the flow:

<a id="array_elem"></a>A node has the element at an index I a node E if all of:
  - [`array`](#array)(it);
  - [`nth`](#nth)(it, I, E);
  - [`parent`](#parent)(it, E);
  - unless [`past_spread`](#past_spread)(it, I).

> after a spread the place of an element is not known: it is somewhere in the list

In the code:

<a id="past_spread"></a>`past_spread`(X, I) if all of:
  - [`array`](#array)(X);
  - [`spread_elems`](#spread_elems)(X, J, something);
  - [`nth`](#nth)(X, I, something);
  - J < I.

In the flow:

<a id="after_spread"></a>An invocation is past a spread at an index E if all of:
  - [`past_spread`](#past_spread)(it, I);
  - [`nth`](#nth)(it, I, E);
  - [`parent`](#parent)(it, E);
  - unless [`spread_elems`](#spread_elems)(it, I, something).

<a id="elem_somewhere"></a>`elem_somewhere`(X, E) if an invocation X [is past a spread](#after_spread) at an index E.

A node has the element at an index I a node X if [`spread_elems`](#spread_elems)(it, I, X).

> the element of the array an expression holds, read where a rule asks: both readers know the expression

`elem_at` of X, I and E is read through its rules and never stored.

<a id="elem_at"></a>The element I of a node X is a node E if X [holds the data](#data_of) Y and Y [has the element](#array_elem) at I E.

> `list[0]`: a read by an index the layer knows is the element at that index

`from_value`(N, E) either:

1. if all of:
   - [`member_cp`](#member_cp)(N, X, I);
   - a node X [has the element](#array_elem) at an index I a node E;
   - unless [`mem_misses`](#mem_misses)(E, N);
   - unless [`reordered`](#reordered)(X);
2. if all of:
   - [`member_cp`](#member_cp)(N, X, I);
   - `int` is type_of(I);
   - [`reordered`](#reordered)(X);
   - [`elem_any`](#elem_any)(X, E).

`elem_somewhere`(Y, E) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "splice";
  - X [holds the data](#data_of) Y;
  - [`reordered`](#reordered)(Y);
  - C [passes](#arg_at) a node E at an index I;
  - I > 1.

> `const xs = [..]; xs.sort()`: its places are no longer those it was written with

In the code:

<a id="reordered"></a>`reordered`(X) if all of:
  - D [is a variable](#var_decl);
  - [`assign`](#assign)(D, something, X);
  - [`array`](#array)(X);
  - a node O [sees](#sees_binder) D;
  - some node [names the key](js-structure.rofl.md#prop_name) of O a key K;
  - [`reorders`](#reorders)(K).

`reorders` includes "sort", "reverse", "splice", "shift", "unshift", "copyWithin".

Declared as facts:

- <a id="reorders"></a>`reorders` — rows in this file

> WHAT A HOST MEMBER RETURNS OF ITS RECEIVER (domains/cs/software/code/js/facts/js-host.rofl `host_returns`): one of its
> elements (`find`, `at`, `pop`), or a new array of them whose places the layer does not keep (`filter`, `slice`,
> `concat`, `Array.from`, `[...xs]`), or of an object's values or keys (`Object.values`, `Object.keys`). An
> element of such an array is read at any index, walked by for-of, handed to a callback.

In the flow:

<a id="host_call_on"></a>`host_call_on`(C, O, Key, R) either:

1. if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key and [the callee](js-callgraph.rofl.md#callee_of) of C [reads a key of](js-structure.rofl.md#object_of) a node R;
2. if all of:
   - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
   - M [reads a key of](js-structure.rofl.md#object_of) a node G;
   - G [refers to the free](#free_global) O in some file;
   - O [is a global](#lib_global) since some release with some form;
   - M [selects](#selects) Key;
   - C [passes](#arg_at) a node R at 0.

<a id="host_src"></a>`host_src`(C, What, R) if all of:
  - [`host_call_on`](#host_call_on)(C, O, Key, R);
  - [`host_returns`](#host_returns)(O, Key, What);
  - unless [`from_mapped`](#from_mapped)(C).

> `Array.from(xs, f)` is a list of what f gives back

`host_src`(C, `results`, R) if [`host_call_on`](#host_call_on)(C, "Array", "from", R) and [`from_mapped`](#from_mapped)(C).

In the code:

<a id="from_mapped"></a>`from_mapped`(C) if all of:
  - a node N [names the key](js-structure.rofl.md#prop_name) of a node O "from";
  - O [refers to the free](#free_global) "Array" in some file;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - an invocation C [is given](js-structure.rofl.md#argument_at) at 1 some node.

In the flow:

<a id="elem_any"></a>`elem_any`(X, E) either:

1. if a node X [has the element](#array_elem) at some index a node E;
2. if [`elem_somewhere`](#elem_somewhere)(X, E).

<a id="host_on"></a>`host_on`(C, What, X) if [`host_src`](#host_src)(C, What, R) and a node R [holds the data](#data_of) X.

A node C may be as VK V either:

1. if [`host_on`](#host_on)(C, `element`, X) and [`any_value`](#any_value)(X, VK, V);
2. if [`host_src`](#host_src)(C, `element`, something), VK is `lit`, and V is `undefined`;
3. if all of:
   - [`host_src`](#host_src)(C, What, something);
   - [`host_makes_array`](#host_makes_array)(What);
   - VK is `node`;
   - V is C.

`elem_somewhere`(C, E) either:

1. if [`host_src`](#host_src)(C, `elements`, R) and a node R [has an element](#iter_elem) E;
2. if [`concat_of`](#concat_of)(C, X) and [`elem_any`](#elem_any)(X, E).

<a id="concat_of"></a>`concat_of`(C, Y) if all of:
  - [`host_src`](#host_src)(C, `elements`, something);
  - [`host_call_on`](#host_call_on)(C, `array`, "concat", something);
  - an invocation C [passes](#arg_at) a node X at some index;
  - X [holds the node](#node_of) Y.

`elem_somewhere`(C, V) if [`host_on`](#host_on)(C, `values`, O) and [the member](#member_value) some key of a node O holds a node V.

<a id="lit_somewhere"></a>`lit_somewhere`(C, Key) if [`host_on`](#host_on)(C, `keys`, O) and [the member](#member_value) Key of a node O holds some node.

> `Object.entries(o)`: each entry a pair `[Key, value]` of its own, `entry(C, Key)`

<a id="entry_of"></a>`entry_of`(C, Key, V) if [`host_on`](#host_on)(C, `entries`, O) and [the member](#member_value) Key of a node O holds a node V.

`elem_somewhere`(C, entry(C, Key)) if [`entry_of`](#entry_of)(C, Key, something).

Entry(C, Key) may be as `node` entry(C, Key) if [`entry_of`](#entry_of)(C, Key, something).

A node N has the element at an index E a node X either:

1. if all of:
   - [`entry_of`](#entry_of)(C, Key, something);
   - N is entry(C, Key);
   - E is 0;
   - X is entry_key(C, Key);
2. if [`entry_of`](#entry_of)(C, Key, X), N is entry(C, Key), and E is 1.

Entry_key(C, Key) may be as `lit` Key if [`entry_of`](#entry_of)(C, Key, something).

`elem_somewhere`(Y, E) if [`spread_elems`](#spread_elems)(Y, something, X) and a node X [has an element](#iter_elem) E.

> AN OBJECT COPIED ENTRY BY ENTRY: `for (const [k, v] of Object.entries(x)) o[k] = ...v...` and
> `Object.entries(x).forEach(([k, v]) => { o[k] = ...v... })` put x's value at each of x's keys on o, as `{ ...x }`
> does: the key and the value of one entry stay paired. Read as two names, each value landed at every key, and every
> caller's x on one o (vscode's deepClone: 57 K values on one settings object, 77 % of the labels' rows).

In the code:

<a id="entries_of_arg"></a>`entries_of_arg`(C, X) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C [names the key](js-structure.rofl.md#prop_name) of a node G "entries";
  - G [refers to the free](#free_global) "Object" in some file;
  - C [is given](js-structure.rofl.md#argument_at) at 0 a node X.

<a id="entries_walk"></a>`entries_walk`(W, P, X) either:

1. if all of:
   - [`entries_of_arg`](#entries_of_arg)(C, X);
   - [`iterates`](#iterates)(W, R, C);
   - a node W [is a for of](js-structure.rofl.md#for_of);
   - [`nth`](#nth)(R, something, D);
   - [`nth`](#nth)(D, something, P);
   - [`pattern_elem`](#pattern_elem)(P, 0, something);
2. if all of:
   - [`entries_of_arg`](#entries_of_arg)(C, X);
   - a node M [reads a key of](js-structure.rofl.md#object_of) a node C;
   - M [names the key](js-structure.rofl.md#prop_name) of C "forEach";
   - [the callee](js-callgraph.rofl.md#callee_of) of a call FE is M;
   - FE [is given](js-structure.rofl.md#argument_at) at 0 a node W;
   - [`param`](js-named-calls.rofl.md#param)(W, 0, P) in the value.

<a id="entry_names"></a>`entry_names`(W, K, V, X) if all of:
  - [`entries_walk`](#entries_walk)(W, P, X);
  - [`pattern_elem`](#pattern_elem)(P, 0, KT);
  - [`binds`](js-walk.rofl.md#binds)(KT, K) in the value;
  - [`pattern_elem`](#pattern_elem)(P, 1, VT);
  - [`binds`](js-walk.rofl.md#binds)(VT, V) in the value.

> (a for-of has no end of its own: its lines run from it to the end of the function it is in)

<a id="entry_lines"></a>`entry_lines`(W, File, L1, L2) either:

1. if [`entry_names`](#entry_names)(W, something, something, something) and [`span`](#span)(W, File, L1, something, L2);
2. if all of:
   - [`entry_names`](#entry_names)(W, something, something, something);
   - W [is a for of](js-structure.rofl.md#for_of);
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
  - a node L [has the computed key](#computed_key) KR.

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
  - LU <= R2;
  - unless [`entry_wrapped`](#entry_wrapped)(L).

> (`o[k] = operator(v)`, where operator gives back a function of its own: x has no such value)

<a id="entry_wrapped"></a>`entry_wrapped`(L) if all of:
  - [`entry_key_at`](#entry_key_at)(L, something, something, something);
  - [`assign`](#assign)(something, L, R);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call R is a node N;
  - [`sees_fn`](#sees_fn)(N, G);
  - G [returns](#returns) a [function](js-callgraph.rofl.md#fn_node) X.

<a id="sees_fn"></a>`sees_fn`(N, G) either:

1. if N [sees the declaration](#sees_decl) G and G is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - N [sees](#sees_binder) D;
   - [`decl`](#decl)(D, something);
   - [`assign`](#assign)(D, something, G);
   - G is a [function](js-callgraph.rofl.md#fn_node).

In the flow:

<a id="entry_copy"></a>`entry_copy`(O, Src) if [`entry_onto`](#entry_onto)(X, O) and a node X [holds the data](#data_of) Src.

<a id="entry_onto"></a>`entry_onto`(X, O) if all of:
  - [`entry_write`](#entry_write)(L, X);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - [`own_node`](#own_node)(Obj, O).

`mwrite`(O, Key, V) if [`entry_copy`](#entry_copy)(O, Src) and [the member](#member_value) Key of a node Src holds a node V.

A node may be as VK V if [`at_index`](#at_index)(it, X) and [`elem_value`](#elem_value)(X, VK, V).

> what any element of an array read by index may be, once for the array and not again for each read

<a id="elem_value"></a>`elem_value`(X, VK, V) if all of:
  - [`indexed`](#indexed)(X);
  - [`elem_somewhere`](#elem_somewhere)(X, E);
  - [`elem_says`](#elem_says)(E, VK, V).

<a id="indexed"></a>`indexed`(X) either:

1. if [`at_index`](#at_index)(something, X);
2. if [`pat_arr`](#pat_arr)(something, something, X).

<a id="any_value"></a>`any_value`(X, VK, V) if all of:
  - [`any_read`](#any_read)(X);
  - [`elem_any`](#elem_any)(X, E);
  - [`elem_says`](#elem_says)(E, VK, V).

> (what is an element of a list read so, or a key asked for, and what each may be: gone through once for the three)

<a id="elem_says"></a>`elem_says`(E, VK, V) if [`elem_asked`](#elem_asked)(E) and a node E [may be](js-api-effects.rofl.md#may_be) as VK V.

<a id="elem_asked"></a>`elem_asked`(E) either:

1. if [`indexed`](#indexed)(X) and [`elem_somewhere`](#elem_somewhere)(X, E);
2. if [`any_read`](#any_read)(X) and [`elem_any`](#elem_any)(X, E);
3. if [`key_at`](#key_at)(something, something, E).

<a id="any_read"></a>`any_read`(X) either:

1. if [`host_on`](#host_on)(something, `element`, X);
2. if [`open_key`](#open_key)(something, X).

A node may be as `lit` K if [`at_index`](#at_index)(it, X) and [`lit_somewhere`](#lit_somewhere)(X, K).

<a id="at_index"></a>`at_index`(N, X) if [`sel_int`](#sel_int)(N) and [`member_ob`](#member_ob)(N, X).

<a id="sel_int"></a>`sel_int`(N) if [`selects_c`](#selects_c)(N, I) and `int` is type_of(I).

> `Object.freeze(o)` is o; `Object.create(p)` reads p's members; `Object.fromEntries(pairs)` has them

`from_value`(C, R) if [`host_src`](#host_src)(C, `same`, R).

A node may be as `node` it if [`host_src`](#host_src)(it, What, something) and [`host_makes_object`](#host_makes_object)(What).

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

`elem_somewhere`(C, E) if all of:
  - [`host_src`](#host_src)(C, `results`, something);
  - [`host_result`](#host_result)(C, E);
  - unless [`flat_list`](#flat_list)(C, E).

> `xs.flatMap((x) => [a, b])` holds a and b, and not the list of them

In the code:

<a id="flat_list"></a>`flat_list`(C, E) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C [names the key](js-structure.rofl.md#prop_name) of some node "flatMap";
  - C [is given](js-structure.rofl.md#argument_at) at 0 a node F;
  - F [returns](#returns) a node E;
  - [`array`](#array)(E).

In the flow:

`elem_somewhere`(C, X) if [`flat_list`](#flat_list)(C, E) and [`elem_any`](#elem_any)(E, X).

> `Promise.allSettled(xs)`: an outcome per value, whose `value` is the value

`elem_somewhere`(C, outcome(C)) if [`host_src`](#host_src)(C, `outcomes`, something).

Outcome(C) may be as `node` outcome(C) if [`host_src`](#host_src)(C, `outcomes`, something).

The plain member "value" of outcome(C) is a node E if [`host_src`](#host_src)(C, `outcomes`, R) and a node R [has an element](#iter_elem) E.

> `new Promise(executor)` settles to what the executor hands its first parameter

<a id="settles_with"></a>`settles_with`(X, Y) if all of:
  - a call X [calls back](js-callgraph.rofl.md#calls_back) F `at_once_caught`;
  - F [takes](#param_of) Name at 0;
  - F [uses](#param_use) Name at a node U;
  - [`callee`](js-jsx.rofl.md#callee)(C, U) in the value;
  - an invocation C [passes](#arg_at) a node Y at 0.

`from_value`(X, Y) either:

1. if [`settles_with`](#settles_with)(X, Y);
2. if [`host_src`](#host_src)(X, `result`, something) and [`host_result`](#host_result)(X, Y).

<a id="member_value"></a>The member Key of a node C holds a node V either:

1. if [`host_on`](#host_on)(C, `inherits`, P) and [the member](#member_value) Key of a node P holds V;
2. if all of:
   - [`host_on`](#host_on)(C, `from_entries`, X);
   - [`elem_any`](#elem_any)(X, E);
   - a node E [holds the node](#node_of) Pair;
   - [`pair_kv`](#pair_kv)(Pair, Key, V).

> `[k, v]` with a literal k: the pair an entries list holds. Only an array an entries list holds is asked:
> any array's first element times its second is keys times values (`path.join(...paths)` over vscode, 2 M rows)

<a id="entry_pair"></a>`entry_pair`(Pair) either:

1. if all of:
   - [`host_on`](#host_on)(something, `from_entries`, X);
   - [`elem_any`](#elem_any)(X, E);
   - a node E [holds the data](#data_of) Pair;
2. if [`keyed_made_elem`](#keyed_made_elem)(E, something) and a node E [holds the node](#node_of) Pair.

<a id="pair_key"></a>`pair_key`(Pair, K) if all of:
  - [`entry_pair`](#entry_pair)(Pair);
  - a node Pair [has the element](#array_elem) at 0 a node KE;
  - KE [holds the literal](#lit_of) K.

<a id="pair_kv"></a>`pair_kv`(Pair, K, V) if [`pair_key`](#pair_key)(Pair, K) and a node Pair [has the element](#array_elem) at 1 a node V.

> `Object.defineProperty(o, k, { value: v })` puts v at k
> (the few calls' arguments first, each its own relation: a node_of read after them is a lookup by a key of a few,
> where one read first walked back from every new node_of row to find no call; vscode/src/vs/base 100 M steps)

<a id="define_on_arg"></a>`define_on_arg`(R, C) if [`host_call_on`](#host_call_on)(C, "Object", "defineProperty", R).

<a id="define_desc_arg"></a>`define_desc_arg`(D, C) if [`host_call_on`](#host_call_on)(C, "Object", "defineProperty", something) and an invocation C [passes](#arg_at) a node D at 2.

<a id="define_on"></a>`define_on`(C, O) if [`define_on_arg`](#define_on_arg)(R, C) and a node R [holds the data](#data_of) O.

<a id="define_desc"></a>`define_desc`(C, DO) if [`define_desc_arg`](#define_desc_arg)(D, C) and a node D [holds the data](#data_of) DO.

The member Key of a node O holds a node V if all of:
  - [`define_on`](#define_on)(C, O);
  - an invocation C [passes](#arg_at) a node K at 1;
  - K [holds the literal](#lit_of) Key;
  - [`define_desc`](#define_desc)(C, DO);
  - [the plain member](#member_plain) "value" of a node DO is V.

> what a host member puts into its receiver (`xs.push(x)`, `s.add(x)`), and what `new Set(xs)` is made with

`elem_somewhere`(Y, X) if [`puts_on`](#puts_on)(C, Y) and an invocation C [passes](#arg_at) a node X at some index.

<a id="puts_on"></a>`puts_on`(C, X) if all of:
  - [`host_call_on`](#host_call_on)(C, O, Key, R);
  - [`host_puts`](#host_puts)(O, Key);
  - a node R [holds the data](#data_of) X.

`elem_somewhere`(X, E) if [`set_from`](#set_from)(X, Arr) and [`elem_any`](#elem_any)(Arr, E).

<a id="set_from"></a>`set_from`(X, Arr) if all of:
  - an invocation X [is an instance](js-globals.rofl.md#es_instance) of "Set" from some release;
  - X [passes](#arg_at) a node Y at 0;
  - Y [holds the data](#data_of) Arr.

> `{ [k]: v }`: a computed key whose value is known

The member Key of a node O holds a node V if all of:
  - O [has the property](#obj_prop) P holding V;
  - [`key_expr`](#key_expr)(P, E);
  - a node E [holds the literal](#lit_of) Key;
  - `string` is type_of(Key).

A node may be as `node` N if all of:
  - a node D [takes its value from](#decl_value) a node Init;
  - [`bare_data`](#bare_data)(Init, X);
  - a node X [has the element](#array_elem) at Index a node V;
  - D [destructures](#destructures_at) Local at Index in File;
  - [`own_node`](#own_node)(V, N);
  - D [is read by its name](#binder_read) Local in File at it.

> A defaulted parameter has an index (the `left` of its `assignment_pattern`)
> and a default that reaches the body.

In the code:

<a id="param_wrap"></a>`param_wrap`(F, I, W, L) if all of:
  - [`param`](js-named-calls.rofl.md#param)(F, I, L) in the value;
  - [`parent`](#parent)(F, W);
  - [`assign`](#assign)(W, L, something);
  - [`parent`](#parent)(W, L).

In the flow:

<a id="param_of"></a>F takes Name at an index I if [`param_node`](#param_node)(F, I, Name, something).

In the execution:

<a id="fallback"></a>A [function](js-callgraph.rofl.md#fn_node) defaults Name to a node Init if all of:
  - [`param_wrap`](#param_wrap)(it, something, P, L);
  - [`binds`](js-walk.rofl.md#binds)(L, Name) in the value;
  - [`assign`](#assign)(P, L, Init).

In the flow:

`from_value`(U, Init) if all of:
  - F [defaults](#fallback) Name to a node Init;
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
  - [`param`](js-named-calls.rofl.md#param)(F, something, R) in the value;
  - a node R [holds in its pattern](#pat_in) some pattern and T;
  - [`binds`](js-walk.rofl.md#binds)(T, Local) in the value.

In the flow:

`param_bound`(F, Name) if [`param_local`](#param_local)(F, Name, something).

`from_value`(U, T) if [`param_local`](#param_local)(F, Local, T) and F [uses](#param_use) Local at a node U.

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

<a id="pattern_source"></a>The pattern source of a node P is a node Init if D [binds the pattern](#declarator_id) P and D [takes its value from](#decl_value) Init.

<a id="rest_at"></a>`rest_at`(P, R) either:

1. if [`rest_props`](#rest_props)(P, R);
2. if [`rest_elems`](#rest_elems)(P, something, R).

<a id="rest_src"></a>A pattern P takes apart a node Init either:

1. if [`rest_at`](#rest_at)(P, something) and [the pattern source](#pattern_source) of P is Init;
2. if all of:
   - [`rest_at`](#rest_at)(P, R);
   - a node Root [holds in its pattern](#pat_in) P and R;
   - Root differs from P;
   - Init is P;
3. if all of:
   - [`rest_at`](#rest_at)(P, something);
   - [`param`](js-named-calls.rofl.md#param)(something, something, P) in the value;
   - Init is P;
4. if [`rest_at`](#rest_at)(P, something), [`decl`](#decl)(P, `catch`), and Init is P;
5. if [`rest_at`](#rest_at)(P, something) and some assignment [takes apart on the left](#assign_pat) P the Init.

<a id="obj_rest"></a>A pattern holds the object rest R taken from a node Src if all of:
  - [`rest_props`](#rest_props)(it, R);
  - some node [holds in its pattern](#pat_in) it and R;
  - it [takes apart](#rest_src) Src.

<a id="arr_rest"></a>An index I holds the array rest R taken from a node Src if all of:
  - [`rest_elems`](#rest_elems)(P, I, R);
  - some node [holds in its pattern](#pat_in) P and R;
  - P [takes apart](#rest_src) Src.

In the flow:

A node R may be as N E either:

1. if some pattern [holds the object rest](#obj_rest) R taken from some node, N is `node`, and E is R;
2. if some index [holds the array rest](#arr_rest) R taken from some node, N is `node`, and E is R.

> the object a rest reads, kept: a new member is matched by its object in one read, not through every `node_of` of it

<a id="rest_obj"></a>`rest_obj`(P, R, Obj) if a pattern P [holds the object rest](#obj_rest) R taken from a node Src and Src [holds the data](#data_of) Obj.

The member Key of a node R holds a node V if all of:
  - [`rest_obj`](#rest_obj)(P, R, Obj);
  - [the member](#member_value) Key of a node Obj holds V;
  - unless P [takes the key](#pattern_takes) Key.

The plain member Key of a node R is a node V if some pattern [holds the object rest](#obj_rest) R taken from some node and [the member](#member_value) Key of R holds V.

A node has the element at an index K a node E if all of:
  - an index I [holds the array rest](#arr_rest) it taken from a node Src;
  - Src [holds the data](#data_of) X;
  - X [has the element](#array_elem) at an index J E;
  - J >= I;
  - K is J - I.

> Spread copies the source's keys. `{ ...o, k: v }` keeps both `k`s — the safe
> direction; narrowing needs an order this layer has not got.

In the code:

<a id="spread_of"></a>`spread_of`(O, X) if a node O [is an object literal](#obj_lit) and [`spread_props`](#spread_props)(O, something, X).

In the flow:

<a id="spread_src"></a>`spread_src`(O, Src) if [`spread_of`](#spread_of)(O, X) and a node X [holds the data](#data_of) Src.

The member Key of a node O holds a node V if all of:
  - [`spread_of`](#spread_of)(O, X);
  - a node X [holds the data](#data_of) Src;
  - [the member](#member_value) Key of Src holds V;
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
2. if E [holds the node](#node_of) some node.

## 7. Across a call

`call_like` of A is read through its rules and never stored.

In the code:

<a id="call_like"></a>An invocation C is a call either:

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

<a id="module_member"></a>`module_member`(M, Key) if a node M [names the key](js-structure.rofl.md#prop_name) of a node O Key and O [refers to the free](#free_global) "module" in some file.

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

<a id="require_main"></a>`require_main`(M) if a node M [names the key](js-structure.rofl.md#prop_name) of a node O "main" and O [refers to the free](#free_global) "require" in some file.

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
   - a node E [names the key](js-structure.rofl.md#prop_name) of a node O Name;
   - O [names the key](js-structure.rofl.md#prop_name) of a node P "env";
   - P [refers to the free](#free_global) "process" in some file;
2. if all of:
   - [`assumed_export`](#assumed_export)(T, Name, V);
   - a site D [means the file](js-modules.rofl.md#module_target) T;
   - Local [imports](#imports_name) Name at D in File;
   - a node E [is read at the top of](#top_read) Local and File;
3. if all of:
   - [`assumed_export`](#assumed_export)(T, Name, V);
   - a site D [means the file](js-modules.rofl.md#module_target) T;
   - Local [imports the namespace](#imports_ns) at D in File;
   - a node O [is read at the top of](#top_read) Local and File;
   - a node E [names the key](js-structure.rofl.md#prop_name) of O Name.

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
   - E [is a logical operation](#logic_op) by "&&" of a node L and some node;
   - [`decided`](#decided)(L, `false`);
   - N is `false`;
8. if all of:
   - E [is a logical operation](#logic_op) by "&&" of some node and R;
   - [`decided`](#decided)(R, `false`);
   - N is `false`;
9. if all of:
   - E [is a logical operation](#logic_op) by "&&" of a node L and R;
   - [`decided`](#decided)(L, `true`);
   - [`decided`](#decided)(R, N);
10. if all of:
   - E [is a logical operation](#logic_op) by "||" of a node L and some node;
   - [`decided`](#decided)(L, `true`);
   - N is `true`;
11. if all of:
   - E [is a logical operation](#logic_op) by "||" of some node and R;
   - [`decided`](#decided)(R, `true`);
   - N is `true`;
12. if all of:
   - E [is a logical operation](#logic_op) by "||" of a node L and R;
   - [`decided`](#decided)(L, `false`);
   - [`decided`](#decided)(R, N).

> ...and a test the text around it decides (`3 > 4`, `const DEBUG = false; if (DEBUG)`, `!(a ? true : true)`): asked of
> the tests down to what they are made of, and only a name nothing writes again is read through

<a id="settled_way"></a>`settled_way` lists:

| arg 1 | arg 2 |
|---|---|
| `true` | `truthy` |
| `false` | `falsy` |

<a id="fold_ask"></a>`fold_ask`(E) if [`executes_if`](#executes_if)(something, E, How) and [`lit_how`](#lit_how)(How).

`fold_ask`(X) if [`fold_ask`](#fold_ask)(E) and [`un_op`](#un_op)(E, "!", X).

`fold_ask`(X) if [`fold_ask`](#fold_ask)(E) and [`passes`](js-fields.rofl.md#passes)(E, X) in the value.

`fold_ask`(X) if all of:
  - [`fold_ask`](#fold_ask)(E);
  - [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
  - unless [`assign`](#assign)(E, something, something).

`fold_ask`(X) if all of:
  - [`fold_ask`](#fold_ask)(E);
  - [`bin_op`](#bin_op)(E, Op, X, something);
  - [`fold_op`](#fold_op)(Op, something).

`fold_ask`(X) if all of:
  - [`fold_ask`](#fold_ask)(E);
  - [`bin_op`](#bin_op)(E, Op, something, X);
  - [`fold_op`](#fold_op)(Op, something).

`fold_ask`(X) if [`fold_ask`](#fold_ask)(E) and [`fold_into`](#fold_into)(E, X).

`fold_op` lists:

| arg 1 | arg 2 |
|---|---|
| "<" | `order` |
| ">" | `order` |
| "<=" | `order` |
| ">=" | `order` |
| "===" | `same` |
| "!==" | `same` |
| "==" | `same` |
| "!=" | `same` |

`settled_decl` includes `const`, `let`.

<a id="fold_into"></a>`fold_into`(E, X) if all of:
  - [`fold_ask`](#fold_ask)(E);
  - a node E [sees](#sees_binder) D;
  - [`decl`](#decl)(D, K);
  - [`settled_decl`](#settled_decl)(K);
  - D [binds](#binder) some name to a node X in some file;
  - unless [`reassigned`](#reassigned)(D);
  - unless [`apart_writes`](#apart_writes)(D).

Declared as facts:

- <a id="fold_op"></a>`fold_op` — rows in this file
- <a id="settled_decl"></a>`settled_decl` — rows in this file

> a function called where it is written gives what its first statement returns

`fold_into`(E, X) if all of:
  - [`fold_ask`](#fold_ask)(E);
  - [`call`](#call)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, W) in the value;
  - [`called_there`](#called_there)(W, F);
  - F [runs its body at once](js-controlflow.rofl.md#sync_body);
  - [`gives_at_once`](#gives_at_once)(F, X).

<a id="called_there"></a>`called_there`(F, N) either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(something, F) in the value;
   - F is a [function](js-callgraph.rofl.md#fn_node);
   - N is F;
2. if [`called_there`](#called_there)(X, N) and [`passes`](js-fields.rofl.md#passes)(F, X) in the value.

<a id="gives_at_once"></a>`gives_at_once`(F, X) either:

1. if [`called_there`](#called_there)(something, F) and [`returns`](#returns)(F, X) in the value;
2. if all of:
   - [`called_there`](#called_there)(something, F);
   - [`body`](#body)(F, B);
   - a node B [runs in order](js-structure.rofl.md#seq_at) at 0 a step S;
   - [`returns`](#returns)(S, X) in the value.

> `[a] = v`, `({ a } = v)`, `for (a of vs)`: a write the plain assignments do not show

<a id="apart_writes"></a>`apart_writes`(D) if [`taken_apart`](#taken_apart)(I) and a node I [sees](#sees_binder) D.

<a id="taken_apart"></a>`taken_apart`(I) either:

1. if [`pattern_elem`](#pattern_elem)(something, something, I);
2. if [`pattern_prop`](#pattern_prop)(something, something, I);
3. if [`rest_elems`](#rest_elems)(something, something, I);
4. if [`rest_props`](#rest_props)(something, I);
5. if [`iterates`](#iterates)(something, I, something);
6. if [`enumerates`](#enumerates)(something, I, something).

<a id="fold"></a>`fold`(E, V) either:

1. if [`fold_ask`](#fold_ask)(E) and [`literal`](#literal)(E, V);
2. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - [`un_op`](#un_op)(E, "!", X);
   - [`decided`](#decided)(X, C);
   - [`truth_not`](#truth_not)(C, V);
3. if [`fold_from`](#fold_from)(E, X) and [`fold`](#fold)(X, V).

> where the value of E is that of X

<a id="fold_from"></a>`fold_from`(E, X) either:

1. if [`fold_ask`](#fold_ask)(E) and [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
2. if [`fold_into`](#fold_into)(E, X);
3. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
   - [`executes_if`](#executes_if)(X, T, How);
   - [`decided`](#decided)(T, B);
   - [`settled_way`](#settled_way)(B, How);
   - unless [`logical`](#logical)(E, something, something, something);
4. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - E [is a logical operation](#logic_op) by "&&" of a node L and X;
   - [`decided`](#decided)(L, `true`);
5. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - E [is a logical operation](#logic_op) by "&&" of X and some node;
   - [`decided`](#decided)(X, `false`);
6. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - E [is a logical operation](#logic_op) by "||" of a node L and X;
   - [`decided`](#decided)(L, `false`);
7. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - E [is a logical operation](#logic_op) by "||" of X and some node;
   - [`decided`](#decided)(X, `true`).

<a id="fold_two"></a>`fold_two`(E, Op, V, W) if all of:
  - [`fold_ask`](#fold_ask)(E);
  - [`bin_op`](#bin_op)(E, Op, L, R);
  - [`fold_op`](#fold_op)(Op, something);
  - [`fold`](#fold)(L, V);
  - [`fold`](#fold)(R, W).

<a id="fold_ints"></a>`fold_ints`(E, Op, V, W) if [`fold_two`](#fold_two)(E, Op, V, W), `int` is type_of(V), and `int` is type_of(W).

`fold`(E, N) either:

1. if [`fold_ints`](#fold_ints)(E, "<", V, W), V < W, and N is `true`;
2. if [`fold_ints`](#fold_ints)(E, "<", V, W), V >= W, and N is `false`;
3. if [`fold_ints`](#fold_ints)(E, ">", V, W), V > W, and N is `true`;
4. if [`fold_ints`](#fold_ints)(E, ">", V, W), V <= W, and N is `false`;
5. if [`fold_ints`](#fold_ints)(E, "<=", V, W), V <= W, and N is `true`;
6. if [`fold_ints`](#fold_ints)(E, "<=", V, W), V > W, and N is `false`;
7. if [`fold_ints`](#fold_ints)(E, ">=", V, W), V >= W, and N is `true`;
8. if [`fold_ints`](#fold_ints)(E, ">=", V, W), V < W, and N is `false`.

`same_op` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "===" | `true` | `false` |
| "!==" | `false` | `true` |
| "==" | `true` | `false` |
| "!=" | `false` | `true` |

`fold`(E, B) either:

1. if [`fold_two`](#fold_two)(E, Op, V, V) and [`same_op`](#same_op)(Op, B, something);
2. if all of:
   - [`fold_two`](#fold_two)(E, Op, V, W);
   - [`same_op`](#same_op)(Op, something, B);
   - V differs from W;
   - T is type_of(V);
   - T is type_of(W);
   - [`fold_kind`](#fold_kind)(T).

`fold_kind` includes `int`, `string`.

`decided`(E, N) either:

1. if [`fold`](#fold)(E, V), [`falsy_value`](#falsy_value)(V), and N is `false`;
2. if [`fold`](#fold)(E, V) and N is `true`, unless [`falsy_value`](#falsy_value)(V);
3. if [`fold_from`](#fold_from)(E, X) and [`decided`](#decided)(X, N);
4. if all of:
   - [`fold_ask`](#fold_ask)(E);
   - [`mark`](#mark)(E, M);
   - [`always_true`](#always_true)(M);
   - N is `true`;
5. if [`fold_ask`](#fold_ask)(E), E is a [function](js-callgraph.rofl.md#fn_node), and N is `true`.

`always_true` includes `object`, `array`, `regexp`, `class`, `construct`.

Declared as facts:

- <a id="same_op"></a>`same_op` — rows in this file
- <a id="fold_kind"></a>`fold_kind` — rows in this file
- <a id="always_true"></a>`always_true` — rows in this file

> WHAT STANDS AFTER A STEP THAT ALWAYS LEAVES never runs; a function declared there is there from the start

<a id="left_for_good"></a>`left_for_good`(B, I) if all of:
  - a node S [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I S;
  - unless [`repeats`](#repeats)(B, S);
  - unless S [is escaped](js-controlflow.rofl.md#label_escaped).

`dead_arm`(S) either:

1. if all of:
   - [`left_for_good`](#left_for_good)(B, I);
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
   - I < J;
   - unless [`finalizes`](#finalizes)(S, something);
   - unless [`hoisted`](#hoisted)(S, something);
2. if [`decided`](#decided)(T, `false`) and [`arm_under`](#arm_under)(S, T, `truthy`);
3. if [`decided`](#decided)(T, `true`) and [`arm_under`](#arm_under)(S, T, `falsy`);
4. if [`decided`](#decided)(T, `false`) and [`logical`](#logical)(something, "&&", T, S);
5. if [`decided`](#decided)(T, `true`) and [`logical`](#logical)(something, "||", T, S).

<a id="dead_in"></a>`dead_in`(X, C) if [`dead_arm`](#dead_arm)(X) and [`inside`](#inside)(X, C).

<a id="dead_site"></a>`dead_site`(C) either:

1. if [`dead_in`](#dead_in)(something, C) and an invocation C [is a call](#call_like);
2. if [`dead_arm`](#dead_arm)(C) and an invocation C [is a call](#call_like).

<a id="mention"></a>`mention`(F, E) either:

1. if all of:
   - E [sees the declaration](#sees_decl) F;
   - [`decl`](#decl)(F, `function`);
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
   - [`has`](js-jsx.rofl.md#has)(something, I) in the value;
3. if F is a [function](js-callgraph.rofl.md#fn_node) and [the default declaration](js-modules.rofl.md#default_declaration) of some node is F.

<a id="dead_fn"></a>`dead_fn`(F) if [`mention`](#mention)(F, something), unless [`live_mention`](#live_mention)(F).

`dead_site`(C) if an invocation C [is a call](#call_like), [`inside`](#inside)(F, C), and [`dead_fn`](#dead_fn)(F).

> Argument into parameter by INDEX. A spread destroys the correspondence for
> everything after it, and a may-set may be silent but not wrong, so `arg_at`
> stops at the first spread; a spread of an array this layer can see (a
> literal, or a rest parameter) contributes element K at position J + K.

`after_spread`(C, I), in the code if all of:
  - an invocation C [has a spread](#spread_arg) at an index J;
  - C [is given](js-structure.rofl.md#argument_at) at an index I some node;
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
   - N [is given](js-structure.rofl.md#argument_at) at X V;
   - unless [`dead_site`](#dead_site)(N);
   - unless [`spread_args`](#spread_args)(N, X, something);
   - unless [`after_spread`](#after_spread)(N, X) in the code;
3. if all of:
   - [`spread_args`](#spread_args)(N, J, Y);
   - [the element](#elem_at) K of a node Y is V;
   - X is J + K;
   - unless [`after_spread`](#after_spread)(N, J) in the code;
   - unless [`dead_site`](#dead_site)(N).

A [function](js-callgraph.rofl.md#fn_node) takes Name at an index I if all of:
  - [`param`](js-named-calls.rofl.md#param)(it, I, X) in the value;
  - [`parent`](#parent)(P, X);
  - [`parent`](#parent)(it, P);
  - [`has`](js-jsx.rofl.md#has)(something, P) in the value;
  - [`binds`](js-walk.rofl.md#binds)(X, Name) in the value.

> A rest parameter is an array of the arguments from its index on: element K
> of `...args` at J is the argument at J + K of every call of the function,
> so `inner(...args)` hands them on through the spread rule above. The caller
> knows its arguments and publishes them (rest_elem, domains/cs/software/code/js/rules/js-surface.rofl).

In the code:

<a id="param_rest"></a>A [function](js-callgraph.rofl.md#fn_node) has the rest parameter at an index J a node L and Name if [`rest_params`](#rest_params)(it, J, L) and [`binds`](js-walk.rofl.md#binds)(L, Name) in the value.

In the flow:

`param_bound`(F, Name) if F [has the rest parameter](#param_rest) at some index some node and Name.

A node may be as `node` a node R if F [has the rest parameter](#param_rest) at some index R and Name, and F [uses](#param_use) Name at it.

> Where a parameter is read: every identifier whose lookup stops at the
> function (section 3a). A declarator whose region is the function itself
> (`function f(x) { var x }`) is the same binding, read there too.

<a id="param_use"></a>F uses Name at a node U if U [finds its name in](#name_scope) Name in some file F and [`param_bound`](#param_bound)(F, Name).

> A read of a parameter is the function's INPUT, not its callers' values: the body says what it does with
> `param(F, I)` once, whoever calls it. What the input may be is what the callers hand it (domains/cs/software/code/js/rules/js-surface.rofl),
> and that is what `may_be_node` and `may_be_lit` read inside the body.

<a id="input_param"></a>`input_param`(N, F, I) either:

1. if F [takes](#param_of) some name at an index I and N is param(F, I);
2. if all of:
   - [`param`](js-named-calls.rofl.md#param)(F, I, R) in the value;
   - a node R [holds in its pattern](#pat_in) some pattern and some target;
   - N is param(F, I).

A node may be as `input` S if all of:
  - [`input_param`](#input_param)(S, F, I);
  - F [takes](#param_of) Name at an index I;
  - F [uses](#param_use) Name at it;
  - unless [`entry_misses`](#entry_misses)(F, Name, it).

<a id="input_of"></a>`input_of`(S, F) either:

1. if [`input_param`](#input_param)(S, F, something);
2. if [`input_this`](#input_this)(S, F).

> what a host hands the function it calls back (domains/cs/software/code/js/facts/js-host.rofl `host_passes`): an element
> of the receiver, its index, the receiver itself, what the receiving promise settles to, or an argument of
> the call (`setTimeout(f, ms, x)`); a promise is read as the value it settles to, as `await` reads it

<a id="callback_recv"></a>An invocation calls back on a receiver R if it [calls back](js-callgraph.rofl.md#calls_back) some function some when and [the callee](js-callgraph.rofl.md#callee_of) of it [reads a key of](js-structure.rofl.md#object_of) R.

<a id="host_hands"></a>The host hands F and E at an index I either:

1. if all of:
   - a call C [calls back](js-callgraph.rofl.md#calls_back) F some when;
   - C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at Key;
   - [`host_passes`](#host_passes)(O, Key, I, `element`);
   - C [calls back on](#callback_recv) a receiver R;
   - R [holds the node](#node_of) X;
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

> A call is its function's summary applied to THIS call: what the function returns of its own, and what it
> returns of an input, here this call's argument or receiver (`ret_own`, `ret_input`, `ret_this`,
> domains/cs/software/code/js/rules/js-surface.rofl). An input of an enclosing function is not this call's to give: the summary holds its values.

<a id="returns"></a>F returns a node E either:

1. if all of:
   - [`exits`](#exits)(R, `return`);
   - [`returns`](#returns)(R, E) in the value;
   - F [is nearest to](#nearest_v) a node R;
2. if F is a [function](js-callgraph.rofl.md#fn_node) and [`returns`](#returns)(F, E) in the value.

> `Promise.resolve(x)` is read as x, as an async call is read as what it returns and `await` as what it awaits

`from_value`(C, X) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - M [reads a key of](js-structure.rofl.md#object_of) a node P;
  - P [refers to the free](#free_global) "Promise" in some file;
  - M [selects](#selects) "resolve";
  - C [passes](#arg_at) a node X at 0.

> `this` is the receiver where the call names one, and only the instances `this` may be in the function at all

In the code:

<a id="recv_call"></a>`recv_call`(C, R) if all of:
  - [`call`](#call)(C);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`member`](#member)(N, something, something);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node R;
  - unless [`super`](#super)(R).

## 7b. LIBRARY CALLS THAT MOVE A VALUE, by the contract of the library member

> the callee IS, found through the value layer (`const assign = Object.assign`,
> `const assign = require('object-assign')`) and never by the method's name.
> 
> A conversion of a number written in digits is that number: `parseInt("8080", 10)` and `Number("8080")` are 8080. Of any
> other text (`"0x1f"`, `"12px"`, `"x"`) the model does not say.

`keeps_argument` includes "parseInt", "parseFloat", "Number".

`keeps_argument_static` lists:

| arg 1 | arg 2 |
|---|---|
| "Number" | "parseInt" |
| "Number" | "parseFloat" |

In the flow:

<a id="converts"></a>`converts`(C) either:

1. if all of:
   - [`keeps_argument`](#keeps_argument)(Name);
   - a node G [refers to the free](#free_global) Name in some file;
   - [`callee`](js-jsx.rofl.md#callee)(C, G) in the value;
   - [`call`](#call)(C);
2. if all of:
   - [`keeps_argument_static`](#keeps_argument_static)(Owner, Key);
   - C [calls the static](js-globals.rofl.md#es_static_call) Key of Owner from some release;
   - [`call`](#call)(C).

A node C may be as N a literal V either:

1. if all of:
   - [`converts`](#converts)(C);
   - C [passes](#arg_at) a node X at 0;
   - X [holds the literal](#lit_of) V;
   - `int` is type_of(V);
   - N is `lit`;
2. if all of:
   - [`converts`](#converts)(C);
   - C [passes](#arg_at) a node X at 0;
   - X [holds the literal](#lit_of) S;
   - `string` is type_of(S);
   - [`key_index`](js-structure.rofl.md#key_index)(S, V);
   - N is `lit`.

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

A node may be as `node` it if [`merge_member`](#merge_member)(it).

<a id="merge_fn"></a>`merge_fn`(M) either:

1. if [`merge_member`](#merge_member)(M);
2. if [`merges_into_first_module`](#merges_into_first_module)(M) and M [comes out of](#external_value) M.

<a id="merge_call"></a>`merge_call`(C) if all of:
  - [`merge_fn`](#merge_fn)(X);
  - a node G [holds the node](#node_of) X;
  - [`callee`](js-jsx.rofl.md#callee)(C, G) in the value;
  - [`call`](#call)(C).

A node C may be as N O either:

1. if all of:
   - [`merge_call`](#merge_call)(C);
   - C [passes](#arg_at) a node T at 0;
   - [`own_node`](#own_node)(T, O);
   - N is `node`;
2. if all of:
   - [`merge_call`](#merge_call)(C);
   - C [passes](#arg_at) a node T at 0;
   - T [may be](js-api-effects.rofl.md#may_be) as `input` O;
   - N is `input`.

<a id="merge_to_arg"></a>`merge_to_arg`(T, C) if [`merge_call`](#merge_call)(C) and an invocation C [passes](#arg_at) a node T at 0.

<a id="merge_from_arg"></a>`merge_from_arg`(S, C) if all of:
  - [`merge_call`](#merge_call)(C);
  - an invocation C [passes](#arg_at) a node S at an index I;
  - I > 0.

<a id="merge_to"></a>`merge_to`(C, O) if [`merge_to_arg`](#merge_to_arg)(T, C) and a node T [holds the node](#node_of) O.

<a id="merge_src"></a>`merge_src`(O, Src) if all of:
  - [`merge_to`](#merge_to)(C, O);
  - [`merge_from_arg`](#merge_from_arg)(S, C);
  - a node S [holds the node](#node_of) Src.

`mwrite`(O, Key, V) if [`merge_src`](#merge_src)(O, Src) and [the member](#member_value) Key of a node Src holds a node V.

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
  - a node O [holds the node](#node_of) X;
  - a node N [reads a key of](js-structure.rofl.md#object_of) O;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`call`](#call)(C);
  - N [selects](#selects) Key.

Declared as facts:

- <a id="keyed_store"></a>`keyed_store` — rows in this file

> the Map a class makes in its field, at a read of the field in any of its methods: `keyed_ref`, where nothing else writes it

`keyed_on`(C, X, P, Key) if all of:
  - [`keyed_ref`](#keyed_ref)(O, H);
  - [`keyed_field`](#keyed_field)(H, P, something, something);
  - [`keyed_field_makes`](#keyed_field_makes)(H, X);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`call`](#call)(C);
  - N [selects](#selects) Key.

In the code:

<a id="keyed_field_makes"></a>`keyed_field_makes`(H, X) either:

1. if all of:
   - [`keyed_field`](#keyed_field)(H, something, something, something);
   - [`assign`](#assign)(H, something, X);
   - X differs from H;
2. if [`keyed_field`](#keyed_field)(H, something, something, something) and [`value`](#value)(H, X).

In the flow:

<a id="keyed_put"></a>`keyed_put`(X, K, V) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Put);
  - [`keyed_store`](#keyed_store)(P, Put, something);
  - an invocation C [passes](#arg_at) a node Y at 0;
  - Y [holds the literal](#lit_of) K;
  - C [passes](#arg_at) a node V at 1.

> `new Map([[k, v], ...])` puts each pair it is made with

<a id="keyed_made_arg"></a>`keyed_made_arg`(Y, X) if [`keyed_obj`](#keyed_obj)(X, something) and an invocation X [passes](#arg_at) a node Y at 0.

<a id="keyed_made_elem"></a>`keyed_made_elem`(E, X) if all of:
  - [`keyed_made_arg`](#keyed_made_arg)(Y, X);
  - a node Y [holds the node](#node_of) Arr;
  - [`elem_any`](#elem_any)(Arr, E).

`keyed_put`(X, K, V) if all of:
  - [`keyed_made_elem`](#keyed_made_elem)(E, X);
  - a node E [holds the node](#node_of) Pair;
  - [`pair_kv`](#pair_kv)(Pair, K, V).

<a id="keyed_get"></a>`keyed_get`(C, X, K) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Get);
  - [`keyed_store`](#keyed_store)(P, something, Get);
  - an invocation C [passes](#arg_at) a node Y at 0;
  - Y [holds the literal](#lit_of) K;
  - unless C [is given](js-structure.rofl.md#argument_at) at 1 some node.

A node may be as `lit` `undefined` if [`keyed_on`](#keyed_on)(it, something, P, Get) and [`keyed_store`](#keyed_store)(P, something, Get).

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

<a id="keyed_key_known"></a>`keyed_key_known`(C) if [`keyed_key_at`](#keyed_key_at)(C, X) and a node X [holds the literal](#lit_of) some literal.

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
  - a node B [runs in order](js-structure.rofl.md#seq_at) at some index a step V;
  - unless [`repeats`](#repeats)(B, something).

<a id="keyed_holder"></a>`keyed_holder`(D, P) if [`keyed_const`](#keyed_const)(D, P, something).

<a id="keyed_born"></a>`keyed_born`(D, B) if [`keyed_const`](#keyed_const)(D, something, B).

<a id="keyed_ref"></a>`keyed_ref`(O, D) if [`keyed_const`](#keyed_const)(D, something, something) and a node O [sees](#sees_binder) D.

<a id="keyed_ctor"></a>`keyed_ctor`(CD, Body) if all of:
  - M [is a constructor](js-callgraph.rofl.md#ctor_method);
  - [`has`](js-jsx.rofl.md#has)(CD, M) in the value;
  - [`body`](#body)(M, Body).

<a id="keyed_this_member"></a>`keyed_this_member`(L, T, Fld) if a node L [names the key](js-structure.rofl.md#prop_name) of a node T Fld and [`this`](#this)(T).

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
   - [`has`](js-jsx.rofl.md#has)(CB, Y) in the value;
   - unless [`body`](#body)(Y, something);
   - unless [`static`](#static)(Y).

> written again on any object: no holder. In any file, unless TypeScript keeps
> the field to its class (`private`, `readonly`): then in its own file only.

<a id="keyed_field_closed"></a>`keyed_field_closed`(H) either:

1. if all of:
   - [`keyed_field`](#keyed_field)(H, something, CB, Fld);
   - [`has`](js-jsx.rofl.md#has)(CB, Q) in the value;
   - [`key`](#key)(Q, Fld);
   - [`access`](#access)(Q, `own`);
   - unless [`body`](#body)(Q, something);
2. if all of:
   - [`keyed_field`](#keyed_field)(H, something, CB, Fld);
   - [`has`](js-jsx.rofl.md#has)(CB, Q) in the value;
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
  - [`has`](js-jsx.rofl.md#has)(CB, M) in the value;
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
  - a node N [names the key](js-structure.rofl.md#prop_name) of a node O Meth;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`call`](#call)(C);
  - [`keyed_in`](#keyed_in)(S, C);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I a step S;
  - [`keyed_list`](#keyed_list)(H, B).

> a call is in the step that is the call itself, or in the step that holds it

<a id="keyed_in"></a>`keyed_in`(S, C) either:

1. if [`keyed_on_ref`](#keyed_on_ref)(C) and [`inside`](#inside)(S, C);
2. if [`keyed_on_ref`](#keyed_on_ref)(S), [`discards`](#discards)(something, S), and C is S.

<a id="keyed_on_ref"></a>`keyed_on_ref`(C) if all of:
  - [`keyed_ref`](#keyed_ref)(O, something);
  - a node N [names the key](js-structure.rofl.md#prop_name) of a node O some key;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`call`](#call)(C).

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

1. if [`keyed_want`](#keyed_want)(E) and [`ref`](#ref)(E, something);
2. if [`keyed_want`](#keyed_want)(E), [`literal`](#literal)(E, V), and `string` is type_of(V);
3. if [`keyed_want`](#keyed_want)(E), [`literal`](#literal)(E, V), and `int` is type_of(V);
4. if [`keyed_want`](#keyed_want)(E) and [`literal`](#literal)(E, float(something));
5. if [`keyed_want`](#keyed_want)(E) and [`template`](#template)(E);
6. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - [`binary`](#binary)(E, something, something, something);
   - unless [`assign`](#assign)(E, something, something);
7. if all of:
   - [`keyed_want`](#keyed_want)(E);
   - [`call`](#call)(E);
   - unless [`construct`](#construct)(E);
   - unless [`optional`](#optional)(E).

<a id="keyed_key_arg"></a>`keyed_key_arg`(C, X) either:

1. if [`keyed_seen`](#keyed_seen)(C, something, something, something, something, something) and an invocation C [is handed](js-structure.rofl.md#arg_node) at 0 a node X;
2. if [`keyed_drop`](#keyed_drop)(C, something) and an invocation C [is handed](js-structure.rofl.md#arg_node) at 0 a node X.

<a id="keyed_want"></a>`keyed_want`(X) either:

1. if [`keyed_remover`](#keyed_remover)(R, something, something, something) and [`keyed_key_arg`](#keyed_key_arg)(R, X);
2. if all of:
   - [`keyed_remover`](#keyed_remover)(something, C, K, something);
   - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at some index;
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
   - X [is written by](#assigned) some target and some name value a node I in some file;
3. if all of:
   - [`keyed_param`](#keyed_param)(E, G, something);
   - G [uses](#param_use) Name at a node E;
   - X [is written into a parameter of](#assign_param) G;
   - X [is written by](#assigned) some target and Name value a node I in some file.

<a id="keyed_arg"></a>`keyed_arg`(U, Q, Pos, X) if all of:
  - [`keyed_param`](#keyed_param)(U, G, Pos);
  - [`keyed_called`](#keyed_called)(G, Q);
  - an invocation Q [is given](js-structure.rofl.md#argument_at) at Pos a node X;
  - unless [`spread_args`](#spread_args)(Q, Pos, something).

`keyed_src`(U, Y) either:

1. if [`keyed_arg`](#keyed_arg)(U, something, something, Y);
2. if [`keyed_want`](#keyed_want)(U) and [`bin_op`](#bin_op)(U, "+", Y, something);
3. if [`keyed_want`](#keyed_want)(U) and [`bin_op`](#bin_op)(U, "+", something, Y);
4. if [`keyed_want`](#keyed_want)(U), [`template`](#template)(U), and [`nth`](#nth)(U, something, Y).

> a key a call gives back is not followed into what the call runs (w_js_keyed_store_by_a_calls_key)

<a id="keyed_open"></a>`keyed_open`(C) either:

1. if [`keyed_want`](#keyed_want)(C) and [`call`](#call)(C);
2. if [`keyed_want`](#keyed_want)(C) and [the callee](js-callgraph.rofl.md#callee_of) of C [comes out of](#external_value) some module.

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

<a id="keyed_lit"></a>`keyed_lit`(X, L) if [`keyed_want`](#keyed_want)(X) and a node X [holds the literal](#lit_of) L.

<a id="keyed_lits"></a>`keyed_lits`(X) if all of:
  - [`keyed_want`](#keyed_want)(X);
  - N is the number of L such that ([`keyed_lit`](#keyed_lit)(X, L));
  - N > 1.

<a id="keyed_key"></a>`keyed_key`(C, Key) if all of:
  - [`keyed_key_arg`](#keyed_key_arg)(C, X);
  - [`keyed_want`](#keyed_want)(X);
  - a node X [holds the literal](#lit_of) Key;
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
  - [`param`](js-named-calls.rofl.md#param)(G, something, Pa) in the value;
  - [`parent`](#parent)(G, Pa);
  - [`binds`](js-walk.rofl.md#binds)(Pa, Name) in the value.

<a id="keyed_param_set"></a>`keyed_param_set`(G, Name) either:

1. if all of:
   - [`keyed_param_name`](#keyed_param_name)(something, G, Name);
   - some assignment [is written by](#assigned) a target L and Name value some node in some file;
   - L [finds its name in](#name_scope) Name in some file G;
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

<a id="keyed_read_site"></a>An invocation C reads the keyed holder H in a node B at an index I either:

1. if all of:
   - [`keyed_call`](#keyed_call)(C, H, Get, B, I);
   - [`keyed_holder`](#keyed_holder)(H, P);
   - [`keyed_store`](#keyed_store)(P, something, Get);
2. if [`keyed_call`](#keyed_call)(C, H, "forEach", B, I);
3. if all of:
   - [`keyed_ref`](#keyed_ref)(R, H);
   - [`iterates`](#iterates)(C, something, R);
   - C [is a for of](js-structure.rofl.md#for_of);
   - B [runs in order](js-structure.rofl.md#seq_at) at I C;
   - [`keyed_list`](#keyed_list)(H, B).

<a id="keyed_put_of"></a>`keyed_put_of`(C, H, V) if all of:
  - [`keyed_seen`](#keyed_seen)(C, H, Put, something, something, something);
  - [`keyed_holder`](#keyed_holder)(H, P);
  - [`keyed_store`](#keyed_store)(P, Put, something);
  - an invocation C [is handed](js-structure.rofl.md#arg_node) at 1 a node V.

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
   - a node G [is nearest to](#nearest_v) a node X;
   - [`keyed_born`](#keyed_born)(H, B);
   - a node B [runs in order](js-structure.rofl.md#seq_at) at some index a step S;
   - S [runs within the step](js-structure.rofl.md#step_in) G;
2. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - a step G [is nearest to](#nearest_v) a node X;
   - [`keyed_born`](#keyed_born)(H, B);
   - a node B [runs in order](js-structure.rofl.md#seq_at) at some index G;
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
   - [`has`](js-jsx.rofl.md#has)(CB, G) in the value;
   - [`member`](#member)(E, something, Name);
   - [`inside`](#inside)(CB, E).

> tsc lets two ways past `private`: `x['f']` and a cast to any. The model
> keeps to `private` and says where a member of that name is reached so: by
> a string anywhere, by a name outside the class in its file

<a id="keyed_private_name"></a>`keyed_private_name`(G, CB, Name) if all of:
  - [`keyed_hop_fn`](#keyed_hop_fn)(G, something);
  - [`access`](#access)(G, `own`);
  - [`key`](#key)(G, Name);
  - [`has`](js-jsx.rofl.md#has)(CB, G) in the value.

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

<a id="keyed_called"></a>`keyed_called`(G, Q) if all of:
  - [`keyed_named_fn`](#keyed_named_fn)(G, E);
  - [`callee`](js-jsx.rofl.md#callee)(Q, E) in the value;
  - [`call`](#call)(Q).

<a id="keyed_by_this"></a>`keyed_by_this`(E) either:

1. if all of:
   - [`keyed_named_fn`](#keyed_named_fn)(G, E);
   - some class [has the method](#class_method_of) G;
   - a node E [reads a key of](js-structure.rofl.md#object_of) a node T;
   - [`this`](#this)(T);
2. if [`keyed_named_fn`](#keyed_named_fn)(something, E) and [`ref`](#ref)(E, something).

<a id="keyed_escapes"></a>`keyed_escapes`(G) either:

1. if [`keyed_fn_need`](#keyed_fn_need)(G), unless [`keyed_has_name`](#keyed_has_name)(G);
2. if [`keyed_named_fn`](#keyed_named_fn)(G, E), unless [`keyed_callee`](#keyed_callee)(E);
3. if [`keyed_named_fn`](#keyed_named_fn)(G, E), unless [`keyed_by_this`](#keyed_by_this)(E).

<a id="keyed_callee"></a>`keyed_callee`(E) if [`keyed_called`](#keyed_called)(something, Q) and [`callee`](js-jsx.rofl.md#callee)(Q, E) in the value.

<a id="keyed_in_fn"></a>`keyed_in_fn`(X, S) either:

1. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - [`keyed_born`](#keyed_born)(H, B);
   - a step S [runs within the step](js-structure.rofl.md#step_in) X;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at some index S;
   - a node G [is nearest to](#nearest_v) X;
   - S [runs within the step](js-structure.rofl.md#step_in) G;
2. if all of:
   - [`keyed_hop`](#keyed_hop)(X, H);
   - [`keyed_born`](#keyed_born)(H, B);
   - a step S [runs within the step](js-structure.rofl.md#step_in) X;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at some index S;
   - S [is nearest to](#nearest_v) X.

<a id="keyed_direct"></a>`keyed_direct`(X, H, J) if all of:
  - [`keyed_hop`](#keyed_hop)(X, H);
  - [`keyed_born`](#keyed_born)(H, B);
  - a step S [runs within the step](js-structure.rofl.md#step_in) X;
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J S;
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

<a id="keyed_born_read"></a>`keyed_born_read`(C, H, I) if an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I and [`keyed_born`](#keyed_born)(H, B).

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
   - C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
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
   - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
   - [`keyed_step`](#keyed_step)(R, H, Meth, B, K);
   - K < I;
   - [`keyed_holder`](#keyed_holder)(H, P);
   - [`keyed_remove`](#keyed_remove)(P, Meth);
2. if all of:
   - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at some index;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at some index;
  - [`body`](#body)(M, B).

Declared as facts:

- <a id="keyed_remove"></a>`keyed_remove` — rows in this file

> what runs between: the method's own code in the statements between, and in
> the read's statement up to the read; a walk runs its body between entries

<a id="keyed_between"></a>`keyed_between`(C, K, Q) either:

1. if all of:
   - [`keyed_again`](#keyed_again)(C, K, M);
   - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at an index I;
   - M [is nearest to](#nearest_v) a node Q;
   - a step S [runs within the step](js-structure.rofl.md#step_in) Q;
   - B [runs in order](js-structure.rofl.md#seq_at) at an index L S;
   - K < L;
   - L <= I;
   - Q differs from C;
   - unless [`inside`](#inside)(Q, C);
2. if all of:
   - [`keyed_again`](#keyed_again)(C, K, M);
   - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at an index I;
   - M [is nearest to](#nearest_v) a node Q;
   - B [runs in order](js-structure.rofl.md#seq_at) at an index L Q;
   - K < L;
   - L <= I;
   - Q differs from C;
   - unless [`inside`](#inside)(Q, C);
3. if all of:
   - [`keyed_again`](#keyed_again)(C, K, something);
   - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at an index I;
   - B [runs in order](js-structure.rofl.md#seq_at) at an index L a step Q;
   - K < L;
   - L < I;
4. if all of:
   - [`keyed_again`](#keyed_again)(C, K, something);
   - [`inside`](#inside)(C, Q);
   - unless [`keyed_get_call`](#keyed_get_call)(C).

<a id="keyed_target"></a>`keyed_target`(M) if [`keyed_again`](#keyed_again)(something, something, M).

> What a call may run. Most of a large program is one ring of functions that all reach one another, so of two
> functions it is asked first whether a path goes through the busiest function; only the paths that miss its ring are
> followed for each function in question, backwards along the call graph.

<a id="keyed_hub"></a>`keyed_hub`(H) if all of:
  - W is the greatest V such that ([`eff_weight`](js-effects.rofl.md#eff_weight)(something, V));
  - [`eff_one`](js-effects.rofl.md#eff_one)(W);
  - [`eff_weight`](js-effects.rofl.md#eff_weight)(H, W).

<a id="keyed_to_hub"></a>`keyed_to_hub`(F) either:

1. if [`keyed_hub`](#keyed_hub)(H) and a node F [has a call to](js-effects.rofl.md#eff_calls) H;
2. if a node F [has a call to](js-effects.rofl.md#eff_calls) G and [`keyed_to_hub`](#keyed_to_hub)(G).

<a id="keyed_from_hub"></a>`keyed_from_hub`(G) either:

1. if [`keyed_hub`](#keyed_hub)(H) and a node H [has a call to](js-effects.rofl.md#eff_calls) G;
2. if [`keyed_from_hub`](#keyed_from_hub)(F) and a node F [has a call to](js-effects.rofl.md#eff_calls) G.

<a id="keyed_ring"></a>`keyed_ring`(F) if [`keyed_to_hub`](#keyed_to_hub)(F) and [`keyed_from_hub`](#keyed_from_hub)(F).

<a id="keyed_past_hub"></a>`keyed_past_hub`(M, N) either:

1. if [`keyed_target`](#keyed_target)(M) and N is M, unless [`keyed_ring`](#keyed_ring)(M);
2. if all of:
   - M [has a call to](js-effects.rofl.md#eff_calls) G;
   - [`keyed_past_hub`](#keyed_past_hub)(G, N);
   - unless [`keyed_ring`](#keyed_ring)(M).

`keyed_runs_m` of F and M is read through its rules and never stored.

<a id="keyed_runs_m"></a>`keyed_runs_m`(F, M) either:

1. if [`keyed_to_hub`](#keyed_to_hub)(F) and [`keyed_from_hub`](#keyed_from_hub)(M);
2. if [`keyed_past_hub`](#keyed_past_hub)(F, M).

<a id="keyed_runs_out"></a>`keyed_runs_out`(F) either:

1. if [`runs_outside`](js-callgraph.rofl.md#runs_outside)(F);
2. if F [has a call to](js-effects.rofl.md#eff_calls) G and [`keyed_runs_out`](#keyed_runs_out)(G).

`keyed_calls_out` of F is read through its rules and never stored.

<a id="keyed_calls_out"></a>`keyed_calls_out`(F) if all of:
  - a node F [has a call to](js-effects.rofl.md#eff_calls) G;
  - [`at`](#at)(F, File, something);
  - unless G [is defined in](js-callgraph.rofl.md#fn_file) File.

<a id="keyed_crosses"></a>`keyed_crosses`(F) either:

1. if [`keyed_calls_out`](#keyed_calls_out)(F);
2. if F [has a call to](js-effects.rofl.md#eff_calls) G and [`keyed_crosses`](#keyed_crosses)(G).

> the functions any of them is reached from, asked once and not once for each it reaches

<a id="keyed_above"></a>`keyed_above`(M) either:

1. if [`keyed_target`](#keyed_target)(M);
2. if M [has a call to](js-effects.rofl.md#eff_calls) G and [`keyed_above`](#keyed_above)(G).

<a id="keyed_hand_need"></a>`keyed_hand_need`(G) if [`keyed_above`/`keyed_once_need`](#keyed_above)(G).

`keyed_hand_need`(I) if all of:
 - [`keyed_once_need`/`keyed_above`](#keyed_once_need)(G);
 - a class CD [has the method](#class_method_of) G;
 - a node I [stands for an instance of](#inst_of) CD.

<a id="keyed_handed"></a>`keyed_handed`(V) either:

1. if [`keyed_hand_need`](#keyed_hand_need)(V) and a node V [is handed out](js-surface.rofl.md#handed_out);
2. if all of:
   - [`keyed_hand_need`](#keyed_hand_need)(V);
   - a node X [holds the node](#node_of) V;
   - an invocation Q [passes](#arg_at) X at some index;
   - [`runs_unknown`](#runs_unknown)(Q);
3. if all of:
   - [`keyed_hand_need`](#keyed_hand_need)(V);
   - a node O [holds the node](#node_of) V;
   - a node N [reads a key of](js-structure.rofl.md#object_of) O;
   - [the callee](js-callgraph.rofl.md#callee_of) of a call Q is N;
   - [`runs_unknown`](#runs_unknown)(Q).

<a id="keyed_open_to"></a>`keyed_open_to`(G) either:

1. if [`keyed_above`](#keyed_above)(G) and [`keyed_handed`](#keyed_handed)(G);
2. if all of:
   - [`keyed_above`](#keyed_above)(G);
   - G [is an entry point](js-controlflow.rofl.md#entry_point);
   - unless some class [has the method](#class_method_of) G;
3. if all of:
   - [`keyed_above`](#keyed_above)(G);
   - a class CD [has the method](#class_method_of) G;
   - a node I [stands for an instance of](#inst_of) CD;
   - [`keyed_handed`](#keyed_handed)(I);
   - unless [`access`](#access)(G, `own`);
4. if all of:
   - [`keyed_open_to`](#keyed_open_to)(F);
   - a node F [has a call to](js-effects.rofl.md#eff_calls) G;
   - [`keyed_above`](#keyed_above)(G).

<a id="keyed_noisy"></a>`keyed_noisy`(C, K) either:

1. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - an invocation Q [may run](js-answers.rofl.md#may_run) M;
2. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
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

<a id="keyed_called_at"></a>`keyed_called_at`(G, Q) if [`keyed_once_need`](#keyed_once_need)(G) and an invocation Q [may run](js-answers.rofl.md#may_run) G.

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

<a id="keyed_twice"></a>`keyed_twice`(G) if all of:
  - [`keyed_once_need`](#keyed_once_need)(G);
  - N is the number of Q such that ([`keyed_called_at`](#keyed_called_at)(G, Q));
  - N > 1.

<a id="keyed_many"></a>`keyed_many`(G) either:

1. if [`keyed_twice`](#keyed_twice)(G);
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
2. if [`keyed_left`](#keyed_left)(G, something) and [`keyed_twice`](#keyed_twice)(G);
3. if [`keyed_left`](#keyed_left)(G, Q) and [`keyed_looped`](#keyed_looped)(Q);
4. if all of:
   - [`keyed_left`](#keyed_left)(G, Q);
   - [`keyed_caller`](#keyed_caller)(G, Q, F);
   - [`keyed_many`](#keyed_many)(F);
5. if [`keyed_caller`](#keyed_caller)(G, something, F) and [`keyed_overlap`](#keyed_overlap)(F);
6. if [`keyed_once_need`](#keyed_once_need)(G) and G [calls on a cycle](js-effects.rofl.md#eff_ring) some function.

`keyed_noisy`(C, K) either:

1. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - [`runs_unknown`](#runs_unknown)(Q);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_open_to`](#keyed_open_to)(M);
2. if all of:
   - [`keyed_between`](#keyed_between)(C, K, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - [`keyed_runs_out`](#keyed_runs_out)(G);
   - [`keyed_again`](#keyed_again)(C, K, M);
   - [`keyed_open_to`](#keyed_open_to)(M).

<a id="keyed_out"></a>`keyed_out`(V, C, P, R, K, Meth) if all of:
  - a node V [is put before](#keyed_put_before) a call C;
  - C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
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
   - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
   - [`keyed_put_site`](#keyed_put_site)(P, H, V, B, J);
   - J < I;
   - B [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
   - J < L;
   - L < I;
   - M [is nearest to](#nearest_v) B;
2. if all of:
   - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
   - [`keyed_put_site`](#keyed_put_site)(P, H, V, B, J);
   - J < I;
   - B [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
   - J < L;
   - L < I;
   - M is `top`;
   - unless B [is inside a function](js-controlflow.rofl.md#in_fn).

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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
  - [`keyed_drop`](#keyed_drop)(D, H).

<a id="keyed_vdrop_at"></a>`keyed_vdrop_at`(V, C, Q, D) if all of:
  - [`keyed_vbetween`](#keyed_vbetween)(V, C, P, Q);
  - [`keyed_vdrop_cand`](#keyed_vdrop_cand)(D, P);
  - unless [`keyed_vdiffers`](#keyed_vdiffers)(D, P).

<a id="keyed_vdrop_may"></a>`keyed_vdrop_may`(V, C) either:

1. if all of:
   - [`keyed_vdrop_at`](#keyed_vdrop_at)(V, C, Q, D);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - G2 [is nearest to](#nearest_v) a node D;
   - [`dwalk_v`](#dwalk_v)(G, G2);
   - unless [`keyed_vsure_out`](#keyed_vsure_out)(V, C, Q);
2. if [`keyed_vdrop_at`](#keyed_vdrop_at)(V, C, Q, something) and [`suspends`](js-controlflow.rofl.md#suspends)(Q, something, something) in the value.

<a id="keyed_vsure_out"></a>`keyed_vsure_out`(V, C, Q) if all of:
  - [`keyed_vbetween`](#keyed_vbetween)(V, C, P, Q);
  - [`nth`](#nth)(B, something, Q);
  - [`discards`](#discards)(B, Q);
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at some index;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at some index;
  - B [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - S [runs within the step](js-structure.rofl.md#step_in) Q;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
  - [`keyed_call`](#keyed_call)(C, H, Get, something, something);
  - [`keyed_holder`](#keyed_holder)(H, Pk);
  - [`keyed_store`](#keyed_store)(Pk, Put, Get);
  - [`keyed_step`](#keyed_step)(P, H, Put, B, J);
  - J < I.

`keyed_want`(X) either:

1. if [`keyed_drop`](#keyed_drop)(D, something) and [`keyed_key_arg`](#keyed_key_arg)(D, X);
2. if [`keyed_put_of`](#keyed_put_of)(P, something, something) and [`keyed_key_arg`](#keyed_key_arg)(P, X);
3. if an invocation C [reads the keyed holder](#keyed_read_site) some node in some node at some index and [`keyed_key_arg`](#keyed_key_arg)(C, X).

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
   - a node Gb [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
   - L < K;
   - S [runs within the step](js-structure.rofl.md#step_in) R;
2. if all of:
   - [`keyed_body_stmt`](#keyed_body_stmt)(G, K, something);
   - [`body`](#body)(G, Gb);
   - a node Gb [runs in order](js-structure.rofl.md#seq_at) at an index L a step R;
   - L < K;
   - [`exits`](#exits)(R, `return`).

<a id="keyed_two_targets"></a>`keyed_two_targets`(Q) if all of:
  - a node Q [is resolved](js-callgraph.rofl.md#resolved_site);
  - N is the number of G such that (Q [may run](js-answers.rofl.md#may_run) G);
  - N > 1.

> a call of a function of another file reaches the collection only where it left
> its file, and there `keyed_lost` holds whatever the call does

<a id="keyed_local_call"></a>`keyed_local_call`(Q, G) if all of:
  - an invocation Q [may run](js-answers.rofl.md#may_run) G;
  - [`at`](#at)(Q, F, something);
  - [`at`](#at)(G, F, something);
  - unless [`keyed_two_targets`](#keyed_two_targets)(Q).

<a id="keyed_this_call"></a>`keyed_this_call`(Q) if [the callee](js-callgraph.rofl.md#callee_of) of a call Q [reads a key of](js-structure.rofl.md#object_of) a node T and [`this`](#this)(T).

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

<a id="keyed_g_drops"></a>`keyed_g_drops`(G, H) if [`keyed_hop_fn`](#keyed_hop_fn)(G, H) and [`keyed_drops_in`](#keyed_drops_in)(G, H).

> walked up from the removals of the one collection, not down through everything the function runs

<a id="keyed_dropper"></a>`keyed_dropper`(F, H) if all of:
  - [`keyed_hop_fn`](#keyed_hop_fn)(something, H);
  - [`keyed_drop`](#keyed_drop)(D, H);
  - F [is nearest to](#nearest_v) a node D.

<a id="keyed_hub_drops"></a>`keyed_hub_drops`(H) if [`keyed_dropper`](#keyed_dropper)(F, H) and [`keyed_from_hub`](#keyed_from_hub)(F).

<a id="keyed_drops_past"></a>`keyed_drops_past`(F, H) either:

1. if [`keyed_dropper`](#keyed_dropper)(F, H), unless [`keyed_ring`](#keyed_ring)(F);
2. if all of:
   - F [has a call to](js-effects.rofl.md#eff_calls) G;
   - [`keyed_drops_past`](#keyed_drops_past)(G, H);
   - unless [`keyed_ring`](#keyed_ring)(F).

`keyed_drops_in` of F and H is read through its rules and never stored.

<a id="keyed_drops_in"></a>`keyed_drops_in`(F, H) either:

1. if [`keyed_to_hub`](#keyed_to_hub)(F) and [`keyed_hub_drops`](#keyed_hub_drops)(H);
2. if [`keyed_drops_past`](#keyed_drops_past)(F, H).

> What a run may remove from a collection is asked of a few functions; the calls are walked down from those alone,
> and only into a function that may remove anything (`drops_any`, one row a function): the pairs of every function
> with every function it reaches grew with the square of the corpus.

`keyed_dropper`(G) if [`keyed_drop`](#keyed_drop)(D, something) and G [is nearest to](#nearest_v) a node D.

<a id="drops_any"></a>`drops_any`(G) either:

1. if [`keyed_dropper`](#keyed_dropper)(G);
2. if G [has a call to](js-effects.rofl.md#eff_calls) H and [`drops_any`](#drops_any)(H).

<a id="dcall"></a>`dcall`(F, H) if a node F [has a call to](js-effects.rofl.md#eff_calls) H and [`drops_any`](#drops_any)(H).

> (a `closure` of `dcall` is stored whole on mesh, whoever asks: 74 M pairs over 900 files of vscode)

<a id="dwalk_v"></a>`dwalk_v`(G, N) either:

1. if all of:
   - [`keyed_vdrop_at`](#keyed_vdrop_at)(something, something, Q, something);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - [`drops_any`](#drops_any)(G);
   - N is G;
2. if [`dwalk_v`](#dwalk_v)(G, F) and [`dcall`](#dcall)(F, N).

<a id="dwalk_p"></a>`dwalk_p`(F, N) either:

1. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, something);
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) F;
   - [`drops_any`](#drops_any)(F);
   - N is F;
2. if [`dwalk_p`](#dwalk_p)(F, G) and [`dcall`](#dcall)(G, N).

<a id="keyed_sure"></a>`keyed_sure`(G, H, P) if all of:
  - [`keyed_sure_at`](#keyed_sure_at)(G, H, P, K);
  - unless [`keyed_early`](#keyed_early)(G, K);
  - unless [`keyed_g_drops`](#keyed_g_drops)(G, H).

<a id="keyed_fill_call"></a>`keyed_fill_call`(C, P, J) if all of:
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at an index I;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
  - [`keyed_drop`](#keyed_drop)(D, H).

<a id="keyed_before_put"></a>`keyed_before_put`(C, J, Q) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J);
  - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
  - [`keyed_born`](#keyed_born)(H, Body);
  - [`body`](#body)(Ct, Body);
  - a node Body [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - L < J;
  - Ct [is nearest to](#nearest_v) a node Q;
  - S [runs within the step](js-structure.rofl.md#step_in) Q.

<a id="keyed_lost_ctor"></a>`keyed_lost_ctor`(C, J) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J);
  - [`keyed_pair`](#keyed_pair)(C, D);
  - unless [`keyed_differs`](#keyed_differs)(D, C);
  - unless [`keyed_drop_early`](#keyed_drop_early)(C, J, D);
  - unless [`keyed_healed`](#keyed_healed)(C, D).

<a id="keyed_drop_early"></a>`keyed_drop_early`(C, J, D) if [`keyed_before_put`](#keyed_before_put)(C, J, D).

`keyed_target`(M) if all of:
  - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, something);
  - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at some index;
  - [`body`](#body)(M, B).

`keyed_lost_ctor`(C, J) either:

1. if all of:
   - [`keyed_before_put`](#keyed_before_put)(C, J, Q);
   - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at some index;
   - [`body`](#body)(M, B);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - [`keyed_runs_m`](#keyed_runs_m)(G, M);
2. if all of:
   - [`keyed_before_put`](#keyed_before_put)(C, J, Q);
   - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at some index;
   - [`body`](#body)(M, B);
   - [`runs_unknown`](#runs_unknown)(Q);
   - [`keyed_open_to`](#keyed_open_to)(M);
3. if all of:
   - [`keyed_fill_ctor`](#keyed_fill_ctor)(C, J);
   - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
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
  - a node Gb [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - S [runs within the step](js-structure.rofl.md#step_in) D;
  - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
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
  - a node Gb [runs in order](js-structure.rofl.md#seq_at) at an index J a step S;
  - L <= J;
  - J <= K;
  - S [runs within the step](js-structure.rofl.md#step_in) Q.

<a id="keyed_heal_broken"></a>`keyed_heal_broken`(C, D) either:

1. if [`keyed_heal_span`](#keyed_heal_span)(C, D, C);
2. if all of:
   - [`keyed_heal_span`](#keyed_heal_span)(C, D, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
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
  - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at an index I;
  - B [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - J < L;
  - L <= I;
  - M [is nearest to](#nearest_v) B.

<a id="keyed_pspan_top"></a>`keyed_pspan_top`(C, J, S) if all of:
  - [`keyed_fill`](#keyed_fill)(C, J);
  - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at an index I;
  - B [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - J < L;
  - L <= I;
  - unless B [is inside a function](js-controlflow.rofl.md#in_fn).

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
   - an invocation C [reads the keyed holder](#keyed_read_site) some node in a node B at an index I;
   - a step S [runs within the step](js-structure.rofl.md#step_in) D;
   - B [runs in order](js-structure.rofl.md#seq_at) at an index L S;
   - J < L;
   - L <= I;
2. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
3. if all of:
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) F;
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
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - [`keyed_runs_out`](#keyed_runs_out)(G).

`keyed_lost`(C, J) if all of:
  - [`keyed_outside_at`](#keyed_outside_at)(C, J);
  - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
  - [`keyed_made`](#keyed_made)(H, X);
  - [`keyed_handed`](#keyed_handed)(X).

<a id="keyed_leaves"></a>`keyed_leaves`(C, J) either:

1. if all of:
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - [`at`](#at)(C, File, something);
   - unless G [is defined in](js-callgraph.rofl.md#fn_file) File;
2. if all of:
   - [`keyed_pbetween`](#keyed_pbetween)(C, J, Q);
   - an invocation Q [may run](js-answers.rofl.md#may_run) G;
   - [`at`](#at)(C, File, something);
   - [`at`](#at)(G, File, something);
   - [`keyed_crosses`](#keyed_crosses)(G).

`keyed_lost`(C, J) either:

1. if all of:
   - [`keyed_leaves`](#keyed_leaves)(C, J);
   - an invocation C [reads the keyed holder](#keyed_read_site) H in some node at some index;
   - [`keyed_made`](#keyed_made)(H, X);
   - a node X [is handed out](js-surface.rofl.md#handed_out);
2. if all of:
   - [`keyed_outside_at`](#keyed_outside_at)(C, J);
   - [`keyed_drop_may`](#keyed_drop_may)(C, J, D);
   - G [is nearest to](#nearest_v) a node D;
   - [`keyed_open_to`](#keyed_open_to)(G).

`keyed_again`(C, J, M) if all of:
  - [`keyed_fill`](#keyed_fill)(C, J);
  - [`keyed_shared`](#keyed_shared)(C, H);
  - an invocation C [reads the keyed holder](#keyed_read_site) H in a node B at some index;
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
  - Y [holds the node](#node_of) N;
  - C [passes](#arg_at) a node V at 1.

`keyed_read`(C, V) if all of:
  - [`keyed_on`](#keyed_on)(C, X, P, Get);
  - [`keyed_store`](#keyed_store)(P, something, Get);
  - C [passes](#arg_at) a node Y at 0;
  - Y [holds the node](#node_of) N;
  - [`keyed_put_obj`](#keyed_put_obj)(X, N, V);
  - unless an invocation C [is given](js-structure.rofl.md#argument_at) at 1 some node.

`from_value`(C, V) if [`keyed_read`](#keyed_read)(C, V).

> the walks: position 0 of the head's pattern is a key, position 1 a value;
> forEach's callback takes (value, key)

<a id="keyed_walk"></a>`keyed_walk`(S, D, X) if all of:
  - [`iterates`](#iterates)(S, H, R);
  - a node S [is a for of](js-structure.rofl.md#for_of);
  - [`parent`](#parent)(H, D);
  - [`decl`](#decl)(D, something);
  - a node R [holds the node](#node_of) X;
  - [`keyed_obj`](#keyed_obj)(X, something).

<a id="keyed_walk_at"></a>`keyed_walk_at`(E, D, Pos) if all of:
  - [`keyed_walk`](#keyed_walk)(something, D, something);
  - a node D [destructures](#destructures_at) Local at Pos in File;
  - D [is read by its name](#binder_read) Local in File at a node E.

`from_value`(E, V) if all of:
  - [`keyed_walk`](#keyed_walk)(something, D, X);
  - [`keyed_put`](#keyed_put)(X, something, V);
  - [`keyed_walk_at`](#keyed_walk_at)(E, D, 1).

A node may be as `lit` K if all of:
  - [`keyed_walk`](#keyed_walk)(something, D, X);
  - [`keyed_put`](#keyed_put)(X, K, something);
  - [`keyed_walk_at`](#keyed_walk_at)(it, D, 0).

`from_value`(E, V) if all of:
  - [`keyed_walk`](#keyed_walk)(something, D, X);
  - [`keyed_put_obj`](#keyed_put_obj)(X, something, V);
  - [`keyed_walk_at`](#keyed_walk_at)(E, D, 1).

A node may be as `node` N if all of:
  - [`keyed_walk`](#keyed_walk)(something, D, X);
  - [`keyed_put_obj`](#keyed_put_obj)(X, N, something);
  - [`keyed_walk_at`](#keyed_walk_at)(it, D, 0).

<a id="keach"></a>`keach`(C, F, X) if all of:
  - [`keyed_on`](#keyed_on)(C, X, something, "forEach");
  - an invocation C [passes](#arg_at) a node Y at 0;
  - Y [holds the node](#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="keyed_each_at"></a>`keyed_each_at`(U, C, X, Pos) if all of:
  - [`keach`](#keach)(C, F, X);
  - F [takes](#param_of) Name at Pos;
  - F [uses](#param_use) Name at a node U.

`from_value`(U, V) if [`keyed_each_at`](#keyed_each_at)(U, something, X, 0) and [`keyed_put`](#keyed_put)(X, something, V).

A node may be as `lit` K if [`keyed_each_at`](#keyed_each_at)(it, something, X, 1) and [`keyed_put`](#keyed_put)(X, K, something).

`from_value`(U, V) if [`keyed_each_at`](#keyed_each_at)(U, something, X, 0) and [`keyed_put_obj`](#keyed_put_obj)(X, something, V).

A node may be as `node` N if [`keyed_each_at`](#keyed_each_at)(it, something, X, 1) and [`keyed_put_obj`](#keyed_put_obj)(X, N, something).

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

1. if a node E [holds the node](#node_of) N, unless [`keyed_viewed`](#keyed_viewed)(E);
2. if [`keyed_holds`](#keyed_holds)(E, V) and a node V [holds the node](#node_of) N.

<a id="read_holds_lit"></a>`read_holds_lit`(E, L) either:

1. if all of:
   - a node E [holds the literal](#lit_of) L;
   - unless [`keyed_viewed`](#keyed_viewed)(E);
   - unless [`member_viewed`](#member_viewed)(E);
2. if all of:
   - [`member_viewed`](#member_viewed)(E);
   - a node E [holds the literal](#lit_of) L;
   - L differs from `undefined`.

> and what the walk brings there from another function; a read of a Map goes by the order alone

`read_holds_lit`(E, L) if all of:
  - [`value_asked`](js-api-effects.rofl.md#value_asked)(E);
  - a node E [is found to be](js-walk-values.rofl.md#lit_at) L;
  - L differs from `undefined`;
  - unless [`keyed_viewed`](#keyed_viewed)(E);
  - unless [`keyed_call_at`](#keyed_call_at)(E).

<a id="keyed_call_at"></a>`keyed_call_at`(C) if [`keyed_on`](#keyed_on)(C, something, something, something).

`read_holds_lit`(N, X) either:

1. if [`member_may_lack`](#member_may_lack)(N) and X is `undefined`;
2. if all of:
   - [`member_unset`](#member_unset)(N, O, Key);
   - [the member](#member_value) Key of a node O holds a node V;
   - V [holds the literal](#lit_of) `undefined`;
   - X is `undefined`;
3. if [`keyed_holds`](#keyed_holds)(N, V) and a node V [holds the literal](#lit_of) X;
4. if [`keyed_holds_key`](#keyed_holds_key)(N, X);
5. if all of:
   - [`keyed_read`](#keyed_read)(N, something);
   - X is `undefined`;
   - unless [`keyed_present`](#keyed_present)(N).

## 8. Reading a property off a value

> An object literal and a class are identical to the question "can it answer
> `.k`". `member_value` names the node a member HOLDS and judges nothing about
> it; what that node may be is `may_be_lit`/`may_be_node`, one step later.

In the code:

<a id="obj_lit"></a>A node is an object literal if [`object`](#object)(it), unless [`decl`](#decl)(it, `enum`).

> the members of an object literal: a property holds a value, a method is itself a function

<a id="obj_prop"></a>A node has the property P holding a node V if all of:
  - it [is an object literal](#obj_lit);
  - [`has`](js-jsx.rofl.md#has)(it, P) in the value;
  - [`value`](#value)(P, V).

<a id="obj_method"></a>`obj_method`(O, a [function](js-callgraph.rofl.md#fn_node) M) if a node O [is an object literal](#obj_lit) and [`has`](js-jsx.rofl.md#has)(O, M) in the value.

In the flow:

<a id="obj_like"></a>A node O is object like either:

1. if O [is an object literal](#obj_lit);
2. if [`class`](#class)(O).

> An INSTANCE is not its class. The class node is the class object (`C`, and
> `this` in a static member); `made(E, C)` is the instance the `new` at E makes
> (section 12), `inst(C)` the one code outside the model makes; each answers the
> prototype half and whatever is written onto it.

The member Key of a node I holds a node V if [`isa`](#isa)(I, CD) and [the instance member](#class_member_proto) Key of a class CD is V.

> `arguments[I]` in a function is what its calls hand it at I

<a id="args_read"></a>`args_read`(N, F, I) if all of:
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`ref`](#ref)(O, "arguments");
  - N [selects](#selects) I;
  - `int` is type_of(I);
  - F [is nearest to](#nearest_v) N.

`from_value`(N, X) if all of:
  - [`applies`](#applies)(C, F);
  - [`args_read`](#args_read)(N, F, I);
  - an invocation C [passes](#arg_at) a node X at an index I.

> `super.m` in an instance method is m of the base class's prototype
> (the read and the base class joined once, by the key: from each new member of a class, the reads were walked again)

<a id="super_read"></a>`super_read`(N, B, Key) if all of:
  - [`super`](#super)(S);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node S;
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](#class_method_of) M;
  - [the super](#super_of) of CD is a class B;
  - N [selects](#selects) Key;
  - unless [`static`](#static)(M).

A node may be as `node` a node V if [`super_read`](#super_read)(it, B, Key) and [the instance member](#class_member_proto) Key of a class B is V.

The plain member Key of a node I is a node V if [`isa`](#isa)(I, something) and [the member](#member_value) Key of I holds V.

The member Key of a node O holds a node V either:

1. if all of:
   - [`obj_method`](#obj_method)(O, M);
   - a node M [spells](js-structure.rofl.md#key_name) Key;
   - V is M;
2. if O [has the property](#obj_prop) P holding V and P [spells](js-structure.rofl.md#key_name) Key;
3. if O [has the open method](#class_method) V and V [spells](js-structure.rofl.md#key_name) Key.

> A member written is a member read, flow-insensitively — `assigns` one step
> over. `plain_assign` is load-bearing: `+=` evaluates to a sum. The object may be
> another file's: the write is published for it (domains/cs/software/code/js/rules/js-surface.rofl) and read back.

<a id="mwrite_at"></a>`mwrite_at`(Obj, Key, V) if all of:
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - L [selects](#selects) Key;
  - [`assign`](#assign)(X, L, V);
  - X [is plain](#plain_assign);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(X);
  - unless [`entry_write`](#entry_write)(L, something).

> `o.k ||= v` (and `&&=`, `??=`) may write v; `[o.k] = xs`, `({ a: o.k } = src)`, `for (o.k of xs)` write what the
> model does not follow: the member may be open

`mwrite_at`(Obj, Key, R) if all of:
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - L [selects](#selects) Key;
  - [`logical`](#logical)(X, something, L, R);
  - [`assign`](#assign)(X, L, something).

In the code:

<a id="mwrite_odd"></a>`mwrite_odd`(N) if all of:
  - [`written_target`](#written_target)(N);
  - a node N [reads a key of](js-structure.rofl.md#object_of) some node;
  - unless [`assign_op`](js-structure.rofl.md#assign_op)(something, N, something).

In the flow:

`mwrite_at`(Obj, Key, N) if all of:
  - [`mwrite_odd`](#mwrite_odd)(N);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - N [selects](#selects) Key.

A node may be as `open` `open` if [`mwrite_odd`](#mwrite_odd)(it).

`mwrite`(O, Key, V) if [`mwrite_at`](#mwrite_at)(Obj, Key, V) and [`own_node`](#own_node)(Obj, O).

The member Key of a node O holds a node V if [`mwrite`](js-concat.rofl.md#mwrite)(O, Key, V).

> A write onto an INPUT (`this.x = v`, `o.x = v` with `o` a parameter) is the function's summary: it lands on what
> the input is at each call, the receiver or the argument, and nowhere else. A value that is the function's own
> input is named apart (`wsum_in`) and becomes this call's argument; a write onto the caller's input is the
> caller's summary in turn, so a summary composes through its callees and a recursion is a fixpoint.

<a id="wsum"></a>`wsum`(G, S, Key, `node`, X) if all of:
  - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
  - a node Obj [may be](js-api-effects.rofl.md#may_be) as `input` S;
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj);
  - a node V [may be](js-api-effects.rofl.md#may_be) as `node` X.

> an instance a call made is written with its label: kept in a field it is still that call's instance

`wsum`(G, S, Key, N, X) either:

1. if all of:
   - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
   - a node Obj [may be](js-api-effects.rofl.md#may_be) as `input` S;
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `inst` X;
   - N is `inst`;
2. if all of:
   - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
   - a node Obj [may be](js-api-effects.rofl.md#may_be) as `input` S;
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `lit` X;
   - N is `lit`;
3. if all of:
   - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
   - a node Obj [may be](js-api-effects.rofl.md#may_be) as `input` S;
   - [`input_of`](#input_of)(S, G);
   - [`inside`](#inside)(G, Obj);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `input` X;
   - N is `input`;
   - unless [`input_of`](#input_of)(X, G).

<a id="wsum_in"></a>`wsum_in`(G, S, Key, X) if all of:
  - [`mwrite_sum`](#mwrite_sum)(Obj, Key, V);
  - a node Obj [may be](js-api-effects.rofl.md#may_be) as `input` S;
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj);
  - a node V [may be](js-api-effects.rofl.md#may_be) as `input` X;
  - [`input_of`](#input_of)(X, G).

> A KEY THE CODE COMPUTES is kept as the key, not as each literal it may be. A parameter (`target[key] =
> clone(source[key])`) is the caller's to say: the summary keeps it (`wk`), a value read off an input at the same
> key stays paired with it (`wkp`), and each call writes the keys it hands, each the value under that key. Any other
> (`source[keys[k]]`) is `kx(P)`, read as one value, `pfield(S, kx(P))`, which says what the input holds at any key P
> may be. Read as every literal, each key took every value: Chart.js's clone and _merger wrote 125 x 125 per target.

In the code:

<a id="key_by_param"></a>`key_by_param`(N, P, KV) if all of:
  - a node N [has the computed key](#computed_key) P;
  - F [uses](#param_use) Name at P;
  - F [takes](#param_of) Name at an index I;
  - [`input_param`](#input_param)(KV, F, I).

In the flow:

<a id="key_param"></a>`key_param`(N, KV) if [`key_by_param`](#key_by_param)(N, something, KV).

> any other key the code computes is any key it may be (`kx(P)`), one value for the read and not one for each key

`key_param`(N, kx(P)) if all of:
  - a node N [has the computed key](#computed_key) P;
  - unless [`literal`](#literal)(P, something);
  - unless [`key_by_param`](#key_by_param)(N, P, something);
  - unless [`symbol_key`](#symbol_key)(P, something).

<a id="kxlit"></a>`kxlit`(P, K) if all of:
  - some node [has the computed key](#computed_key) P;
  - [`lit_key`](#lit_key)(P, K);
  - unless [`literal`](#literal)(P, something).

<a id="kxkey"></a>`kxkey`(kx(P), K) if [`kxlit`](#kxlit)(P, K).

<a id="keylit"></a>`keylit`(KT, K) if [`kxkey`](#kxkey)(KT, K).

<a id="sel_sum"></a>`sel_sum`(N, Key) if N [selects](#selects) Key, unless [`key_param`](#key_param)(N, something).

> the selection paired with its key's param first: a new `may_be(P, lit, Key)` then reads it by (P, Key)

<a id="sel_param"></a>`sel_param`(N, P, Key) if [`key_by_param`](#key_by_param)(N, P, something) and N [selects](#selects) Key.

`sel_sum`(N, Key) if [`sel_param`](#sel_param)(N, P, Key) and a node P [may be](js-api-effects.rofl.md#may_be) as `lit` Key.

<a id="mwrite_sum"></a>`mwrite_sum`(Obj, Key, V) either:

1. if all of:
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
   - [`sel_sum`](#sel_sum)(L, Key);
   - [`assign`](#assign)(X, L, V);
   - X [is plain](#plain_assign);
   - unless [`store_sym`](js-surface.rofl.md#store_sym)(X);
   - unless [`entry_write`](#entry_write)(L, something);
2. if all of:
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
   - [`sel_sum`](#sel_sum)(L, Key);
   - [`open_write`](js-structure.rofl.md#open_write)(V, L).

<a id="mwrite_k"></a>`mwrite_k`(Obj, KV, V) if all of:
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - [`key_param`](#key_param)(L, KV);
  - [`assign`](#assign)(X, L, V);
  - X [is plain](#plain_assign);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(X);
  - unless [`entry_write`](#entry_write)(L, something).

> the value read off a parameter at the key parameter: what `wkp` keeps paired with the key

<a id="pf_keyed"></a>`pf_keyed`(pfield(S, KV)) if all of:
  - [`key_param`](#key_param)(N, KV);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - F [uses](#param_use) Name at O;
  - F [takes](#param_of) Name at an index I;
  - [`input_param`](#input_param)(S, F, I).

<a id="wk_put"></a>`wk_put`(G, S, KV, V) if all of:
  - [`mwrite_k`](#mwrite_k)(Obj, KV, V);
  - a node Obj [may be](js-api-effects.rofl.md#may_be) as `input` S;
  - [`input_of`](#input_of)(S, G);
  - [`inside`](#inside)(G, Obj).

<a id="wk"></a>`wk`(G, S, KV, N, X) either:

1. if [`wk_put`](#wk_put)(G, S, KV, V), [`own_node`](#own_node)(V, X), and N is `node`;
2. if all of:
   - [`wk_put`](#wk_put)(G, S, KV, V);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `lit` X;
   - N is `lit`.

> the value written, an input of another function: a parameter, a `this`, a field, a hop; or what an input holds at
> a key, but not an input read at this key, whose literal reads it already stands for

`wk`(G, S, KV, N, E) either:

1. if all of:
   - [`wk_put`](#wk_put)(G, S, KV, V);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `input` param(F, I);
   - N is `input`;
   - E is param(F, I);
   - unless [`input_of`](#input_of)(param(F, I), G);
2. if all of:
   - [`wk_put`](#wk_put)(G, S, KV, V);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `input` this(M);
   - N is `input`;
   - E is this(M);
   - unless [`input_of`](#input_of)(this(M), G);
3. if all of:
   - [`wk_put`](#wk_put)(G, S, KV, V);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `input` field(M, K);
   - N is `input`;
   - E is field(M, K);
   - unless [`input_of`](#input_of)(field(M, K), G);
4. if all of:
   - [`wk_put`](#wk_put)(G, S, KV, V);
   - a node V [may be](js-api-effects.rofl.md#may_be) as `input` pfield(Src, K);
   - N is `input`;
   - E is pfield(Src, K);
   - unless [`kread_src`](#kread_src)(Src, KV).

<a id="kread_src"></a>`kread_src`(Src, KV) if [`pf_keyed`](#pf_keyed)(pfield(Src, KV)).

<a id="wkp"></a>`wkp`(G, S, KV, Src) if [`wk_put`](#wk_put)(G, S, KV, V) and a node V [may be](js-api-effects.rofl.md#may_be) as `input` pfield(Src, KV).

<a id="wk_in"></a>`wk_in`(G, S, KV, X) if all of:
  - [`wk_put`](#wk_put)(G, S, KV, V);
  - a node V [may be](js-api-effects.rofl.md#may_be) as `input` X;
  - [`input_of`](#input_of)(X, G).

<a id="winput"></a>`winput`(G, S) either:

1. if [`wk`](#wk)(G, S, something, something, something);
2. if [`wk`](#wk)(G, something, S, something, something) and [`input_param`](#input_param)(S, something, something);
3. if [`wkp`](#wkp)(G, S, something, something);
4. if [`wkp`](#wkp)(G, something, S, something) and [`input_param`](#input_param)(S, something, something);
5. if [`wk_in`](#wk_in)(G, S, something, something);
6. if [`wk_in`](#wk_in)(G, something, S, something) and [`input_param`](#input_param)(S, something, something);
7. if [`wk_in`](#wk_in)(G, something, something, S).

> a key of the function's own making, or a parameter of a function inside it (`methods.forEach((m) => { this[m] =
> ... })`), is each literal it may be, whatever the call

<a id="wkey"></a>`wkey`(G, S, K) either:

1. if [`wk`](#wk)(G, S, KV, something, something) and [`keylit`](#keylit)(KV, K);
2. if [`wkp`](#wkp)(G, S, KV, something) and [`keylit`](#keylit)(KV, K);
3. if [`wk_in`](#wk_in)(G, S, KV, something) and [`keylit`](#keylit)(KV, K).

`winput`(G, S) either:

1. if [`wsum`](#wsum)(G, S, something, something, something);
2. if [`wsum_in`](#wsum_in)(G, S, something, something);
3. if [`wsum_in`](#wsum_in)(G, something, something, S);
4. if [`wruns`](#wruns)(G, S, something, something);
5. if [`on_in`](#on_in)(G, S, something).

<a id="wthis"></a>`wthis`(G, S) if [`winput`](#winput)(G, S) and [`input_this`](#input_this)(S, G).

`wkey`(G, S, Key) either:

1. if [`wsum`](#wsum)(G, S, Key, something, something);
2. if [`wsum_in`](#wsum_in)(G, S, Key, something);
3. if [`wruns`](#wruns)(G, S, M, SM) and [`wsum`](#wsum)(M, SM, Key, something, something);
4. if [`on_in`](#on_in)(G, S, MKey) and [`key_runs`](#key_runs)(MKey, Key).

> What the callee's input is at THIS call: the argument; the instance a `new` makes; the caller's own `this` for
> `super`; at a call on a receiver (`r.m()`, a getter), each instance `r` may be whose class finds the callee under
> the key (`lookup`): which method runs is the instance's to decide, not the call's.

In the code:

<a id="super_recv"></a>`super_recv`(C) either:

1. if [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node N and [`super`](#super)(N);
2. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - [`member`](#member)(N, something, something);
   - a node N [reads a key of](js-structure.rofl.md#object_of) a node R;
   - [`super`](#super)(R).

In the flow:

<a id="recv_key"></a>`recv_key`(C, R, Key) either:

1. if all of:
   - [`recv_call`](#recv_call)(C, R);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - N [selects](#selects) Key;
2. if all of:
   - C [reads through the accessor](js-controlflow.rofl.md#accessor_read) some node;
   - C [reads a key of](js-structure.rofl.md#object_of) R;
   - C [selects](#selects) Key.

<a id="proto_lookup"></a>`proto_lookup`(CD, Key, G) if all of:
  - [the instance member](#class_member_proto) Key of a class CD is a node V;
  - CD [is a class](#class_like);
  - [`own_node`](#own_node)(V, G).

<a id="applies"></a>`applies`(C, G) either:

1. if a call C [resolves to](js-callgraph.rofl.md#resolves) G;
2. if [`new_of`](js-callgraph.rofl.md#new_of)(C, CD) in the flow and [the constructor](#ctor_of) of a class CD is G.

> a value the writer was handed: on the label too, read off the argument of each call of the writer, and of its
> callers' where they hand on what they were handed (`this.state.set(x)` in `update(x)`)

<a id="lset_in"></a>`lset_in`(C2, O, Key, F2, J) if all of:
  - [`lset_at`](#lset_at)(C3, I, C2, O, Key);
  - an invocation C3 [passes](#arg_at) a node X at an index I;
  - X [may be](js-api-effects.rofl.md#may_be) as `input` T;
  - [`input_param`](#input_param)(T, F2, J).

<a id="lset_at"></a>`lset_at`(C3, I, C2, O, Key) if [`lset_in`](#lset_in)(C2, O, Key, F, I) and [`applies`](#applies)(C3, F).

> What a callee writes that its inputs do not decide (a node or a literal of its own) is not copied into the caller:
> the caller's summary says which function's own writes land on which of its inputs (`wruns`; where a
> call on the input decides the method, the key in `on_in` and the class in `cls_runs`), and an instance reads them where they were written.

<a id="wconst"></a>`wconst`(G, S) if [`wsum`](#wsum)(G, S, something, `node` or `inst` or `lit`, something).

<a id="wruns"></a>`wruns`(G, S, G, S) if [`wconst`](#wconst)(G, S).

> Where a call on the input decides the method, the input says only the key it is called with (`on_in`), and the
> class says what its method under that key runs (`cls_runs`); the two meet where an instance lands. Said per class
> in every function that hands the input on, `dispose` of every class reached every helper that disposes an
> argument: over the whole of vscode/src/vs the world did not converge (f_runs_by_class_were_copied_into_every_caller).

<a id="on_in"></a>`on_in`(H, T, MKey) if all of:
  - [`recv_key`](#recv_key)(C, R, MKey);
  - a node R [may be](js-api-effects.rofl.md#may_be) as `input` T;
  - [`input_of`](#input_of)(T, H);
  - [`runs_key`](#runs_key)(MKey).

<a id="cls_runs"></a>`cls_runs`(CD, MKey, M, SM) either:

1. if all of:
   - [`proto_lookup`](#proto_lookup)(CD, MKey, G);
   - [`input_this`](#input_this)(S, G);
   - [`wruns`](#wruns)(G, S, M, SM);
2. if all of:
   - [`proto_lookup`](#proto_lookup)(CD, MKey, G);
   - [`input_this`](#input_this)(S, G);
   - [`on_in`](#on_in)(G, S, K);
   - [`cls_runs`](#cls_runs)(CD, K, M, SM).

<a id="runs_key"></a>`runs_key`(MKey) if [`cls_runs`](#cls_runs)(something, MKey, something, something).

<a id="key_runs"></a>`key_runs`(MKey, Key) if [`cls_runs`](#cls_runs)(something, MKey, M, SM) and [`wsum`](#wsum)(M, SM, Key, something, something).

<a id="lands"></a>`lands`(I, M2, SM2) either:

1. if all of:
   - [`meth_on`](#meth_on)(I, something, M);
   - [`wthis`](#wthis)(M, S);
   - [`wruns`](#wruns)(M, S, M2, SM2);
2. if all of:
   - [`meth_on`](#meth_on)(I, C, M);
   - [`wthis`](#wthis)(M, S);
   - [`on_in`](#on_in)(M, S, MKey);
   - [`cls_runs`](#cls_runs)(C, MKey, M2, SM2).

<a id="inst_put"></a>`inst_put`(I, Key, N, X) either:

1. if [`lands`](#lands)(I, M, SM), [`wsum`](#wsum)(M, SM, Key, `node`, X), and N is `node`;
2. if [`lands`](#lands)(I, M, SM), [`wsum`](#wsum)(M, SM, Key, `inst`, X), and N is `inst`;
3. if [`lands`](#lands)(I, M, SM), [`wsum`](#wsum)(M, SM, Key, `lit`, X), and N is `lit`.

> read back where a member is read at all (`member_plain`, `class_member_static`): not an array's index

<a id="holds_members"></a>`holds_members`(O) either:

1. if a node O [is an object literal](#obj_lit);
2. if a node O [is the module object of](#module_object) some file;
3. if [`isa`](#isa)(O, something);
4. if a node O [is a class](#class_like);
5. if a node O [comes out of](#external_value) some module.

A node may be as VK X if all of:
  - [`member_at_out`](#member_at_out)(it, I, Key);
  - [`inst_put`](#inst_put)(I, Key, VK, X);
  - [`holds_members`](#holds_members)(I).

> a read of a member not through `this`, joined once: from a new member value, the reads by `this` were each read to be dropped

<a id="member_at_out"></a>`member_at_out`(N, I, Key) if [`member_cp`](#member_cp)(N, I, Key), unless [`this_reads`](#this_reads)(N).

> `inst(CD)` is an instance of CD in general, `this` in its methods' bodies: what any run of its methods, its
> ancestors' and its constructor may write on it (an argument as the input, whatever any caller hands), and what is
> written onto each instance. An instance a `new` made, `made(E, CD)`, holds only what the calls made on it write.

<a id="proto_method"></a>`proto_method`(C, M) if a class C [has the method](#class_method_of) M, unless [`static`](#static)(M).

<a id="meth_on"></a>`meth_on`(I, C, M) either:

1. if a node I [stands for an instance of](#inst_of) a class C and [`proto_method`](#proto_method)(C, M);
2. if all of:
   - [`sub_inst`](#sub_inst)(SD, I);
   - a node I [stands for an instance of](#inst_of) a class C;
   - [`proto_method`](#proto_method)(SD, M).

`inst_put`(I, Key, `input`, X) if all of:
  - [`meth_on`](#meth_on)(I, something, M);
  - [`wthis`](#wthis)(M, S);
  - [`wsum`](#wsum)(M, S, Key, `input`, X).

`inst_put`(I, Key, `input`, P) if all of:
  - [`meth_on`](#meth_on)(I, something, M);
  - [`wthis`](#wthis)(M, S);
  - [`wsum_in`](#wsum_in)(M, S, Key, P).

`inst_put`(J, Key, VK, X) if all of:
  - [`inst_put`](#inst_put)(I, Key, VK, X);
  - [`made_of`](#made_of)(I, CD);
  - a node J [stands for an instance of](#inst_of) a class CD.

The member Key of a node J holds a node V if all of:
  - [`mwrite`](js-concat.rofl.md#mwrite)(I, Key, V);
  - [`made_of`](#made_of)(I, CD);
  - J [stands for an instance of](#inst_of) a class CD.

> A run of a method the model does not see writes nothing; every instance of its class says instead that the
> member may be changed there (`changed_outside`, with where): the method is handed to code outside the model
> (`cb_fn`, the module), no call in the model reaches it (`uncalled`), or a call reaches it on a receiver the model
> does not know (the call). A class handed to a call nothing resolves may be constructed there: `inst(CD)` says so
> for what its constructor writes of its arguments.

<a id="class_writes"></a>`class_writes`(CD, Key, M) if all of:
  - a class CD [has the method](#class_method_of) M;
  - [`input_this`](#input_this)(S, M);
  - [`wkey`](#wkey)(M, S, Key);
  - unless M [is a constructor](js-callgraph.rofl.md#ctor_method).

<a id="this_bound"></a>`this_bound`(C, M) if all of:
  - [`applies`](#applies)(C, M);
  - [`recv_key`](#recv_key)(C, R, something);
  - a node R [may be](js-api-effects.rofl.md#may_be) as `input` some value.

<a id="ran_out"></a>`ran_out`(M, Spec) if [`cb_fn`](js-surface.rofl.md#cb_fn)(M, Spec) and [`wthis`](#wthis)(M, something).

<a id="writes_this"></a>`writes_this`(M) if [`class_writes`](#class_writes)(something, something, M).

`ran_out`(M, N) either:

1. if all of:
   - [`writes_this`](#writes_this)(M);
   - N is `uncalled`;
   - unless [`called_fn`](js-surface.rofl.md#called_fn)(M);
2. if all of:
   - [`applies`](#applies)(N, M);
   - [`wthis`](#wthis)(M, something);
   - unless [`this_bound`](#this_bound)(N, M);
   - unless [`super_recv`](#super_recv)(N);
   - unless [`new_of`](js-callgraph.rofl.md#new_of)(N, something) in the flow.

<a id="made_out"></a>`made_out`(CD, C) if all of:
  - a call C [is unresolved](js-callgraph.rofl.md#unresolved_call) with some shape;
  - C [passes](#arg_at) a node X at some index;
  - X [holds the node](#node_of) CD;
  - inst(CD) [stands for an instance of](#inst_of) CD.

<a id="out_inst"></a>`out_inst`(inst(CD), Key, M, C) if all of:
  - [`made_out`](#made_out)(CD, C);
  - [the constructor](#ctor_of) of a class CD is M;
  - [`wthis`](#wthis)(M, S);
  - [`wsum_in`](#wsum_in)(M, S, Key, something).

<a id="changed_outside"></a>`changed_outside`(N, Key, M, Where) if all of:
  - [`member_any`](#member_any)(N, something, I, Key);
  - [`made_of`](#made_of)(I, CD);
  - [`ancestor`](#ancestor)(CD, AD);
  - [`class_writes`](#class_writes)(AD, Key, M);
  - [`ran_out`](#ran_out)(M, Where).

<a id="ancestor"></a>`ancestor`(CD, N) either:

1. if a node CD [is a class](#class_like) and N is CD;
2. if [`sub_inst`](#sub_inst)(N, I) and a node I [stands for an instance of](#inst_of) a class CD.

`changed_outside`(N, Key, M, Where) if [`out_inst`](#out_inst)(I, Key, M, Where) and [`member_any`](#member_any)(N, something, I, Key).

> Inheritance walks `super_of`, and `not own_key` makes it a LOOKUP rather
> than a union: a subclass declaring `hold` answers with its own. `own_key`
> reads the class body only, so the negation is stratified; it leads with
> `key_name` because that relation is derived and a leading kind scan re-ran
> every round. The negation is written last: until 2026-09-05 the evaluator
> read it with `Key` unbound as "no own key at all"; the kernel now defers a
> negation until its variables are bound, and the order is kept for the reader.

<a id="own_key"></a>A class owns the key Key if a node M [spells](js-structure.rofl.md#key_name) Key and it [has the open method](#class_method) M.

The member Key of a node CD holds a node V if all of:
  - [the super](#super_of) of CD is a class SD;
  - [the member](#member_value) Key of SD holds V;
  - unless CD [owns the key](#own_key) Key.

> The key an expression selects. Static and computed collapse here:
> `may_be_lit` closes the distance for `o[k]`.

`member_node_v` of A is read through its rules and never stored.

<a id="selects"></a>A node selects Key if it [names the key](js-structure.rofl.md#prop_name) of some node Key.

In the code:

A node

- <a id="computed_key"></a>has the computed key P if [`member_expr`](#member_expr)(it, something, P).
- has the computed key E if some node [holds in its pattern](#pat_in) P and it, and [`pat_computed`](#pat_computed)(P, it, E).

In the flow:

N selects Key if [`selects_c`](#selects_c)(N, Key).

> the keys a computed key may select (`o[k]`)

<a id="selects_c"></a>`selects_c`(N, Key) if a node N [has the computed key](#computed_key) P and [`lit_key`](#lit_key)(P, Key).

> the key a value computed as a key names (js-structure.rofl, key_index): a digit string is the index, `true` and
> `null` their names, a number that is not an integer and a bigint the property their text names

<a id="lit_key"></a>`lit_key`(P, Key) if all of:
  - a node P [holds the literal](#lit_of) Key;
  - some node [has the computed key](#computed_key) P;
  - `int` is type_of(Key);
  - unless [`counts`](#counts)(P).

> `for (let i = 0; i < xs.length; i++) use(xs[i])`: i is no 0 there, but any

In the code:

<a id="counts"></a>`counts`(P) if all of:
  - [`counter`](#counter)(D);
  - a node P [sees](#sees_binder) D;
  - some node [has the computed key](#computed_key) P.

<a id="counter"></a>`counter`(D) either:

1. if [`unary`](#unary)(something, "++" or "--", X) and a node X [sees](#sees_binder) D;
2. if [`compound_write`](js-structure.rofl.md#compound_write)(something, L) and a node L [sees](#sees_binder) D.

In the flow:

`lit_key`(P, Key) either:

1. if all of:
   - a node P [holds the literal](#lit_of) Key;
   - some node [has the computed key](#computed_key) P;
   - `string` is type_of(Key);
   - unless [`key_index`](js-structure.rofl.md#key_index)(Key, something);
2. if all of:
   - a node P [holds the literal](#lit_of) S;
   - some node [has the computed key](#computed_key) P;
   - [`key_index`](js-structure.rofl.md#key_index)(S, Key);
3. if all of:
   - a node P [holds the literal](#lit_of) X;
   - some node [has the computed key](#computed_key) P;
   - [`key_word`](js-structure.rofl.md#key_word)(X, Key);
4. if all of:
   - a node P [holds the literal](#lit_of) Key;
   - some node [has the computed key](#computed_key) P;
   - `atom` is type_of(Key);
   - unless [`key_word`](js-structure.rofl.md#key_word)(Key, something);
5. if a node P [holds the literal](#lit_of) float(Key) and some node [has the computed key](#computed_key) P;
6. if [`neg_key`](#neg_key)(P, Key) and some node [has the computed key](#computed_key) P;
7. if all of:
   - a node P [holds the literal](#lit_of) bigint(Key);
   - some node [has the computed key](#computed_key) P;
   - unless [`key_index`](js-structure.rofl.md#key_index)(Key, something);
8. if all of:
   - a node P [holds the literal](#lit_of) B;
   - some node [has the computed key](#computed_key) P;
   - [`big_index`](#big_index)(B, Key).

In the code:

<a id="big_index"></a>`big_index`(B, I) if [`key_index`](js-structure.rofl.md#key_index)(S, I) and B is bigint(S).

In the flow:

`selects_c`(N, Key) if a node P [is the well known symbol](#symbol_ref) Key and a node N [has the computed key](#computed_key) P.

> a symbol of the program's own (`const kRec = Symbol('rec')`, then `this[kRec]`): the key is the call that made it, the
> same value wherever it flows and no other key

In the code:

<a id="own_symbol"></a>`own_symbol`(S, S) if all of:
  - [`call`](#call)(S);
  - [`callee`](js-jsx.rofl.md#callee)(S, G) in the value;
  - a node G [refers to the free](#free_global) "Symbol" in some file.

> (`Symbol.for('rec')` is the same symbol wherever the program says that name)

`own_symbol`(S, symbol_for(N)) if all of:
  - [`call`](#call)(S);
  - [`callee`](js-jsx.rofl.md#callee)(S, G) in the value;
  - a node G [names the key](js-structure.rofl.md#prop_name) of a node O "for";
  - O [refers to the free](#free_global) "Symbol" in some file;
  - [`nth`](#nth)(S, 0, X);
  - [`literal`](#literal)(X, N).

<a id="symbol_key"></a>`symbol_key`(P, S) either:

1. if [`own_symbol`](#own_symbol)(P, S) and some node [has the computed key](#computed_key) P;
2. if a node P [sees](#sees_binder) D and [`symbol_decl`](#symbol_decl)(D, S).

<a id="symbol_decl"></a>`symbol_decl`(D, K) either:

1. if [`assign`](#assign)(D, something, S) and [`own_symbol`](#own_symbol)(S, K);
2. if [`assign`](#assign)(D, something, X) and [`symbol_key`](#symbol_key)(X, K).

> and in another file: imported or required by its name, or read off the module (`symbols.kRec`)

<a id="symbol_out"></a>`symbol_out`(T, N, S) either:

1. if [`exports_value`](#exports_value)(X, N, T) and [`symbol_or_name`](#symbol_or_name)(X, S);
2. if all of:
   - [`given_out`](#given_out)(T, O);
   - a node O [has the property](#obj_prop) P holding a node X;
   - [`key`](#key)(P, N);
   - [`symbol_or_name`](#symbol_or_name)(X, S).

<a id="given_out"></a>`given_out`(T, O) either:

1. if a node L [is module exports in](#cjs_module_exports) a file T and [`assign`](#assign)(something, L, O);
2. if all of:
   - a node L [is module exports in](#cjs_module_exports) a file T;
   - [`assign`](#assign)(something, L, X);
   - a node X [sees](#sees_binder) D;
   - [`assign`](#assign)(D, something, O).

`symbol_out`(T, N, S) either:

1. if all of:
   - a node O [refers to the free](#free_global) "exports" in a file T;
   - a node L [names the key](js-structure.rofl.md#prop_name) of O a key N;
   - [`assign`](#assign)(something, L, X);
   - [`symbol_or_name`](#symbol_or_name)(X, S);
2. if all of:
   - a node O [is module exports in](#cjs_module_exports) a file T;
   - a node L [names the key](js-structure.rofl.md#prop_name) of O a key N;
   - [`assign`](#assign)(something, L, X);
   - [`symbol_or_name`](#symbol_or_name)(X, S).

<a id="symbol_or_name"></a>`symbol_or_name`(S, K) either:

1. if [`own_symbol`](#own_symbol)(S, K);
2. if [`symbol_key`](#symbol_key)(S, K).

`symbol_key`(E, S) either:

1. if all of:
   - [`symbol_out`](#symbol_out)(T, N, S);
   - a site D [means the file](js-modules.rofl.md#module_target) T;
   - a name L [imports](#imports_name) N at D in File;
   - E [reads](#ident_in) L in File;
2. if all of:
   - [`symbol_out`](#symbol_out)(T, N, S);
   - a site C [means the file](js-modules.rofl.md#module_target) T;
   - [`required_as`](#required_as)(D, C);
   - a node D [binds in its pattern](#pat_local) L at a node P in File;
   - P [names the key](js-structure.rofl.md#prop_name) of some node a key N;
   - D [is read by its name](#binder_read) L in File at E;
3. if all of:
   - [`symbol_out`](#symbol_out)(T, N, S);
   - a site C [means the file](js-modules.rofl.md#module_target) T;
   - [`required_as`](#required_as)(D, C);
   - a node O [sees](#sees_binder) D;
   - E [names the key](js-structure.rofl.md#prop_name) of O a key N;
4. if all of:
   - [`symbol_out`](#symbol_out)(T, N, S);
   - a site D [means the file](js-modules.rofl.md#module_target) T;
   - a name L [imports the namespace](#imports_ns) at D in File;
   - a node O [reads](#ident_in) L in File;
   - E [names the key](js-structure.rofl.md#prop_name) of O a key N.

<a id="required_as"></a>`required_as`(D, C) either:

1. if a node C [is a require site](js-modules.rofl.md#require_site) and [`assign`](#assign)(D, something, C);
2. if all of:
   - [`required_as`](#required_as)(B, C);
   - a node X [sees](#sees_binder) B;
   - [`assign`](#assign)(D, something, X).

In the flow:

`selects_c`(N, S) if a node N [has the computed key](#computed_key) P and [`symbol_key`](#symbol_key)(P, S).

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

1. if a node O [is an object literal](#obj_lit) and [`spread_props`](#spread_props)(O, something, something);
2. if all of:
   - a node O [is an object literal](#obj_lit);
   - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
   - [`key_expr`](#key_expr)(P, something).

<a id="obj_own_key"></a>`obj_own_key`(O, Key) if all of:
  - a node P [spells](js-structure.rofl.md#key_name) Key;
  - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
  - a node O [is an object literal](#obj_lit).

<a id="written_target"></a>`written_target`(N) either:

1. if [`assign_op`](js-structure.rofl.md#assign_op)(something, N, something);
2. if [`pattern_target`](js-structure.rofl.md#pattern_target)(N) and [`member`](#member)(N, something, something);
3. if [`pattern_target`](js-structure.rofl.md#pattern_target)(N) and [`member_expr`](#member_expr)(N, something, something);
4. if [`iterates`](#iterates)(S, N, something) and a node S [is a for of](js-structure.rofl.md#for_of);
5. if [`enumerates`](#enumerates)(something, N, something).

In the flow:

<a id="member_unset"></a>`member_unset`(N, O, Key) if all of:
  - a node O [is an object literal](#obj_lit);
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
  - [`has`](js-jsx.rofl.md#has)(CD, Q) in the value;
  - [`key`](#key)(Q, Key);
  - unless [`body`](#body)(Q, something);
  - unless [`value`](#value)(Q, something);
  - unless [`static`](#static)(Q);
  - unless [`private`](#private)(Q);
  - unless [`assign`](#assign)(Q, Q, something).

`member_unset`(N, I, Key) if all of:
  - [`isa`](#isa)(I, CD);
  - [`class_unset_field`](#class_unset_field)(CD, Key);
  - [`member_any`](#member_any)(N, something, I, Key);
  - unless [`written_target`](#written_target)(N).

> `this.k` in a method of the class: every object of the class, said by the class itself

`member_unset`(N, CD, Key) if all of:
  - [`class_unset_field`](#class_unset_field)(CD, Key);
  - [`this_member_of`](#this_member_of)(N, CD, Key);
  - unless [`written_target`](#written_target)(N).

In the code:

<a id="this_member_of"></a>`this_member_of`(N, CD, Key) if all of:
  - [`keyed_this_member`](#keyed_this_member)(N, T, Key);
  - a [function](js-callgraph.rofl.md#fn_node) M [hosts](#this_host) T;
  - [`has`](js-jsx.rofl.md#has)(CD, M) in the value;
  - unless [`static`](#static)(M).

In the flow:

<a id="object_of_class"></a>`object_of_class`(I, CD) either:

1. if [`isa`](#isa)(I, CD);
2. if [`class_unset_field`](#class_unset_field)(I, something) and CD is I.

A node may be as `lit` `undefined` if all of:
  - [`member_unset`](#member_unset)(it, something, something);
  - unless [`pat_default`](#pat_default)(it);
  - unless [`mx_set`](#mx_set)(it).

> a target with a default takes the default where the member is missing

In the code:

<a id="pat_default"></a>`pat_default`(W) if some pattern [places](#pat_place) a target W and [`assign`](#assign)(W, something, something).

> ...declared, its target is the name itself and the default an assign onto it: `const { k = 5 } = o`

`pat_default`(T) if some pattern [places](#pat_place) a target T and [`assign`](#assign)(something, T, something).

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
  - [`gives`](js-walk-effects.rofl.md#gives)(X, R) in the value;
  - a node L [names the key](js-structure.rofl.md#prop_name) of a node T Key.

In the flow:

<a id="member_dropped"></a>`member_dropped`(O, Key) either:

1. if [`unary`](#unary)(U, "delete", N) and [`member_any`](#member_any)(N, something, O, Key);
2. if [`unary`](#unary)(U, "delete", N) and [`this_member_of`](#this_member_of)(N, O, Key).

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
  - a node Body [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - L < J;
  - S [runs within the step](js-structure.rofl.md#step_in) R.

<a id="member_ctor_before"></a>`member_ctor_before`(Body, J, X) if all of:
  - [`member_ctor_set`](#member_ctor_set)(Body, something, J);
  - a node Body [runs in order](js-structure.rofl.md#seq_at) at an index L a step S;
  - L <= J;
  - S [runs within the step](js-structure.rofl.md#step_in) X.

<a id="member_ctor_this"></a>`member_ctor_this`(Body, J) either:

1. if all of:
   - [`member_ctor_before`](#member_ctor_before)(Body, J, T);
   - [`this`](#this)(T);
   - unless some node [reads a key of](js-structure.rofl.md#object_of) a node T;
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
  - an invocation Q [may run](js-answers.rofl.md#may_run) G.

<a id="member_ctor_inside"></a>`member_ctor_inside`(CD, Key, J, N) if all of:
  - [`member_field_sure`](#member_field_sure)(CD, Key, J);
  - [`keyed_ctor`](#keyed_ctor)(CD, Body);
  - [`member_ctor_before`](#member_ctor_before)(Body, J, N).

> the reader: after the write unless it is constructor code before it, or a
> function that runs before it reaches the read's function

<a id="member_ctor_read"></a>`member_ctor_read`(N, I, Key, CD, J) if all of:
  - [`member_unset`](#member_unset)(N, I, Key);
  - [`object_of_class`](#object_of_class)(I, CD);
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
  - O [is an object literal](#obj_lit);
  - [`decl`](#decl)(D, `const`);
  - [`parent`](#parent)(V, D);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index L a step V;
  - [`nth`](#nth)(B, J, X);
  - L < J;
  - [`member_assign`](#member_assign)(X, T, Key);
  - a node T [sees](#sees_binder) D;
  - unless [`repeats`](#repeats)(B, something).

In the flow:

<a id="member_const_read"></a>`member_const_read`(N, O, Key, W) if all of:
  - [`member_unset`](#member_unset)(N, O, Key);
  - [`member_const_set`](#member_const_set)(O, Key, B, J);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at an index I a step S;
  - an index J < I;
  - S [runs within the step](js-structure.rofl.md#step_in) N;
  - B [runs in order](js-structure.rofl.md#seq_at) at J a step W.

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
  - some class [has the open method](#class_method) M;
  - unless [`static`](#static)(M).

The plain member Key of a node O is a node V if O [is an object literal](#obj_lit) and [the member](#member_value) Key of O holds V.

> an array is an object too: `a[1] = v` and `a.k = v` are members of it, beside the elements it was made with

The plain member Key of a node X is a node V either:

1. if [`array`](#array)(X) and [the member](#member_value) Key of X holds V;
2. if X [is the module object of](#module_object) some file and [the member](#member_value) Key of X holds V.

The static member Key of a class CD is a node V if CD [is a class](#class_like) and [`mwrite`](js-concat.rofl.md#mwrite)(CD, Key, V).

<a id="member_obj"></a>`member_obj`(a [member access](#member_node_v) N, O, Obj) if [`bare_node`](#bare_node)(O, Obj) and N [reads a key of](js-structure.rofl.md#object_of) a node O.

> stored for a named key; where the key is computed, every object the receiver may hold by every key the expression may select was
> stored (objects.ts:158 `one[oneKeys[i]]` in vscode's equals: 5.8 K objects by 3.6 K keys, 42 of 44 M rows at 2405
> files); a reader asks it by the object and the key it holds

`member_at` of A, B, C and D is read through its rules and never stored.

<a id="member_at"></a>`member_at`(N, O, Obj, Key) either:

1. if [`member_at_s`](#member_at_s)(N, O, Obj, Key);
2. if [`selects_c`](#selects_c)(N, Key) and [`member_obj`](#member_obj)(N, O, Obj).

<a id="member_at_s"></a>`member_at_s`(N, O, Obj, Key) if [`member_obj`](#member_obj)(N, O, Obj) and a node N [names the key](js-structure.rofl.md#prop_name) of some node Key.

`from_value`(N, V) either:

1. if [`member_cp`](#member_cp)(N, Obj, Key) and [the static member](#class_member_static) Key of a class Obj is a node V;
2. if [`member_via`](#member_via)(N, something, something, Obj, Key) and [the static member](#class_member_static) Key of a class Obj is a node V;
3. if all of:
   - [`member_cp`](#member_cp)(N, Obj, Key);
   - [the plain member](#member_plain) Key of a node Obj is a node V;
   - unless [`this_reads`](#this_reads)(N);
   - unless [`getter`](js-named-calls.rofl.md#getter)(V, V) in the value;
   - unless [`setter`](js-text.rofl.md#setter)(V, V) in the value;
   - unless [`mem_misses`](#mem_misses)(V, N).

> A READ OFF AN INSTANCE. `member_at` is the object where the receiver holds it bare (`bare_node`: itself, or
> through its input), and what a member holds is read off it as above. Where the receiver holds an instance,
> `member_via`, it is read through the label: the summary of the function the label's call ran, with that
> call's own argument where the summary says a parameter. The instance stores nothing. What asks of the object
> itself (is the member set, changed outside, written) reads both: `member_any`, `member_obj_any`.

`bare_node` of E and N is read through its rules and never stored.

<a id="bare_node"></a>`bare_node`(E, N) if a node E [may be](js-api-effects.rofl.md#may_be) as `node` N.

> What a parameter is handed stays the parameter's (`input`) in `node_of`, but for code (a function, a class, a
> module) and a value that is no node of the tree (an instance): a helper every package calls is handed thousands
> of values, and each expression reading the parameter took them all (f_node_of_is_kept_not_unfolded). A reader that walks the data itself (its elements, its keys) asks `data_of`,
> which unfolds them where it asks.

`data_of` of A and B is read through its rules and never stored.

> the same without what a call's label holds (`via_node`): a template's own contents are its inputs, which a call
> maps to its arguments only through the label (`key_on`)

`bare_data` of A and B is read through its rules and never stored.

<a id="bare_data"></a>`bare_data`(E, N) if [`bare_node`](#bare_node)(E, N).

> A READ OFF A PARAMETER IS THE FUNCTION'S INPUT TOO: `pfield(S, Key)`, the Key of what the parameter S is handed.
> What a caller's object holds under Key is asked of the walk by the use (`value_asked`, js-walk-values.rofl). Where the read's object is the function's own, or an
> input of another kind, the member is copied as before (`member_cp`).

<a id="member_ob"></a>`member_ob`(a [member access](#member_node_v) N, Obj) if N [reads a key of](js-structure.rofl.md#object_of) a node O and O [may be](js-api-effects.rofl.md#may_be) as `node` Obj.

> a named key is read off every object the receiver holds; a computed one only at the keys each object has (`has_key`), which is
> all a reader of the copy joins: `one[oneKeys[i]]` in vscode's equals (objects.ts:158) was every object by every key
> of every object compared, 21 M rows each at 2405 files (f_a_computed_key_stored_every_object_by_every_key)

<a id="member_cp"></a>`member_cp`(N, Obj, Key) either:

1. if [`member_ob`](#member_ob)(N, Obj) and a node N [names the key](js-structure.rofl.md#prop_name) of some node Key;
2. if all of:
   - [`member_ob`](#member_ob)(N, Obj);
   - [`has_key`](#has_key)(Obj, Key);
   - [`selects_c`](#selects_c)(N, Key).

<a id="pread"></a>`pread`(a [member access](#member_node_v) N, S, Key) if all of:
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [may be](js-api-effects.rofl.md#may_be) as `input` S;
  - [`input_param`](#input_param)(S, something, something);
  - [`sel_sum`](#sel_sum)(N, Key);
  - unless [`this_reads`](#this_reads)(N).

> read at a key that is a parameter: `pfield(S, KV)`, what the input holds at any key KV may be, where a rule asks

<a id="preadk"></a>`preadk`(a [member access](#member_node_v) N, S, KV) if all of:
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [may be](js-api-effects.rofl.md#may_be) as `input` S;
  - [`input_param`](#input_param)(S, something, something);
  - [`key_param`](#key_param)(N, KV);
  - unless [`this_reads`](#this_reads)(N).

A node N may be as E X either:

1. if [`preadk`](#preadk)(N, S, KV), E is `input`, and X is pfield(S, KV);
2. if [`pread`](#pread)(N, S, Key), E is `input`, and X is pfield(S, Key).

> A READ OFF `this` IS THE METHOD'S INPUT TOO: `field(M, Key)`, the Key of the object the method was called on. In
> the body it is what any instance holds (`this_val`, the general case, behind `input_lit` and `input_node` as a
> parameter's is); a method that hands it out says so in its summary (`ret_field`, rules/js-surface.rofl) and
> the call reads the Key off its own receiver (`key_on`): the instance stores nothing. `this_read` is the read
> by its form, `this.key`; a computed key or `this` under another name is read as before.

In the code:

<a id="this_read"></a>`this_read`(N, M, Key) either:

1. if all of:
   - a node M [hosts](#this_host) a node T;
   - a node N [reads a key of](js-structure.rofl.md#object_of) T;
   - N [names the key](js-structure.rofl.md#prop_name) of some node Key;
   - [`method_fn`](#method_fn)(M);
   - unless [`static`](#static)(M);
2. if all of:
   - a node M [hosts](#this_host) a node T;
   - a node N [reads a key of](js-structure.rofl.md#object_of) T;
   - N [has the computed key](#computed_key) P;
   - [`symbol_key`](#symbol_key)(P, Key);
   - [`method_fn`](#method_fn)(M);
   - unless [`static`](#static)(M).

<a id="this_reads"></a>`this_reads`(N) if [`this_read`](#this_read)(N, something, something).

In the flow:

A node may be as `input` field(M, Key) if [`this_read`](#this_read)(it, M, Key).

`input_of`(field(M, Key), M) if [`this_read`](#this_read)(something, M, Key).

<a id="key_this"></a>`key_this`(R, Key, M) if all of:
  - [`key_wanted`](#key_wanted)(R, Key);
  - a node R [may be](js-api-effects.rofl.md#may_be) as `input` S;
  - [`input_this`](#input_this)(S, M).

> what an object holds under a Key, where somebody asks (`key_ask`): what was written onto it, what it holds
> plain, and where the Key is a getter there, what the getter hands out, read off the same object
> the objects a receiver is, where the call is to say which: its own, and what callers hand a parameter

`recv_obj` of A and B is read through its rules and never stored.

`recv_own` of A and B is read through its rules and never stored.

<a id="recv_own"></a>`recv_own`(R, I) if a node R [may be](js-api-effects.rofl.md#may_be) as `node` I.

<a id="recv_obj"></a>`recv_obj`(R, I) if [`recv_own`](#recv_own)(R, I).

> a Key read off what a parameter is handed, through a method or a function that hands it out, is the function's
> input as a read of the parameter is (`pfield`): the caller reads it off its own argument, through the label of
> the call that made it. Read as every object any caller hands, one helper over observables made every `.get()`
> of vscode the value of every derived (f_an_instance_keeps_its_label_through_a_field_but_not_through_a_parameter)

<a id="key_ask"></a>`key_ask`(I, Key) if [`key_wanted`](#key_wanted)(R, Key) and [`recv_obj`](#recv_obj)(R, I).

> the keys an object has, for an ask that would otherwise be made of every object for every key a reader reads

<a id="has_key"></a>`has_key`(I, Key) either:

1. if [the member](#member_value) Key of a node I holds some node;
2. if [the static member](#class_member_static) Key of a class I is some node;
3. if [`inst_put`](#inst_put)(I, Key, something, something);
4. if a node I [has the element](#array_elem) at Key some node.

<a id="key_of"></a>`key_of`(I, Key, VK, X) either:

1. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - [`inst_put`](#inst_put)(I, Key, VK, X);
   - [`holds_members`](#holds_members)(I);
2. if [`key_at`](#key_at)(I, Key, V) and [`elem_says`](#elem_says)(V, VK, X).

<a id="key_at"></a>`key_at`(I, Key, V) either:

1. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - [the plain member](#member_plain) Key of a node I is a node V;
   - unless [`getter`](js-named-calls.rofl.md#getter)(V, V) in the value;
   - unless [`setter`](js-text.rofl.md#setter)(V, V) in the value;
2. if [`key_ask`](#key_ask)(I, Key) and [the static member](#class_member_static) Key of a class I is a node V;
3. if [`key_ask`](#key_ask)(I, Key) and a node I [has the element](#array_elem) at Key a node V.

`key_of`(I, Key, VK, X) either:

1. if [`key_ask`](#key_ask)(I, Key), `int` is type_of(Key), and [`elem_value`](#elem_value)(I, VK, X);
2. if all of:
   - [`key_ask`](#key_ask)(I, Key);
   - `int` is type_of(Key);
   - [`lit_somewhere`](#lit_somewhere)(I, X);
   - VK is `lit`.

`indexed`(I) if [`key_ask`](#key_ask)(I, Key) and `int` is type_of(Key).

> met by the object and the key, as `wanted_inst` is: a key an object comes to hold is not met with every expression
> that holds the object and then checked against the keys each wants

<a id="wanted_own"></a>`wanted_own`(I, Key, R) if [`key_wanted`](#key_wanted)(R, Key) and [`recv_own`](#recv_own)(R, I).

> `key_val` is what an object the receiver holds has under the key; `key_on` adds the field of `this`

`key_val` of A, B, C and D is read through its rules and never stored.

<a id="key_val"></a>`key_val`(R, Key, VK, X) if [`wanted_own`](#wanted_own)(I, Key, R) and [`key_of`](#key_of)(I, Key, VK, X).

<a id="key_on"></a>`key_on`(R, Key, VK, X) if [`key_val`](#key_val)(R, Key, VK, X).

> A CALL OF A FUNCTION `this` HOLDS (`this._computeFn(this)`) is the method's input too: `fcall(M, K)`, what the
> function the instance's K holds returns. Which function that is, is the instance's to say: read off the receiver
> of a call of M (`key_on`), off an instance M's writes land on (`key_of`), or off the label of the call that made
> it (`via_holds`). Read as every function any instance holds, one `new Derived` in derived() held the values of
> every derived of vscode, and the whole of src/vs did not converge
> (f_one_new_in_a_shared_factory_holds_every_callers_values). In the body it is the general case, as `field` is.

In the code:

<a id="this_call"></a>`this_call`(C, M, K) if all of:
  - [`call`](#call)(C);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`this_read`](#this_read)(N, M, K).

In the flow:

A node may be as `input` fcall(M, K) if [`this_call`](#this_call)(it, M, K).

> the same called on what a parameter is handed (`o.read()`): `pfcall(S, K)`, read at the caller off its argument

<a id="fcall_k"></a>`fcall_k`(I, K) if [`key_of`](#key_of)(I, something, `input`, fcall(something, K)).

`key_ask`(I, K) if [`fcall_k`](#fcall_k)(I, K).

> where the function is what an enclosing function was handed (`derived(fn)` making `new Derived(fn)`), the result
> waits for that function's caller, as the function does: read here it was every function any caller hands, so every
> derived of vscode held the value of every other

`inst_put`(I, Key, `input`, fcall(M, K)) if [`lands`](#lands)(I, M, SM) and [`wsum`](#wsum)(M, SM, Key, `input`, fcall(M, K)).

`key_on`(R, Key, `input`, field(M, Key)) if [`key_this`](#key_this)(R, Key, M).

> (an instance is held by every expression that reads it: a key the instance holds is met with the expressions that
> want that key by an index on the key, not with every holder of the instance and then a check of the key,
> f_key_on_met_every_holder_of_an_instance)

<a id="via_obj"></a>`via_obj`(a [member access](#member_node_v) N, O, C, Obj) if a node O [may be](js-api-effects.rofl.md#may_be) as `inst` via(C, Obj) and N [reads a key of](js-structure.rofl.md#object_of) O.

<a id="member_via"></a>`member_via`(N, O, C, Obj, Key) if [`via_obj`](#via_obj)(N, O, C, Obj) and N [selects](#selects) Key.

`member_obj_any` of A, B and C is read through its rules and never stored.

<a id="member_obj_any"></a>`member_obj_any`(N, O, Obj) either:

1. if [`member_obj`](#member_obj)(N, O, Obj);
2. if [`via_obj`](#via_obj)(N, O, something, Obj).

`member_any` of A, B, C and D is read through its rules and never stored.

<a id="member_any"></a>`member_any`(N, O, Obj, Key) either:

1. if [`member_at`](#member_at)(N, O, Obj, Key);
2. if [`member_via`](#member_via)(N, O, something, Obj, Key).

> A method is a value; a declared function is reached by its name, looked up
> as any name is.

A node M may be as N X either:

1. if [`obj_method`](#obj_method)(something, M), N is `node`, and X is M;
2. if some class [has the method](#class_method_of) M, N is `node`, and X is M;
3. if all of:
   - [`hoisted`](#hoisted)(M, something);
   - M is a [function](js-callgraph.rofl.md#fn_node);
   - N is `node`;
   - X is M;
4. if all of:
   - M [sees the declaration](#sees_decl) X;
   - [`decl`](#decl)(X, `function`);
   - X is a [function](js-callgraph.rofl.md#fn_node);
   - N is `node`.

`from_value`(P, X) if all of:
  - [`has`](js-jsx.rofl.md#has)(O, P) in the value;
  - a node O [is an object literal](#obj_lit);
  - [`value`](#value)(P, X).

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
   - some node [holds in its pattern](#pat_in) Q and T;
   - [`parent`](#parent)(Q, P);
   - [`parent`](#parent)(P, T);
   - unless [`assign`](#assign)(P, something, something).

In the flow:

`from_value`(P, T) if [`pattern_entry`](#pattern_entry)(P, T).

## 9. `this` — bound by the nearest enclosing function that is NOT an arrow (an

> ordinary nested function rebinds it), by a field initialiser (the instance)
> and by a static block (the class); a private method binds it too. `this_over`
> binds T first: a handful of nodes, then their ancestors.

<a id="this_binder"></a>A node F binds this either:

1. if [`binds`](js-walk.rofl.md#binds)(F, "this") in the value, unless [`decl`](#decl)(F, `param`);
2. if all of:
   - [`class`](#class)(C);
   - [`has`](js-jsx.rofl.md#has)(C, F) in the value;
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

<a id="class_slot"></a>`class_slot`(CD, M) if [`class`](#class)(CD) and [`has`](js-jsx.rofl.md#has)(CD, M) in the value.

<a id="class_method"></a>A class has the open method M if all of:
  - [`class_slot`](#class_slot)(it, M);
  - M is a [function](js-callgraph.rofl.md#fn_node);
  - unless [`private`](#private)(M).

In the flow:

<a id="class_method_of"></a>A class has the method M if it [has the open method](#class_method) M.

`method_fn` of A is read through its rules and never stored.

<a id="method_fn"></a>`method_fn`(M) if some class [has the method](#class_method_of) M.

<a id="input_this"></a>`input_this`(this(M), M) if [`method_fn`](#method_fn)(M), unless [`static`](#static)(M).

A node may be as `input` S if [`input_this`](#input_this)(S, M) and a node M [hosts](#this_host) it.

> `f.call(t)`, `f.apply(t)`, `f.bind(t)`: t is `this` in f

`input_this`(this(a [function](js-callgraph.rofl.md#fn_node) F), F) if F [hosts](#this_host) some this, unless [`method_fn`](#method_fn)(F).

> `f.call(t)` and `f.apply(t)` run f (`runs`) and give what f returns of its own, and the members of t it returns

<a id="invoked"></a>`invoked`(C, F) if all of:
  - an invocation C [calls on](js-callgraph.rofl.md#call_on) a node F and Key;
  - [`fn_invoker`](#fn_invoker)(Key);
  - F [is a function value](js-surface.rofl.md#fn_value).

> an instance of a subclass runs the parent's methods and constructor with
> itself as `this`, so `this.m()` there reaches the subclass's override

<a id="sub_inst"></a>`sub_inst`(SD, I) either:

1. if [the super](#super_of) of a class CD is a class SD and a node I [stands for an instance of](#inst_of) CD;
2. if [the super](#super_of) of a class MD is a class SD and [`sub_inst`](#sub_inst)(MD, I).

> a static method's `this` is its class, or a subclass it is called on (`Sub.make()`)

<a id="class_under"></a>`class_under`(CD, N) either:

1. if a node CD [is a class](#class_like) and N is CD;
2. if [the super](#super_of) of a class CD is a class MD and [`class_under`](#class_under)(MD, N).

A node may be as `node` SD if all of:
  - a class CD [has the method](#class_method_of) M;
  - [`static`](#static)(M);
  - M [hosts](#this_host) it;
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

`field_at`(CD, Key, V, N), in the flow either:

1. if all of:
   - a class CD [has the field](#field_of) Key at a node P holding a node V;
   - [`static`](#static)(P);
   - N is `true`;
2. if all of:
   - a class CD [has the field](#field_of) Key at a node P holding a node V;
   - N is `false`;
   - unless [`static`](#static)(P).

<a id="inherited_field"></a>A class inherits the field Key holding a node V a static S if all of:
  - [the super](#super_of) of it is a class SD;
  - [`field_at`](js-concurrency.rofl.md#field_at)(SD, Key, V, S) in the flow;
  - unless it [owns the key](#own_key) Key.

`field_at`(CD, Key, V, S), in the flow if a class CD [inherits the field](#inherited_field) Key holding a node V a static S.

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
  - [`has`](js-jsx.rofl.md#has)(it, M) in the value;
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

A node M may be as E X either:

1. if [`private_method`](#private_method)(M), E is `node`, and X is M;
2. if M [binds privately to](#private_binds) X, [`private_method`](#private_method)(X), and E is `node`.

`from_value`(N, V) if N [binds privately to](#private_binds) a node M and [`value`](#value)(M, V).

> ...and what the class's own code writes to it (`this.#map = new Map()` in the constructor)

In the code:

<a id="private_written"></a>`private_written`(M, R) if all of:
  - [`assign`](#assign)(X, L, R);
  - [`gives`](js-walk-effects.rofl.md#gives)(X, R) in the value;
  - L [binds privately to](#private_binds) a node M.

> `get req() { this.#req ??= new Req(this.raw); return this.#req }`

`private_written`(M, R) if all of:
  - [`logical`](#logical)(X, something, L, R);
  - [`assign`](#assign)(X, L, something);
  - L [binds privately to](#private_binds) a node M.

In the flow:

`from_value`(N, R) if N [binds privately to](#private_binds) a node M and [`private_written`](#private_written)(M, R).

A class has the method M if [`class_slot`](#class_slot)(it, M) and [`private_method`](#private_method)(M).

<a id="class_field_this"></a>A class CD has the field site P either:

1. if CD [has the field](#field_of) some key at P holding some node;
2. if CD [has the private member](#private_member) some name at P, unless P is a [function](js-callgraph.rofl.md#fn_node).

A node T may be as N E either:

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

A node may be as `node` a class CD if CD [has the static block](#static_block_of) SB and SB [hosts](#this_host) it.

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
   - [`binds`](js-walk.rofl.md#binds)(I, Name) in the value;
   - [`has`](js-jsx.rofl.md#has)(P, I) in the value;
   - [`program`](#program)(P, File);
2. if all of:
   - [`class_or_namespace`](#class_or_namespace)(F);
   - F [carries its own name](#own_name) Name and File and `around`;
   - [`target`](#target)(F, I);
   - [`has`](js-jsx.rofl.md#has)(P, I) in the value;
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
- is exported as Ext from File if a node L [is exported locally as](#export_local) Ext from File and L [holds the node](#node_of) it.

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
  - [`module_value`](js-surface.rofl.md#module_value)(Target, it).

In the flow:

A node may be as `node` a node F if all of:
  - Local [imports](#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - F [is exported as](#exports_name) Name from Target;
  - it [is read at the top of](#top_read) Local and File.

> `export const X = init`: the name offers what the initialiser may be, a node through `exports_name` and a
> literal through `exports_value`, which also carries `export { x }` and the re-exports, so a constant written
> in one file reaches a use in another (vscode's channel names and ports, w_next_version_cutoff).

In the code:

<a id="export_var"></a>`export_var`(Init, Name, File) if all of:
  - D [binds](#binder) Name to a node Init in File;
  - [`assign`](#assign)(D, I, something);
  - [`has`](js-jsx.rofl.md#has)(P, I) in the value;
  - [`program`](#program)(P, File).

A node is exported as Name from File if [`export_var`](#export_var)(Init, Name, File) and a node Init [holds the node](#node_of) it.

<a id="exports_value"></a>`exports_value`(Init, Name, File) either:

1. if [`export_var`](#export_var)(Init, Name, File);
2. if Init [is exported locally as](#export_local) Name from File.

> an exported `let` is a live binding: what the module later writes to it is exported too

`exports_value`(R, Name, File) either:

1. if all of:
   - [`export_var`](#export_var)(Init, Name, File);
   - a node D [binds](#binder) Name to a node Init in File;
   - D [is read by its name](#binder_read) Name in File at a node L;
   - [`assign`](#assign)(Y, L, R);
   - Y [is plain](#plain_assign);
2. if all of:
   - a node E [is a reexport site](js-modules.rofl.md#reexport_site) of `reexport_all`;
   - [`at`](#at)(E, File, something);
   - E [means the file](js-modules.rofl.md#module_target) Target;
   - [`exports_value`](#exports_value)(R, Name, Target);
3. if File [reexports](js-modules.rofl.md#reexport_offers) Int of a file T as Name and [`exports_value`](#exports_value)(R, Int, T).

In the flow:

A node may be as `lit` V if all of:
  - Local [imports](#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`export_lit`](js-surface.rofl.md#export_lit)(Target, Name, V);
  - it [is read at the top of](#top_read) Local and File.

The member Name of a node P holds a node X if P [is the module object of](#module_object) Target and [`exports_value`](#exports_value)(X, Name, Target).

> A namespace import binds the module object. A default import binds the one
> unnamed export, whose syntactic name is NOT the importer's name.

In the code:

<a id="imports_ns"></a>Local imports the namespace at a site D in File if all of:
  - a node Sp [imports the name](js-modules.rofl.md#spec_imported) "*";
  - [`target`](#target)(Sp, L);
  - [`binds`](js-walk.rofl.md#binds)(L, Local) in the type;
  - [`parent`](#parent)(D, Sp);
  - [`at`](#at)(D, File, something).

In the flow:

A node may be as `node` P if all of:
  - Local [imports the namespace](#imports_ns) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`module_value`](js-surface.rofl.md#module_value)(Target, P);
  - it [is read at the top of](#top_read) Local and File.

> `import('./m')` settles to the module object, as a namespace import binds it (a promise is read as its value)

A node may be as `node` P if all of:
  - it [is an import site](js-modules.rofl.md#import_site) of `dynamic_import`;
  - it [means the file](js-modules.rofl.md#module_target) Target;
  - [`module_value`](js-surface.rofl.md#module_value)(Target, P).

The member Name of a node P holds a node F if P [is the module object of](#module_object) Target and F [is exported as](#exports_name) Name from Target.

> `require('./m').default`, `ns.default`

The member "default" of a node P holds a node X if all of:
  - [the default declaration](js-modules.rofl.md#default_declaration) of a node E is X;
  - [`at`](#at)(E, Target, something);
  - P [is the module object of](#module_object) Target.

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
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E [holds the node](#node_of) F;
   - [`at`](#at)(E, File, something);
   - F is a [function](js-callgraph.rofl.md#fn_node);
2. if all of:
   - [the default declaration](js-modules.rofl.md#default_declaration) of a node E [holds the node](#node_of) F;
   - [`at`](#at)(E, File, something);
   - [`class_or_namespace`](#class_or_namespace)(F).

In the flow:

A node may be as `node` a node F if all of:
  - Local [imports the default](#imports_default) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - F [is the default export of](#exports_default) Target;
  - it [is read at the top of](#top_read) Local and File.

> CommonJS. `require(S)` is what the target's `module.exports` may be: first
> the module's own object — its `program` node, as for a namespace — then
> whatever `module.exports = X` puts there. Both stay in the may-set, so
> `module.exports = f; module.exports.g = h` answers `.g`, and `exports.a = f`
> is an ordinary member write (section 8) on the first.

In the code:

<a id="cjs_module_exports"></a>A node is module exports in File if a node O [refers to the free](#free_global) "module" in File and it [names the key](js-structure.rofl.md#prop_name) of O "exports".

In the flow:

<a id="cjs_exports"></a>File exports by commonjs a node P either:

1. if P [is the module object of](#module_object) File;
2. if all of:
   - a node L [is module exports in](#cjs_module_exports) File;
   - [`assign`](#assign)(X, L, R);
   - X [is plain](#plain_assign);
   - a node R [holds the node](#node_of) P.

A node M may be as N a node V either:

1. if all of:
   - M [is module exports in](#cjs_module_exports) File;
   - File [exports by commonjs](#cjs_exports) V;
   - N is `node`;
2. if all of:
   - M [refers to the free](#free_global) "exports" in File;
   - V [is the module object of](#module_object) File;
   - N is `node`;
3. if all of:
   - M [is a require site](js-modules.rofl.md#require_site);
   - M [means the file](js-modules.rofl.md#module_target) T;
   - T [exports by commonjs](#cjs_exports) V;
   - N is `node`.

> `import x, { f } from './m.cjs'`: of a module that exports the CommonJS way the default is `module.exports`, a name its member

A node E may be as N a node V either:

1. if all of:
   - [`cjs_default`](#cjs_default)(E, T);
   - a file T [exports by commonjs](#cjs_exports) V;
   - N is `node`;
2. if [`cjs_named`](#cjs_named)(E, X), a node X [holds the node](#node_of) V, and N is `node`.

<a id="cjs_named"></a>`cjs_named`(E, X) if all of:
  - a file T [exports by commonjs](#cjs_exports) a node V;
  - [the member](#member_value) N of V holds a node X;
  - [`cjs_name`](#cjs_name)(E, N, T).

In the code:

<a id="cjs_default"></a>`cjs_default`(E, T) if all of:
  - a name L [imports the default](#imports_default) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) T;
  - [`cjs_file`](#cjs_file)(T);
  - a node E [is read at the top of](#top_read) L and File.

<a id="cjs_name"></a>`cjs_name`(E, N, T) if all of:
  - a name L [imports](#imports_name) N at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) T;
  - [`cjs_file`](#cjs_file)(T);
  - a node E [is read at the top of](#top_read) L and File.

<a id="cjs_file"></a>`cjs_file`(File) if some node [refers to the free](#free_global) "exports" or "module" in File.

> The frontier: a module this corpus does not contain, one row per module.

In the audit:

<a id="import_outside_corpus"></a>Src is outside the corpus from File if all of:
  - [the source text](js-modules.rofl.md#site_source) of a site N is Src;
  - N [sits in](js-modules.rofl.md#site_file) File;
  - unless N [means the file](js-modules.rofl.md#module_target) some file.

> `this` in an object literal's own method is that object.

In the flow:

A node may be as `node` O if [`obj_method`](#obj_method)(O, M) and a node M [hosts](#this_host) it.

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

A node I may be as N a module Spec either:

1. if all of:
   - I [is an external site](#external_site) of Spec;
   - I [is a require site](js-modules.rofl.md#require_site);
   - N is `node`;
2. if all of:
   - [`module_ref`](#module_ref)(I, Spec);
   - I [is an external site](#external_site) of Spec;
   - N is `node`;
3. if all of:
   - Local [imports the default](#imports_default) at a site D in File;
   - D [is an external site](#external_site) of Spec;
   - I [is read at the top of](#top_read) Local and File;
   - N is `node`;
4. if all of:
   - Local [imports the namespace](#imports_ns) at a site D in File;
   - D [is an external site](#external_site) of Spec;
   - I [is read at the top of](#top_read) Local and File;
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

A node

- comes out of a module Spec if it [imports from outside](#external_import) some name from Spec in some file.
- may be as `node` a node Sp if Sp [imports from outside](#external_import) Local from some module in File, and it [is read at the top of](#top_read) Local and File.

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
  - a node F [holds the node](#node_of) X;
  - [`callee`](js-jsx.rofl.md#callee)(it, F) in the value;
  - it [is a call](#call_like).

A node

- comes out of a module Spec if it [is an external call of](#ext_call) Spec.
- may be as `node` it if it [is an external call of](#ext_call) some module.

<a id="ext_member"></a>A [member access](#member_node_v) is an external member of a module Spec if all of:
  - a node X [comes out of](#external_value) Spec;
  - a node O [holds the node](#node_of) X;
  - it [reads a key of](js-structure.rofl.md#object_of) O.

A node

- comes out of a module Spec if it [is an external member of](#ext_member) Spec.
- may be as `node` it if it [is an external member of](#ext_member) some module.

> The corpus writes members onto an external value (`app.handler = f`) and
> reads them back like any plain object's.

The plain member Key of a node X is a node V if X [comes out of](#external_value) some module and [the member](#member_value) Key of X holds V.

> A pattern off an external value: each name is a member of it (ext_member), the rest is
> another object of the same origin.

A node comes out of a module Spec if all of:
  - some pattern [holds the object rest](#obj_rest) it taken from a node Src;
  - Src [holds the node](#node_of) X;
  - X [comes out of](#external_value) Spec.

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
> I)` is the argument I itself; `copies_argument(Pkg, Key, I)` is a new object
> with what the argument I holds, of the same prototype. Key `call` is the package called as it is,
> another a member of it, read off it or imported by name. A package used on
> one site only (a company's runner) gets its rows there, in the world that
> loads it.

`runs_coroutine` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "co" | `call` | 0 |

`copies_argument` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "@hapi/hoek" | "clone" | 0 |
| "lodash" | "clone" | 0 |
| "lodash" | "cloneDeep" | 0 |
| "lodash.clonedeep" | `call` | 0 |
| "klona" | "klona" | 0 |

In the main:

<a id="contract_key"></a>`contract_key`(Pkg, Key) either:

1. if [`runs_coroutine`](#runs_coroutine)(Pkg, Key, something);
2. if [`returns_argument`](#returns_argument)(Pkg, Key, something);
3. if [`copies_argument`](#copies_argument)(Pkg, Key, something).

In the flow:

<a id="contract_pkg"></a>`contract_pkg`(Spec, Pkg) if [`external_package`](#external_package)(Spec, Pkg, something) and [`contract_key`](#contract_key)(Pkg, something).

<a id="contract_fn"></a>`contract_fn`(Spec, Pkg, `call`) if all of:
  - [`contract_pkg`](#contract_pkg)(Spec, Pkg);
  - [`contract_key`](#contract_key)(Pkg, `call`);
  - a node Spec [comes out of](#external_value) Spec.

`contract_fn`(a [member access](#member_node_v) M, Pkg, Key) if all of:
  - a node Spec [comes out of](#external_value) Spec;
  - a node O [holds the node](#node_of) Spec;
  - M [reads a key of](js-structure.rofl.md#object_of) O;
  - M [selects](#selects) Key;
  - [`contract_key`](#contract_key)(Pkg, Key);
  - [`contract_pkg`](#contract_pkg)(Spec, Pkg).

`contract_fn`(Sp, Pkg, Key) if all of:
  - a node Sp [imports from outside](#external_import) some name from a module Spec in some file;
  - [`contract_pkg`](#contract_pkg)(Spec, Pkg);
  - [`import_ident_key`](js-modules.rofl.md#import_ident_key)(Sp, Key);
  - [`contract_key`](#contract_key)(Pkg, Key).

<a id="contract_call"></a>`contract_call`(C, Pkg, Key) if all of:
  - [`contract_fn`](#contract_fn)(X, Pkg, Key);
  - a node G [holds the node](#node_of) X;
  - [`callee`](js-jsx.rofl.md#callee)(C, G) in the value;
  - [`call`](#call)(C).

<a id="coroutine_of"></a>`coroutine_of`(C, F) if all of:
  - [`contract_call`](#contract_call)(C, Pkg, Key);
  - [`runs_coroutine`](#runs_coroutine)(Pkg, Key, I);
  - an invocation C [passes](#arg_at) a node X at an index I;
  - X [holds the node](#node_of) F;
  - F [is a generator function](#gen_fn).

<a id="coroutine_yield"></a>`coroutine_yield`(Y, X) if all of:
  - [`coroutine_of`](#coroutine_of)(something, F);
  - F [is nearest to](#nearest_v) a node Y;
  - [`yields`](#yields)(Y, X) in the value.

`from_value`(Y, X) if [`coroutine_yield`](#coroutine_yield)(Y, X).

A node C may be as E N either:

1. if all of:
   - [`coroutine_of`](#coroutine_of)(C, F);
   - [`gen_ret`](js-surface.rofl.md#gen_ret)(F, N);
   - E is `node`;
2. if all of:
   - [`coroutine_of`](#coroutine_of)(C, F);
   - [`gen_rlit`](js-surface.rofl.md#gen_rlit)(F, N);
   - E is `lit`.

`from_value`(C, X) if all of:
  - [`contract_call`](#contract_call)(C, Pkg, Key);
  - [`returns_argument`](#returns_argument)(Pkg, Key, I);
  - an invocation C [passes](#arg_at) a node X at an index I.

Declared as facts:

- <a id="runs_coroutine"></a>`runs_coroutine` — rows in this file
- <a id="returns_argument"></a>`returns_argument` — no rows: declared so a rule may read it
- <a id="copies_argument"></a>`copies_argument` — rows in this file

> A function handed to an external call as an argument is called back with
> values the corpus does not build: each plain parameter is an external value
> of the callee's origin, read wherever the parameter is.

A node

- <a id="callback_param"></a>is called back with in F from a module Spec if all of:
  - [`cb_fn`](js-surface.rofl.md#cb_fn)(F, Spec);
  - [`param`](js-named-calls.rofl.md#param)(F, something, it) in the value;
  - [`parent`](#parent)(F, it);
  - [`binds`](js-walk.rofl.md#binds)(it, something) in the value.
- comes out of a module Spec if it [is called back with](#callback_param) in some function from Spec.
- may be as `node` a node P if all of:
  - P [is called back with](#callback_param) in F from some module;
  - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
  - F [uses](#param_use) Name at it.

> A TypeScript namespace is an object made at run time (not a `declare`d one):
> reached by its name, holding what its body exports.

In the code:

<a id="ts_namespace"></a>`ts_namespace`(NS) if [`decl`](#decl)(NS, `namespace`), unless [`ambient`](#ambient)(NS).

In the flow:

A node may be as `node` NS if it [sees the declaration](#sees_decl) NS and [`ts_namespace`](#ts_namespace)(NS).

The plain member Key of a node NS is a node V if [`ts_namespace`](#ts_namespace)(NS) and [the member](#member_value) Key of NS holds V.

> A TypeScript enum is an object of its members, reached by its name; a member with an initialiser holds it

A node may be as `node` D if it [sees the declaration](#sees_decl) D and [`decl`](#decl)(D, `enum`).

The plain member Key of a node D is a node V if all of:
  - [`decl`](#decl)(D, `enum`);
  - [`has`](js-jsx.rofl.md#has)(D, M) in the value;
  - [`key`](#key)(M, Key);
  - [`value`](#value)(M, V).

> an enum with no initialiser at all numbers its members from 0

In the code:

<a id="enum_valued"></a>`enum_valued`(D) if all of:
  - [`decl`](#decl)(D, `enum`);
  - [`has`](js-jsx.rofl.md#has)(D, M) in the value;
  - [`value`](#value)(M, something).

In the flow:

The plain member Key of a node D is a node M if all of:
  - [`decl`](#decl)(D, `enum`);
  - [`has`](js-jsx.rofl.md#has)(D, M) in the value;
  - [`key`](#key)(M, Key);
  - unless [`enum_valued`](#enum_valued)(D).

A node may be as `lit` K if [`decl`](#decl)(D, `enum`) and [`nth`](#nth)(D, K, it), unless [`enum_valued`](#enum_valued)(D).

The member Name of a node NS holds a node D if all of:
  - [`ts_namespace`](#ts_namespace)(NS);
  - [`namespace`](#namespace)(NS, B);
  - [`has`](js-jsx.rofl.md#has)(B, I) in the value;
  - [`target`](#target)(D, I);
  - D [carries its own name](#own_name) Name and some file and `around`;
  - unless [`bodiless`](js-callgraph.rofl.md#bodiless)(D).

The member Name of a node NS holds a node Init if all of:
  - [`ts_namespace`](#ts_namespace)(NS);
  - [`namespace`](#namespace)(NS, B);
  - [`has`](js-jsx.rofl.md#has)(B, I) in the value;
  - [`assign`](#assign)(D, I, something);
  - D [binds](#binder) Name to Init in some file.

The member Name of a node NS holds a node In if all of:
  - [`ts_namespace`](#ts_namespace)(NS);
  - [`parent`](#parent)(NS, In);
  - In [carries its own name](#own_name) Name and some file and `around`.

## 12. Construction

> A class declaration is reached by its name, looked up as any name is.

A node may be as `node` CD if it [sees the declaration](#sees_decl) CD and [`decl`](#decl)(CD, `class`).

> `new X()` is an instance of whichever class its callee may be, by value:
> `new ns.Foo()` and an imported class are reached as a call's callee is.
> Each `new` site makes an instance of its own, `made(E, CD)`; `inst(CD)` is an instance of CD in general.
> `isa` is either, by its class.

`new_of`(E, CD), in the flow if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, CE) in the value;
  - a node CE [holds the node](#node_of) CD;
  - some node [stands for an instance of](#inst_of) CD.

<a id="made_of"></a>`made_of`(made(E, CD), CD) if [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow.

<a id="isa"></a>`isa`(I, CD) either:

1. if a node I [stands for an instance of](#inst_of) a class CD;
2. if [`made_of`](#made_of)(I, CD).

A node may be as `node` made(it, CD) if [`new_of`](js-callgraph.rofl.md#new_of)(it, CD) in the flow.

> `new f()` of a plain function is the object it makes, or an object f returns: open. What f returns is not carried:
> three.js calls one such function from thousands of places, and their values met in it (past ten minutes)

<a id="new_fn"></a>`new_fn`(E, a [function](js-callgraph.rofl.md#fn_node) F) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](js-jsx.rofl.md#callee)(E, CE) in the value;
  - a node CE [holds the node](#node_of) F.

A node may be as `open` `open` if [`new_fn`](#new_fn)(it, something).

> a parameter property (`constructor(private name: string)`) is a member each `new` sets to its argument

<a id="param_member"></a>`param_member`(CD, Key, I) if all of:
  - [`has`](js-jsx.rofl.md#has)(CD, FP) in the value;
  - [`key`](#key)(FP, Key);
  - [`assign`](#assign)(FP, FP, X);
  - a class CD [has its own constructor](#own_ctor) M;
  - [`param`](js-named-calls.rofl.md#param)(M, I, X) in the value.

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
  - a node SC [holds the node](#node_of) SD;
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

A node may be as `node` a class SD if all of:
  - [`super`](#super)(it);
  - [`inside`](#inside)(M, it);
  - a class CD [has the method](#class_method_of) M;
  - [the super](#super_of) of CD is SD.

## 13. EXPRESSION FORMS. A sequence is its LAST element: the maximum index of

> its expressions, over base data, so it stratifies below the flow. A
> conditional and a logical operator (`||`, `&&`, `??`) are both operands.
> `await` is transparent: `await v` is `v`, `await f()` is f's returns; a
> promise constructed and awaited later reaches the Promise class, which no
> corpus here declares. A plain assignment is its right-hand side; `+=` is a sum.

`from_value`(E, X) if all of:
  - [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
  - unless [`assign`](#assign)(E, something, something);
  - unless a node E [is a logical operation](#logic_op) by some operator of a node X and some node;
  - unless [`dead_right`](#dead_right)(E, X).

> the right of `||` is never the value where the left is truthy as written, of `&&` where it is falsy, of `??` where
> it is neither null nor undefined: a function, a class, an object or array literal, a regexp, a literal, or a `const`
> or `let` never written again whose initialiser is one of these

In the code:

<a id="dead_right"></a>`dead_right`(E, R) either:

1. if a node E [is a logical operation](#logic_op) by "||" or "??" of a node L and R, and [`truth_of`](#truth_of)(L, `truthy`);
2. if a node E [is a logical operation](#logic_op) by "&&" of a node L and R, and [`truth_of`](#truth_of)(L, `falsy`);
3. if all of:
   - a node E [is a logical operation](#logic_op) by "??" of a node L and R;
   - [`truth_of`](#truth_of)(L, `falsy`);
   - unless [`truth_of`](#truth_of)(L, `nullish`).

<a id="truth_of"></a>`truth_of`(X, N) either:

1. if X is a [function](js-callgraph.rofl.md#fn_node) and N is `truthy`;
2. if [`class`](#class)(X) and N is `truthy`;
3. if X [is an object literal](#obj_lit) and N is `truthy`;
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
  - a node D [binds](#binder) some name to a node Init in some file;
  - [`decl`](#decl)(D, K);
  - K differs from `var`;
  - D [is read by its name](#binder_read) some name in some file at a node X;
  - unless some assignment [is written into](#assign_binder) D;
  - unless [`cw_binder`](#cw_binder)(something, D);
  - unless D [binds the pattern](#declarator_id) X.

> the left of `||` is the value only where it is truthy, of `&&` only where falsy, of `??` only where it is neither
> null nor undefined: a literal the operator passes over is not its value

In the flow:

A node E may be as VK V either:

1. if all of:
   - E [is a logical operation](#logic_op) by some operator of a node X and some node;
   - X [may be](js-api-effects.rofl.md#may_be) as VK V;
   - VK differs from `lit`;
2. if all of:
   - E [is a logical operation](#logic_op) by "||" of a node X and some node;
   - X [may be](js-api-effects.rofl.md#may_be) as `lit` V;
   - VK is `lit`;
   - unless [`falsy_lit`](#falsy_lit)(V);
3. if all of:
   - E [is a logical operation](#logic_op) by "&&" of a node X and some node;
   - X [may be](js-api-effects.rofl.md#may_be) as `lit` V;
   - [`falsy_lit`](#falsy_lit)(V);
   - VK is `lit`;
4. if all of:
   - E [is a logical operation](#logic_op) by "??" of a node X and some node;
   - X [may be](js-api-effects.rofl.md#may_be) as `lit` V;
   - V differs from `null`;
   - V differs from `undefined`;
   - VK is `lit`.

`falsy_lit` includes `undefined`, `null`, `false`, 0, "", bigint("0").

`from_value`(E, X) if [`awaits`](#awaits)(E, X).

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

A node may be as `node` it if it [makes a generator of](#gen_of) some function.

<a id="next_send"></a>G is sent a node V if all of:
  - a node N [selects](#selects) "next";
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is N;
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [holds the node](#node_of) GC;
  - GC [makes a generator of](#gen_of) G;
  - C [is handed](js-structure.rofl.md#arg_node) at 0 V.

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

A node Y may be as N X either:

1. if all of:
   - G [is sent](#next_send) a node V;
   - G [is nearest to](#nearest_v) Y;
   - [`yield_back`](#yield_back)(Y);
   - [`own_node`](#own_node)(V, X);
   - N is `node`;
2. if all of:
   - G [is sent](#next_send) a node V;
   - G [is nearest to](#nearest_v) Y;
   - [`yield_back`](#yield_back)(Y);
   - V [may be](js-api-effects.rofl.md#may_be) as `input` X;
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
  - N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [holds the node](#node_of) GC;
  - GC [makes a generator of](#gen_of) G.

A node may be as `node` step(it) if [`gen_step`](#gen_step)(it, something).

Step(C) may be as `node` step(C) if [`gen_step`](#gen_step)(C, something).

The plain member X of a node N is a node E either:

1. if [`gen_step`](#gen_step)(C, G), G [yields](#yields) E, N is step(C), and X is "value";
2. if [`gen_step`](#gen_step)(C, G), G [returns](#returns) E, N is step(C), and X is "value".

> FOR-OF: the head is a declarator like any other, whose value is each
> element walked. An array is a VALUE (through `may_be_node`); a generator is
> a CALL, read at the site, because its returns are not what for-of walks.
> only what is walked: every alias of a large array taking each of its elements was a product of the two (tailwindcss)

`walked`(X), in the flow either:

1. if [`iterates`](#iterates)(S, something, X) and a node S [is a for of](js-structure.rofl.md#for_of);
2. if [`spread_elems`](#spread_elems)(something, something, X);
3. if [`host_src`](#host_src)(something, `elements` or `outcomes`, X).

<a id="iter_elem"></a>A node X has an element E either:

1. if all of:
   - [`walked`](js-answers.rofl.md#walked)(X) in the flow;
   - X [holds the data](#data_of) Y;
   - Y [has the element](#array_elem) at some index E;
2. if [`walks`](#walks)(X, Y) and [`elem_somewhere`](#elem_somewhere)(Y, E).

<a id="walks"></a>`walks`(X, Y) if [`walked`](js-answers.rofl.md#walked)(X) in the flow and a node X [holds the data](#data_of) Y.

A node has an element E if all of:
  - [`walked`](js-answers.rofl.md#walked)(it) in the flow;
  - it [holds the node](#node_of) GC;
  - GC [makes a generator of](#gen_of) F;
  - F [yields](#yields) E.

> an object of the program that is iterable by a generator at `[Symbol.iterator]`

A node has an element E if all of:
  - [`walked`](js-answers.rofl.md#walked)(it) in the flow;
  - it [holds the node](#node_of) O;
  - [the member](#member_value) `symbol_iterator` of O holds a node M;
  - M [is a generator function](#gen_fn);
  - M [yields](#yields) E.

D takes its value from a node E if all of:
  - [`iterates`](#iterates)(S, V, X);
  - a node S [is a for of](js-structure.rofl.md#for_of);
  - [`nth`](#nth)(V, 0, D);
  - a node X [has an element](#iter_elem) E.

`from_value`(U, E) if all of:
  - a node D [declares without a value](#bare_binder) Name in File;
  - D [takes its value from](#decl_value) a node E;
  - D [is read by its name](#binder_read) Name in File at a node U.

> FOR-IN: the head takes the keys of the object

<a id="enum_obj"></a>`enum_obj`(D, O) if all of:
  - [`enumerates`](#enumerates)(something, V, X);
  - [`nth`](#nth)(V, 0, D);
  - a node X [holds the node](#node_of) O.

<a id="key_walk"></a>`key_walk`(D, K) if all of:
  - [`enum_obj`](#enum_obj)(D, O);
  - [the member](#member_value) K of a node O holds some node;
  - `string` is type_of(K).

> a key used as a key again (`dst[k] = src[k]`) is each key with its own member, which a may-set does not keep
> together: read so, every key would take every member; there it is an open key

A node U may be as N K either:

1. if all of:
   - a node D [declares without a value](#bare_binder) Name in File;
   - [`key_walk`](#key_walk)(D, K);
   - D [is read by its name](#binder_read) Name in File at U;
   - N is `lit`;
   - unless some node [has the computed key](#computed_key) U;
2. if all of:
   - a node D [declares without a value](#bare_binder) Name in File;
   - [`nth`](#nth)(V, 0, D);
   - [`enumerates`](#enumerates)(something, V, something);
   - D [is read by its name](#binder_read) Name in File at U;
   - some node [has the computed key](#computed_key) U;
   - N is `open`;
   - K is `open`.

<a id="plain_assign"></a>E is plain if [`assign`](#assign)(E, something, R) and [`gives`](js-walk-effects.rofl.md#gives)(E, R) in the value.

> an operator written between operands, not an assignment with an operator

In the code:

<a id="bin_op"></a>`bin_op`(E, Op, L, R) if [`binary`](#binary)(E, Op, L, R), unless [`assign`](#assign)(E, something, something).

<a id="logic_op"></a>A node is a logical operation by an operator Op of a node L and R if [`logical`](#logical)(it, Op, L, R), unless [`assign`](#assign)(it, something, something).

<a id="un_op"></a>`un_op`(E, Op, X) if [`unary`](#unary)(E, Op, X), unless [`assign`](#assign)(E, something, something).

In the flow:

`from_value`(E, X) if [`assign`](#assign)(E, something, X) and E [is plain](#plain_assign).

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

A node

- catches a node V if all of:
  - [the catch](#catch_of) of T is H;
  - [the param](#catch_param) of H is it;
  - T [throws](#thrown_in) V.
- may be as `node` a node V if it [catches](js-controlflow.rofl.md#caught_value) V.

> a read of a catch name is what its target holds: the thrown value, or a part of it

`from_value`(U, T) if all of:
  - a clause H [declares its caught name](#catch_names) Name in File;
  - H [catches into](#catch_local) Name and T;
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

<a id="decorated_by"></a>A node is replaced by its decorator with a node N if it [is decorated by](js-callgraph.rofl.md#decorates) a node D and D [holds the node](#node_of) N.

A node E may be as X a node N either:

1. if all of:
   - a node CD [is replaced by its decorator with](#decorated_by) N;
   - E [sees the declaration](#sees_decl) CD;
   - X is `node`;
2. if all of:
   - E [is replaced by its decorator with](#decorated_by) N;
   - [`class`](#class)(E);
   - X is `node`;
   - unless [`hoisted`](#hoisted)(E, something).

<a id="decorated_member"></a>A class has the decorated member Key at a node M replaced with a node N if all of:
  - M [is replaced by its decorator with](#decorated_by) N;
  - it [has the open method](#class_method) M;
  - M [spells](js-structure.rofl.md#key_name) Key.

The static/instance member Key of a class CD is a node N if CD [has the decorated member](#decorated_member) Key at M replaced with N and/unless [`static`](#static)(M).

> 17. A VALUE THE MODEL CANNOT NAME IS OPEN. An operator's result (`a * b`, `-x`, `` `t${x}` ``, `x += v`, `x++`)
> and what a host member returns where no table says what (`Math.random()`, `s.toUpperCase()`, `JSON.parse(s)`)
> are `may_be(E, open, open)`: E may be a value the model does not compute. It goes where a value goes, as any kind
> does, so a read whose may-set holds an open value says it may be more than the values it names, instead of
> silently fewer. A member of an open value, and what calling one returns, is open too. The row is one per place,
> not one per place it came from: where it came from is asked (`rofl why --all`), not kept for every read.

A node E may be as N X either:

1. if [`bin_op`](#bin_op)(E, something, something, something), N is `open`, and X is `open`;
2. if [`un_op`](#un_op)(E, Op, something), Op differs from "void", N is `open`, and X is `open`;
3. if [`template_part`](#template_part)(E, 1, something), N is `open`, and X is `open`;
4. if [`open_write`](js-structure.rofl.md#open_write)(E, something), N is `open`, and X is `open`.

> a Proxy answers every read by its handler, which the model does not run

A node C may be as E X either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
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
   - C [reads a key of](js-structure.rofl.md#object_of) a node O;
   - O [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - E is `open`;
   - X is `open`;
4. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - E is `open`;
   - X is `open`.

> a function handed in as a parameter returns what the model does not see, whoever hands it

A node may be as `open` `open` if all of:
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - a node N [may be](js-api-effects.rofl.md#may_be) as `input` some value;
  - [`call`](#call)(it).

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
  - a node N [has the computed key](#computed_key) P;
  - P [may be](js-api-effects.rofl.md#may_be) as `open` or `input` some value;
  - [`member_obj`](#member_obj)(N, something, Obj).

A node N may be as VK V either:

1. if [`open_key`](#open_key)(N, X) and [`any_value`](#any_value)(X, VK, V);
2. if [`open_key`](#open_key)(N, O), VK is `open`, and V is `open`, unless [`array`](#array)(O).

`mwrite_at`(Obj, Key, X) if all of:
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node Obj;
  - L [selects](#selects) Key;
  - [`open_write`](js-structure.rofl.md#open_write)(X, L).

A node E may be as N X either:

1. if all of:
   - [`open_write`](js-structure.rofl.md#open_write)(Y, L);
   - [`ref`](#ref)(L, Name);
   - a node L [sees](#sees_binder) a node D;
   - D [introduces](#binds_name) Name in File;
   - D [is read by its name](#binder_read) Name in File at E;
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

A node C may be as N X either:

1. if all of:
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - F [returns to its call](js-surface.rofl.md#call_returns) E;
   - E [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - N is `open`;
   - X is `open`;
2. if all of:
   - D [binds the pattern](#declarator_id) C;
   - C [holds in its pattern](#pat_in) some pattern and some target;
   - D [takes its value from](#decl_value) a node Init;
   - Init [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - N is `open`;
   - X is `open`;
3. if all of:
   - some assignment [takes apart on the left](#assign_pat) C the Src;
   - Src [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - N is `open`;
   - X is `open`.

> a name nothing declares is the environment's: the global by that name (`Object`, `process`, `require`); a member of it
> no table values, and a call of one the environment alone defines, are open

A node

- may be as `global` Name if all of:
  - it [refers to the free](#free_global) Name in some file;
  - Name differs from "undefined";
  - Name differs from "exports".
- may be as `open` `open` if all of:
  - it [reads a key of](js-structure.rofl.md#object_of) a node G;
  - G [may be](js-api-effects.rofl.md#may_be) as `global` Name;
  - it [selects](#selects) Key;
  - unless [`host_valued`](#host_valued)(Name, Key).
- may be as `open` `open` if all of:
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - a node N [refers to the free](#free_global) Name in some file;
  - unless Name [is a global](#lib_global) since some release with some form or it [is a require site](js-modules.rofl.md#require_site).
- may be as `open` `open` if it [is a require site](js-modules.rofl.md#require_site) and it neither [means the file](js-modules.rofl.md#module_target) some file nor [is an external site](#external_site) of some module.

`host_valued` lists:

| arg 1 | arg 2 |
|---|---|
| "module" | "exports" |

> a member of a value whose members the model does not keep, a parameter's or a literal's, is open

<a id="opaque"></a>`opaque`(O) if a node O [may be](js-api-effects.rofl.md#may_be) as `input` or `lit` some value.

A node may be as `open` `open` if it [reads a key of](js-structure.rofl.md#object_of) a node O and [`opaque`](#opaque)(O).

> a pattern takes apart a global or a literal as it does any value: its targets are members of it

<a id="pat_src"></a>`pat_src`(R, X) either:

1. if all of:
   - D [binds the pattern](#declarator_id) R;
   - [`pattern_root`](#pattern_root)(R);
   - D [takes its value from](#decl_value) a node X;
2. if some assignment [takes apart on the left](#assign_pat) R the X.

In the code:

<a id="pattern_root"></a>`pattern_root`(R) if a node R [holds in its pattern](#pat_in) R and some target.

In the flow:

A node R may be as N G either:

1. if all of:
   - [`pat_src`](#pat_src)(R, X);
   - a node X [may be](js-api-effects.rofl.md#may_be) as `global` G;
   - N is `global`;
2. if all of:
   - [`pat_src`](#pat_src)(R, X);
   - a node X [may be](js-api-effects.rofl.md#may_be) as `lit` G;
   - N is `lit`;
3. if all of:
   - [`pattern_elem`](#pattern_elem)(P, something, R);
   - some node [holds in its pattern](#pat_in) P and R;
   - P [may be](js-api-effects.rofl.md#may_be) as `open` some value;
   - N is `open`;
   - G is `open`;
4. if all of:
   - [`pattern_elem`](#pattern_elem)(P, something, R);
   - some node [holds in its pattern](#pat_in) P and R;
   - [`opaque`](#opaque)(P);
   - N is `open`;
   - G is `open`.

> a for-of over what the model does not keep the elements of walks values it does not name

`has_open` of X is read through its rules and never stored.

<a id="has_open"></a>`has_open`(X) if a node X [may be](js-api-effects.rofl.md#may_be) as `open` some value.

<a id="walks_unknown"></a>`walks_unknown`(D) either:

1. if [`walks_over`](#walks_over)(D, X) and [`opaque`](#opaque)(X);
2. if [`walks_over`](#walks_over)(D, X) and [`has_open`](#has_open)(X).

<a id="walks_over"></a>`walks_over`(D, X) either:

1. if all of:
   - [`iterates`](#iterates)(S, V, X);
   - a node S [is a for of](js-structure.rofl.md#for_of);
   - [`nth`](#nth)(V, 0, D);
2. if [`enumerates`](#enumerates)(something, V, X) and [`nth`](#nth)(V, 0, D).

> a length is a number the model does not count

A node N may be as E X either:

1. if all of:
   - N [reads a key of](js-structure.rofl.md#object_of) some node;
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
   - D [binds the pattern](#declarator_id) N;
   - [`pattern_root`](#pattern_root)(N);
   - E is `open`;
   - X is `open`.

> what a function returns that is a global is the global where it is called

A node may be as `global` G if all of:
  - it [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [returns to its call](js-surface.rofl.md#call_returns) E;
  - E [may be](js-api-effects.rofl.md#may_be) as `global` G.

> what a try catches from a call is what the call throws, which the model does not follow; `arguments` is what the
> caller handed, read whole

A node P may be as N X either:

1. if all of:
   - [the catch](#catch_of) of T is H;
   - [the param](#catch_param) of H is P;
   - T [calls](#call_in_try);
   - N is `open`;
   - X is `open`;
2. if all of:
   - F [declares](#scope_declares) "arguments" in File;
   - P [finds its name in](#name_scope) "arguments" in File F;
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

A node may be as `open` `open` if all of:
  - [`import_local`](#import_local)(Local, D, File);
  - [`unseen_module`](#unseen_module)(D);
  - it [is read at the top of](#top_read) Local and File.

> a default import is what the other module exports as default, a name what it exports under the name, open or not

In the code:

<a id="default_value"></a>`default_value`(X, File) if [the default declaration](js-modules.rofl.md#default_declaration) of a node E is a node X and [`at`](#at)(E, File, something).

In the flow:

A node may be as VK V if all of:
  - [`default_import`](#default_import)(it, X);
  - a node X [may be](js-api-effects.rofl.md#may_be) as VK V;
  - VK differs from `node`.

> an object exported as default, a literal or an instance (`export default new Registry()`), is read at its members where
> it is imported (`utils.isFunction(x)` calls the function the object holds); handed on whole it is open. Read so, the
> registry's calls reached `merge`, which took Chart.js from 8 s to 49 s until a read at a computed key became one value
> (`key_param`); a function or a class is carried whole (exports_default) (f_a_default_object_is_read_at_its_members)

<a id="default_object"></a>`default_object`(E, D) if all of:
  - [`default_import`](#default_import)(E, X);
  - a node X [holds the node](#node_of) D;
  - unless D is a [function](js-callgraph.rofl.md#fn_node);
  - unless [`class_or_namespace`](#class_or_namespace)(D).

`member_ob`(a [member access](#member_node_v) N, D) if N [reads a key of](js-structure.rofl.md#object_of) a node E and [`default_object`](#default_object)(E, D).

A node may be as `open` `open` if [`default_object`](#default_object)(it, something).

<a id="default_import"></a>`default_import`(E, X) if all of:
  - Local [imports the default](#imports_default) at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`default_value`](#default_value)(X, Target);
  - a node E [is read at the top of](#top_read) Local and File.

A node may be as `open` `open` if all of:
  - Local [imports](#imports_name) Name at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) Target;
  - [`exports_value`](#exports_value)(X, Name, Target);
  - a node X [may be](js-api-effects.rofl.md#may_be) as `open` some value;
  - it [is read at the top of](#top_read) Local and File.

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

