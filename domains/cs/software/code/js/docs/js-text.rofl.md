---
world: js-text
books: code, effect, execution, flow, main, tree, value, walk
default: walk
---

# js-text

> js-text.rofl — WHAT THE TEXT SAYS, ONE STEP EACH, for the walk of values (js-walk.rofl). No value is carried here: every
> row is an expression and what stands beside it.
> 
>   takes(E, X)       E is what X is: a name and its declaration, `a ? x : y` and x, `(await p)` and p
>   param(U, F, I)    U is a use of the parameter I of F          rest(U, F, I)    of the rest parameter from I on
>   arg(C, I, A)      the argument I of the call C is A           callee(C, N)     what C calls is written N
>   mem(N, O, K)      N is `O.K`                                  puts(O, K, V)    `O.K = V`
>   ret(F, E)         F gives back E                              has(O, K, V)     the literal O holds V under K
>   field(CD, K, V)   the class CD holds V under K, a method too  ctorp(CD, K, I)  its constructor keeps its parameter I in K
>   modm(M, K, V)     the module or namespace M holds V under K   elem(A, E), elof(U, X)   an element of A; U is one of X
>   settled(C, F)     the call C runs F by the names alone

Reads:

- from js-api-effects, in the effect: [api_root](js-api-effects.rofl.md#api_root), [api_via](js-api-effects.rofl.md#api_via), [made_as](js-api-effects.rofl.md#made_as)
- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be)
- from js-api-effects, in the main: [global_object](js-api-effects.rofl.md#global_object)
- from js-bundles: [mem](js-bundles.rofl.md#mem), [packs](js-bundles.rofl.md#packs), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [await_arg](js-callgraph.rofl.md#await_arg), [call_site](js-callgraph.rofl.md#call_site), [callback_site](js-callgraph.rofl.md#callback_site), [fn_node](js-callgraph.rofl.md#fn_node), [new_of](js-callgraph.rofl.md#new_of), [param_property](js-callgraph.rofl.md#param_property), [resolves](js-callgraph.rofl.md#resolves), [site](js-callgraph.rofl.md#site)
- from js-callgraph, in the flow: [declared_lib](js-callgraph.rofl.md#declared_lib), [member_call](js-callgraph.rofl.md#member_call)
- from js-controlflow, in the code: [async_body](js-controlflow.rofl.md#async_body), [try_walk](js-controlflow.rofl.md#try_walk), [written_member](js-controlflow.rofl.md#written_member)
- from js-controlflow, in the flow: [then_call](js-controlflow.rofl.md#then_call)
- from js-dataflow, in the code: [assign_binder](js-dataflow.rofl.md#assign_binder), [assign_pat](js-dataflow.rofl.md#assign_pat), [assigned](js-dataflow.rofl.md#assigned), [bare_binder](js-dataflow.rofl.md#bare_binder), [binder_read](js-dataflow.rofl.md#binder_read), [catch_local](js-dataflow.rofl.md#catch_local), [catch_names](js-dataflow.rofl.md#catch_names), [cjs_default](js-dataflow.rofl.md#cjs_default), [cjs_module_exports](js-dataflow.rofl.md#cjs_module_exports), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [dead_right](js-dataflow.rofl.md#dead_right), [dead_site](js-dataflow.rofl.md#dead_site), [declarator_id](js-dataflow.rofl.md#declarator_id), [exports_value](js-dataflow.rofl.md#exports_value), [free_global](js-dataflow.rofl.md#free_global), [ident_in](js-dataflow.rofl.md#ident_in), [imports_name](js-dataflow.rofl.md#imports_name), [imports_ns](js-dataflow.rofl.md#imports_ns), [logic_op](js-dataflow.rofl.md#logic_op), [name_scope](js-dataflow.rofl.md#name_scope), [obj_lit](js-dataflow.rofl.md#obj_lit), [obj_method](js-dataflow.rofl.md#obj_method), [obj_prop](js-dataflow.rofl.md#obj_prop), [param_local](js-dataflow.rofl.md#param_local), [param_rest](js-dataflow.rofl.md#param_rest), [pat_in](js-dataflow.rofl.md#pat_in), [pat_local](js-dataflow.rofl.md#pat_local), [private_binds](js-dataflow.rofl.md#private_binds), [private_method](js-dataflow.rofl.md#private_method), [private_written](js-dataflow.rofl.md#private_written), [sees_binder](js-dataflow.rofl.md#sees_binder), [sees_decl](js-dataflow.rofl.md#sees_decl), [spread_of](js-dataflow.rofl.md#spread_of), [symbol_key](js-dataflow.rofl.md#symbol_key), [symbol_ref](js-dataflow.rofl.md#symbol_ref), [ts_namespace](js-dataflow.rofl.md#ts_namespace)
- from js-dataflow, in the execution: [fallback](js-dataflow.rofl.md#fallback)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [arg_lit](js-dataflow.rofl.md#arg_lit), [arg_node](js-dataflow.rofl.md#arg_node), [array_elem](js-dataflow.rofl.md#array_elem), [assign_param](js-dataflow.rofl.md#assign_param), [assign_reaches_unscoped](js-dataflow.rofl.md#assign_reaches_unscoped), [catch_of](js-dataflow.rofl.md#catch_of), [catch_param](js-dataflow.rofl.md#catch_param), [cjs_exports](js-dataflow.rofl.md#cjs_exports), [cjs_named](js-dataflow.rofl.md#cjs_named), [class_field_this](js-dataflow.rofl.md#class_field_this), [class_like](js-dataflow.rofl.md#class_like), [decl_value](js-dataflow.rofl.md#decl_value), [default_import](js-dataflow.rofl.md#default_import), [delegates](js-dataflow.rofl.md#delegates), [elem_at](js-dataflow.rofl.md#elem_at), [entry_misses](js-dataflow.rofl.md#entry_misses), [field_of](js-dataflow.rofl.md#field_of), [head_writes](js-dataflow.rofl.md#head_writes), [host_hands](js-dataflow.rofl.md#host_hands), [host_src](js-dataflow.rofl.md#host_src), [init_read](js-dataflow.rofl.md#init_read), [lit_of](js-dataflow.rofl.md#lit_of), [member_key](js-dataflow.rofl.md#member_key), [member_value](js-dataflow.rofl.md#member_value), [module_object](js-dataflow.rofl.md#module_object), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [own_ctor](js-dataflow.rofl.md#own_ctor), [param_member](js-dataflow.rofl.md#param_member), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [static_block_of](js-dataflow.rofl.md#static_block_of), [super_of](js-dataflow.rofl.md#super_of), [this_host](js-dataflow.rofl.md#this_host), [write_misses](js-dataflow.rofl.md#write_misses), [yields](js-dataflow.rofl.md#yields)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect), [host_calls_back](js-es-effects.rofl.md#host_calls_back)
- from js-fields, in the field: [field_site](js-fields.rofl.md#field_site), [passes](js-fields.rofl.md#passes)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [settled](js-jsx.rofl.md#settled)
- from js-modules, in the code: [module_target](js-modules.rofl.md#module_target), [require_site](js-modules.rofl.md#require_site)
- from js-named-calls: [getter](js-named-calls.rofl.md#getter), [invokes](js-named-calls.rofl.md#invokes), [own_again](js-named-calls.rofl.md#own_again), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [in_sight](js-prototypes.rofl.md#in_sight), [new_said](js-prototypes.rofl.md#new_said)
- from js-structure, in the code: [for_of](js-structure.rofl.md#for_of), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [call_returns](js-surface.rofl.md#call_returns), [fn_value](js-surface.rofl.md#fn_value)
- from js-walk: [odd_strings](js-walk.rofl.md#odd_strings)
- from js-walk-container: [box_said](js-walk-container.rofl.md#box_said)
- from js-walk-derived: [hands_owner](js-walk-derived.rofl.md#hands_owner)
- from js-walk-effects: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language: [names_a_use](js-walk-language.rofl.md#names_a_use), [other_key](js-walk-language.rofl.md#other_key)
- from js-walk-lists, in the main: [folds](js-walk-lists.rofl.md#folds)
- from js-walk-literals: [has_ctor](js-walk-literals.rofl.md#has_ctor)
- from js-walk-objects: [own_mem](js-walk-objects.rofl.md#own_mem)
- from js-walk-promises: [put_now](js-walk-promises.rofl.md#put_now)
- from js-walk-rows: [turn_known](js-walk-rows.rofl.md#turn_known)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="edge"></a>`edge`
  - <a id="inside"></a>`inside`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="decorated"></a>`decorated`
  - <a id="discards"></a>`discards`
  - <a id="extends"></a>`extends`
  - <a id="generator"></a>`generator`
  - <a id="iterates"></a>`iterates`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="member"></a>`member`
  - <a id="member_expr"></a>`member_expr`
  - <a id="pattern_elem"></a>`pattern_elem`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="super"></a>`super`
  - <a id="throws"></a>`throws`
  - <a id="unary"></a>`unary`
  - <a id="value"></a>`value`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

Phrases this file defines in one step, each by the sentence it stands for:

- Nth(I) is asked for if [`pattern_elem`](#pattern_elem)(something, I, something).
- F is a getter if [`getter`](js-named-calls.rofl.md#getter)(F, something) in the value.
- <a id="is_fn"></a>F is a function if F [is a function value](js-surface.rofl.md#fn_value).
- A class stands as a class if it [is a class](js-dataflow.rofl.md#class_like).
- A class is built by M if it [has its own constructor](js-dataflow.rofl.md#own_ctor) M.
- <a id="this_of"></a>A node is the this of a node M if M [hosts](js-dataflow.rofl.md#this_host) it.

`imports` lists:

| book | book |
|---|---|
| `walk` | `value` |
| `walk` | `code` |
| `walk` | `flow` |
| `walk` | `tree` |
| `walk` | `main` |
| `walk` | `effect` |
| `walk` | `taint` |
| `taint` | `walk` |
| `walk` | `execution` |
| `code` | `walk` |
| `effect` | `walk` |
| `error` | `walk` |
| `flow` | `walk` |

A node E is the value of a node I either:

1. if [`init_read`](js-dataflow.rofl.md#init_read)(E, I);
2. if all of:
   - Y [is written into](js-dataflow.rofl.md#assign_binder) a node D;
   - Y [is written by](js-dataflow.rofl.md#assigned) some target and N value I in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) N in File at E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(Y, E);
3. if all of:
   - Y [is written into a parameter of](js-dataflow.rofl.md#assign_param) F;
   - Y [is written by](js-dataflow.rofl.md#assigned) some target and N value I in some file;
   - F [uses](js-dataflow.rofl.md#param_use) N at E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(Y, E);
4. if E [may hold by name alone](js-dataflow.rofl.md#assign_reaches_unscoped) what node I;
5. if [`passes`](js-fields.rofl.md#passes)(E, I) in the value;
6. if some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and E, and [`assign`](#assign)(something, E, I);
7. if a node D [binds in its pattern](js-dataflow.rofl.md#pat_local) L at I in File and D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at E;
8. if all of:
   - F [defaults](js-dataflow.rofl.md#fallback) N to I;
   - F [uses](js-dataflow.rofl.md#param_use) N at E;
   - unless [`entry_misses`](js-dataflow.rofl.md#entry_misses)(F, N, E);
9. if [`param_local`](js-dataflow.rofl.md#param_local)(F, L, I) and F [uses](js-dataflow.rofl.md#param_use) L at E;
10. if [`gives`](js-walk-effects.rofl.md#gives)(E, I) in the value, unless [`dead_right`](js-dataflow.rofl.md#dead_right)(E, I);
11. if E [is a logical operation](js-dataflow.rofl.md#logic_op) by some operator of I and some node;
12. if [`awaits`](#awaits)(E, I);
13. if all of:
   - a node D [declares without a value](js-dataflow.rofl.md#bare_binder) N in File;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) I;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) N in File at E;
   - unless [`yielded_to`](#yielded_to)(D, I).

> what a loop gets from a generator belongs to the object the generator was run on (js-walk-lists.rofl, A GENERATOR GIVES BACK A LIST)

<a id="yielded_to"></a>`yielded_to`(D, E) either:

1. if all of:
   - [`loop_decl`](#loop_decl)(D, something);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
   - [`yielded`](#yielded)(something, E);
2. if all of:
   - [`loop_decl`](#loop_decl)(D, something);
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node E;
   - [`spread_elems`](#spread_elems)(something, something, E).

A node is the value of a node X if [`assign`](#assign)(it, something, X) and it [is plain](js-dataflow.rofl.md#plain_assign).

> `return cached ??= make()`

A node E is the value of a node X either:

1. if [`logical`](#logical)(E, something, something, X) and [`assign`](#assign)(E, something, something);
2. if all of:
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) E;
   - E [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and some target;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) X;
   - unless [`yielded_to`](#yielded_to)(D, X);
3. if some assignment [takes apart on the left](js-dataflow.rofl.md#assign_pat) E the X;
4. if E [binds privately to](js-dataflow.rofl.md#private_binds) a node M and [`value`](#value)(M, X);
5. if E [binds privately to](js-dataflow.rofl.md#private_binds) a node M and [`private_written`](js-dataflow.rofl.md#private_written)(M, X);
6. if E [binds privately to](js-dataflow.rofl.md#private_binds) X and [`private_method`](js-dataflow.rofl.md#private_method)(X);
7. if all of:
   - E [sees the declaration](js-dataflow.rofl.md#sees_decl) X;
   - [`decl`](#decl)(X, `function`);
   - X is a [function](js-callgraph.rofl.md#fn_node);
8. if E [sees the declaration](js-dataflow.rofl.md#sees_decl) X and [`decl`](#decl)(X, `class`);
9. if E [sees the declaration](js-dataflow.rofl.md#sees_decl) X and [`ts_namespace`](js-dataflow.rofl.md#ts_namespace)(X);
10. if [`default_import`](js-dataflow.rofl.md#default_import)(E, X).

> `global.App = v` in one file, `App.run()` in another

A node is the value of a node V if all of:
  - [`global_read`](#global_read)(it, Name);
  - [`global_put`](#global_put)(Name, V);
  - unless [`put_often`](#put_often)(Name).

> a global written at several places (every test puts its own `globalThis.fetch`) is a place of its own, `glob(Name)`,
> between those who read it and what is written: 2 163 reads by 400 mocks were each read by each mock (claude-mem)

A node E is the value of a node N either:

1. if [`global_read`](#global_read)(E, Name), [`put_often`](#put_often)(Name), and N is glob(Name);
2. if [`put_often`](#put_often)(Name), [`global_put`](#global_put)(Name, N), and E is glob(Name).

<a id="put_often"></a>`put_often`(Name) if [`global_put`](#global_put)(Name, V), [`global_put`](#global_put)(Name, W), and V differs from W.

<a id="global_read"></a>`global_read`(E, Name) either:

1. if a node E [refers to the free](js-dataflow.rofl.md#free_global) Name in some file and [`global_put`](#global_put)(Name, something);
2. if all of:
   - [`the_global`](#the_global)(O);
   - a node E [names the key](js-structure.rofl.md#prop_name) of a node O Name;
   - [`global_put`](#global_put)(Name, something).

<a id="global_put"></a>`global_put`(Name, V) if [`the_global`](#the_global)(O) and [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(O, Name, V).

<a id="the_global"></a>`the_global`(O) either:

1. if a node O [refers to the free](js-dataflow.rofl.md#free_global) G in some file and [`global_object`](js-api-effects.rofl.md#global_object)(G);
2. if all of:
   - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
   - [`the_global`](#the_global)(X).

A node is the value of a node X if all of:
  - a name L [imports](js-dataflow.rofl.md#imports_name) N at a site D in File;
  - D [means the file](js-modules.rofl.md#module_target) T;
  - [`exports_value`](js-dataflow.rofl.md#exports_value)(X, N, T);
  - it [reads](js-dataflow.rofl.md#ident_in) L in File.

<a id="imp"></a>`imp`(E, V) either:

1. if all of:
   - a name L [imports](js-dataflow.rofl.md#imports_name) some name at some site in File;
   - a node E [reads](js-dataflow.rofl.md#ident_in) L in File;
   - E [may be](js-api-effects.rofl.md#may_be) as `node` V;
2. if all of:
   - a name L [imports the namespace](js-dataflow.rofl.md#imports_ns) at some site in File;
   - a node E [reads](js-dataflow.rofl.md#ident_in) L in File;
   - E [may be](js-api-effects.rofl.md#may_be) as `node` V;
   - V [is the module object of](js-dataflow.rofl.md#module_object) some file;
3. if all of:
   - a node E [is a require site](js-modules.rofl.md#require_site);
   - E [means the file](js-modules.rofl.md#module_target) some file;
   - E [may be](js-api-effects.rofl.md#may_be) as `node` V.

A node C is the value of a node R either:

1. if all of:
   - C [is a require site](js-modules.rofl.md#require_site);
   - C [means the file](js-modules.rofl.md#module_target) T;
   - a node L [is module exports in](js-dataflow.rofl.md#cjs_module_exports) T;
   - [`assign`](#assign)(Y, L, R);
   - Y [is plain](js-dataflow.rofl.md#plain_assign);
2. if all of:
   - [`cjs_default`](js-dataflow.rofl.md#cjs_default)(C, T);
   - a node L [is module exports in](js-dataflow.rofl.md#cjs_module_exports) a file T;
   - [`assign`](#assign)(Y, L, R);
   - Y [is plain](js-dataflow.rofl.md#plain_assign);
3. if [`cjs_named`](js-dataflow.rofl.md#cjs_named)(C, R).

`imp`(E, V) if [`cjs_default`](js-dataflow.rofl.md#cjs_default)(E, something) and a node E [may be](js-api-effects.rofl.md#may_be) as `node` V.

> what a call of the host gives back is known where it stands: `m.get(this)`, `Object.freeze(o)`

`imp`(C, V) if all of:
  - [`call`](#call)(C);
  - a node C [may be](js-api-effects.rofl.md#may_be) as `node` V;
  - V differs from C;
  - unless [`settled`](js-jsx.rofl.md#settled)(C, something).

> `const secret = new WeakMap()` is a private field of the objects it is asked with: what `get` gives is what `set` put

A node is the value of a node V if all of:
  - [`weak_call`](#weak_call)(it, D, "get");
  - [`weak_call`](#weak_call)(S, D, "set");
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) V at 1;
  - unless [`other_key`](js-walk-language.rofl.md#other_key)(it).

<a id="weak_call"></a>`weak_call`(C, D, K) if all of:
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
  - [`new_of`](js-callgraph.rofl.md#new_of)(X, "WeakMap", something);
  - a node R [sees](js-dataflow.rofl.md#sees_binder) D;
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of R a key K.

`imp`(M, V) if a node M [is module exports in](js-dataflow.rofl.md#cjs_module_exports) File and File [exports by commonjs](js-dataflow.rofl.md#cjs_exports) a node V.

> `exports.f()` in the file that says `exports.f = ..` runs that f. Only the step is said: what it is handed is not walked
> (joi's compile.js calls itself so with whole schemas, and the walk over them does not end)

`could_enter`(C, a [function](js-callgraph.rofl.md#fn_node) F) if all of:
  - a node E [refers to the free](js-dataflow.rofl.md#free_global) "exports" in File;
  - [`member`](#member)(N, E, K);
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node P [is the module object of](js-dataflow.rofl.md#module_object) File;
  - [the member](js-dataflow.rofl.md#member_value) K of P holds F.

> `xs.reduce((a, b) => .., from)`: the call, and a, is `from` or what the function gave back the turn before

<a id="folded"></a>`folded`(C, F) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
  - [`folds`](js-walk-lists.rofl.md#folds)(G);
  - C [is handed](js-dataflow.rofl.md#arg_node) at 0 a node F;
  - F [is a function value](js-surface.rofl.md#fn_value);
  - unless [`settled`](js-jsx.rofl.md#settled)(C, something).

<a id="fold_of"></a>`fold_of`(C, X) either:

1. if [`folded`](#folded)(C, something) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
2. if [`folded`](#folded)(C, F) and F [returns](js-dataflow.rofl.md#returns) a node X.

A node

- is the value of a node X if [`fold_of`](#fold_of)(it, X).
- is the value of a node X if all of:
  - [`folded`](#folded)(C, F);
  - [`param`](js-named-calls.rofl.md#param)(it, F, 0);
  - [`fold_of`](#fold_of)(C, X);
  - X differs from it.

`same`(C, R) if [`host_src`](js-dataflow.rofl.md#host_src)(C, `same`, R).

`param`(U, F, I) either:

1. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) N at an index I;
   - F [uses](js-dataflow.rofl.md#param_use) N at a node U;
   - unless [`entry_misses`](js-dataflow.rofl.md#entry_misses)(F, N, U);
2. if [`param`](js-named-calls.rofl.md#param)(F, I, U) in the value, and a node U [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and some target.

<a id="rest"></a>`rest`(U, F, J) either:

1. if F [has the rest parameter](js-dataflow.rofl.md#param_rest) at an index J some node and Name, and F [uses](js-dataflow.rofl.md#param_use) Name at a node U;
2. if a node U [finds its name in](js-dataflow.rofl.md#name_scope) "arguments" in some file F and J is 0.

An invocation

- gets at an index I a node X if all of:
  - it [passes](js-dataflow.rofl.md#arg_at) X at I;
  - unless it [runs through](js-named-calls.rofl.md#invokes) some node by some name;
  - unless [`own_again`](js-named-calls.rofl.md#own_again)(it, X);
  - unless [`packs`](js-bundles.rofl.md#packs)(it);
  - unless [`box_said`](js-walk-container.rofl.md#box_said)(it);
  - unless [`hands_owner`](js-walk-derived.rofl.md#hands_owner)(it, I, something).
- gets at 0 a node V if all of:
  - [`assign`](#assign)(X, it, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`set_name`](#set_name)(K).

<a id="set_name"></a>`set_name`(K) if [`setter`](#setter)(M, something) in the value and a node M [spells](js-structure.rofl.md#key_name) K.

An invocation calls what is at a node N if [`call`](#call)(it) and [`callee`](js-jsx.rofl.md#callee)(it, N) in the value.

> (`[...xs].map(f)` hands f what xs holds and not xs)

<a id="hands"></a>`hands`(F, I, E) if [the host hands](js-dataflow.rofl.md#host_hands) F and E at an index I, unless [`spread_elems`](#spread_elems)(something, something, E).

A node reads the key of a node O a key K if all of:
  - it [reads a key of](js-structure.rofl.md#object_of) O;
  - it [selects](js-dataflow.rofl.md#selects) K;
  - unless [`put_now`](js-walk-promises.rofl.md#put_now)(it).

> a list taken apart by place, `const [map, extra] = build(cb)`, `for (const [k, f] of rows)`, `rows.map(([k, f]) => ..)`: the
> pattern is the list, as `{ a }` is the object, and the name at the place I is what the list holds there.
> (asked for a name used where it stands, `f()`, `f.x`, `[f, 1]`, as an element is, used_here of js-walk.rofl. A name only
> handed on, `const [listener, event] = queue.shift(); listener(event)`, brings every event of the program to every listener:
> whole src/vs of vscode does not end)

A node reads the key of a node P nth(I) if [`pattern_elem`](#pattern_elem)(P, I, it) and [`used_as`](#used_as)(it).

<a id="used_as"></a>`used_as`(T) either:

1. if some node [holds in its pattern](js-dataflow.rofl.md#pat_in) T and some target, and [`pattern_elem`](#pattern_elem)(something, something, T);
2. if [`read_as`](#read_as)(T, U) and some node [reads a key of](js-structure.rofl.md#object_of) a node U;
3. if [`read_as`](#read_as)(T, U) and [`callee`](js-jsx.rofl.md#callee)(something, U) in the value;
4. if [`read_as`](#read_as)(T, U) and some node [has the element](js-dataflow.rofl.md#array_elem) at some index a node U;
5. if [`read_as`](#read_as)(T, U) and some node [has the property](js-dataflow.rofl.md#obj_prop) some node holding a node U;
6. if [`read_as`](#read_as)(T, U) and [`iterates`](#iterates)(something, something, U);
7. if [`read_as`](#read_as)(T, U) and some function [returns](js-dataflow.rofl.md#returns) a node U.

<a id="read_as"></a>`read_as`(T, U) either:

1. if [`names_a_use`](js-walk-language.rofl.md#names_a_use)(T, U);
2. if [`param_local`](js-dataflow.rofl.md#param_local)(F, L, T) and F [uses](js-dataflow.rofl.md#param_use) L at U.

`puts`(O, K, V) if [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(O, K, V).

> `put(o, s, key) { o[key] = s[key] }`: the call with a key written in it puts that key of what it hands, `copy(C, K)`

<a id="key_store"></a>`key_store`(F, T, Q, V) if all of:
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`param`](js-named-calls.rofl.md#param)(O, F, T);
  - [`param`](js-named-calls.rofl.md#param)(KN, F, Q).

<a id="key_called"></a>`key_called`(C, F, T, K) if all of:
  - [`key_store`](#key_store)(F, T, Q, something);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`arg_lit`](js-dataflow.rofl.md#arg_lit)(C, Q, K).

`puts`(O, K, X) either:

1. if all of:
   - [`key_store`](#key_store)(F, T, Q, V);
   - [`param`](js-named-calls.rofl.md#param)(V, F, I);
   - [`key_called`](#key_called)(C, F, T, K);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at an index T;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
2. if all of:
   - [`key_copy`](#key_copy)(F, T, Q, something);
   - [`key_called`](#key_called)(C, F, T, K);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at an index T;
   - X is copy(C, K).

Copy(an invocation C, a key K) reads the key of a node S K if all of:
  - [`key_copy`](#key_copy)(F, T, Q, I);
  - [`key_called`](#key_called)(C, F, T, K);
  - C [passes](js-dataflow.rofl.md#arg_at) S at an index I.

<a id="key_copy"></a>`key_copy`(F, T, Q, I) if all of:
  - [`key_store`](#key_store)(F, T, Q, V);
  - a node V [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - V [reads a key of](js-structure.rofl.md#object_of) a node S;
  - [`param`](js-named-calls.rofl.md#param)(S, F, I);
  - [`param`](js-named-calls.rofl.md#param)(KN, F, Q).

<a id="ret"></a>F gives back a node E if F [returns to its call](js-surface.rofl.md#call_returns) E.

> `yield* xs` hands on the whole of xs, `yield x` one element

F gives back a node X if F [yields](js-dataflow.rofl.md#yields) X and [`delegates`](js-dataflow.rofl.md#delegates)(something, X) in the value.

<a id="yielded"></a>`yielded`(F, X) if F [yields](js-dataflow.rofl.md#yields) a node X, unless [`delegates`](js-dataflow.rofl.md#delegates)(something, X) in the value.

<a id="setter"></a>`setter`(F) if [`setter`](#setter)(F, something) in the value.

`written`(N), in the walk if a member N [is written](js-controlflow.rofl.md#written_member).

<a id="dead"></a>`dead`(C) if [`dead_site`](js-dataflow.rofl.md#dead_site)(C).

`has`(O, K, V) either:

1. if a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding a node V and P [spells](js-structure.rofl.md#key_name) K;
2. if [`obj_method`](js-dataflow.rofl.md#obj_method)(O, V) and a node V [spells](js-structure.rofl.md#key_name) K.

`literal_obj`(O) if a node O [is an object literal](js-dataflow.rofl.md#obj_lit).

`spread`(O, X) if [`spread_of`](js-dataflow.rofl.md#spread_of)(O, X).

> (`[...xs]` holds what xs holds and not xs)

`elem`(X, E) either:

1. if [`elem_at`](js-dataflow.rofl.md#elem_at)(X, something, E) in the walk and [`array`](#array)(X);
2. if X [is past a spread](js-dataflow.rofl.md#after_spread) at E.

<a id="elof"></a>A node is an element of a node X if all of:
  - [`head_writes`](js-dataflow.rofl.md#head_writes)(S, something, D, X);
  - a node S [is a for of](js-structure.rofl.md#for_of);
  - a node D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at it.

> a list written in sight of the loop, or at the very call that runs it (`each(['a', 'b'], f)`, `each_of`). A list that
> comes from further, out of a field or through another parameter, is filled by strangers, and a loop over it would give
> each of them what every other one put there (vscode, 2405 files: the walk did not end; no call the tests made was lost)

A node is an element of a node X if [`loop_use`](#loop_use)(it, X) and [`in_sight`](js-prototypes.rofl.md#in_sight)(X).

`each_of`(U, F, I), in the walk if [`loop_use`](#loop_use)(U, X) and [`param`](js-named-calls.rofl.md#param)(X, F, I).

<a id="loop_use"></a>`loop_use`(U, X) either:

1. if all of:
   - [`loop_decl`](#loop_decl)(D, X);
   - a node D [declares without a value](js-dataflow.rofl.md#bare_binder) some name in some file;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node U;
2. if all of:
   - [`loop_decl`](#loop_decl)(D, X);
   - D [binds the pattern](js-dataflow.rofl.md#declarator_id) U;
   - U [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and some target.

<a id="loop_decl"></a>`loop_decl`(D, X) if all of:
  - [`iterates`](#iterates)(S, T, X);
  - a node S [is a for of](js-structure.rofl.md#for_of);
  - [`edge`](#edge)(T, D);
  - D [binds the pattern](js-dataflow.rofl.md#declarator_id) some node.

`in_sight`(X) either:

1. if [`elem`](js-jsx.rofl.md#elem)(X, something);
2. if X [is the value of](js-bundles.rofl.md#takes) a node Y and [`in_sight`](js-prototypes.rofl.md#in_sight)(Y).

A node is an element of a node O if all of:
  - [`member_expr`](#member_expr)(it, O, something);
  - it [has the computed key](js-dataflow.rofl.md#computed_key) P;
  - unless [`says_symbol`](#says_symbol)(P);
  - unless [`says_name`](#says_name)(P);
  - unless [`turn_known`](js-walk-rows.rofl.md#turn_known)(it).

<a id="says_name"></a>`says_name`(P) if all of:
  - some node [has the computed key](js-dataflow.rofl.md#computed_key) P;
  - [`literal`](#literal)(P, K);
  - `string` is type_of(K).

<a id="says_symbol"></a>`says_symbol`(P) either:

1. if [`symbol_key`](js-dataflow.rofl.md#symbol_key)(P, something);
2. if P [is the well known symbol](js-dataflow.rofl.md#symbol_ref) some key.

<a id="elof_at"></a>`elof_at`(N, K) if all of:
  - [`member_expr`](#member_expr)(N, something, something);
  - N [selects](js-dataflow.rofl.md#selects) K;
  - `int` is type_of(K).

`elem_at`(X, K, E), in the walk if all of:
  - a node X [has the element](js-dataflow.rofl.md#array_elem) at an index K a node E;
  - [`array`](#array)(X);
  - unless [`spread_elems`](#spread_elems)(X, something, E).

<a id="modm"></a>`modm`(P, K, V) either:

1. if a node P [is the module object of](js-dataflow.rofl.md#module_object) some file and [the member](js-dataflow.rofl.md#member_value) K of P holds a node V;
2. if [`ts_namespace`](js-dataflow.rofl.md#ts_namespace)(P) and [the member](js-dataflow.rofl.md#member_value) K of a node P holds a node V.

A class CD holds for its objects K and V either:

1. if CD [has the field](js-dataflow.rofl.md#field_of) K at some node holding V;
2. if CD [has the open method](js-dataflow.rofl.md#class_method) V and V [spells](js-structure.rofl.md#key_name) K.

> a parameter property (`constructor(@ILog private readonly log)`) is a field the constructor writes, decorated or not

A class holds for its objects K and X if all of:
  - it [is built by](js-prototypes.rofl.md#ctor) F;
  - [`param`](js-named-calls.rofl.md#param)(F, something, R) in the value;
  - [`parent`](#parent)(P, R);
  - [`param_property`](js-callgraph.rofl.md#param_property)(P, K, X).

<a id="ctorp"></a>`ctorp`(CD, K, I) if [`param_member`](js-dataflow.rofl.md#param_member)(CD, K, I).

`stands_on`(CD, SD) if [the super](js-dataflow.rofl.md#super_of) of a class CD is a class SD.

> a base made elsewhere (`cls => class extends cls`, `extends mix(A)`) is asked of the walk

<a id="base_asked"></a>`base_asked`(CD, S) if all of:
  - [`extends`](#extends)(CD, S);
  - a node CD [is a class](js-dataflow.rofl.md#class_like);
  - unless [the super](js-dataflow.rofl.md#super_of) of CD is some class.

`new_seen`(E, CD) if [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow.

`new_at`(E) if [`new_said`](js-prototypes.rofl.md#new_said)(E).

`new_said`(E) if [`new_of`](js-callgraph.rofl.md#new_of)(E, something) in the flow.

<a id="tcls"></a>`tcls`(T, CD) either:

1. if a class CD [has the field site](js-dataflow.rofl.md#class_field_this) P and P [hosts](js-dataflow.rofl.md#this_host) T;
2. if a class CD [has the static block](js-dataflow.rofl.md#static_block_of) SB and SB [hosts](js-dataflow.rofl.md#this_host) T.

<a id="sup"></a>`sup`(C) if [`callee`](js-jsx.rofl.md#callee)(C, N) in the value and [`super`](#super)(N).

<a id="supm"></a>`supm`(N, K) if [`member_key`](js-dataflow.rofl.md#member_key)(N, S, K) and [`super`](#super)(S).

> a call a class makes in its own body on what it holds (`listener.value(v)` in Emitter)

<a id="own_body_call"></a>`own_body_call`(C, CD) either:

1. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`param`](js-named-calls.rofl.md#param)(X, M, something);
   - a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and M;
2. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and some key.

<a id="sets_this"></a>`sets_this`(X, K, V) either:

1. if a class X [holds for its objects](js-prototypes.rofl.md#field) K and V;
2. if a node T [is the this of the class](js-prototypes.rofl.md#in_class) X and [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(T, K, V).

In the code:

<a id="typeof_test"></a>`typeof_test`(G, Name, File, T, N) either:

1. if [`typeof_cmp`](#typeof_cmp)(G, Op, Name, File, T), [`says_same`](#says_same)(Op), and N is `yes`;
2. if [`typeof_cmp`](#typeof_cmp)(G, Op, Name, File, T), [`says_other`](#says_other)(Op), and N is `no`.

> `const isCallback = typeof x === 'function'; isCallback ? x(el) : x`

`typeof_test`(E, Name, File, T, S) if all of:
  - [`decl`](#decl)(D, `const`);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node G;
  - [`typeof_cmp`](#typeof_cmp)(G, something, something, something, something);
  - [`typeof_test`](#typeof_test)(G, Name, File, T, S);
  - a node E [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="typeof_cmp"></a>`typeof_cmp`(G, Op, Name, File, T) if all of:
  - [`unary`](#unary)(Q, "typeof", O);
  - [`binary`](#binary)(G, Op, Q, S);
  - a node S [holds the literal](js-dataflow.rofl.md#lit_of) T;
  - O [reads](js-dataflow.rofl.md#ident_in) Name in File.

`says_same` includes "===", "==".

`says_other` includes "!==", "!=".

Declared as facts:

- <a id="says_same"></a>`says_same` — rows in this file
- <a id="says_other"></a>`says_other` — rows in this file

> `path.indexOf(..)` where path is written a string: a string's own method, whatever object a mixed list may bring there, where no code
> of the program makes a string with methods of its own (`odd_strings`)

In the walk:

<a id="of_primitive"></a>`of_primitive`(C) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R some key;
  - R [is declared of the library](js-callgraph.rofl.md#declared_lib) P;
  - [`primitive`](#primitive)(P);
  - unless [`odd_strings`](js-walk.rofl.md#odd_strings)(`yes`).

`primitive` includes `string`, `number`, `boolean`, `bigint`, `symbol`.

`settled`(C, F) if a call C [resolves to](js-callgraph.rofl.md#resolves) F.

Declared as facts:

- <a id="primitive"></a>`primitive` — rows in this file

> OF THROWS: where each stands, the innermost try that catches there, what is awaited and handed back

`site`(S), in the walk either:

1. if [`throws`](#throws)(S, something);
2. if S [is a call site](js-callgraph.rofl.md#call_site) in some file;
3. if S [reads the key](js-bundles.rofl.md#mem) of some node some key;
4. if [`awaits`](#awaits)(S, something);
5. if [`construct`](#construct)(S);
6. if [`x_iter`](#x_iter)(S, something);
7. if [`keyed_set`](#keyed_set)(S, something).

<a id="keyed_set"></a>`keyed_set`(N, T) if all of:
  - a member N [is written](js-controlflow.rofl.md#written_member);
  - N [has the computed key](js-dataflow.rofl.md#computed_key) K;
  - N [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [is the this of the class](js-prototypes.rofl.md#in_class) some class;
  - unless K [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

<a id="stored_at"></a>`stored_at`(N, V) if [`keyed_set`](#keyed_set)(N, something) and [`assign`](#assign)(something, N, V).

<a id="in_try"></a>`in_try`(S, T) if [`site`](js-callgraph.rofl.md#site)(S) in the walk and a node T [holds within its try](js-controlflow.rofl.md#try_walk) S.

<a id="outer_try"></a>`outer_try`(S, T) if all of:
  - [`in_try`](#in_try)(S, T);
  - [`in_try`](#in_try)(S, T2);
  - a node T [holds within its try](js-controlflow.rofl.md#try_walk) T2.

<a id="x_try"></a>`x_try`(S, T) if [`in_try`](#in_try)(S, T), unless [`outer_try`](#outer_try)(S, T).

<a id="x_fn"></a>`x_fn`(S, F) if [`site`](js-callgraph.rofl.md#site)(S) in the walk and F [is nearest to](#nearest_v) a node S.

<a id="x_throw"></a>`x_throw`(S, V) if [`throws`](#throws)(S, V).

<a id="x_await"></a>`x_await`(Y, X) if Y [awaits](js-callgraph.rofl.md#await_arg) a node X.

> where a generator is run: the loop over it, `yield*`, `[...g()]`, `it.next()`

<a id="x_iter"></a>`x_iter`(L, X) either:

1. if [`iterates`](#iterates)(L, something, X) and a node L [is a for of](js-structure.rofl.md#for_of);
2. if [`delegates`](js-dataflow.rofl.md#delegates)(L, X) in the value;
3. if [`spread_elems`](#spread_elems)(L, something, X);
4. if an invocation L [calls a member](js-callgraph.rofl.md#member_call) of X a key K and K is "next".

<a id="x_async"></a>`x_async`(F) if F [is async](js-controlflow.rofl.md#async_body).

<a id="x_gen"></a>`x_gen`(a [function](js-callgraph.rofl.md#fn_node) F) if [`generator`](#generator)(F).

<a id="x_ret"></a>`x_ret`(F, X) if F [returns](js-dataflow.rofl.md#returns) a node X.

<a id="x_catch"></a>`x_catch`(T, P) if [the catch](js-dataflow.rofl.md#catch_of) of T is H and [the param](js-dataflow.rofl.md#catch_param) of H is a node P.

<a id="x_use"></a>`x_use`(U, P) if all of:
  - [the catch](js-dataflow.rofl.md#catch_of) of some try is a clause H;
  - [the param](js-dataflow.rofl.md#catch_param) of H is a node P;
  - H [declares its caught name](js-dataflow.rofl.md#catch_names) Name in File;
  - H [catches into](js-dataflow.rofl.md#catch_local) Name and P;
  - a node U [finds its name in](js-dataflow.rofl.md#name_scope) Name in File H.

<a id="x_then"></a>`x_then`(M, X, K) if an invocation M [calls a then](js-controlflow.rofl.md#then_call) on a node X a key K.

<a id="x_nargs"></a>`x_nargs`(M, N) if an invocation M [calls a then](js-controlflow.rofl.md#then_call) on some node some key and M [has the number of arguments](js-surface.rofl.md#arg_count) N.

`x_cb`(C, I, W) either:

1. if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of an origin O at a key K, and O [calls back its argument](js-es-effects.rofl.md#host_calls_back) K and I and W;
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node R a key K;
   - R [is declared of the library](js-callgraph.rofl.md#declared_lib) P;
   - P [calls back its argument](js-es-effects.rofl.md#host_calls_back) K and I and W.

> `nodes.map(f)`, whatever nodes is: an array's or a map's member runs f, and a member of that name in the corpus is found
> by the walk beside it

`x_cb`(C, I, W) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
  - [`listed_cb`](#listed_cb)(K, I, W);
  - unless [`settled`](js-jsx.rofl.md#settled)(C, something).

<a id="listed_cb"></a>`listed_cb`(K, I, W) if `array` or `map` [calls back its argument](js-es-effects.rofl.md#host_calls_back) K and I and W.

<a id="x_exec"></a>`x_exec`(C, E) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at `itself` and [`arg_node`](js-dataflow.rofl.md#arg_node)(C, 0, E) in the code.

<a id="x_comb"></a>`x_comb`(C, K) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at a key K and [`x_comb_key`](#x_comb_key)(K).

<a id="dropped"></a>`dropped`(X) if [`discards`](#discards)(something, X).

<a id="x_refuse"></a>`x_refuse`(C) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at "reject".

`x_comb_key` includes "all", "race", "any", "resolve".

<a id="x_pdef"></a>`x_pdef`(F, I, D) if F [takes](js-dataflow.rofl.md#param_of) N at an index I and F [defaults](js-dataflow.rofl.md#fallback) N to a node D.

Declared as facts:

- <a id="x_comb_key"></a>`x_comb_key` — rows in this file

> a field's first value is worked out when the object is made: the class stands for that run

`field_site`(CD, P, S), in the walk if all of:
  - a class CD [has the field site](js-dataflow.rofl.md#class_field_this) P;
  - [`inside`](#inside)(P, S);
  - [`site`](js-callgraph.rofl.md#site)(S) in the walk.

<a id="in_field_fn"></a>`in_field_fn`(S, P) if all of:
  - [`field_site`](js-fields.rofl.md#field_site)(something, P, S) in the walk;
  - F [is nearest to](#nearest_v) a node S;
  - [`inside`](#inside)(P, F).

`x_fn`(S, CD) if [`field_site`](js-fields.rofl.md#field_site)(CD, P, S) in the walk, unless [`in_field_fn`](#in_field_fn)(S, P).

> OF THE OUTSIDE: the names that are a value of the host, the calls that touch it in plain sight, the table of effects
> `undefined` is a name of the host and no object: nothing is asked of it

<a id="e_root"></a>`e_root`(X, T) if [`e_name`](#e_name)(X, T).

<a id="e_name"></a>`e_name`(X, T) either:

1. if [`api_root`](js-api-effects.rofl.md#api_root)(X, T, "") and T differs from "undefined";
2. if all of:
   - [`api_root`](js-api-effects.rofl.md#api_root)(X, R, K);
   - K differs from "";
   - T is concat(R, concat(".", K)).

> (`Object.create(http.ServerResponse.prototype)` is an object of that class and not the module)

`e_root`(X, T) if [`api_via`](js-api-effects.rofl.md#api_via)(X, T), unless [`of_proto`](#of_proto)(X).

In the effect:

<a id="of_proto"></a>`of_proto`(X) either:

1. if all of:
   - [`member`](#member)(X, O, "prototype");
   - [`api_via`](js-api-effects.rofl.md#api_via)(X, something);
   - [`api_via`](js-api-effects.rofl.md#api_via)(O, something);
2. if [`member`](#member)(X, O, something) and [`of_proto`](#of_proto)(O).

In the walk:

<a id="e_made"></a>`e_made`(C, T) if [`made_as`](js-api-effects.rofl.md#made_as)(C, T).

<a id="e_eff"></a>`e_eff`(T, K, E) if [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, K, E).

> `fs.promises` is the key `promises` of `fs`: cat(T, K, T2), T2 written T.K

<a id="host_name"></a>`host_name`(T) either:

1. if [`e_eff`](#e_eff)(T, something, something);
2. if [`e_root`](#e_root)(something, T);
3. if [`e_made`](#e_made)(something, T);
4. if [`cat`](#cat)(T, something, something).

<a id="cat"></a>`cat`(T, K, T2) if all of:
  - [`host_name`](#host_name)(T2);
  - N is the number of segments of T2 split by ".";
  - N > 1;
  - I is N - 1;
  - K is the segment I of T2 split by ".";
  - LK is the length of K;
  - L is the length of T2;
  - X is L - LK;
  - B is X - 1;
  - T is the substring of T2 from 0 of length B.

> a list or a map: what puts an element in (which argument it is), what gives one out

`adds` lists:

| arg 1 | arg 2 |
|---|---|
| "push" | 0 |
| "push" | 1 |
| "push" | 2 |
| "push" | 3 |
| "push" | 4 |
| "push" | 5 |
| "push" | 6 |
| "push" | 7 |
| "unshift" | 0 |
| "unshift" | 1 |
| "unshift" | 2 |
| "unshift" | 3 |
| "add" | 0 |
| "set" | 1 |

`gives_el` includes "shift", "pop", "at", "get", "values", "find", "slice", "filter", "reverse".

Declared as facts:

- <a id="adds"></a>`adds` — rows in this file
- <a id="gives_el"></a>`gives_el` — rows in this file

> A CONTAINER BY KEY (dependency injection): a parameter decorated by a value (`constructor(@ILog log)`) is given what a
> container holds under that key. The key is the object the decorator is, one per call that made it
> (`ILog = createDecorator('log')`), so two keys made by one function stay two. A call handed a key and a class
> (`register(ILog, FileLog)`, `[ILog, new Wrapper(FileLog)]`) binds the key to one object of the class made there; one
> handed a key and a value binds it to the value; one handed only a key (`get(ILog)`) gives what is bound; one handed a
> class whose constructor takes keys (`createInstance(Svc, a)`) makes an object of it there, its own arguments first.
> Where nothing binds a key the parameter stays unknown.

<a id="dec_param"></a>`dec_param`(F, I, E) either:

1. if all of:
   - [`decorated`](#decorated)(O, E);
   - [`parent`](#parent)(O, R);
   - [`param`](js-named-calls.rofl.md#param)(F, I, R) in the value;
2. if [`decorated`](#decorated)(O, E) and [`param`](js-named-calls.rofl.md#param)(F, I, O) in the value.

<a id="dk_reach"></a>`dk_reach`(E, X) if [`dec_param`](#dec_param)(something, something, E) and a node E [is the value of](js-bundles.rofl.md#takes) a node X.

`dk_reach`(E, Y) if [`dk_reach`](#dk_reach)(E, X) and a node X [is the value of](js-bundles.rofl.md#takes) a node Y.

<a id="di_key"></a>`di_key`(K) either:

1. if [`dk_reach`](#dk_reach)(something, K) and [`call`](#call)(K);
2. if [`dec_param`](#dec_param)(something, something, K) and [`call`](#call)(K).

> (a key no parameter is decorated with, `get(ILog)` alone, is one by who made it)

`di_key`(K) if [`key_maker`](#key_maker)(F) and [`run_named`](#run_named)(K, F).

<a id="key_maker"></a>`key_maker`(F) if [`di_key`](#di_key)(K) and [`run_named`](#run_named)(K, F).

<a id="run_named"></a>`run_named`(K, F) either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(K, N) in the value;
   - a node N [is the value of](js-bundles.rofl.md#takes) a node F;
   - F [is a function](#is_fn);
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(K, N) in the value;
   - [`imp`](#imp)(N, F);
   - F [is a function](#is_fn).

<a id="kref"></a>`kref`(K, N) either:

1. if [`di_key`](#di_key)(K) and N is K;
2. if K [is the value of](js-bundles.rofl.md#takes) a node Y and [`kref`](#kref)(Y, N).

<a id="pkey"></a>`pkey`(F, I, K) if [`dec_param`](#dec_param)(F, I, E) and [`kref`](#kref)(E, K).

> (the constructor may be the one of the class above)

<a id="keyed"></a>`keyed`(CD) if [`near_ctor`](#near_ctor)(CD, F) and [`pkey`](#pkey)(F, something, something).

<a id="near_ctor"></a>`near_ctor`(CD, F) either:

1. if a class CD [is built by](js-prototypes.rofl.md#ctor) F;
2. if all of:
   - a class CD [stands as a class](js-prototypes.rofl.md#cls);
   - [the super](js-dataflow.rofl.md#super_of) of CD is a class B;
   - [`near_ctor`](#near_ctor)(B, F);
   - unless [`has_ctor`](js-walk-literals.rofl.md#has_ctor)(CD).

<a id="cref"></a>`cref`(E, CD) if all of:
  - [`given_expr`](#given_expr)(E);
  - a node E [holds the node](js-dataflow.rofl.md#node_of) CD;
  - CD [is a class](js-dataflow.rofl.md#class_like).

<a id="given_expr"></a>`given_expr`(E) either:

1. if some invocation [passes](js-dataflow.rofl.md#arg_at) a node E at some index;
2. if some node [has the element](js-dataflow.rofl.md#array_elem) at 1 a node E.

<a id="key_arg"></a>`key_arg`(S, K) if an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0 and [`kref`](#kref)(X, K).

> the binding is a call `set(KEY, v)` or a pair `[KEY, v]`

<a id="di_pair"></a>`di_pair`(K, S, V) either:

1. if [`key_arg`](#key_arg)(S, K) and an invocation S [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
2. if all of:
   - a node S [has the element](js-dataflow.rofl.md#array_elem) at 0 a node X;
   - [`kref`](#kref)(X, K);
   - S [has the element](js-dataflow.rofl.md#array_elem) at 1 a node V.

<a id="di_bind"></a>`di_bind`(K, S, C) either:

1. if [`di_pair`](#di_pair)(K, S, V) and [`cref`](#cref)(V, C);
2. if all of:
   - [`di_pair`](#di_pair)(K, S, W);
   - [`new_of`](js-callgraph.rofl.md#new_of)(W, something) in the flow;
   - an invocation W [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`cref`](#cref)(X, C).

<a id="di_val"></a>`di_val`(K, S) either:

1. if [`di_bind`](#di_bind)(K, S, something);
2. if [`di_pair`](#di_pair)(K, something, S), unless [`cref`](#cref)(S, something).

<a id="di_made"></a>`di_made`(S, C) either:

1. if [`di_bind`](#di_bind)(something, S, C);
2. if [`di_create`](#di_create)(S, C).

<a id="di_create"></a>`di_create`(S, C) if all of:
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`cref`](#cref)(X, C);
  - [`keyed`](#keyed)(C);
  - [`call`](#call)(S).

`new_seen`(S, C) if [`di_made`](#di_made)(S, C).

`new_at`(S) if [`di_made`](#di_made)(S, something).

An invocation

- gets at an index I a node V if all of:
  - [`di_made`](#di_made)(it, C);
  - [`near_ctor`](#near_ctor)(C, F);
  - [`pkey`](#pkey)(F, I, K);
  - [`di_val`](#di_val)(K, V).
- gets at an index J a node X if all of:
  - [`di_create`](#di_create)(it, something);
  - it [passes](js-dataflow.rofl.md#arg_at) X at an index I;
  - I > 0;
  - J is I - 1.

> the function it runs gives back whatever it is asked for: the call asks its own key and not the function

A node is the value of a node V if [`under_key`](#under_key)(it, V).

<a id="under_key"></a>`under_key`(S, V) if all of:
  - [`key_arg`](#key_arg)(S, K);
  - [`di_val`](#di_val)(K, V);
  - unless an invocation S [passes](js-dataflow.rofl.md#arg_at) some node at 1.

`runs_plain`(S, M) if [`di_made`](#di_made)(S, C) and [`near_ctor`](#near_ctor)(C, M).

