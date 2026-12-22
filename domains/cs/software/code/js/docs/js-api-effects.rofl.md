---
world: js-api-effects
books: code, effect, flow, main, tree, value
default: effect
---

# js-api-effects

> js-api-effects.rofl — WHAT A JS FUNCTION DOES OUTSIDE ITS PROGRAM, in the words of @graph's effects
> (graph/effects/vocabulary.rofl) and by its table for the family (graph/effects/typescript.rofl): the network, the disk,
> the operating system, the clock. The root of a call is found by the flow of values, not by the name: the module a value
> came out of (external_value), the name an import takes from it, a global of the runtime; then the member called on
> it, or a method of a value an outside call made ("Root.Key"). A function has the effects of the outside calls it
> makes and of the corpus functions it calls (calls[code]).
> 
>   api_at[effect](C, Root, Key)   the outside call C is Key of Root as the table writes it ("fs", "readFile")
>   call_effect[effect](C, E)      the call C has the effect E
>   effect_of[effect](F, E)        the function F (or the file, for code at its top) has E, by a call of its own or a callee
>   area_of[effect](F, A)          the same by area: net, disk, os, time, random, io
>   api_unknown[effect](javascript, R, K, N)   the outside APIs no row says, with how often they are called

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global"></a>A name Name is a global since a release Rel with a form Form (`lib_global(Name, Rel, Form)`)
- from js-callgraph, in the code: [call_passes](js-callgraph.rofl.md#call_passes), [call_spreads](js-callgraph.rofl.md#call_spreads), [callee_of](js-callgraph.rofl.md#callee_of), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [obj_member_fn](js-callgraph.rofl.md#obj_member_fn), [runs](js-callgraph.rofl.md#runs), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [declared_lib](js-callgraph.rofl.md#declared_lib)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [cjs_module_exports](js-dataflow.rofl.md#cjs_module_exports), [external_import](js-dataflow.rofl.md#external_import), [external_module](js-dataflow.rofl.md#external_module), [free_global](js-dataflow.rofl.md#free_global), [pat_local](js-dataflow.rofl.md#pat_local)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [class_method_of](js-dataflow.rofl.md#class_method_of), [input_param](js-dataflow.rofl.md#input_param), [lit_of](js-dataflow.rofl.md#lit_of), [node_of](js-dataflow.rofl.md#node_of)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect), [api_none](js-es-effects.rofl.md#api_none)
- from js-modules, in the code: [module_target](js-modules.rofl.md#module_target), [require_site](js-modules.rofl.md#require_site), [spec_imported](js-modules.rofl.md#spec_imported)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label)
- from js-values, in the flow: [input_node](js-values.rofl.md#input_node)
- from outside these files, in the main:
  - <a id="api_spec_mark"></a>`api_spec_mark`
  - <a id="effect"></a>`effect`
  - <a id="fn_invoker"></a>`fn_invoker`
  - <a id="host_type_extends"></a>`host_type_extends`
  - <a id="host_type_member"></a>`host_type_member`
  - <a id="host_type_prim"></a>`host_type_prim`
  - <a id="lib_instance_member"></a>`lib_instance_member`
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="callee"></a>`callee`
  - <a id="construct"></a>`construct`
  - <a id="extends"></a>`extends`
  - <a id="gives"></a>`gives`
  - <a id="member"></a>`member`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="super"></a>`super`

`imports` lists:

| book | book |
|---|---|
| `effect` | `value` |
| `effect` | `code` |
| `effect` | `flow` |
| `effect` | `tree` |
| `effect` | `main` |
| `code` | `effect` |
| `main` | `effect` |

> the module as the table names it, a mark `H:` before it taken off (api_spec_mark, at most two: `pkg:node:fs` is fs)

<a id="lib_spec"></a>`lib_spec`(S, E) either:

1. if all of:
   - a module S [is an external module](js-dataflow.rofl.md#external_module);
   - H is the prefix of S before ":";
   - E is S;
   - unless [`api_spec_mark`](#api_spec_mark)(H);
2. if all of:
   - [`spec_once`](#spec_once)(S, E);
   - H is the prefix of E before ":";
   - unless [`api_spec_mark`](#api_spec_mark)(H);
3. if all of:
   - [`spec_once`](#spec_once)(S, R1);
   - H is the prefix of R1 before ":";
   - [`api_spec_mark`](#api_spec_mark)(H);
   - LH is the length of H;
   - LS is the length of R1;
   - X is LH + 1;
   - N is LS - X;
   - E is the substring of R1 from X of length N.

<a id="spec_once"></a>`spec_once`(S, R) if all of:
  - a module S [is an external module](js-dataflow.rofl.md#external_module);
  - H is the prefix of S before ":";
  - [`api_spec_mark`](#api_spec_mark)(H);
  - LH is the length of H;
  - LS is the length of S;
  - X is LH + 1;
  - N is LS - X;
  - R is the substring of S from X of length N.

<a id="api_root"></a>`api_root`(O, R, N) either:

1. if [`node_of`](js-dataflow.rofl.md#node_of)(O, S), [`lib_spec`](#lib_spec)(S, R), and N is "";
2. if all of:
   - [`node_of`](js-dataflow.rofl.md#node_of)(O, Sp);
   - a node Sp [imports from outside](js-dataflow.rofl.md#external_import) some name from a module S in some file;
   - Sp [imports the name](js-modules.rofl.md#spec_imported) N;
   - [`lib_spec`](#lib_spec)(S, R);
3. if O [refers to the free](js-dataflow.rofl.md#free_global) R in some file and N is "".

> a global read off the global object is that global: `window.localStorage` is `localStorage`

`api_root`(O, K, "") if all of:
  - [`member`](#member)(O, G, K);
  - a node G [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`global_object`](#global_object)(Name);
  - [`api_table_root`](#api_table_root)(K).

`global_object` includes "window", "self", "globalThis", "global".

Declared as facts:

- <a id="global_object"></a>`global_object` — rows in this file

> ...and a value that may be the global the table says, from where it was taken (`module.exports = typeof URL ===
> "function" ? URL : require("url").URL`, then `new (require("./url"))(s)` in another file)

`api_root`(O, Name, "") if all of:
  - [`node_of`](js-dataflow.rofl.md#node_of)(O, C);
  - a node C [is a require site](js-modules.rofl.md#require_site);
  - C [means the file](js-modules.rofl.md#module_target) T;
  - [`exported_global`](#exported_global)(T, Name);
  - [`api_table_root`](#api_table_root)(Name).

<a id="exported_global"></a>`exported_global`(F, Name) if all of:
  - a node L [is module exports in](js-dataflow.rofl.md#cjs_module_exports) a file F;
  - [`assign`](#assign)(something, L, R);
  - [`gives_global`](#gives_global)(R, Name).

<a id="gives_global"></a>`gives_global`(V, Name) either:

1. if [`may_be`](#may_be)(V, `global`, Name);
2. if [`gives`](#gives)(V, X) and [`gives_global`](#gives_global)(X, Name).

> a name a pattern takes out of a module is that member of it: `let { readFileSync } = require('fs')` read is fs's

`api_root`(E, R, Key) if all of:
  - [`pat_local`](js-dataflow.rofl.md#pat_local)(D, Local, T, File);
  - [`pattern_prop`](#pattern_prop)(P, Key, T);
  - [`api_root`](#api_root)(P, R, "");
  - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, Local, File, E).

> a member of a member keeps its root: `fs.promises.readFile` is readFile of fs

<a id="api_via"></a>`api_via`(O, R) either:

1. if [`member`](#member)(O, X, something) and [`api_root`](#api_root)(X, R, something);
2. if [`member`](#member)(O, X, something) and [`api_via`](#api_via)(X, R).

> a require the model resolved to a file of the program loads that file: no outside call, and its value no outside value

<a id="ext_site"></a>`ext_site`(C) if [`callee`](#callee)(C, something), unless an invocation C [runs the function](js-callgraph.rofl.md#runs) some function or C [means the file](js-modules.rofl.md#module_target) some file.

<a id="api_call"></a>`api_call`(C, R, K) if [`ext_site`](#ext_site)(C), [`callee`](#callee)(C, F), and [`api_root`](#api_root)(F, R, K).

`api_call`(C, R, Key) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, Key);
  - [`api_root`](#api_root)(X, R, "").

`api_call`(C, T, Key) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, Key);
  - [`api_root`](#api_root)(X, R, K);
  - K differs from "";
  - T is concat(R, concat(".", K)).

`api_call`(C, R, Key) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, Key);
  - [`api_via`](#api_via)(X, R);
  - unless [`fn_invoker`](#fn_invoker)(Key).

> `EE.prototype.on.call(body, ...)`: call/apply run the method they are read from

`api_call`(C, R, K) either:

1. if all of:
   - [`ext_site`](#ext_site)(C);
   - [`callee`](#callee)(C, F);
   - [`member`](#member)(F, X, M);
   - [`fn_invoker`](#fn_invoker)(M);
   - [`member`](#member)(X, Y, K);
   - [`api_via`](#api_via)(Y, R);
2. if all of:
   - [`ext_site`](#ext_site)(C);
   - [`callee`](#callee)(C, F);
   - [`member`](#member)(F, X, M);
   - [`fn_invoker`](#fn_invoker)(M);
   - [`member`](#member)(X, Y, K);
   - [`api_root`](#api_root)(Y, R, "").

> ...and, where the table has rows for the member it went through, as a member of that member too: `process.stderr.write`
> is also write of "process.stderr", which the table tells from `process.stdout.write`

`api_call`(C, T, Key) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, Key);
  - [`member`](#member)(X, Y, K1);
  - [`api_root`](#api_root)(Y, R, "");
  - T is concat(R, concat(".", K1));
  - [`api_table_root`](#api_table_root)(T).

In the main:

<a id="api_table_root"></a>`api_table_root`(T) either:

1. if [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, something, something);
2. if [`api_none`](js-es-effects.rofl.md#api_none)(`javascript`, T, something).

> `super.emit(e)` in a class that extends an outside class (`class M extends EventEmitter`) is that class's member

In the effect:

`api_call`(C, T, Key) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, S, Key);
  - [`super`](#super)(S);
  - [`inside`](#inside)(M, S);
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M;
  - [`extends`](#extends)(CD, H);
  - [`api_class`](#api_class)(H, T).

<a id="api_class"></a>`api_class`(H, R) if [`api_root`](#api_root)(H, R, "").

`api_class`(H, T) if [`api_root`](#api_root)(H, R, K), K differs from "", and T is concat(R, concat(".", K)).

`api_class`(H, T) if all of:
  - [`member`](#member)(H, X, K);
  - [`api_root`](#api_root)(X, R, "");
  - T is concat(R, concat(".", K)).

> a value an outside call made: its methods are the methods of that API's object (`s = net.connect(o); s.write(b)`)

<a id="made_as"></a>`made_as`(C, R) if [`api_call`](#api_call)(C, R, K) and K is "".

`made_as`(C, T) if [`api_call`](#api_call)(C, R, K), K differs from "", and T is concat(R, concat(".", K)).

<a id="api_mcall"></a>`api_mcall`(C, T, M) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, M);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, V);
  - [`made_as`](#made_as)(V, T);
  - unless [`api_call`](#api_call)(C, something, something).

> a value the program declares to be a runtime type the table has rows for (`ws: WebSocket`, a field `ws: WebSocket |
> null`, wherever the object came from: a ponyfill handed in, a constructor of the caller's): its methods are that API's

`api_mcall`(C, T, M) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, M);
  - [`declared_lib`](js-callgraph.rofl.md#declared_lib)(X, T);
  - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, M, something);
  - unless [`api_call`](#api_call)(C, something, something).

> `new G()` of a runtime global the language's library does not declare (XMLHttpRequest, WebSocket) is an object of its own

In the flow:

<a id="may_be"></a>`may_be`(X, `node`, X) if all of:
  - [`construct`](#construct)(X);
  - [`callee`](#callee)(X, N);
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - unless Name [is a global](#lib_global) since some release with some form.

> a string, number or boolean property of such a value (`new URL(s).pathname`) is a value of the language: its methods
> are the language's String, Number or Boolean members (lib_instance_member) and do nothing outside

In the effect:

<a id="prim_read"></a>`prim_read`(X, T2) if all of:
  - [`member`](#member)(X, Y, K);
  - [`node_of`](js-dataflow.rofl.md#node_of)(Y, V);
  - [`made_as`](#made_as)(V, T);
  - [`host_prim_root`](#host_prim_root)(T, K, T2).

In the main:

<a id="host_prim_root"></a>`host_prim_root`(T, K, T2) if [`host_type_prim`](#host_type_prim)(something, T, K, something) and T2 is concat(T, concat(".", K)).

<a id="prim_root_type"></a>`prim_root_type`(T2, G) if [`host_type_prim`](#host_type_prim)(something, T, K, G) and [`host_prim_root`](#host_prim_root)(T, K, T2).

In the effect:

<a id="api_said"></a>`api_said`(C) if all of:
  - [`api_mcall`](#api_mcall)(C, T, K);
  - [`prim_root_type`](#prim_root_type)(T, G);
  - [`lib_instance_member`](#lib_instance_member)(G, K);
  - unless [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, K, something).

`api_mcall`(C, T, M) if all of:
  - [`ext_site`](#ext_site)(C);
  - [`callee`](#callee)(C, F);
  - [`member`](#member)(F, X, M);
  - [`prim_read`](#prim_read)(X, T);
  - unless [`api_call`](#api_call)(C, something, something).

<a id="api_at"></a>`api_at`(C, R, K) either:

1. if [`api_call`](#api_call)(C, R, K);
2. if [`api_mcall`](#api_mcall)(C, R, K).

<a id="call_effect"></a>`call_effect`(C, E) either:

1. if all of:
   - [`api_at`](#api_at)(C, R, K);
   - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, K, E);
   - unless [`arg_decides`](#arg_decides)(C);
2. if [`api_at`](#api_at)(C, R, something) and [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, "*", E).

<a id="effect_of"></a>The effect of F is an effect E either:

1. if F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C and [`call_effect`](#call_effect)(C, E);
2. if a node C [runs at the top of](js-callgraph.rofl.md#top_call) F and [`call_effect`](#call_effect)(C, E);
3. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
   - [the effect](#effect_of) of G is E;
   - unless [`handed_run`](#handed_run)(C, G);
4. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - C [runs at the top of](js-callgraph.rofl.md#top_call) F;
   - [the effect](#effect_of) of G is E;
   - unless [`handed_run`](#handed_run)(C, G).

> A function that runs what it is handed (`promiseTry(fn)` calls `fn()`, `executeAction(action)` calls
> `action.perform()`) does not do what every function anyone hands it does: the call that hands it a function does
> that function's effects, and the higher-order function's other callers do not.

<a id="handed_run"></a>`handed_run`(C, G) if [`handed_in`](#handed_in)(C, G, something, something).

> (a function a caller hands, or a method of an object a caller hands; a method the parameter's declared type names is
> not handed, and runs as any call does)

<a id="handed_in"></a>`handed_in`(C, G, F, I) either:

1. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - [the callee](js-callgraph.rofl.md#callee_of) of C is a node N;
   - [`may_be`](#may_be)(N, `input`, S);
   - [`input_node`](js-values.rofl.md#input_node)(S, G);
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
2. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - [the callee](js-callgraph.rofl.md#callee_of) of C is a node M;
   - [`member`](#member)(M, X, K);
   - [`may_be`](#may_be)(X, `input`, S);
   - [`input_node`](js-values.rofl.md#input_node)(S, O);
   - O [has the member function](js-callgraph.rofl.md#obj_member_fn) G at a key K;
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I).

> ...the parameter I of F is run as G, there or where F hands it on as an argument of its own call

<a id="runs_input"></a>`runs_input`(F, I, G) either:

1. if [`handed_in`](#handed_in)(something, G, F, I);
2. if all of:
   - an invocation D [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) D;
   - D [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
   - [`may_be`](#may_be)(X, `input`, S);
   - [`input_param`](js-dataflow.rofl.md#input_param)(S, F, I);
   - [`runs_input`](#runs_input)(H, J, G).

> ...and the call that hands G (or an object whose method G is) to such a parameter, not itself handed it, does G's effects

<a id="hands_run"></a>`hands_run`(D, G) either:

1. if all of:
   - an invocation D [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - D [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, G);
   - [`runs_input`](#runs_input)(H, I, G);
   - unless [`may_be`](#may_be)(X, `input`, something);
2. if all of:
   - an invocation D [runs before it returns](js-callgraph.rofl.md#runs_now) H;
   - D [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, O);
   - O [has the member function](js-callgraph.rofl.md#obj_member_fn) G at some key;
   - [`runs_input`](#runs_input)(H, I, G);
   - unless [`may_be`](#may_be)(X, `input`, something).

The effect of F is an effect E either:

1. if all of:
   - [`hands_run`](#hands_run)(D, G);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node D;
   - [the effect](#effect_of) of G is E;
2. if all of:
   - [`hands_run`](#hands_run)(D, G);
   - a node D [runs at the top of](js-callgraph.rofl.md#top_call) F;
   - [the effect](#effect_of) of G is E.

<a id="area_of"></a>`area_of`(F, X) if [the effect](#effect_of) of F is an effect E and [`effect`](#effect)(E, X).

> the calls of a global or of a library's member, asked by its name as a function of the corpus is
> (js-callgraph.rofl): `callers[code]("fetch", Site, Caller)`, "setTimeout", "setItem" or "localStorage.setItem";
> `callees[code]("f", Site, "fetch")` names the outside call by the same name

<a id="api_named"></a>`api_named`(C, R) if [`api_at`](#api_at)(C, R, "").

`api_named`(C, K) if [`api_at`](#api_at)(C, something, K) and K differs from "".

`api_named`(C, T) if [`api_at`](#api_at)(C, R, K), K differs from "", and T is concat(R, concat(".", K)).

<a id="api_full"></a>`api_full`(C, R) if [`api_at`](#api_at)(C, R, "").

`api_full`(C, T) if [`api_at`](#api_at)(C, R, K), K differs from "", and T is concat(R, concat(".", K)).

In the code:

<a id="callers"></a>`callers`(N, C, X) either:

1. if [`api_named`](#api_named)(C, N) and X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if [`api_named`](#api_named)(C, N) and a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

<a id="callees"></a>`callees`(Y, C, T) if all of:
  - [`fn_label`](js-surface.rofl.md#fn_label)(X, Y);
  - [`inside`](#inside)(X, C);
  - [`api_full`](#api_full)(C, T).

> why a function named Name has the effects it has, or none: each call written in it and what the model says of it, so
> that an empty effect_of is read without reading the code. Says: "does" (What the effect), "does through" (a function
> of the program it runs has What), "nothing outside" (What the API, or the function of the program it runs, has none),
> "unknown" (What the API no table says, or "" where the model does not know what the call runs), "unknown through"
> (no effect found in the function it runs, but below it is a call the model does not know: What is that call)

In the effect:

<a id="effect_why"></a>`effect_why`(Name, C, N, E) either:

1. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - [`call_effect`](#call_effect)(C, E);
   - N is "does";
2. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [runs the function](js-callgraph.rofl.md#runs) G;
   - [the effect](#effect_of) of G is E;
   - N is "does through";
3. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [runs the function](js-callgraph.rofl.md#runs) E;
   - N is "nothing outside";
   - unless [the effect](#effect_of) of E is some effect;
   - unless [`unknown_depth`](#unknown_depth)(E, something) in the effect;
4. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [runs the function](js-callgraph.rofl.md#runs) G;
   - [`unknown_below`](#unknown_below)(G, E);
   - N is "unknown through";
   - unless [the effect](#effect_of) of G is some effect;
5. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - [`api_at`](#api_at)(C, R, K);
   - [`api_said`](#api_said)(C);
   - E is concat(R, concat(".", K));
   - N is "nothing outside";
   - unless [`call_effect`](#call_effect)(C, something);
6. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - [`api_at`](#api_at)(C, R, K);
   - E is concat(R, concat(".", K));
   - N is "unknown";
   - unless [`api_said`](#api_said)(C);
7. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - [`ext_site`](#ext_site)(C);
   - N is "unknown";
   - E is "";
   - unless [`api_at`](#api_at)(C, something, something).

<a id="blind_call"></a>`blind_call`(C) either:

1. if [`api_at`](#api_at)(C, something, something), unless [`api_said`](#api_said)(C);
2. if [`ext_site`](#ext_site)(C), unless [`api_at`](#api_at)(C, something, something).

> how far below F the nearest unknown call is, and which they are: the walk goes one step shallower each time, so a
> function keeps only its nearest ones and not every unknown of the program it reaches

`unknown_depth` keeps the least D for each F.

<a id="unknown_depth"></a>`unknown_depth`(F, N), in the effect either:

1. if all of:
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - [`blind_call`](#blind_call)(C);
   - N is 0;
2. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) C;
   - [`unknown_depth`](#unknown_depth)(G, E) in the effect;
   - N is E + 1;
   - unless [`handed_run`](#handed_run)(C, G).

<a id="unknown_below"></a>`unknown_below`(F, C) if all of:
  - [`unknown_depth`](#unknown_depth)(F, 0) in the effect;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
  - [`blind_call`](#blind_call)(C).

`unknown_below`(F, U) if all of:
  - [`unknown_depth`](#unknown_depth)(F, D) in the effect;
  - E is D - 1;
  - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
  - C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
  - [`unknown_depth`](#unknown_depth)(G, E) in the effect;
  - [`unknown_below`](#unknown_below)(G, U);
  - unless [`handed_run`](#handed_run)(C, G).

`api_said`(C) either:

1. if [`call_effect`](#call_effect)(C, something);
2. if [`api_at`](#api_at)(C, R, K) and [`api_none`](js-es-effects.rofl.md#api_none)(`javascript`, R, K).

> Object.prototype's own members (`toString`, `valueOf`, `hasOwnProperty`) of a value an outside call made
> (`pathToFileURL(p).toString()`, `readFileSync(f).toString()`): the host's objects keep them to memory

`api_said`(C) if all of:
  - [`api_mcall`](#api_mcall)(C, T, K);
  - [`lib_instance_member`](#lib_instance_member)("Object", K);
  - unless [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, K, something).

> a method the host's type of the value does not have (`loc.includes(x)` where loc may also be a `new URL(...)`): on
> that value the call throws before it does anything, so that value adds no effect to it

`api_said`(C) if all of:
  - [`api_mcall`](#api_mcall)(C, T, K);
  - [`host_typed`](#host_typed)(T);
  - unless [`host_type_has`](#host_type_has)(T, K);
  - unless [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, K, something);
  - unless [`lib_instance_member`](#lib_instance_member)("Object", K).

In the main:

<a id="host_typed"></a>`host_typed`(T) if [`host_type_member`](#host_type_member)(something, T, something).

<a id="host_type_has"></a>`host_type_has`(T, K) either:

1. if [`host_type_member`](#host_type_member)(something, T, K);
2. if [`host_type_extends`](#host_type_extends)(something, T, S) and [`host_type_has`](#host_type_has)(S, K).

In the effect:

<a id="api_unknown"></a>`api_unknown`(`javascript`, R, K, N) if all of:
  - [`api_at`](#api_at)(C, R, K);
  - N is the number of C2 such that ([`api_at`](#api_at)(C2, R, K));
  - unless [`api_said`](#api_said)(C).

## AN OUTSIDE CALL WHOSE ARGUMENT SAYS WHAT IT DOES, as Node's documentation says it: the flags of `fs.open` (`'r'`

> reads, `'w'` and `'a'` write, `+` both; none is `'r'`), a descriptor written as a number (`fs.writeSync(1, s)` is
> standard output, `fs.readFileSync(0)` standard input), `process.kill(pid, 0)` that sends no signal and only asks
> whether the process is there. Where the argument is one of these, the call has what the row says instead of its
> table's rows; another value, or one the model cannot read, keeps the table's rows.
>   api_arg_guard(R, K, I, V, E)   arg I of R.K written V gives E ("" for V: left out)

`gate_open_mod` includes "fs", "fs/promises", "fs.promises".

In the main:

`api_arg_guard`(M, N, X, V, Y) either:

1. if all of:
   - [`gate_open_mod`](#gate_open_mod)(M);
   - [`open_flag`](#open_flag)(V, `r` or `rw`);
   - N is "open";
   - X is 1;
   - Y is `disk_read`;
2. if all of:
   - [`gate_open_mod`](#gate_open_mod)(M);
   - [`open_flag`](#open_flag)(V, `w` or `rw`);
   - N is "open";
   - X is 1;
   - Y is `disk_write`;
3. if [`api_arg_guard`](#api_arg_guard)("fs", "open", 1, V, Y), M is "fs", N is "openSync", and X is 1.

`open_flag` lists:

| arg 1 | arg 2 |
|---|---|
| "" | `r` |
| "r" | `r` |
| "rs" | `r` |
| "sr" | `r` |
| "r+" | `rw` |
| "rs+" | `rw` |
| "sr+" | `rw` |
| "w" | `w` |
| "wx" | `w` |
| "xw" | `w` |
| "a" | `w` |
| "ax" | `w` |
| "xa" | `w` |
| "as" | `w` |
| "w+" | `rw` |
| "wx+" | `rw` |
| "xw+" | `rw` |
| "a+" | `rw` |
| "ax+" | `rw` |
| "xa+" | `rw` |
| "as+" | `rw` |

`gate_fd_write` includes "write", "writeSync", "writeFile", "writeFileSync", "appendFile", "appendFileSync".

`api_arg_guard`(N, K, E, X, Y) either:

1. if [`gate_fd_write`](#gate_fd_write)(K), N is "fs", E is 0, X is 1, and Y is `stdout`;
2. if [`gate_fd_write`](#gate_fd_write)(K), N is "fs", E is 0, X is 2, and Y is `stderr`;
3. if [`gate_fd_write`](#gate_fd_write)(K), N is "fs", E is 0, X is "/dev/stdout", and Y is `stdout`;
4. if [`gate_fd_write`](#gate_fd_write)(K), N is "fs", E is 0, X is "/dev/stderr", and Y is `stderr`.

`gate_fd_read` includes "read", "readSync", "readFile", "readFileSync".

`api_arg_guard`(N, K, E, X, Y) either:

1. if [`gate_fd_read`](#gate_fd_read)(K), N is "fs", E is 0, X is 0, and Y is `stdin`;
2. if [`gate_fd_read`](#gate_fd_read)(K), N is "fs", E is 0, X is "/dev/stdin", and Y is `stdin`.

`api_arg_guard` lists:

| arg 1 | arg 2 | arg 3 | arg 4 | arg 5 |
|---|---|---|---|---|
| "process" | "kill" | 1 | 0 | `os_info` |

In the effect:

<a id="arg_guard_at"></a>`arg_guard_at`(C, R, K, I) if [`api_at`](#api_at)(C, R, K) and [`api_arg_guard`](#api_arg_guard)(R, K, I, something, something).

<a id="arg_guard_val"></a>`arg_guard_val`(C, I, V) either:

1. if all of:
   - [`arg_guard_at`](#arg_guard_at)(C, something, something, I);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`lit_of`](js-dataflow.rofl.md#lit_of)(X, V);
2. if all of:
   - [`arg_guard_at`](#arg_guard_at)(C, something, something, I);
   - V is "";
   - unless [`call_passes`](js-callgraph.rofl.md#call_passes)(C, I);
   - unless [`call_spreads`](js-callgraph.rofl.md#call_spreads)(C).

Declared as facts:

- <a id="api_arg_guard"></a>`api_arg_guard` — rows in this file
- <a id="gate_open_mod"></a>`gate_open_mod` — rows in this file
- <a id="open_flag"></a>`open_flag` — rows in this file
- <a id="gate_fd_write"></a>`gate_fd_write` — rows in this file
- <a id="gate_fd_read"></a>`gate_fd_read` — rows in this file

> the argument is one value, and a row says it

<a id="arg_guard_hit"></a>`arg_guard_hit`(C, E) if all of:
  - [`arg_guard_at`](#arg_guard_at)(C, R, K, I);
  - [`arg_guard_val`](#arg_guard_val)(C, I, V);
  - [`api_arg_guard`](#api_arg_guard)(R, K, I, V, E).

<a id="arg_guard_miss"></a>`arg_guard_miss`(C) if all of:
  - [`arg_guard_at`](#arg_guard_at)(C, R, K, I);
  - [`arg_guard_val`](#arg_guard_val)(C, I, V);
  - unless [`api_arg_guard`](#api_arg_guard)(R, K, I, V, something).

<a id="arg_guard_read"></a>`arg_guard_read`(C) if [`arg_guard_val`](#arg_guard_val)(C, something, something).

<a id="arg_decides"></a>`arg_decides`(C) if [`arg_guard_hit`](#arg_guard_hit)(C, something), unless [`arg_guard_miss`](#arg_guard_miss)(C).

`call_effect`(C, E) if [`arg_decides`](#arg_decides)(C) and [`arg_guard_hit`](#arg_guard_hit)(C, E).

