---
world: js-declared-host
books: code, effect, flow, main, tree, walk
default: effect
---

# js-declared-host

> js-declared-host.rofl — A CALL OF THE WINDOW BY ANOTHER NAME: `const win = owner as Window; win.showSaveFilePicker(..)`
> calls the browser's own `showSaveFilePicker`, as `window.showSaveFilePicker(..)` does (js-api-effects.rofl, api_root).
> What the value is comes first: the declaration is asked only of the one object of the one call that runs no function
> of the program, and only for a type no program makes a value of, the Window.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-api-effects: [ext_site](js-api-effects.rofl.md#ext_site)
- from js-api-effects, in the main: [package_only](js-api-effects.rofl.md#package_only)
- from js-bundles, in the walk: [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [nearest_fn](js-callgraph.rofl.md#nearest_fn), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [declared_lib](js-callgraph.rofl.md#declared_lib), [member_call](js-callgraph.rofl.md#member_call)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`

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

