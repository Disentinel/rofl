---
world: js-api-effects
books: code, effect, flow, main, tree, value, walk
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
>   direct_effect[effect](F, E)    the function F (or the file, for code at its top) has E by a call written in it
>   transitive_effect[effect](F, E)   F has E by a function it runs, hands to one that runs it, or waits for
>   effect_of[effect](F, E)        either; a function may have E both ways
>   area_of[effect](F, A)          the same by area: net, disk, os, time, random, io
>   api_unknown[effect](javascript, R, K, N)   the outside APIs no row says, with how often they are called

Reads:

- from domains/cs/software/code/js/facts/js-globals.rofl, in the main:
  - <a id="lib_global"></a>A name Name is a global since a release Rel with a form Form (`lib_global(Name, Rel, Form)`)
- from js-answers, in the code: [runs_here](js-answers.rofl.md#runs_here)
- from js-answers: [by_class](js-answers.rofl.md#by_class), [by_known](js-answers.rofl.md#by_known), [by_other](js-answers.rofl.md#by_other), [effect_of](js-answers.rofl.md#effect_of), [from_hand](js-answers.rofl.md#from_hand), [handed_run](js-answers.rofl.md#handed_run), [heard](js-answers.rofl.md#heard), [left_later](js-answers.rofl.md#left_later), [open_call](js-answers.rofl.md#open_call), [open_does](js-answers.rofl.md#open_does)
- from js-callgraph, in the code: [call_passes](js-callgraph.rofl.md#call_passes), [call_spreads](js-callgraph.rofl.md#call_spreads), [nearest_fn](js-callgraph.rofl.md#nearest_fn), [new_of](js-callgraph.rofl.md#new_of), [runs](js-callgraph.rofl.md#runs), [runs_now](js-callgraph.rofl.md#runs_now), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [declared_lib](js-callgraph.rofl.md#declared_lib)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [cjs_module_exports](js-dataflow.rofl.md#cjs_module_exports), [external_import](js-dataflow.rofl.md#external_import), [external_module](js-dataflow.rofl.md#external_module), [free_global](js-dataflow.rofl.md#free_global), [pat_local](js-dataflow.rofl.md#pat_local)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [node_of](js-dataflow.rofl.md#node_of), [super_of](js-dataflow.rofl.md#super_of)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect), [api_none](js-es-effects.rofl.md#api_none)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-modules, in the code: [module_target](js-modules.rofl.md#module_target), [require_site](js-modules.rofl.md#require_site), [spec_imported](js-modules.rofl.md#spec_imported)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label)
- from js-text, in the walk: [x_await](js-text.rofl.md#x_await)
- from js-walk-effects, in the walk: [awaited](js-walk-effects.rofl.md#awaited), [does_it](js-walk-effects.rofl.md#does_it), [fe](js-walk-effects.rofl.md#fe), [gives](js-walk-effects.rofl.md#gives), [loaned](js-walk-effects.rofl.md#loaned), [o_site](js-walk-effects.rofl.md#o_site), [waits_pool](js-walk-effects.rofl.md#waits_pool)
- from js-walk-throws, in the walk: [sets](js-walk-throws.rofl.md#sets)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at)
- from outside these files, in the main:
  - <a id="api_itself"></a>`api_itself`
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
  - <a id="construct"></a>`construct`
  - <a id="extends"></a>`extends`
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

1. if all of:
   - a node O [holds the node](js-dataflow.rofl.md#node_of) S;
   - [`lib_spec`](#lib_spec)(S, R);
   - N is "";
2. if all of:
   - a node O [holds the node](js-dataflow.rofl.md#node_of) Sp;
   - Sp [imports from outside](js-dataflow.rofl.md#external_import) some name from a module S in some file;
   - Sp [imports the name](js-modules.rofl.md#spec_imported) N;
   - [`lib_spec`](#lib_spec)(S, R);
3. if all of:
   - a node O [refers to the free](js-dataflow.rofl.md#free_global) R in some file;
   - N is "";
   - unless [`package_only`](#package_only)(R).

> the table says `open` of the package that starts a program; the browser's own `open(url)` starts none

`package_only` includes "open".

Declared as facts:

- <a id="package_only"></a>`package_only` — rows in this file

> a global read off the global object is that global: `window.localStorage` is `localStorage`

`api_root`(O, K, "") if all of:
  - [`member`](#member)(O, G, K);
  - a node G [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - [`global_object`](#global_object)(Name);
  - [`api_table_root`](#api_table_root)(K);
  - unless [`package_only`](#package_only)(K).

`global_object` includes "window", "self", "globalThis", "global".

Declared as facts:

- <a id="global_object"></a>`global_object` — rows in this file

> ...and a value that may be the global the table says, from where it was taken (`module.exports = typeof URL ===
> "function" ? URL : require("url").URL`, then `new (require("./url"))(s)` in another file)

`api_root`(O, Name, "") if all of:
  - a node O [holds the node](js-dataflow.rofl.md#node_of) C;
  - C [is a require site](js-modules.rofl.md#require_site);
  - C [means the file](js-modules.rofl.md#module_target) T;
  - [`exported_global`](#exported_global)(T, Name);
  - [`api_table_root`](#api_table_root)(Name).

<a id="exported_global"></a>`exported_global`(F, Name) if all of:
  - a node L [is module exports in](js-dataflow.rofl.md#cjs_module_exports) a file F;
  - [`assign`](#assign)(something, L, R);
  - [`gives_global`](#gives_global)(R, Name).

<a id="gives_global"></a>`gives_global`(V, Name) either:

1. if a node V [may be](#may_be) as `global` Name;
2. if [`gives`](js-walk-effects.rofl.md#gives)(V, X) in the value and [`gives_global`](#gives_global)(X, Name).

> a name a pattern takes out of a module is that member of it: `let { readFileSync } = require('fs')` read is fs's

`api_root`(E, R, Key) if all of:
  - a node D [binds in its pattern](js-dataflow.rofl.md#pat_local) Local at a node T in File;
  - [`pattern_prop`](#pattern_prop)(P, Key, T);
  - [`api_root`](#api_root)(P, R, "");
  - D [is read by its name](js-dataflow.rofl.md#binder_read) Local in File at a node E.

> a member of a member keeps its root: `fs.promises.readFile` is readFile of fs

<a id="api_via"></a>`api_via`(O, R) either:

1. if [`member`](#member)(O, X, something) and [`api_root`](#api_root)(X, R, something);
2. if [`member`](#member)(O, X, something) and [`api_via`](#api_via)(X, R).

> a require the model resolved to a file of the program loads that file: no outside call, and its value no outside value

<a id="ext_site"></a>An invocation is an outside call if all of:
  - [`callee`](js-jsx.rofl.md#callee)(it, something) in the value;
  - it neither [runs the function](js-callgraph.rofl.md#runs) some function nor [means the file](js-modules.rofl.md#module_target) some file;
  - unless [`own_new`](#own_new)(it).

> `new B()` of a class of the program that writes no constructor runs nothing outside, unless it stands on a class of the outside

<a id="own_new"></a>`own_new`(E) if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(E, CD) in the flow;
  - a node CD [is a class](js-dataflow.rofl.md#class_like);
  - unless [`stands_out`](#stands_out)(CD).

<a id="stands_out"></a>`stands_out`(CD) either:

1. if [`extends`](#extends)(CD, something), unless [the super](js-dataflow.rofl.md#super_of) of a class CD is some class;
2. if [the super](js-dataflow.rofl.md#super_of) of a class CD is a class S and [`stands_out`](#stands_out)(S).

<a id="api_call"></a>`api_call`(C, R, K) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`api_root`](#api_root)(F, R, K).

`api_call`(C, R, Key) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, Key);
  - [`api_root`](#api_root)(X, R, "").

`api_call`(C, T, Key) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, Key);
  - [`api_root`](#api_root)(X, R, K);
  - K differs from "";
  - T is concat(R, concat(".", K)).

`api_call`(C, R, Key) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, Key);
  - [`api_via`](#api_via)(X, R);
  - unless [`fn_invoker`](#fn_invoker)(Key).

> `EE.prototype.on.call(body, ...)`: call/apply run the method they are read from

`api_call`(C, R, K) either:

1. if all of:
   - an invocation C [is an outside call](#ext_site);
   - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
   - [`member`](#member)(F, X, M);
   - [`fn_invoker`](#fn_invoker)(M);
   - [`member`](#member)(X, Y, K);
   - [`api_via`](#api_via)(Y, R);
2. if all of:
   - an invocation C [is an outside call](#ext_site);
   - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
   - [`member`](#member)(F, X, M);
   - [`fn_invoker`](#fn_invoker)(M);
   - [`member`](#member)(X, Y, K);
   - [`api_root`](#api_root)(Y, R, "").

> ...and, where the table has rows for the member it went through, as a member of that member too: `process.stderr.write`
> is also write of "process.stderr", which the table tells from `process.stdout.write`

`api_call`(C, T, Key) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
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
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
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
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, M);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) V;
  - [`made_as`](#made_as)(V, T);
  - unless [`api_call`](#api_call)(C, something, something).

> what a method that gives its own object back hands on (`createHash(a).update(b).digest()`)

`api_mcall`(C, T, M) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, M);
  - [`api_mcall`](#api_mcall)(X, T, K);
  - [`api_itself`](#api_itself)(T, K);
  - unless [`api_call`](#api_call)(C, something, something).

> a value the program declares to be a runtime type the table has rows for (`ws: WebSocket`, a field `ws: WebSocket |
> null`, wherever the object came from: a ponyfill handed in, a constructor of the caller's): its methods are that API's

`api_mcall`(C, T, M) if all of:
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, M);
  - a node X [is declared of the library](js-callgraph.rofl.md#declared_lib) T;
  - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, M, something);
  - unless [`api_call`](#api_call)(C, something, something).

> `new G()` of a runtime global the language's library does not declare (XMLHttpRequest, WebSocket) is an object of its own

In the flow:

<a id="may_be"></a>A node may be as `node` it if all of:
  - [`construct`](#construct)(it);
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) Name in some file;
  - unless Name [is a global](#lib_global) since some release with some form.

> a string, number or boolean property of such a value (`new URL(s).pathname`) is a value of the language: its methods
> are the language's String, Number or Boolean members (lib_instance_member) and do nothing outside

In the effect:

<a id="prim_read"></a>`prim_read`(X, T2) if all of:
  - [`member`](#member)(X, Y, K);
  - a node Y [holds the node](js-dataflow.rofl.md#node_of) V;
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
  - an invocation C [is an outside call](#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, X, M);
  - [`prim_read`](#prim_read)(X, T);
  - unless [`api_call`](#api_call)(C, something, something).

<a id="api_at"></a>An invocation C goes to the api R and K either:

1. if [`api_call`](#api_call)(C, R, K);
2. if [`api_mcall`](#api_mcall)(C, R, K).

> a host's object that came from another function (`this.fs.readFile(p)`), by the walk back from the call (js-walk-effects.rofl)

An invocation goes to the api R and K if all of:
  - [`o_site`](js-walk-effects.rofl.md#o_site)(it, R, K);
  - [`api_row`](#api_row)(R, K);
  - unless [`api_here`](#api_here)(it).

<a id="api_row"></a>`api_row`(R, K) either:

1. if [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, K, something);
2. if [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, "*", something) and [`o_site`](js-walk-effects.rofl.md#o_site)(something, R, K);
3. if [`api_none`](js-es-effects.rofl.md#api_none)(`javascript`, R, K) and [`o_site`](js-walk-effects.rofl.md#o_site)(something, R, K).

<a id="api_here"></a>`api_here`(C) either:

1. if [`api_call`](#api_call)(C, something, something);
2. if [`api_mcall`](#api_mcall)(C, something, something).

<a id="call_effect"></a>An invocation C has the effect of its api E either:

1. if all of:
   - C [goes to the api](#api_at) R and K;
   - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, K, E);
   - unless [`arg_decides`](#arg_decides)(C);
2. if C [goes to the api](#api_at) R and some key, and [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, "*", E).

<a id="area_of"></a>`area_of`(F, X) if [the effect](js-answers.rofl.md#effect_of) of F is an effect E and [`effect`](#effect)(E, X).

> the calls of a global or of a library's member, asked by its name as a function of the corpus is
> (js-callgraph.rofl): `callers[code]("fetch", Site, Caller)`, "setTimeout", "setItem" or "localStorage.setItem";
> `callees[code]("f", Site, "fetch")` names the outside call by the same name

<a id="api_named"></a>`api_named`(C, T) either:

1. if [`api_full`](#api_full)(C, T);
2. if C [goes to the api](#api_at) some api and T, and T differs from "".

<a id="api_full"></a>`api_full`(C, R) if an invocation C [goes to the api](#api_at) R and "".

`api_full`(C, T) if all of:
  - an invocation C [goes to the api](#api_at) R and K;
  - K differs from "";
  - T is concat(R, concat(".", K)).

In the code:

`callers`(N, C, X) either:

1. if [`api_named`](#api_named)(C, N) and X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if [`api_named`](#api_named)(C, N) and a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

`callees`(Y, C, T) if all of:
  - [`fn_label`](js-surface.rofl.md#fn_label)(X, Y);
  - [`inside`](#inside)(X, C);
  - [`api_full`](#api_full)(C, T).

> why a function named Name has the effects it has, or none: each call written in it and what the model says of it, so
> that an empty effect_of is read without reading the code. Says: "does" (What the effect), "does through" (a function
> of the program it runs has What), "nothing outside" (What the API, or the function of the program it runs, has none),
> "one of several does" (the call runs what the function was handed or keeps, and one of the functions it may be has
> What), "one of its heirs does" (the call runs a method that does What on an object of some class that stands on its own, and
> which object it is the call does not say), "what it was handed does" (the call runs a function its caller, or the maker of its object, gave), "later does"
> (`p.then(g)`, which g has What), "a listener does" (the object it is called on holds a listener that has What), none of them in effect_of,
> "unknown" (What the API no table says, or "" where the model does not know what the call runs), "unknown through"
> (no effect found in the function it runs, but below it is a call the model does not know: What is that call)

In the effect:

<a id="effect_why"></a>`effect_why`(Name, C, N, E) either:

1. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [has the effect of its api](#call_effect) E;
   - N is "does";
2. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [ends up running](js-answers.rofl.md#runs_here) G;
   - [`fe`](js-walk-effects.rofl.md#fe)(G, E);
   - N is "does through";
   - unless [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
   - unless [`from_hand`](js-answers.rofl.md#from_hand)(C, G);
3. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`by_known`](js-answers.rofl.md#by_known)(C, E);
   - N is "does through";
4. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`by_class`](js-answers.rofl.md#by_class)(C, something, E);
   - N is "one of its heirs does";
   - unless [`by_known`](js-answers.rofl.md#by_known)(C, E);
5. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`open_does`](js-answers.rofl.md#open_does)(C, E);
   - N is "one of several does";
6. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`from_hand`](js-answers.rofl.md#from_hand)(C, G);
   - [the effect](js-answers.rofl.md#effect_of) of G is an effect E;
   - N is "what it was handed does";
7. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`left_later`](js-answers.rofl.md#left_later)(C, G);
   - [the effect](js-answers.rofl.md#effect_of) of G is an effect E;
   - N is "later does";
8. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`heard`](js-answers.rofl.md#heard)(C, something, E);
   - N is "a listener does";
9. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [ends up running](js-answers.rofl.md#runs_here) E;
   - N is "nothing outside";
   - unless [the effect](js-answers.rofl.md#effect_of) of E is some effect;
   - unless [`unknown_depth`](#unknown_depth)(E, something) in the effect;
10. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [ends up running](js-answers.rofl.md#runs_here) G;
   - [`unknown_below`](#unknown_below)(G, E);
   - N is "unknown through";
   - unless [the effect](js-answers.rofl.md#effect_of) of G is some effect;
11. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [goes to the api](#api_at) R and K;
   - [`api_said`](#api_said)(C);
   - E is concat(R, concat(".", K));
   - N is "nothing outside";
   - unless C [has the effect of its api](#call_effect) some effect;
12. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [goes to the api](#api_at) R and K;
   - E is concat(R, concat(".", K));
   - N is "unknown";
   - unless [`api_said`](#api_said)(C);
13. if all of:
   - [`fn_label`](js-surface.rofl.md#fn_label)(F, Name);
   - F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
   - C [is an outside call](#ext_site);
   - N is "unknown";
   - E is "";
   - C neither [goes to the api](#api_at) some api and some key nor [ends up running](js-answers.rofl.md#runs_here) some function.

<a id="blind_call"></a>`blind_call`(C) either:

1. if an invocation C [goes to the api](#api_at) some api and some key, unless [`api_said`](#api_said)(C);
2. if an invocation C [is an outside call](#ext_site), and C neither [goes to the api](#api_at) some api and some key nor [ends up running](js-answers.rofl.md#runs_here) some function.

<a id="blind_in"></a>`blind_in`(F, C) either:

1. if F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C and [`blind_call`](#blind_call)(C);
2. if [`by_other`](js-answers.rofl.md#by_other)(F, C, something), unless [`from_hand`](js-answers.rofl.md#from_hand)(C, something).

> `await this.written`, a promise somebody else began, and none is found

`blind_in`(F, Y) if all of:
  - [`x_await`](js-text.rofl.md#x_await)(Y, X);
  - [`loaned`](js-walk-effects.rofl.md#loaned)(X, something);
  - [`does_it`](js-walk-effects.rofl.md#does_it)(Y, F);
  - unless an invocation X [calls what is at](js-jsx.rofl.md#callee) some node;
  - unless [`awaited`](js-walk-effects.rofl.md#awaited)(Y, something);
  - unless [`waits_pool`](js-walk-effects.rofl.md#waits_pool)(Y).

> how far below F the nearest unknown call is, and which they are: the walk goes one step shallower each time, so a
> function keeps only its nearest ones and not every unknown of the program it reaches

`unknown_depth` keeps the least D for each F.

<a id="unknown_depth"></a>`unknown_depth`(F, N), in the effect either:

1. if [`blind_in`](#blind_in)(F, something) and N is 0;
2. if all of:
   - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
   - [`steps_from`](#steps_from)(F, C);
   - [`unknown_depth`](#unknown_depth)(G, E) in the effect;
   - N is E + 1;
   - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G);
3. if all of:
   - [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
   - [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`unknown_depth`](#unknown_depth)(G, something) in the effect;
   - N is 0.

> (`this.value = v`, where value is a setter, is a step too)

<a id="steps_from"></a>`steps_from`(F, C) either:

1. if F [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if [`sets`](js-walk-throws.rofl.md#sets)(C, something) and [`does_it`](js-walk-effects.rofl.md#does_it)(C, F).

<a id="unknown_below"></a>`unknown_below`(F, C) if [`blind_in`](#blind_in)(F, C).

> what the call runs was handed to F, and is itself not known whole; of an open call F's callers hear it too

`unknown_below`(F, C) either:

1. if all of:
   - [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk;
   - [`does_it`](js-walk-effects.rofl.md#does_it)(C, F);
   - [`unknown_depth`](#unknown_depth)(G, something) in the effect;
2. if [`unknown_step`](#unknown_step)(F, G) and [`unknown_below`](#unknown_below)(G, C).

<a id="unknown_step"></a>`unknown_step`(F, G) if all of:
  - [`unknown_depth`](#unknown_depth)(F, D) in the effect;
  - E is D - 1;
  - [`steps_from`](#steps_from)(F, C);
  - an invocation C [runs before it returns](js-callgraph.rofl.md#runs_now) G;
  - [`unknown_depth`](#unknown_depth)(G, E) in the effect;
  - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G).

`api_said`(C) either:

1. if an invocation C [has the effect of its api](#call_effect) some effect;
2. if an invocation C [goes to the api](#api_at) R and K, and [`api_none`](js-es-effects.rofl.md#api_none)(`javascript`, R, K).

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
  - an invocation C [goes to the api](#api_at) R and K;
  - N is the number of C2 such that (C2 [goes to the api](#api_at) R and K);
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

<a id="arg_guard_at"></a>`arg_guard_at`(C, R, K, I) if an invocation C [goes to the api](#api_at) R and K, and [`api_arg_guard`](#api_arg_guard)(R, K, I, something, something).

<a id="arg_guard_val"></a>`arg_guard_val`(C, I, V) if all of:
  - [`arg_guard_at`](#arg_guard_at)(C, something, something, I);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - X [is found to be](js-walk-values.rofl.md#lit_at) V.

In the flow:

<a id="value_asked"></a>`value_asked`(X) if [`arg_guard_at`](#arg_guard_at)(C, something, something, I) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

In the effect:

`arg_guard_val`(C, I, "") if all of:
  - [`arg_guard_at`](#arg_guard_at)(C, something, something, I);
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

An invocation has the effect of its api E if [`arg_decides`](#arg_decides)(it) and [`arg_guard_hit`](#arg_guard_hit)(it, E).

