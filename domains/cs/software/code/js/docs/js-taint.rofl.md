---
world: js-taint
books: code, effect, fixpointplan, flow, main, taint, tree, value, walk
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
>                              the parameter I of the function F E is in;
>                              `held(S)` is the input S inside a class or a function it was handed to: it goes no further out
>   tainted[taint](S, Src, K)  the sink call S is handed what the input Src gave; K what kind of sink
>   input_lost[taint](C, Src)  the input Src is handed to C, and what C does with it is not known
>   sinks_arg[taint](F, I, S, K)  the function F hands its parameter I to the sink S (through what it calls too)
>   way_in[taint](F, I, S, K)     ... and somebody outside the program, or a caller that did not check it, hands it that
>   config_read[taint](Name, R)   R reads the setting or environment variable Name
>   config_use[taint](Name, R, U) the value R read goes to U: a call handed it, a test of it, a field holding it read back
>   config_set[taint](Name, V)    V is put under the name Name (`env[NAME] = V`, `{ NAME: V }`)
> 
> K is `command` (what a shell reads, or the program started), `argument` (what a program started without a shell is handed),
> `code`, `path` or `request`. A check or a cleaning on the way ends it for the kinds it is good for (js-taint-checks.rofl).
> `rofl why 'tainted(S, Src, K)'` is the path. A value that becomes a number (`Number(x)`, `parseInt`, `x.length`,
> `a - b`) carries nothing: those cut the path. An outside library with no row in the tables carries nothing either,
> and nor does a field of an object read outside its class: what the model does not follow it does not claim, and a call that took
> an input from it is named (`input_lost[taint](C, Src)`).

Reads:

- from js-answers, in the code: [external_call](js-answers.rofl.md#external_call), [may_run](js-answers.rofl.md#may_run)
- from js-answers, in the effect: [handed_run](js-answers.rofl.md#handed_run)
- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at), [api_mcall](js-api-effects.rofl.md#api_mcall), [api_root](js-api-effects.rofl.md#api_root), [api_said](js-api-effects.rofl.md#api_said), [blind_call](js-api-effects.rofl.md#blind_call), [call_effect](js-api-effects.rofl.md#call_effect), [es_on](js-api-effects.rofl.md#es_on), [made_as](js-api-effects.rofl.md#made_as)
- from js-bundles, in the walk: [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node)
- from js-callgraph, in the fixpointplan: [whole](js-callgraph.rofl.md#whole)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-controlflow, in the code: [exported_fn](js-controlflow.rofl.md#exported_fn)
- from js-dataflow, in the code: [assign_binder](js-dataflow.rofl.md#assign_binder), [assigned](js-dataflow.rofl.md#assigned), [bare_binder](js-dataflow.rofl.md#bare_binder), [bin_op](js-dataflow.rofl.md#bin_op), [binder_read](js-dataflow.rofl.md#binder_read), [cw_binder](js-dataflow.rofl.md#cw_binder), [exports_value](js-dataflow.rofl.md#exports_value), [fixed_read](js-dataflow.rofl.md#fixed_read), [free_global](js-dataflow.rofl.md#free_global), [given_out](js-dataflow.rofl.md#given_out), [imports_name](js-dataflow.rofl.md#imports_name), [obj_prop](js-dataflow.rofl.md#obj_prop), [pat_in](js-dataflow.rofl.md#pat_in), [pat_local](js-dataflow.rofl.md#pat_local), [top_read](js-dataflow.rofl.md#top_read), [truth_of](js-dataflow.rofl.md#truth_of)
- from js-dataflow, in the flow: [after_spread](js-dataflow.rofl.md#after_spread), [arg_at](js-dataflow.rofl.md#arg_at), [arg_lit](js-dataflow.rofl.md#arg_lit), [arg_node](js-dataflow.rofl.md#arg_node), [array_elem](js-dataflow.rofl.md#array_elem), [assign_param](js-dataflow.rofl.md#assign_param), [assign_reaches_unscoped](js-dataflow.rofl.md#assign_reaches_unscoped), [cjs_exports](js-dataflow.rofl.md#cjs_exports), [class_method_of](js-dataflow.rofl.md#class_method_of), [cw_param](js-dataflow.rofl.md#cw_param), [decl_value](js-dataflow.rofl.md#decl_value), [default_object](js-dataflow.rofl.md#default_object), [init_read](js-dataflow.rofl.md#init_read), [input_of](js-dataflow.rofl.md#input_of), [member_key](js-dataflow.rofl.md#member_key), [member_value](js-dataflow.rofl.md#member_value), [node_of](js-dataflow.rofl.md#node_of), [param_of](js-dataflow.rofl.md#param_of), [param_use](js-dataflow.rofl.md#param_use), [pat_src](js-dataflow.rofl.md#pat_src), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [spread_src](js-dataflow.rofl.md#spread_src), [this_host](js-dataflow.rofl.md#this_host), [write_misses](js-dataflow.rofl.md#write_misses)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-guards, in the gate: [field_put](js-guards.rofl.md#field_put)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [own_call](js-jsx.rofl.md#own_call)
- from js-modules, in the code: [entry_file](js-modules.rofl.md#entry_file), [module_target](js-modules.rofl.md#module_target)
- from js-named-calls, in the walk: [getter](js-named-calls.rofl.md#getter), [param](js-named-calls.rofl.md#param)
- from js-prototypes, in the walk: [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class)
- from js-structure, in the code: [assign_op](js-structure.rofl.md#assign_op), [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [open_write](js-structure.rofl.md#open_write)
- from js-taint-checks, in the main: [taint_kind](js-taint-checks.rofl.md#taint_kind)
- from js-taint-checks: [cut](js-taint-checks.rofl.md#cut), [cutting](js-taint-checks.rofl.md#cutting), [fresh](js-taint-checks.rofl.md#fresh), [orders](js-taint-checks.rofl.md#orders), [put_back](js-taint-checks.rofl.md#put_back)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from outside these files, in the main:
  - <a id="lib_instance_returns"></a>`lib_instance_returns`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="program"></a>`program`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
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

<a id="hands_fn"></a>`hands_fn`(C, a [function](js-callgraph.rofl.md#fn_node) F) if an invocation C [is handed](js-dataflow.rofl.md#arg_node) at some index F.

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

<a id="comes"></a>`comes`(U, src(C)) if all of:
  - [`input_call`](#input_call)(C, something);
  - [`hands_fn`](#hands_fn)(C, F);
  - F [uses](js-dataflow.rofl.md#param_use) some name at a node U.

> a method called on a value that carries an input (`process.stdin.on('data', f)`) hands f what the value holds

`comes`(U, L) if all of:
  - [`carries`](#carries)(O, L);
  - a node M [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`callee`](js-jsx.rofl.md#callee)(C, M) in the value;
  - [`hands_fn`](#hands_fn)(C, F);
  - F [uses](js-dataflow.rofl.md#param_use) some name at a node U.

> A PARAMETER IS ITS FUNCTION'S OWN LABEL: what the body does with it is said once (the summary)

`comes`(U, arg(F, I)) if [`param`](js-named-calls.rofl.md#param)(U, F, I).

> WHAT COMES TO A PLACE AND WHAT IT CARRIES ON. A read of a name, a member or a call may stand where a check has passed, or
> clean what it gives (js-taint-checks.rofl, `cut`): from there an input goes on for the kinds of sink it is still a danger
> to, one row each, `only(K, L)`, and a second check takes away from what the first left

`carries`(E, L) if [`comes`](#comes)(E, L), unless [`cutting`](js-taint-checks.rofl.md#cutting)(E).

`carries`(E, only(K, L)) if all of:
  - [`comes`](#comes)(E, L);
  - [`cutting`](js-taint-checks.rofl.md#cutting)(E);
  - [`said_of_all`](#said_of_all)(L);
  - [`taint_kind`](js-taint-checks.rofl.md#taint_kind)(K);
  - unless [`cut`](js-taint-checks.rofl.md#cut)(E, K).

`carries`(E, only(K, L)) if all of:
  - [`comes`](#comes)(E, only(K, L));
  - [`cutting`](js-taint-checks.rofl.md#cutting)(E);
  - unless [`cut`](js-taint-checks.rofl.md#cut)(E, K).

`carries`(E, cfg(R)) if [`comes`](#comes)(E, cfg(R)) and [`cutting`](js-taint-checks.rofl.md#cutting)(E).

`carries`(E, cfgin(R)) if [`comes`](#comes)(E, cfgin(R)) and [`cutting`](js-taint-checks.rofl.md#cutting)(E).

`carries`(E, of(K, L)) if [`comes`](#comes)(E, of(K, L)) and [`cutting`](js-taint-checks.rofl.md#cutting)(E).

> E is made of X, `made_with[taint](E, X)`: a sum, a template, a list holding it

`carries`(E, L) if [`carries`](#carries)(X, L) and [`made_with`](#made_with)(E, X).

<a id="made_with"></a>`made_with`(E, X) if [`fresh`](js-taint-checks.rofl.md#fresh)(E, X).

> WHERE A VALUE GOES, as the value layer reads it: a name, an assignment, a parenthesis, an arm, an await, a pattern
> E is given the value of X, `given[taint](E, X)`: every such way says its pair once, and the input goes over it in one rule

`comes`(E, L) if [`carries`](#carries)(X, L), [`input_label`](#input_label)(L), and [`given`](#given)(E, X).

<a id="given"></a>`given`(E, X) either:

1. if a node E [is the value of](js-bundles.rofl.md#takes) a node X;
2. if [`put_back`](js-taint-checks.rofl.md#put_back)(E, X).

> (a setting goes by the names alone, `set_step`: it stays on every object it is put in, and by all that the walk takes for a
> value it came to all of vscode)

`carries`(E, N) either:

1. if [`carries`](#carries)(X, cfg(S)), [`set_step`](#set_step)(E, X), and N is cfg(S);
2. if [`carries`](#carries)(X, cfgin(S)), [`set_step`](#set_step)(E, X), and N is cfgin(S);
3. if [`carries`](#carries)(X, of(K, L)), [`set_step`](#set_step)(E, X), and N is of(K, L).

<a id="set_step"></a>`set_step`(E, X) either:

1. if [`init_read`](js-dataflow.rofl.md#init_read)(E, X);
2. if all of:
   - Y [is written into](js-dataflow.rofl.md#assign_binder) a node D;
   - Y [is written by](js-dataflow.rofl.md#assigned) some target and Name value X in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at E;
3. if all of:
   - Y [is written into a parameter of](js-dataflow.rofl.md#assign_param) F;
   - Y [is written by](js-dataflow.rofl.md#assigned) some target and Name value X in some file;
   - F [uses](js-dataflow.rofl.md#param_use) Name at E;
4. if E [may hold by name alone](js-dataflow.rofl.md#assign_reaches_unscoped) what node X;
5. if [`passes`](js-fields.rofl.md#passes)(E, X) in the value;
6. if [`gives`](js-walk-effects.rofl.md#gives)(E, X) in the value;
7. if [`awaits`](#awaits)(E, X);
8. if all of:
   - a node D [takes its value from](js-dataflow.rofl.md#decl_value) X;
   - D [declares without a value](js-dataflow.rofl.md#bare_binder) Name in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at E;
9. if a node D [binds in its pattern](js-dataflow.rofl.md#pat_local) Local at X in File and D [is read by its name](js-dataflow.rofl.md#binder_read) Local in File at E.

`carries`(T, L) if all of:
  - [`carries`](#carries)(X, L);
  - [`whole`](js-callgraph.rofl.md#whole)(L) in the taint;
  - [`pat_src`](js-dataflow.rofl.md#pat_src)(R, X);
  - a node R [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and T.

> `x += v` holds v, and what is read of x after it

`carries`(Y, L) if all of:
  - [`carries`](#carries)(X, L);
  - [`input_label`](#input_label)(L);
  - [`binary`](#binary)(Y, "+", something, X);
  - [`assign`](#assign)(Y, something, something).

`given`(E, X) either:

1. if all of:
   - [`cw_binder`](js-dataflow.rofl.md#cw_binder)(X, D);
   - a node D [is read by its name](js-dataflow.rofl.md#binder_read) some name in some file at a node E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(X, E);
2. if all of:
   - [`cw_param`](js-dataflow.rofl.md#cw_param)(X, F);
   - [`open_write`](js-structure.rofl.md#open_write)(X, T);
   - [`ref`](#ref)(T, Name);
   - F [uses](js-dataflow.rofl.md#param_use) Name at a node E;
   - unless [`write_misses`](js-dataflow.rofl.md#write_misses)(X, E).

> WHAT IS MADE FROM IT: a sum (a string joined), a template, a member read off it and a method called on it, what
> holds it (an object or an array literal), what an outside function with no effect makes of it

`made_with`(E, X) either:

1. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "+", X, something);
2. if [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "+", something, X);
3. if [`template_part`](#template_part)(E, something, X).

`comes`(M, L) if all of:
  - [`carries`](#carries)(O, L);
  - [`whole`](js-callgraph.rofl.md#whole)(L) in the taint;
  - a node M [reads a key of](js-structure.rofl.md#object_of) a node O;
  - unless [`number_read`](#number_read)(M).

> a call C gives back what X holds, `answers[taint](C, X)`

`comes`(C, L) if [`carries`](#carries)(X, L) and [`answers`](#answers)(C, X).

<a id="answers"></a>`answers`(C, M) if [`callee`](js-jsx.rofl.md#callee)(C, M) in the value.

`carries`(O, L) if all of:
  - [`carries`](#carries)(X, L);
  - [`said_of_all`](#said_of_all)(L);
  - a node O [has the property](js-dataflow.rofl.md#obj_prop) some node holding a node X.

`carries`(O, only(K, L)) if [`carries`](#carries)(X, only(K, L)) and a node O [has the property](js-dataflow.rofl.md#obj_prop) some node holding a node X.

`made_with`(Y, X) either:

1. if a node Y [has the element](js-dataflow.rofl.md#array_elem) at some index a node X;
2. if an invocation Y [is past a spread](js-dataflow.rofl.md#after_spread) at an index X.

`answers`(C, X) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - C [goes to the api](js-api-effects.rofl.md#api_at) R and K;
  - unless C [has the effect of its api](js-api-effects.rofl.md#call_effect) some effect;
  - unless [`taint_cut`](#taint_cut)(R, K);
  - unless [`taint_cut_root`](#taint_cut_root)(R).

> (`path.resolve` reads the folder it runs in, and gives the path back all the same)

`answers`(C, X) if an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index and [`orders`](js-taint-checks.rofl.md#orders)(C).

> a function of the language that writes a text over

`answers`(C, X) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) G in some file;
  - [`taint_text_of`](#taint_text_of)(G).

`taint_text_of` includes "decodeURIComponent", "decodeURI", "unescape", "escape", "encodeURI", "encodeURIComponent", "String".

Declared as facts:

- <a id="taint_text_of"></a>`taint_text_of` — rows in this file

> a method of the language gives back what it is handed (`s.replace(p, x)`, `s.concat(x)`), unless a yes, no or number

`answers`(C, X) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`es_on`](js-api-effects.rofl.md#es_on)(C, G, K);
  - [`lib_instance_returns`](#lib_instance_returns)(G, K, R);
  - [`holds_text`](#holds_text)(R).

<a id="holds_text"></a>`holds_text` includes "String", "Array".

> an input makes tainted the whole object it is put in, a setting only the key it is put under (`of(Key, L)`, below)

<a id="said_of_all"></a>`said_of_all`(N) either:

1. if [`source`](#source)(S, something) and N is src(S);
2. if [`source`](#source)(S, something) and N is held(S);
3. if F [takes](js-dataflow.rofl.md#param_of) some name at an index I and N is arg(F, I).

<a id="input_label"></a>`input_label`(L) if [`said_of_all`](#said_of_all)(L).

`input_label`(only(K, L)) if [`carries`](#carries)(something, only(K, L)).

`whole`(L), in the taint either:

1. if [`input_label`](#input_label)(L);
2. if [`config_read`](#config_read)(something, R) and L is cfg(R);
3. if [`config_read`](#config_read)(something, R) and L is cfgin(R).

<a id="number_read"></a>`number_read`(M) if M [selects](js-dataflow.rofl.md#selects) Key and [`taint_number_key`](#taint_number_key)(Key).

> ACROSS A CALL OF THE CORPUS, by the callee's summary: the parameters its result carries, and the inputs it returns

<a id="ret_arg"></a>`ret_arg`(F, I) if F [returns](js-dataflow.rofl.md#returns) a node E and [`carries`](#carries)(E, arg(F, I)).

<a id="ret_for"></a>`ret_for`(F, I, K) if F [returns](js-dataflow.rofl.md#returns) a node E and [`carries`](#carries)(E, only(K, arg(F, I))).

<a id="back_from"></a>`back_from`(C, X) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - [`ret_arg`](#ret_arg)(F, I);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="back_for"></a>`back_for`(C, X, K) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - [`ret_for`](#ret_for)(F, I, K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

`answers`(C, X) if [`back_from`](#back_from)(C, X).

`comes`(C, N) either:

1. if all of:
   - [`back_for`](#back_for)(C, X, K);
   - [`carries`](#carries)(X, L);
   - [`said_of_all`](#said_of_all)(L);
   - N is only(K, L);
2. if [`back_for`](#back_for)(C, X, K), [`carries`](#carries)(X, only(K, L)), and N is only(K, L);
3. if all of:
   - C [may run](js-answers.rofl.md#may_run) F;
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, src(S));
   - N is src(S);
   - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, F) in the taint;
4. if all of:
   - C [may run](js-answers.rofl.md#may_run) F;
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, only(K, src(S)));
   - N is only(K, src(S));
   - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, F) in the taint.

> (a function the code was handed, as a parameter or in a field, `derived(f)`: what f gives stays where it is called, `held`,
> and goes out only to the one who handed f; else every reader of a shared class would hold what any of its functions gives)

`handed_run`(C, F), in the taint either:

1. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`param`](js-named-calls.rofl.md#param)(N, something, something);
   - C [may run](js-answers.rofl.md#may_run) F;
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - [`at_field`](#at_field)(N, something, something);
   - an invocation C [may run](js-answers.rofl.md#may_run) F;
   - unless some class [has the method](js-dataflow.rofl.md#class_method_of) F.

`comes`(C, N) either:

1. if all of:
   - [`handed_run`](js-answers.rofl.md#handed_run)(C, F) in the taint;
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, src(S));
   - N is held(S);
2. if all of:
   - [`handed_run`](js-answers.rofl.md#handed_run)(C, F) in the taint;
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, only(K, src(S)));
   - N is only(K, held(S)).

<a id="gives_handed"></a>`gives_handed`(H, I) if H [returns](js-dataflow.rofl.md#returns) a node E and [`handed_back`](#handed_back)(E, H, I).

<a id="handed_back"></a>`handed_back`(E, H, I) either:

1. if an invocation E [calls what is at](js-jsx.rofl.md#callee) a node N and [`param`](js-named-calls.rofl.md#param)(N, H, I);
2. if [`handed_back`](#handed_back)(X, H, I) and a node E [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="gave_out"></a>`gave_out`(C, a [function](js-callgraph.rofl.md#fn_node) F) if all of:
  - [`gives_handed`](#gives_handed)(H, I);
  - an invocation C [may run](js-answers.rofl.md#may_run) H;
  - C [is handed](js-dataflow.rofl.md#arg_node) at an index I F.

`comes`(C, N) either:

1. if all of:
   - [`gave_out`](#gave_out)(C, F);
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, src(S));
   - N is src(S);
2. if all of:
   - [`gave_out`](#gave_out)(C, F);
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, only(K, src(S)));
   - N is only(K, src(S)).

> THROUGH A FIELD OF AN OBJECT OF A CLASS. What one method puts there (`this.file = f`, `this.opts.file = f`) another reads:
> the parameter of the first is then a way to a sink of the second. All objects of the class are one here. The label stays
> with the class: it goes out through a return only to a call of the method on the same object

<a id="own_this"></a>`own_this`(T, CD) if a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

`own_this`(X, CD) if a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD and a node X [is the value of](js-bundles.rofl.md#takes) T.

<a id="at_field"></a>`at_field`(E, CD, K) if [`own_this`](#own_this)(O, CD) and [`member_key`](js-dataflow.rofl.md#member_key)(E, O, K).

`at_field`(E, CD, in(K, K2)) if all of:
  - [`at_field`](#at_field)(O, CD, K);
  - `string` is type_of(K);
  - [`member_key`](js-dataflow.rofl.md#member_key)(E, O, K2).

`field_put`(CD, K, L, V), in the taint if all of:
  - [`at_field`](#at_field)(L, CD, K);
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign).

<a id="field_got"></a>`field_got`(R, V) if all of:
  - [`field_put`](js-guards.rofl.md#field_put)(CD, K, something, V) in the taint;
  - [`at_field`](#at_field)(R, CD, K);
  - unless [`field_put`](js-guards.rofl.md#field_put)(something, something, R, something) in the taint.

`comes`(R, H) if [`carries`](#carries)(V, L), [`field_got`](#field_got)(R, V), and [`in_field`](#in_field)(L, H).

`comes`(R, only(K, H)) if all of:
  - [`carries`](#carries)(V, only(K, L));
  - [`field_got`](#field_got)(R, V);
  - [`in_field`](#in_field)(L, H).

> (an input read back from a field is `held(S)`: as `arg`, it does not go out to everyone who calls the class)

<a id="in_field"></a>`in_field`(N, E) either:

1. if [`source`](#source)(S, something), N is src(S), and E is held(S);
2. if [`source`](#source)(S, something), N is held(S), and E is held(S);
3. if all of:
   - F [takes](js-dataflow.rofl.md#param_of) some name at an index I;
   - N is arg(F, I);
   - E is arg(F, I).

`input_of`(N, S), in the taint either:

1. if [`source`](#source)(S, something) and N is src(S);
2. if [`source`](#source)(S, something) and N is held(S).

<a id="held_in"></a>`held_in`(CD, F, I) if [`field_put`](js-guards.rofl.md#field_put)(CD, something, something, V) in the taint and [`carries`](#carries)(V, arg(F, I) or only(something, arg(F, I))).

`own_call`(C, CD, M), in the taint either:

1. if all of:
   - [`own_this`](#own_this)(O, CD);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O some key;
   - C [may run](js-answers.rofl.md#may_run) M;
2. if all of:
   - [`own_this`](#own_this)(O, CD);
   - [`member_key`](js-dataflow.rofl.md#member_key)(C, O, K);
   - CD [holds for its objects](js-prototypes.rofl.md#field) K and M;
   - [`getter`](js-named-calls.rofl.md#getter)(M, M) in the value.

`comes`(C, arg(F, I)) if all of:
  - [`far_back`](#far_back)(M, F, I);
  - [`own_call`](js-jsx.rofl.md#own_call)(C, CD, M) in the taint;
  - [`held_in`](#held_in)(CD, F, I).

> (what a method gives back that another of its class was handed: few, where a class holds much and is called much)

<a id="far_back"></a>`far_back`(M, F, I) if all of:
  - M [returns](js-dataflow.rofl.md#returns) a node E;
  - [`carries`](#carries)(E, arg(F, I));
  - F differs from M.

`comes`(C, only(K, arg(F, I))) if all of:
  - [`far_for`](#far_for)(M, F, I, K);
  - [`own_call`](js-jsx.rofl.md#own_call)(C, CD, M) in the taint;
  - [`held_in`](#held_in)(CD, F, I).

<a id="far_for"></a>`far_for`(M, F, I, K) if all of:
  - M [returns](js-dataflow.rofl.md#returns) a node E;
  - [`carries`](#carries)(E, only(K, arg(F, I)));
  - F differs from M.

`comes`(C, N) either:

1. if all of:
   - [`own_call`](js-jsx.rofl.md#own_call)(C, something, M) in the taint;
   - M [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, held(S));
   - N is held(S);
2. if all of:
   - [`own_call`](js-jsx.rofl.md#own_call)(C, something, M) in the taint;
   - M [returns](js-dataflow.rofl.md#returns) a node E;
   - [`carries`](#carries)(E, only(K, held(S)));
   - N is only(K, held(S)).

> THE SINKS: the argument that says what a call does outside, and what runs as code. A process is started by a command
> line a shell reads (`exec`), where any text is a command, or by a program and a list of arguments (`execFile`, `spawn`),
> where the program is a command and the list is no more than what that program makes of it (`argument`), unless the
> program is a shell itself or the options ask for one

<a id="sink_arg"></a>`sink_arg`(C, X, K) if all of:
  - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E;
  - [`taint_sink`](#taint_sink)(E, K);
  - K differs from `command`;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`sink_arg`(C, X, `command`) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn` and C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`sink_arg`(C, X, `command`) if all of:
  - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn`;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`by_shell`](#by_shell)(C).

`sink_arg`(C, X, `argument`) if all of:
  - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn`;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - unless [`by_shell`](#by_shell)(C);
  - unless [`reads_line`](#reads_line)(C).

`sink_arg`(C, X, `code`) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - [`runs_text`](#runs_text)(N);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index.

`sink_arg`(C, X, `code`) if all of:
  - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and K;
  - [`taint_code_call`](#taint_code_call)(R, K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`taint_line` includes "exec", "execSync", "command", "commandSync", "execaCommand", "execaCommandSync", "fork".

<a id="reads_line"></a>`reads_line`(C) if an invocation C [goes to the api](js-api-effects.rofl.md#api_at) some api and K, and [`taint_line`](#taint_line)(K).

<a id="by_shell"></a>`by_shell`(C) either:

1. if all of:
   - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn`;
   - [`arg_lit`](js-dataflow.rofl.md#arg_lit)(C, 0, V);
   - [`taint_shell`](#taint_shell)(V);
2. if all of:
   - an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn`;
   - C [is handed](js-dataflow.rofl.md#arg_node) at some index a node N;
   - [the member](js-dataflow.rofl.md#member_value) "shell" of N holds a node V;
   - unless [`truth_of`](js-dataflow.rofl.md#truth_of)(V, `falsy`);
3. if an invocation C [goes to the api](js-api-effects.rofl.md#api_at) some api and "$", and C [has the effect of its api](js-api-effects.rofl.md#call_effect) `proc_spawn`.

`taint_shell` includes "sh", "bash", "zsh", "dash", "/bin/sh", "/bin/bash", "/bin/zsh", "cmd", "cmd.exe", "powershell", "powershell.exe", "pwsh", "ssh", "eval", "osascript".

Declared as facts:

- <a id="taint_line"></a>`taint_line` — rows in this file
- <a id="taint_shell"></a>`taint_shell` — rows in this file
- <a id="taint_code_call"></a>`taint_code_call` — rows in this file

> `eval`, also as `(0, eval)(s)` and under another name

<a id="runs_text"></a>`runs_text`(N) either:

1. if a node N [refers to the free](js-dataflow.rofl.md#free_global) G in some file and [`taint_code_global`](#taint_code_global)(G);
2. if [`api_root`](js-api-effects.rofl.md#api_root)(N, G, "") and [`taint_code_global`](#taint_code_global)(G);
3. if a node N [is the value of](js-bundles.rofl.md#takes) a node X and [`runs_text`](#runs_text)(X).

`taint_code_call` lists:

| arg 1 | arg 2 |
|---|---|
| "vm" | "runInContext" |
| "vm" | "runInNewContext" |
| "vm" | "runInThisContext" |
| "vm" | "Script" |
| "vm" | "createScript" |
| "vm" | "compileFunction" |
| "vm" | "SourceTextModule" |

<a id="hit"></a>`hit`(S, L, K) either:

1. if all of:
   - [`sink_arg`](#sink_arg)(S, X, K);
   - [`carries`](#carries)(X, L);
   - [`said_of_all`](#said_of_all)(L);
2. if [`sink_arg`](#sink_arg)(S, X, K) and [`carries`](#carries)(X, only(K, L)).

<a id="tainted"></a>`tainted`(S, Src, K) if [`hit`](#hit)(S, L, K) and [`input_of`](js-dataflow.rofl.md#input_of)(L, Src) in the taint.

<a id="sinks_arg"></a>`sinks_arg`(F, I, S, K) if [`hit`](#hit)(S, arg(F, I), K).

<a id="into_sink"></a>`into_sink`(X, S, K) if [`sinks_arg`](#sinks_arg)(F, I, S, K) and [`bears_at`](#bears_at)(F, I, X).

<a id="bears_at"></a>`bears_at`(F, I, X) if all of:
  - [`bears`](#bears)(X);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - C [may run](js-answers.rofl.md#may_run) F.

<a id="bears"></a>`bears`(X) if [`carries`](#carries)(X, something).

`sinks_arg`(G, J, S, K) if [`into_sink`](#into_sink)(X, S, K) and [`carries`](#carries)(X, arg(G, J) or only(K, arg(G, J))).

`tainted`(S, Src, K) either:

1. if all of:
   - [`into_sink`](#into_sink)(X, S, K);
   - [`carries`](#carries)(X, L);
   - [`input_of`](js-dataflow.rofl.md#input_of)(L, Src) in the taint;
2. if all of:
   - [`into_sink`](#into_sink)(X, S, K);
   - [`carries`](#carries)(X, only(K, L));
   - [`input_of`](js-dataflow.rofl.md#input_of)(L, Src) in the taint.

> FROM THE OUTSIDE OF THE PROGRAM. `sinks_arg` says what a function does with whatever it is handed, and a check in its
> caller changes nothing there. `way_in[taint](F, I, S, K)` leaves out the function that every caller found hands a
> parameter checked for K, or fixed, itself or further up. What nobody in the corpus calls, what a file nobody imports or
> a package's entry gives out, and what is handed something whose origin is not known, stay

<a id="way_in"></a>`way_in`(F, I, S, K) if [`sinks_arg`](#sinks_arg)(F, I, S, K) and [`way_open`](#way_open)(F, I, K).

<a id="way_asked"></a>`way_asked`(F, I, K) if [`sinks_arg`](#sinks_arg)(F, I, something, K).

<a id="way_open"></a>`way_open`(F, I, K) either:

1. if [`way_asked`](#way_asked)(F, I, K), unless [`way_checked`](#way_checked)(F, I, K);
2. if [`way_asked`](#way_asked)(F, I, K) and [`given_out`](js-dataflow.rofl.md#given_out)(F) in the taint;
3. if [`handed_for`](#handed_for)(F, I, K, X), unless [`origin_known`](#origin_known)(X, K);
4. if [`way_up`](#way_up)(F, I, K, G, J) and [`way_open`](#way_open)(G, J, K).

<a id="way_checked"></a>`way_checked`(F, I, K) either:

1. if [`handed_for`](#handed_for)(F, I, K, X) and [`handed_checked`](#handed_checked)(X, K);
2. if [`way_up`](#way_up)(F, I, K, G, J) and [`way_checked`](#way_checked)(G, J, K).

<a id="handed_for"></a>`handed_for`(F, I, K, X) if all of:
  - [`way_asked`](#way_asked)(F, I, K);
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="way_arg"></a>`way_arg`(X, K) if [`handed_for`](#handed_for)(something, something, K, X).

<a id="way_up"></a>`way_up`(F, I, K, G, J) if [`handed_for`](#handed_for)(F, I, K, X) and [`carries`](#carries)(X, arg(G, J) or only(K, arg(G, J))).

<a id="handed_checked"></a>`handed_checked`(X, K) either:

1. if [`way_arg`](#way_arg)(X, K) and [`cut`](js-taint-checks.rofl.md#cut)(X, K);
2. if all of:
   - [`way_arg`](#way_arg)(X, K);
   - [`carries`](#carries)(X, only(something, something));
   - unless [`still_handed`](#still_handed)(X, K).

<a id="still_handed"></a>`still_handed`(X, K) either:

1. if [`way_arg`](#way_arg)(X, K) and [`carries`](#carries)(X, only(K, something));
2. if [`way_arg`](#way_arg)(X, K), [`carries`](#carries)(X, L), and [`said_of_all`](#said_of_all)(L).

<a id="origin_known"></a>`origin_known`(X, K) either:

1. if [`still_handed`](#still_handed)(X, K);
2. if [`handed_checked`](#handed_checked)(X, K);
3. if [`way_arg`](#way_arg)(X, K) and [`written_here`](#written_here)(X).

<a id="written_here"></a>`written_here`(E) either:

1. if [`text_here`](#text_here)(E);
2. if [`orders`](js-taint-checks.rofl.md#orders)(E), unless [`ordered_other`](#ordered_other)(E);
3. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(E, X) and [`written_here`](#written_here)(X);
4. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(E, "+", X, Y);
   - [`written_here`](#written_here)(X);
   - [`written_here`](#written_here)(Y).

<a id="ordered_other"></a>`ordered_other`(C) if all of:
  - [`orders`](js-taint-checks.rofl.md#orders)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - unless [`text_here`](#text_here)(X);
  - unless [`folder_here`](#folder_here)(X).

> (`path.join(ROOT, 'a.html')` where ROOT is `path.join(__dirname, 'files')`)

<a id="folder_here"></a>`folder_here`(E) either:

1. if all of:
   - [`fixed_read`](js-dataflow.rofl.md#fixed_read)(E, X);
   - [`orders`](js-taint-checks.rofl.md#orders)(X);
   - unless [`ordered_two`](#ordered_two)(X);
2. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(E, X) and [`text_here`](#text_here)(X).

<a id="ordered_two"></a>`ordered_two`(C) if all of:
  - [`orders`](js-taint-checks.rofl.md#orders)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - unless [`text_here`](#text_here)(X).

<a id="text_here"></a>`text_here`(E) either:

1. if [`literal`](#literal)(E, something);
2. if E [refers to the free](js-dataflow.rofl.md#free_global) G in some file and [`taint_here`](#taint_here)(G).

`taint_here` includes "__dirname", "__filename".

`given_out`(F), in the taint either:

1. if all of:
   - [`way_asked`](#way_asked)(F, something, something);
   - File [exports by commonjs](js-dataflow.rofl.md#cjs_exports) a node F;
   - [`outer_file`](#outer_file)(File);
2. if all of:
   - [`way_asked`](#way_asked)(F, something, something);
   - File [exports by commonjs](js-dataflow.rofl.md#cjs_exports) a node O;
   - [the member](js-dataflow.rofl.md#member_value) some key of O holds a node F;
   - [`outer_file`](#outer_file)(File);
3. if all of:
   - [`way_asked`](#way_asked)(F, something, something);
   - F [is exported](js-controlflow.rofl.md#exported_fn);
   - [`at`](#at)(F, File, something);
   - [`outer_file`](#outer_file)(File);
4. if all of:
   - [`way_asked`](#way_asked)(F, something, something);
   - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at some index a node F;
   - C [calls the library](js-answers.rofl.md#external_call) some module.

<a id="outer_file"></a>`outer_file`(T) either:

1. if [`entry_file`](js-modules.rofl.md#entry_file)(T);
2. if [`program`](#program)(something, T), unless [`brought_in`](#brought_in)(T).

<a id="brought_in"></a>`brought_in`(T) if some site [means the file](js-modules.rofl.md#module_target) T.

Declared as facts:

- <a id="taint_here"></a>`taint_here` — rows in this file

> WHERE THE PATH IS LOST: the input is handed to a call, or a method is called on it, and what that call does with it nobody
> says (no function of the program found, no row of the tables). No path past C is not "it stops there"

<a id="holds_input"></a>`holds_input`(X, S) either:

1. if [`carries`](#carries)(X, L) and [`input_of`](js-dataflow.rofl.md#input_of)(L, S) in the taint;
2. if [`carries`](#carries)(X, only(something, L)) and [`input_of`](js-dataflow.rofl.md#input_of)(L, S) in the taint.

<a id="input_lost"></a>`input_lost`(C, Src) either:

1. if all of:
   - [`blind_call`](js-api-effects.rofl.md#blind_call)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - [`holds_input`](#holds_input)(X, Src);
   - unless [`sink_arg`](#sink_arg)(C, X, something);
2. if all of:
   - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) some api and some key;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
   - [`holds_input`](#holds_input)(X, Src);
   - unless [`api_said`](js-api-effects.rofl.md#api_said)(C);
   - unless [`sink_arg`](#sink_arg)(C, X, something).

> ... or is put into a list, a Map or a Set, and who takes it out is not followed

`input_lost`(C, Src) if all of:
  - [`es_on`](js-api-effects.rofl.md#es_on)(C, something, K);
  - [`puts_in`](#puts_in)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`holds_input`](#holds_input)(X, Src).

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

<a id="config_read"></a>`config_read`(Name, M) if all of:
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, O, Name);
  - [`env_at`](#env_at)(O);
  - unless [`callee`](js-jsx.rofl.md#callee)(something, M) in the value;
  - unless [`cfg_key_param`](#cfg_key_param)(M).

Declared as facts:

- <a id="config_getter"></a>`config_getter` — rows in this file
- <a id="config_test"></a>`config_test` — rows in this file

> (the environment itself, under its names, as a function gives it back and under the key it was put at: a member of any object it was put in is no setting)

<a id="env_at"></a>`env_at`(S) either:

1. if [`source_read`](#source_read)(S, `env`);
2. if [`env_at`](#env_at)(X) and [`set_step`](#set_step)(S, X);
3. if all of:
   - [`env_at`](#env_at)(X);
   - F [returns](js-dataflow.rofl.md#returns) a node X;
   - S [may run](js-answers.rofl.md#may_run) F;
4. if [`env_at`](#env_at)(X) and [`spread_src`](js-dataflow.rofl.md#spread_src)(S, X);
5. if all of:
   - [`env_at`](#env_at)(V);
   - [the member](js-dataflow.rofl.md#member_value) Key of a node O holds a node V;
   - a node X [holds the node](js-dataflow.rofl.md#node_of) O;
   - [`member_key`](js-dataflow.rofl.md#member_key)(S, X, Key);
   - unless [`callee`](js-jsx.rofl.md#callee)(something, S) in the value.

`config_read`(Name, C) if [`config_got`](#config_got)(C, Name).

<a id="config_got"></a>`config_got`(C, Name) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key G;
  - [`config_getter`](#config_getter)(G);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`cfg_key`](#cfg_key)(X, Name).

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

> ...and so is the call of a function that gives back what it read under the name it was handed: `env('SECRET')`,
> `const value = env(name); if (!value) throw ..; return value`, however far down the reading is

<a id="cfg_under"></a>`cfg_under`(M, K) either:

1. if all of:
   - [`env_at`](#env_at)(O);
   - [`member_expr`](#member_expr)(M, O, K);
   - some function [uses](js-dataflow.rofl.md#param_use) some name at a node K;
2. if all of:
   - [`cfg_gives`](#cfg_gives)(F, I);
   - M [may run](js-answers.rofl.md#may_run) F;
   - M [passes](js-dataflow.rofl.md#arg_at) a node K at an index I;
   - some function [uses](js-dataflow.rofl.md#param_use) some name at K;
3. if [`cfg_under`](#cfg_under)(X, K) and [`set_step`](#set_step)(M, X).

<a id="cfg_gives"></a>`cfg_gives`(F, I) if all of:
  - [`cfg_under`](#cfg_under)(E, K);
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - F [uses](js-dataflow.rofl.md#param_use) Name at a node K;
  - F [takes](js-dataflow.rofl.md#param_of) Name at an index I.

`config_read`(Name, C) if all of:
  - [`cfg_gives`](#cfg_gives)(F, I);
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`cfg_key`](#cfg_key)(X, Name).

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

`carries`(M, L) if [`carries`](#carries)(O, of(K, L)) and [`member_key`](js-dataflow.rofl.md#member_key)(M, O, K).

`carries`(C, cfg(S)) if all of:
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`carries`](#carries)(E, cfg(S)).

> `export const SECRET = process.env.SECRET`, read where it is imported

`carries`(E, cfg(S)) if all of:
  - [`carries`](#carries)(X, cfg(S));
  - [`exports_value`](js-dataflow.rofl.md#exports_value)(X, Name, T);
  - a site D [means the file](js-modules.rofl.md#module_target) T;
  - Local [imports](js-dataflow.rofl.md#imports_name) Name at D in File;
  - a node E [is read at the top of](js-dataflow.rofl.md#top_read) Local and File.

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
  - [`member_key`](js-dataflow.rofl.md#member_key)(R, X, Key);
  - unless [`callee`](js-jsx.rofl.md#callee)(something, R) in the value.

> (the settings object a module exports as default, `import env from './environment'`: read there at its members alone)

`cfg_field`(R, L) if all of:
  - [`cfg_has`](#cfg_has)(V, L);
  - [the member](js-dataflow.rofl.md#member_value) Key of a node O holds a node V;
  - [`default_object`](js-dataflow.rofl.md#default_object)(X, O);
  - [`member_key`](js-dataflow.rofl.md#member_key)(R, X, Key);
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
   - [`member_key`](js-dataflow.rofl.md#member_key)(R, O, K);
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
4. if [`config_read`](#config_read)(Name, R) and [`cfg_back`](#cfg_back)(C, R);
5. if all of:
   - [`config_read`](#config_read)(Name, R);
   - [`cfg_at`](#cfg_at)(X, R);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X some key.

