---
world: js-declared-host
books: code, effect, flow, main, tree, value, walk
default: effect
---

# js-declared-host

> js-declared-host.rofl — A VALUE OF THE HOST THAT CAME BY ANOTHER WAY: by another name, out of an event, or unnamed.
> A CALL OF THE WINDOW BY ANOTHER NAME: `const win = owner as Window; win.showSaveFilePicker(..)`
> calls the browser's own `showSaveFilePicker`, as `window.showSaveFilePicker(..)` does (js-api-effects.rofl, api_root).
> What the value is comes first: the declaration is asked only of the one object of the one call that runs no function
> of the program, and only for a type no program makes a value of, the Window.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-api-effects: [api_root](js-api-effects.rofl.md#api_root), [ext_site](js-api-effects.rofl.md#ext_site), [made_as](js-api-effects.rofl.md#made_as)
- from js-api-effects, in the main: [api_table_root](js-api-effects.rofl.md#api_table_root), [package_only](js-api-effects.rofl.md#package_only)
- from js-bundles, in the walk: [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [nearest_fn](js-callgraph.rofl.md#nearest_fn), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [declared_lib](js-callgraph.rofl.md#declared_lib), [handed_fn](js-callgraph.rofl.md#handed_fn), [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-named-calls, in the walk: [param](js-named-calls.rofl.md#param)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label)
- from js-walk-effects, in the walk: [o_site](js-walk-effects.rofl.md#o_site)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at)
- from outside these files, in the main:
  - <a id="lib_instance_member"></a>`lib_instance_member`
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="member"></a>`member`

<a id="window_call"></a>`window_call`(C, O, K) if all of:
  - an invocation C [is an outside call](js-api-effects.rofl.md#ext_site);
  - C [calls a member](js-callgraph.rofl.md#member_call) of a node O a key K;
  - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, K, "", something);
  - unless C [may run](js-answers.rofl.md#may_run) some function.

> the names the object went by up to the declaration, `X` one of them

<a id="went_by"></a>`went_by`(O, N) either:

1. if [`window_call`](#window_call)(something, O, something) and N is O;
2. if [`went_by`](#went_by)(O, X) and a node X [is the value of](js-bundles.rofl.md#takes) N.

<a id="of_window"></a>`of_window`(C, K) if all of:
  - [`window_call`](#window_call)(C, O, K);
  - [`went_by`](#went_by)(O, X);
  - a node X [is declared of the library](js-callgraph.rofl.md#declared_lib) "Window".

An invocation has the effect of its api E if all of:
  - [`of_window`](#of_window)(it, K);
  - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, K, "", E);
  - unless [`package_only`](js-api-effects.rofl.md#package_only)(K).

In the code:

`callers`(K, C, X) either:

1. if [`of_window`](#of_window)(C, K) and X [is the nearest function of](js-callgraph.rofl.md#nearest_fn) a node C;
2. if [`of_window`](#of_window)(C, K) and a node C [runs at the top of](js-callgraph.rofl.md#top_call) X.

`callees`(Y, C, K) if all of:
  - [`of_window`](#of_window)(C, K);
  - [`inside`](#inside)(X, C);
  - [`fn_label`](js-surface.rofl.md#fn_label)(X, Y).

> WHAT THE HOST HANDS A LISTENER: `server.on('upgrade', (req, socket) => socket.end(..))`, `net.createServer((socket) => ..)`: the socket is
> the host's as one the program opened is, and goes where values go (js-walk-effects.rofl, is_host), into `this._socket` of another file too.
> `hands_out(Who, Event, I, T)`: what Who fires Event with, as its argument I, by Node's documentation.

`hands_out` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `http_server` | "upgrade" | 1 | "net.Socket" |
| `http_server` | "connect" | 1 | "net.Socket" |
| `http_server` | "connection" | 0 | "net.Socket" |
| `http_server` | "secureConnection" | 0 | "net.Socket" |
| `http_server` | "clientError" | 1 | "net.Socket" |
| `http_server` | "tlsClientError" | 1 | "net.Socket" |
| `net_server` | "connection" | 0 | "net.Socket" |
| `net_server` | "secureConnection" | 0 | "net.Socket" |
| `http_ask` | "upgrade" | 1 | "net.Socket" |
| `http_ask` | "connect" | 1 | "net.Socket" |
| `http_ask` | "socket" | 0 | "net.Socket" |

`host_fires` lists:

| arg 1 | arg 2 |
|---|---|
| "http.createServer" | `http_server` |
| "https.createServer" | `http_server` |
| "http.Server" | `http_server` |
| "https.Server" | `http_server` |
| "http2.createServer" | `http_server` |
| "http2.createSecureServer" | `http_server` |
| "net.createServer" | `net_server` |
| "net.Server" | `net_server` |
| "tls.createServer" | `net_server` |
| "tls.Server" | `net_server` |
| "http.request" | `http_ask` |
| "http.get" | `http_ask` |
| "https.request" | `http_ask` |
| "https.get" | `http_ask` |

`listens_by` includes "on", "once", "addListener", "prependListener", "prependOnceListener".

In the effect:

<a id="listens_to"></a>`listens_to`(C, W) if all of:
  - [`o_site`](js-walk-effects.rofl.md#o_site)(C, R, K);
  - [`listens_by`](#listens_by)(K);
  - [`host_fires`](#host_fires)(R, W).

In the flow:

`value_asked`(X) if [`listens_to`](#listens_to)(C, something) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

In the effect:

<a id="given_host"></a>`given_host`(F, I, T) either:

1. if all of:
   - [`listens_to`](#listens_to)(C, W);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [is found to be](js-walk-values.rofl.md#lit_at) V;
   - [`hands_out`](#hands_out)(W, V, I, T);
   - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(C, 1, F) in the walk;
2. if all of:
   - [`made_as`](js-api-effects.rofl.md#made_as)(C, R);
   - [`host_fires`](#host_fires)(R, `net_server`);
   - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(C, something, F) in the walk;
   - I is 0;
   - T is "net.Socket".

In the walk:

<a id="is_host"></a>`is_host`(U, T) if [`given_host`](#given_host)(F, I, T) and [`param`](js-named-calls.rofl.md#param)(U, F, I).

Declared as facts:

- <a id="hands_out"></a>`hands_out` — rows in this file
- <a id="host_fires"></a>`host_fires` — rows in this file
- <a id="listens_by"></a>`listens_by` — rows in this file

> `const stream = process.stdout; stream.write(..)`, `console._stdout.write(..)`: a member the table has rows for is a root of its own

`is_host`(O, T) either:

1. if all of:
   - [`host_part`](#host_part)(O, R, K);
   - T is concat(R, concat(".", K));
   - [`api_table_root`](js-api-effects.rofl.md#api_table_root)(T);
2. if [`host_part`](#host_part)(O, R, K) and [`same_part`](#same_part)(R, K, T).

In the effect:

<a id="host_part"></a>`host_part`(O, R, K) if [`member`](#member)(O, X, K) and [`api_root`](js-api-effects.rofl.md#api_root)(X, R, "").

`same_part` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "console" | "_stdout" | "process.stdout" |
| "console" | "_stderr" | "process.stderr" |

Declared as facts:

- <a id="same_part"></a>`same_part` — rows in this file

> A METHOD OF THE LANGUAGE ON A VALUE NOBODY NAMES: every global of the language that has a `toLocale..` reads the host's locale in it
> (js-es-effects.rofl), so whichever this one is, `name.toLocaleLowerCase()` does

An invocation has the effect of its api `os_info` if [`of_locale`](#of_locale)(it).

<a id="of_locale"></a>`of_locale`(C) if all of:
  - an invocation C [is an outside call](js-api-effects.rofl.md#ext_site);
  - [`callee`](js-jsx.rofl.md#callee)(C, F) in the value;
  - [`member`](#member)(F, something, K);
  - [`lib_instance_member`](#lib_instance_member)(something, K);
  - N is the length of K;
  - N > 8;
  - H is the substring of K from 0 of length 8;
  - H is "toLocale".

`es_done`(C) if [`of_locale`](#of_locale)(C).

