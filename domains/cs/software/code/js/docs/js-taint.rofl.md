---
world: js-taint
books: code, effect, fixpointplan, flow, main, taint, value
default: taint
---

# js-taint

> js-taint.rofl — AN OUTSIDE INPUT THAT REACHES A SINK. What came in from outside the program (the environment, a
> file, the network, the command line, stdin) and where it goes out again as a command, code, a path or a request
> (a URL, an SQL string). Both ends are said by the effects a call has (js-api-effects.rofl over graph/effects): a
> call that reads from outside is an input, a call that acts outside is a sink at the argument that says what it
> does. Between them the value is carried along the same ways the value layer reads (js-dataflow.rofl), and also
> through what computes a new value from it: `+`, a template, a member read off it, a method called on it, a
> library function that does nothing outside (`path.join`, `String`). A function says once what it does with its
> parameters (the summary): which of them its result carries, which of them reach a sink; a call applies that to
> its own arguments, in this file or another.
> 
>   carries[taint](E, L)       E's value may be or be made from L: `src(S)`, the input at site S, or `arg(F, I)`,
>                              the parameter I of the function F E is in
>   tainted[taint](S, Src, K)  the sink call S is handed what the input Src gave; K what kind of sink
>   input_lost[taint](C, Src)  the input Src is handed to C, and what C does with it is not known
>   sinks_arg[taint](F, I, S, K)  the function F hands its parameter I to the sink S (through what it calls too)
>   config_read[taint](Name, R)   R reads the setting or environment variable Name
>   config_use[taint](Name, R, U) the value R read goes to U: a call handed it, a test of it, a field holding it read back
>   config_set[taint](Name, V)    V is put under the name Name (`env[NAME] = V`, `{ NAME: V }`)
> 
> `rofl why 'tainted(S, Src, K)'` is the path. A value that becomes a number (`Number(x)`, `parseInt`, `x.length`,
> `a - b`) carries nothing: those cut the path. An outside library with no row in the tables carries nothing either,
> and nor do `this` and the fields of instances: what the model does not follow it does not claim, and a call that took
> an input from it is named (`input_lost[taint](C, Src)`).

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at), [api_mcall](js-api-effects.rofl.md#api_mcall), [api_root](js-api-effects.rofl.md#api_root), [api_said](js-api-effects.rofl.md#api_said), [blind_call](js-api-effects.rofl.md#blind_call), [call_effect](js-api-effects.rofl.md#call_effect), [es_on](js-api-effects.rofl.md#es_on), [made_as](js-api-effects.rofl.md#made_as)
- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [assign_binder](js-dataflow.rofl.md#assign_binder), [assigned](js-dataflow.rofl.md#assigned), [bare_binder](js-dataflow.rofl.md#bare_binder), [bin_op](js-dataflow.rofl.md#bin_op), [binder](js-dataflow.rofl.md#binder), [binder_read](js-dataflow.rofl.md#binder_read), [free_global](js-dataflow.rofl.md#free_global), [obj_prop](js-dataflow.rofl.md#obj_prop), [pat_in](js-dataflow.rofl.md#pat_in), [pat_local](js-dataflow.rofl.md#pat_local)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [assign_param](js-dataflow.rofl.md#assign_param), [assign_reaches_unscoped](js-dataflow.rofl.md#assign_reaches_unscoped), [class_method_of](js-dataflow.rofl.md#class_method_of), [decl_value](js-dataflow.rofl.md#decl_value), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [pat_src](js-dataflow.rofl.md#pat_src), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [this_host](js-dataflow.rofl.md#this_host)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-structure, in the code: [assign_op](js-structure.rofl.md#assign_op), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from outside these files, in the main:
  - <a id="lib_instance_returns"></a>`lib_instance_returns`
- from outside these files, in the value:
  - <a id="awaits"></a>`awaits`
  - <a id="construct"></a>`construct`
  - <a id="literal"></a>`literal`
  - <a id="member"></a>`member`
  - <a id="member_expr"></a>`member_expr`
  - <a id="ref"></a>`ref`
  - <a id="template_part"></a>`template_part`
  - <a id="this"></a>`this`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

`imports` lists:

| book | book |
|---|---|
| `taint` | `value` |
| `taint` | `code` |
| `taint` | `flow` |
| `taint` | `tree` |
| `taint` | `effect` |
| `taint` | `main` |
| `main` | `taint` |

> WHAT COMES IN AND WHAT GOES OUT, by the effects of the vocabulary

`taint_source` lists:

| arg 1 | arg 2 |
|---|---|
| `env_read` | `env` |
| `disk_read` | `file` |
| `stdin` | `stdin` |
| `net_request` | `network` |

`taint_sink` lists:

| arg 1 | arg 2 |
|---|---|
| `proc_spawn` | `command` |
| `disk_write` | `path` |
| `disk_read` | `path` |
| `disk_delete` | `path` |
| `net_request` | `request` |
| `net_connect` | `request` |

Declared as facts:

- <a id="taint_source"></a>`taint_source` — rows in this file
- <a id="taint_sink"></a>`taint_sink` — rows in this file
- <a id="taint_input_member"></a>`taint_input_member` — rows in this file
- <a id="taint_code_global"></a>`taint_code_global` — rows in this file
- <a id="taint_cut"></a>`taint_cut` — rows in this file
- <a id="taint_cut_root"></a>`taint_cut_root` — rows in this file
- <a id="taint_number_key"></a>`taint_number_key` — rows in this file

> the command line, which the effect tables say as os_info with the platform and the pid

`taint_input_member` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "process" | "argv" | `argv` |
| "process" | "execArgv" | `argv` |

> what runs a string as code; the tables say it unknown

`taint_code_global` includes "eval", "Function".

> what makes a number of anything

`taint_cut` lists:

| arg 1 | arg 2 |
|---|---|
| "Number" | "" |
| "parseInt" | "" |
| "parseFloat" | "" |
| "Boolean" | "" |
| "isNaN" | "" |
| "isFinite" | "" |

`taint_cut_root` includes "Math".

`taint_cut` lists:

| arg 1 | arg 2 |
|---|---|
| "Number" | "parseInt" |
| "Number" | "parseFloat" |

`taint_number_key` includes "length".

> THE INPUTS: a call that reads from outside is its result; a member read that does (`process.env`, `process.argv`)

<a id="source_call"></a>`source_call`(C, K) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E and [`taint_source`](#taint_source)(E, K).

<a id="source_read"></a>`source_read`(M, K) either:

1. if all of:
   - [`member`](#member)(M, O, Key);
   - [`api_root`](js-api-effects.rofl.md#api_root)(O, R, "");
   - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, R, Key, E);
   - [`taint_source`](#taint_source)(E, K);
   - unless [`callee`](js-jsx.rofl.md#callee)(something, M) in the value;
2. if all of:
   - [`member`](#member)(M, O, Key);
   - [`api_root`](js-api-effects.rofl.md#api_root)(O, R, "");
   - [`taint_input_member`](#taint_input_member)(R, Key, K).

<a id="source"></a>`source`(S, K) either:

1. if [`source_call`](#source_call)(S, K);
2. if [`source_read`](#source_read)(S, K).

<a id="carries"></a>`carries`(S, src(S)) if [`source`](#source)(S, something).

> a function handed to a call that reads from outside, or to a server (an API the tables say listens), is called
> with what came in: its parameters are the input at that call

<a id="hands_fn"></a>`hands_fn`(C, a [function](js-callgraph.rofl.md#fn_node) F) if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and X [holds the node](js-dataflow.rofl.md#node_of) F.

<a id="server_api"></a>`server_api`(T) if [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, T, something, `net_listen`).

<a id="input_call"></a>`input_call`(C, K) either:

1. if [`source_call`](#source_call)(C, K);
2. if all of:
   - [`made_as`](js-api-effects.rofl.md#made_as)(C, T);
   - [`server_api`](#server_api)(T);
   - K is `network`;
3. if all of:
   - [`api_mcall`](js-api-effects.rofl.md#api_mcall)(C, T, something);
   - [`server_api`](#server_api)(T);
   - K is `network`.

`source`(C, K) if [`input_call`](#input_call)(C, K) and [`hands_fn`](#hands_fn)(C, something).

`carries`(U, src(C)) if all of:
  - [`input_call`](#input_call)(C, something);
  - [`hands_fn`](#hands_fn)(C, F);
  - F [uses](js-dataflow.rofl.md#param_use) some name at a node U.

> a method called on a value that carries an input (`process.stdin.on('data', f)`) hands f what the value holds

`carries`(U, L) if all of:
  - [`carries`](#carries)(O, L);
  - a node M [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`callee`](js-jsx.rofl.md#callee)(C, M) in the value;
  - [`hands_fn`](#hands_fn)(C, F);
  - F [uses](js-dataflow.rofl.md#param_use) some name at a node U.

> A PARAMETER IS ITS FUNCTION'S OWN LABEL: what the body does with it is said once (the summary)

`carries`(U, arg(F, I)) if F [takes](js-dataflow.rofl.md#param_of) Name at an index I and F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

> WHERE A VALUE GOES, as the value layer reads it: a name, an assignment, a parenthesis, an arm, an await, a pattern

`carries`(E, L) either:

1. if all of:
   - [`carries`](#carries)(Init, L);
   - a node D [binds](js-dataflow.rofl.md#binder) Name to a node Init in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at a node E;
2. if all of:
   - [`carries`](#carries)(Src, L);
   - Y [is written by](js-dataflow.rofl.md#assigned) some target and Name value a node Src in File;
   - Y [is written into](js-dataflow.rofl.md#assign_binder) a node D;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at a node E;
3. if all of:
   - [`carries`](#carries)(Src, L);
   - Y [is written by](js-dataflow.rofl.md#assigned) some target and Name value a node Src in some file;
   - Y [is written into a parameter of](js-dataflow.rofl.md#assign_param) F;
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node E;
4. if [`carries`](#carries)(Src, L) and a node E [may hold by name alone](js-dataflow.rofl.md#assign_reaches_unscoped) what node a Src Src;
5. if [`carries`](#carries)(X, L) and [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
6. if [`carries`](#carries)(X, L) and [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
7. if [`carries`](#carries)(X, L) and [`awaits`](#awaits)(E, X);
8. if all of:
   - [`carries`](#carries)(X, L);
   - a node D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
   - D [declares without a value](js-dataflow.rofl.md#bare_binder) Name in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at a node E;
9. if all of:
   - [`carries`](#carries)(X, L);
   - [`whole`](js-callgraph.rofl.md#whole)(L) in the taint;
   - [`pat_src`](js-dataflow.rofl.md#pat_src)(R, X);
   - a node R [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and E;
10. if all of:
   - [`carries`](#carries)(T, L);
   - a node D [binds in its pattern](js-dataflow.rofl.md#pat_local) Local at a node T in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Local in File at a node E.

> WHAT IS MADE FROM IT: a sum (a string joined), a template, a member read off it and a method called on it, what
> holds it (an object or an array literal), what an outside function with no effect makes of it

`carries`(E, L) either:

1. if [`carries`](#carries)(X, L) and [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "+", X, something);
2. if [`carries`](#carries)(X, L) and [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "+", something, X);
3. if [`carries`](#carries)(X, L) and [`template_part`](#template_part)(E, something, X);
4. if all of:
   - [`carries`](#carries)(O, L);
   - [`whole`](js-callgraph.rofl.md#whole)(L) in the taint;
   - E [reads a key of](js-structure.rofl.md#object_of) a node O;
   - unless [`number_read`](#number_read)(E);
5. if [`carries`](#carries)(M, L) and [`callee`](js-jsx.rofl.md#callee)(E, M) in the value;
6. if all of:
   - [`carries`](#carries)(X, L);
   - [`said_of_all`](#said_of_all)(L);
   - E [has the property](js-dataflow.rofl.md#obj_prop) some node holding a node X;
7. if [`carries`](#carries)(X, L) and E [has the element](js-dataflow.rofl.md#array_elem) at some index a node X;
8. if [`carries`](#carries)(X, L) and E [is past a spread](js-dataflow.rofl.md#after_spread) at an index X;
9. if all of:
   - [`carries`](#carries)(Y, L);
   - E [passes](js-dataflow.rofl.md#arg_at) a node Y at some index;
   - E [goes to the api](js-api-effects.rofl.md#api_at) R and K;
   - unless E [has the effect of its api](js-api-effects.rofl.md#call_effect) some effect;
   - unless [`taint_cut`](#taint_cut)(R, K);
   - unless [`taint_cut_root`](#taint_cut_root)(R).

> a method of the language gives back what it is handed (`s.replace(p, x)`, `s.concat(x)`), unless a yes, no or number

`carries`(C, L) if all of:
  - [`carries`](#carries)(X, L);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`es_on`](js-api-effects.rofl.md#es_on)(C, G, K);
  - [`lib_instance_returns`](#lib_instance_returns)(G, K, R);
  - [`holds_text`](#holds_text)(R).

<a id="holds_text"></a>`holds_text` includes "String", "Array".

> an input makes tainted the whole object it is put in, a setting only the key it is put under (`of(Key, L)`, below)

<a id="said_of_all"></a>`said_of_all`(N) either:

1. if [`source`](#source)(S, something) and N is src(S);
2. if F [takes](js-dataflow.rofl.md#param_of) some name at an index I and N is arg(F, I).

`whole`(L), in the taint either:

1. if [`said_of_all`](#said_of_all)(L);
2. if [`config_read`](#config_read)(something, R) and L is cfg(R);
3. if [`config_read`](#config_read)(something, R) and L is cfgin(R).

<a id="number_read"></a>`number_read`(M) if M [selects](js-dataflow.rofl.md#selects) Key and [`taint_number_key`](#taint_number_key)(Key).

> ACROSS A CALL OF THE CORPUS, by the callee's summary: the parameters its result carries, and the inputs it returns

<a id="ret_arg"></a>`ret_arg`(F, I) if F [returns](js-dataflow.rofl.md#returns) a node E and [`carries`](#carries)(E, arg(F, I)).

`carries`(C, L) either:

1. if all of:
   - an invocation C [may run](js-answers.rofl.md#may_run) F;
   - [`ret_arg`](#ret_arg)(F, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`carries`](#carries)(X, L);
2. if all of:
   - an invocation C [may run](js-answers.rofl.md#may_run) F;
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, src(S));
   - L is src(S).

> THE SINKS: the argument that says what a call does outside (every argument of a process started), and what runs
> as code

<a id="sink_arg"></a>`sink_arg`(C, X, K) either:

1. if all of:
   - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E;
   - [`taint_sink`](#taint_sink)(E, K);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
2. if all of:
   - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn`;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - K is `command`;
3. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) G in some file;
   - [`taint_code_global`](#taint_code_global)(G);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - K is `code`.

<a id="hit"></a>`hit`(S, L, K) if [`sink_arg`](#sink_arg)(S, X, K) and [`carries`](#carries)(X, L).

<a id="tainted"></a>`tainted`(S, Src, K) if [`hit`](#hit)(S, src(Src), K).

<a id="sinks_arg"></a>`sinks_arg`(F, I, S, K) if [`hit`](#hit)(S, arg(F, I), K).

`sinks_arg`(G, J, S, K) if all of:
  - [`sinks_arg`](#sinks_arg)(F, I, S, K);
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`carries`](#carries)(X, arg(G, J)).

`tainted`(S, Src, K) if all of:
  - [`sinks_arg`](#sinks_arg)(F, I, S, K);
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`carries`](#carries)(X, src(Src)).

> WHERE THE PATH IS LOST: the input is handed to a call, or a method is called on it, and what that call does with it nobody
> says (no function of the program found, no row of the tables). No path past C is not "it stops there"

<a id="input_lost"></a>`input_lost`(C, Src) either:

1. if all of:
   - [`blind_call`](js-api-effects.rofl.md#blind_call)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - [`carries`](#carries)(X, src(Src));
   - unless [`sink_arg`](#sink_arg)(C, X, something);
2. if all of:
   - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) some api and some key;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - [`carries`](#carries)(X, src(Src));
   - unless [`api_said`](js-api-effects.rofl.md#api_said)(C);
   - unless [`sink_arg`](#sink_arg)(C, X, something).

> ... or is put into a list, a Map or a Set, and who takes it out is not followed

`input_lost`(C, Src) if all of:
  - [`es_on`](js-api-effects.rofl.md#es_on)(C, something, K);
  - [`puts_in`](#puts_in)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`carries`](#carries)(X, src(Src)).

<a id="puts_in"></a>`puts_in` includes "push", "unshift", "splice", "fill", "set", "add".

`short_by` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `tainted` | `taint` | "input_lost[taint](AtCall, $2)" | "the input is handed to that call, and what it does with it is not known: a path may go on from there" |

> A SETTING BY ITS NAME: where the value the environment or the configuration holds under a name is read
> (`process.env.NAME`, `env["NAME"]` of an alias, a getter called with the name or a constant of it:
> `config.get("STORAGE_LOCAL_PATH")`, `getValue("update.mode")`), and each place the value then goes: a call it is
> handed to, a comparison that tests it, and a field read back where it was put: a field of an object literal
> (`new LocalDriver({ storagePath })`), a field of `this` one method sets and another reads
> (`this.options.storagePath`). A number made of it (`parseInt`) and what a function returns of it are still the
> setting. A constructor handed it is followed into (an instance keeps its settings); any other function handed it is
> a use, not followed (a logger or `resolve(p)` would carry it everywhere they are called). Its own labels, so what
> `tainted` says does not move: `cfg(R)` where it is read and returned, `cfgin(R)` inside an instance, which does not
> go back out through a return, and `of(Key, L)` on an object that holds it under Key.

`config_getter` includes "get", "getValue", "getOrThrow", "getOrDefault", "inspect".

`config_test` includes "===", "!==", "==", "!=", "<", ">", "<=", ">=".

<a id="config_read"></a>`config_read`(Name, M) either:

1. if all of:
   - a node M [reads a key of](js-structure.rofl.md#object_of) a node O;
   - [`carries`](#carries)(O, src(S));
   - [`source_read`](#source_read)(S, `env`);
   - M [selects](js-dataflow.rofl.md#selects) Name;
   - unless [`callee`](js-jsx.rofl.md#callee)(something, M) in the value;
   - unless [`cfg_key_param`](#cfg_key_param)(M);
2. if [`config_got`](#config_got)(M, Name).

<a id="config_got"></a>`config_got`(C, Name) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
  - [`config_getter`](#config_getter)(G);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`cfg_key`](#cfg_key)(X, Name).

Declared as facts:

- <a id="config_getter"></a>`config_getter` — rows in this file
- <a id="config_test"></a>`config_test` — rows in this file

> the name is written at the read or is a constant's; a getter's own body (`process.env[key]`, `cache.get(this.key)`)
> reads whatever name it is handed: the read is its call

<a id="cfg_key"></a>`cfg_key`(X, Name) either:

1. if [`literal`](#literal)(X, Name) and `string` is type_of(Name);
2. if all of:
   - [`ref`](#ref)(X, something);
   - X [holds the node](js-dataflow.rofl.md#node_of) L;
   - [`literal`](#literal)(L, Name);
   - `string` is type_of(Name);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at X;
3. if all of:
   - [`member`](#member)(X, O, something);
   - X [holds the node](js-dataflow.rofl.md#node_of) L;
   - [`literal`](#literal)(L, Name);
   - `string` is type_of(Name);
   - unless [`this`](#this)(O);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at a node O.

<a id="cfg_key_param"></a>`cfg_key_param`(M) if [`member_expr`](#member_expr)(M, something, K) and some function [uses](js-dataflow.rofl.md#param_use) some name at a node K.

> where a value is put under the name, in an environment built for a child or a settings object

<a id="config_set"></a>`config_set`(Name, V) if [the member](js-dataflow.rofl.md#member_value) Name of some node holds a node V and `string` is type_of(Name).

`carries`(R, cfg(R)) if [`config_read`](#config_read)(something, R).

> `cfg_has(E, L)`: E holds the setting, itself or under one key, as an instance or a constructor is handed it

<a id="cfg_has"></a>`cfg_has`(E, N) either:

1. if [`carries`](#carries)(E, cfg(S) or cfgin(S)) and N is cfgin(S);
2. if [`carries`](#carries)(E, of(K, cfg(S)) or of(K, cfgin(S))) and N is of(K, cfgin(S)).

> an object the setting is put in holds it under that key alone, and only a read of the key takes it out

`carries`(O, of(K, cfg(S))) if all of:
  - [`carries`](#carries)(X, cfg(S));
  - a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding a node X;
  - P [spells](js-structure.rofl.md#key_name) K.

`carries`(O, of(K, cfgin(S))) if all of:
  - [`carries`](#carries)(X, cfgin(S));
  - a node O [has the property](js-dataflow.rofl.md#obj_prop) P holding a node X;
  - P [spells](js-structure.rofl.md#key_name) K.

`carries`(R, of(K, L)) if [`carries`](#carries)(X, of(K, L)) and [`pat_src`](js-dataflow.rofl.md#pat_src)(R, X).

`carries`(M, L) if all of:
  - [`carries`](#carries)(O, of(K, L));
  - a node M [reads a key of](js-structure.rofl.md#object_of) a node O;
  - M [selects](js-dataflow.rofl.md#selects) K.

`carries`(C, cfg(S)) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`carries`](#carries)(E, cfg(S)).

`carries`(C, of(K, cfg(S))) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`carries`](#carries)(E, of(K, cfg(S))).

`carries`(C, cfg(S)) if all of:
  - [`carries`](#carries)(Y, cfg(S));
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at some index;
  - C [goes to the api](js-api-effects.rofl.md#api_at) R and K;
  - [`taint_cut`](#taint_cut)(R, K).

`carries`(U, L) if all of:
  - [`cfg_has`](#cfg_has)(Y, L);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - [`construct`](#construct)(C);
  - C [may run](js-answers.rofl.md#may_run) F;
  - F [takes](js-dataflow.rofl.md#param_of) Name at I;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node U.

<a id="cfg_field"></a>`cfg_field`(R, L) if all of:
  - [`cfg_has`](#cfg_has)(V, L);
  - [the member](js-dataflow.rofl.md#member_value) Key of a node O holds a node V;
  - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
  - a node R [reads a key of](js-structure.rofl.md#object_of) X;
  - R [selects](js-dataflow.rofl.md#selects) Key;
  - unless [`callee`](js-jsx.rofl.md#callee)(something, R) in the value.

<a id="cfg_this_set"></a>`cfg_this_set`(CD, Key, L) if all of:
  - [`cfg_has`](#cfg_has)(V, L);
  - [`assign_op`](js-structure.rofl.md#assign_op)(something, To, V);
  - [`member`](#member)(To, T, Key);
  - [`this`](#this)(T);
  - a node M [hosts](js-dataflow.rofl.md#this_host) T;
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M.

`cfg_field`(R, L) if all of:
  - [`cfg_this_set`](#cfg_this_set)(CD, Key, L);
  - a class CD [has the method](js-dataflow.rofl.md#class_method_of) M;
  - M [hosts](js-dataflow.rofl.md#this_host) T;
  - [`member`](#member)(R, T, Key);
  - unless [`assign_op`](js-structure.rofl.md#assign_op)(something, R, something).

`carries`(R, L) if [`cfg_field`](#cfg_field)(R, L).

> where it is read back: the field that is the setting, or its key taken off the object that holds it

<a id="cfg_back"></a>`cfg_back`(R, S) either:

1. if [`cfg_field`](#cfg_field)(R, cfgin(S));
2. if all of:
   - [`carries`](#carries)(O, of(K, cfgin(S)));
   - R [reads a key of](js-structure.rofl.md#object_of) a node O;
   - R [selects](js-dataflow.rofl.md#selects) K;
   - unless [`callee`](js-jsx.rofl.md#callee)(something, R) in the value.

<a id="cfg_at"></a>`cfg_at`(E, S) if [`cfg_has`](#cfg_has)(E, cfgin(S) or of(something, cfgin(S))).

<a id="config_use"></a>`config_use`(Name, R, C) either:

1. if all of:
   - [`config_read`](#config_read)(Name, R);
   - [`cfg_at`](#cfg_at)(Y, R);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at some index;
2. if all of:
   - [`config_read`](#config_read)(Name, R);
   - [`cfg_at`](#cfg_at)(X, R);
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(C, Op, X, something);
   - [`config_test`](#config_test)(Op);
3. if all of:
   - [`config_read`](#config_read)(Name, R);
   - [`cfg_at`](#cfg_at)(X, R);
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(C, Op, something, X);
   - [`config_test`](#config_test)(Op);
4. if [`config_read`](#config_read)(Name, R) and [`cfg_back`](#cfg_back)(C, R).

