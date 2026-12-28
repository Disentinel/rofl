---
world: js-walk-origins
books: code, flow, tree, value, walk
default: walk
---

# js-walk-origins

> js-walk-origins.rofl — WHERE A THING CAME FROM BY A WAY THAT IS NOT WRITTEN AS A VALUE HANDED ON: a thing of the host with names of the
> program's own laid on it, an object made with descriptors, a key of a Map. A part of the walk (js-walk.rofl says what a job is).

> A THING OF THE HOST WITH NAMES OF THE PROGRAM'S OWN LAID ON IT: `this.z = zlib.createGzip(); this.z[kDone] = f`, `const s =
> session.request(headers); s[kState] = state`. What makes it is the call: `from_host`, a value of the host or what a method of
> one gives back, of which the model knows only what the program lays on it

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-controlflow, in the code: [only_written](js-controlflow.rofl.md#only_written)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [destructures_at](js-dataflow.rofl.md#destructures_at), [name_scope](js-dataflow.rofl.md#name_scope), [own_symbol](js-dataflow.rofl.md#own_symbol), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [lit_of](js-dataflow.rofl.md#lit_of), [node_of](js-dataflow.rofl.md#node_of), [plain_assign](js-dataflow.rofl.md#plain_assign)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has), [result](js-jsx.rofl.md#result)
- from js-named-calls: [by_description](js-named-calls.rofl.md#by_description), [need](js-named-calls.rofl.md#need), [param](js-named-calls.rofl.md#param), [put_in](js-named-calls.rofl.md#put_in), [reads_by](js-named-calls.rofl.md#reads_by), [reads_name](js-named-calls.rofl.md#reads_name)
- from js-prototypes: [created_from](js-prototypes.rofl.md#created_from), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [is_descriptor](js-prototypes.rofl.md#is_descriptor), [walks_all](js-prototypes.rofl.md#walks_all), [wants_name](js-prototypes.rofl.md#wants_name)
- from js-structure, in the code: [argument_at](js-structure.rofl.md#argument_at), [key_index](js-structure.rofl.md#key_index), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-taint, in the main: [puts_in](js-taint.rofl.md#puts_in)
- from js-text: [keyed](js-text.rofl.md#keyed), [loop_decl](js-text.rofl.md#loop_decl), [loop_use](js-text.rofl.md#loop_use), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written)
- from js-walk: [binds](js-walk.rofl.md#binds)
- from js-walk-copies: [is_host](js-walk-copies.rofl.md#is_host)
- from js-walk-language: [src](js-walk-language.rofl.md#src)
- from js-walk-lists: [a_list](js-walk-lists.rofl.md#a_list), [in_bag](js-walk-lists.rofl.md#in_bag), [list_op](js-walk-lists.rofl.md#list_op), [list_use](js-walk-lists.rofl.md#list_use)
- from js-walk-literals: [asked](js-walk-literals.rofl.md#asked)
- from js-walk-objects: [out](js-walk-objects.rofl.md#out)
- from js-walk-proxy: [lets_whole](js-walk-proxy.rofl.md#lets_whole), [named_true](js-walk-proxy.rofl.md#named_true), [proxied](js-walk-proxy.rofl.md#proxied), [ret_holds](js-walk-proxy.rofl.md#ret_holds), [trap_of](js-walk-proxy.rofl.md#trap_of)
- from js-walk-questions: [asks_by](js-walk-questions.rofl.md#asks_by), [reader](js-walk-questions.rofl.md#reader)
- from outside these files, in the tree:
  - <a id="nth"></a>`nth`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="executes_if"></a>`executes_if`
  - <a id="literal"></a>`literal`
  - <a id="template_part"></a>`template_part`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- An invocation calls what is at a node F if [`in_scope`](#in_scope)(it, F).
- A node reads the key of a node X `keyed` if [`of_map`](#of_map)(it, X).

<a id="from_host"></a>`from_host`(X) either:

1. if [`is_host`](js-walk-copies.rofl.md#is_host)(X, something);
2. if [`host_gives`](#host_gives)(X).

<a id="host_gives"></a>`host_gives`(C) if all of:
  - [`is_host`](js-walk-copies.rofl.md#is_host)(X, something);
  - a node X [is asked](js-bundles.rofl.md#does) at(something, to(a node N));
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) N.

`born`(C) if [`host_gives`](#host_gives)(C).

> (under a symbol of the program: a plain name, `x.next = y`, is written to whatever a function is handed, and every thing of the host that
> comes there would hold it)

`lands`(V, J), in the walk if [`laid_on_host`](#laid_on_host)(X, K, V) and a node X [is asked](js-bundles.rofl.md#does) at(K, J).

<a id="laid_on_host"></a>`laid_on_host`(X, K, V) if all of:
  - [`from_host`](#from_host)(X);
  - a node X [is asked](js-bundles.rofl.md#does) put(K, V);
  - [`own_symbol`](js-dataflow.rofl.md#own_symbol)(something, K).

> kept in a field, or given back by a function (of what it was handed too, `open(session) { return session.request() }`). Only what is
> laid and asked under such a symbol: `session.request()` may as well be a method of the program, and its `dispose` one of any class

A node E is asked a job N either:

1. if all of:
   - [`out_host`](#out_host)(T, E);
   - [`puts_in`](js-taint.rofl.md#puts_in)(T, K, V) in the walk;
   - [`own_symbol`](js-dataflow.rofl.md#own_symbol)(something, K);
   - N is put(K, V);
2. if all of:
   - [`out_host`](#out_host)(T, E);
   - [`asks_by`](js-walk-questions.rofl.md#asks_by)(T, K, J);
   - [`own_symbol`](js-dataflow.rofl.md#own_symbol)(something, K);
   - N is at(K, J).

<a id="out_host"></a>`out_host`(T, E) either:

1. if all of:
   - F [hands out](js-walk-objects.rofl.md#out) a job T;
   - [`from_host`](#from_host)(E);
   - ret(F) [is filled from](js-walk-language.rofl.md#src) a node E;
2. if all of:
   - [`keyed`](js-text.rofl.md#keyed)(P, something);
   - [`from_host`](#from_host)(E);
   - a place P [is filled from](js-walk-language.rofl.md#src) a node E;
   - T is fd(P).

> `resource.runInAsyncScope(f, o, a, b)` of Node's AsyncResource is `f.call(o, a, b)`

<a id="in_scope"></a>`in_scope`(C, F) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "runInAsyncScope";
  - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
  - unless C [resolves to](js-callgraph.rofl.md#resolves) some function.

An invocation C gets at an index N a node O either:

1. if [`in_scope`](#in_scope)(C, something), C [passes](js-dataflow.rofl.md#arg_at) O at 1, and N is -1;
2. if all of:
   - [`in_scope`](#in_scope)(C, something);
   - C [passes](js-dataflow.rofl.md#arg_at) O at an index I;
   - I > 1;
   - N is I - 2.

> WHAT IS PUT IN A MAP AS A KEY: `m.set(client, n)`, and `for (const c of m.keys()) c.close()`, `for (const [c] of m)`,
> `m.forEach((n, c) => c.close())`. `of_map(U, X)`: U is a key of the Map X

<a id="map_key"></a>`map_key`(X, Y) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "set";
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) some node at 1;
  - unless Y [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

<a id="of_map"></a>`of_map`(U, X) either:

1. if [`loop_use`](js-text.rofl.md#loop_use)(U, C) and an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "keys";
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "forEach";
   - C [passes](js-dataflow.rofl.md#arg_at) a node F at 0;
   - [`param`](js-named-calls.rofl.md#param)(U, F, 1);
3. if all of:
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, X);
   - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at U;
4. if all of:
   - [`loop_decl`](js-text.rofl.md#loop_decl)(D, C);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "entries";
   - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at 0 in File;
   - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at U;
   - unless C [calls the static](js-globals.rofl.md#es_static_call) some key of some name from some release.

`puts`(O, mk(K), Y) if [`map_key`](#map_key)(X, Y) and [`list_use`](js-walk-lists.rofl.md#list_use)(X, O, K).

`el_mem`(U, O, mk(K)) if [`of_map`](#of_map)(U, X) and [`list_use`](js-walk-lists.rofl.md#list_use)(X, O, K).

`puts`(X, `keyed`, Y) if [`map_key`](#map_key)(X, Y) and [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, something).

> `const all = { 12: new A(), 13: new B() }; return all[version]`: asked for "12" it is the row 12, and where that name was put again by
> something no text says (`if (o.version) version = o.version.toString()`), any row

`reads_name`(X, I, C) if all of:
  - [`reads_by`](js-named-calls.rofl.md#reads_by)(C, B, X);
  - a node B [holds the literal](js-dataflow.rofl.md#lit_of) S;
  - [`key_index`](js-structure.rofl.md#key_index)(S, I);
  - an invocation C [is asked of its result](js-jsx.rofl.md#result) some job.

`reads_any`(X, C) if [`unsaid_row`](#unsaid_row)(X, something, C) and an invocation C [is asked of its result](js-jsx.rofl.md#result) some job.

`lands`(V, rs(C)), in the walk if all of:
  - [`unsaid_row`](#unsaid_row)(something, K, C);
  - [`asked`](js-walk-literals.rofl.md#asked)(O, `each`, rs(C));
  - [`literal_obj`](js-bundles.rofl.md#literal_obj)(O);
  - [`has`](js-jsx.rofl.md#has)(O, K, something);
  - [`has`](js-jsx.rofl.md#has)(O, something, V).

<a id="unsaid_row"></a>`unsaid_row`(X, K, C) if all of:
  - [`reads_name`](js-named-calls.rofl.md#reads_name)(X, K, C);
  - [`reads_by`](js-named-calls.rofl.md#reads_by)(C, B, X);
  - a node B [sees](js-dataflow.rofl.md#sees_binder) D;
  - a node L [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`assign`](#assign)(something, L, V);
  - unless a node V [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

> `child() { return Object.create(this, { write: { value: f } }) }`: a method of the class run on what is made from its own object finds
> the member laid on that one. `over_own(CD, K, V)`: on something made from an object of CD lies V under K

<a id="over_own"></a>`over_own`(CD, K, V) either:

1. if [`made_from_own`](#made_from_own)(H, CD) and [`has`](js-jsx.rofl.md#has)(H, K, V);
2. if all of:
   - [`made_from_own`](#made_from_own)(H, CD);
   - a node X [is the value of](js-bundles.rofl.md#takes) a node H;
   - [`puts`](js-bundles.rofl.md#puts)(X, K, V).

<a id="made_from_own"></a>`made_from_own`(H, CD) either:

1. if [`created_from`](js-prototypes.rofl.md#created_from)(H, P) and a node P [is the this of the class](js-prototypes.rofl.md#in_class) CD;
2. if all of:
   - [`created_from`](js-prototypes.rofl.md#created_from)(H, P);
   - a node P [is the value of](js-bundles.rofl.md#takes) a node T;
   - T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

`lands`(V, J), in the walk if [`over_own`](#over_own)(CD, K, V) and [`need`](js-named-calls.rofl.md#need)(any(CD), K, J).

> A PROXY A FUNCTION GIVES BACK, `return new Proxy(o, { get: (t, k) => k === 'run' ? run : t[k] })`: under the name the trap tests lies
> what it gives for it, and the rest is the target's own

<a id="far_proxy"></a>`far_proxy`(P) either:

1. if [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, something) and some function [gives back](js-text.rofl.md#ret) a node P;
2. if all of:
   - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, something);
   - some function [gives back](js-text.rofl.md#ret) a node E;
   - E [is the value of](js-bundles.rofl.md#takes) a node P.

A node is asked at("get", tg(P)) if [`far_proxy`](#far_proxy)(P) and [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, it).

<a id="for_name"></a>`for_name`(far(P), F, 1) if [`far_proxy`](#far_proxy)(P) and [`trap_of`](js-walk-proxy.rofl.md#trap_of)(P, F).

`thing`(P) if [`far_proxy`](#far_proxy)(P).

`born`(P) if [`far_proxy`](#far_proxy)(P).

`has_k`(P, K) if [`far_trap`](#far_trap)(P, F) and [`given_for`](#given_for)(F, K, something).

`lands`(V, J), in the walk if all of:
  - [`far_trap`](#far_trap)(P, F);
  - [`given_for`](#given_for)(F, K, V);
  - [`asked`](js-walk-literals.rofl.md#asked)(P, K, J).

<a id="far_trap"></a>`far_trap`(P, F) if all of:
  - [`far_proxy`](#far_proxy)(P);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, something, H);
  - a node H [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`has`](js-jsx.rofl.md#has)(O, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F.

<a id="given_for"></a>`given_for`(F, K, E) if all of:
  - [`far_trap`](#far_trap)(something, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`ret_holds`](js-walk-proxy.rofl.md#ret_holds)(E, T, `truthy`);
  - [`named_true`](js-walk-proxy.rofl.md#named_true)(T, K).

`given_for`(F, K, V) if all of:
  - [`far_trap`](#far_trap)(something, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`executes_if`](#executes_if)(V, T, `truthy`);
  - E [is the value of](js-bundles.rofl.md#takes) a node V;
  - [`named_true`](js-walk-proxy.rofl.md#named_true)(T, K).

> (and a method of the target's class, run on the proxy, reads there too: `compose() { return new Proxy(this, ..) }`)

`over_own`(CD, K, V) if all of:
  - [`far_trap`](#far_trap)(P, F);
  - [`given_for`](#given_for)(F, K, V);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, T, something);
  - a node T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

A node is asked a job J if all of:
  - [`far_proxy`](#far_proxy)(P);
  - [`lets_whole`](js-walk-proxy.rofl.md#lets_whole)(P);
  - [`proxied`](js-walk-proxy.rofl.md#proxied)(P, it, something);
  - it [is the this of](js-text.rofl.md#this_of) some function;
  - a node P [is asked](js-bundles.rofl.md#does) J.

> `const shown = c.commands.filter(..); shown.push(help); return shown`: the list the host made is the one given back, with what was put in it.
> (only of `filter`: with `map` and `concat` too, every list a function gives back would hold what is put in any, and whole src/vs of vscode
> does not end)

`a_list`(C) if all of:
  - [`list_op`](js-walk-lists.rofl.md#list_op)(C, something, "filter");
  - some function [gives back](js-text.rofl.md#ret) a node V;
  - V [is the value of](js-bundles.rofl.md#takes) a node C.

`puts`(X, `each`, V) if all of:
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - a node X [is the value of](js-bundles.rofl.md#takes) a node C;
  - [`a_list`](js-walk-lists.rofl.md#a_list)(C).

`thing`(C) if [`a_list`](js-walk-lists.rofl.md#a_list)(C) and a node C [is asked](js-bundles.rofl.md#does) put(`each`, something).

> `['open', 'close'].forEach((m) => Object.defineProperty(P, `on${m}`, { get() { .. }, set(f) { .. } }))`: a name glued of a text and
> one of a list walked there, and the function a description gives for a write

`key_text_of`(E, K) if [`name_glued`](#name_glued)(E, K).

<a id="name_glued"></a>`name_glued`(E, K) if all of:
  - [`glued_key`](#glued_key)(E, Y, X, B);
  - [`walks_words`](#walks_words)(X, L);
  - [`nth`](#nth)(L, something, S);
  - [`literal`](#literal)(S, N);
  - `string` is type_of(N);
  - K is concat(Y, concat(N, B)).

<a id="walks_words"></a>`walks_words`(X, L) either:

1. if all of:
   - [`glued_key`](#glued_key)(something, something, X, something);
   - [`loop_use`](js-text.rofl.md#loop_use)(X, L);
   - [`array`](#array)(L);
2. if all of:
   - [`glued_key`](#glued_key)(something, something, X, something);
   - X [finds its name in](js-dataflow.rofl.md#name_scope) Name in some file a node F;
   - [`param`](js-named-calls.rofl.md#param)(F, 0, P) in the value;
   - [`binds`](js-walk.rofl.md#binds)(P, Name) in the value;
   - an invocation C [is given](js-structure.rofl.md#argument_at) at 0 F;
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [names the key](js-structure.rofl.md#prop_name) of L a key W;
   - [`walks_all`](js-prototypes.rofl.md#walks_all)(W);
   - [`array`](#array)(L).

<a id="glued_key"></a>`glued_key`(E, Y, X, B) either:

1. if all of:
   - [`wants_name`](js-prototypes.rofl.md#wants_name)(E);
   - [`template_part`](#template_part)(E, 0, S);
   - [`literal`](#literal)(S, Y);
   - [`template_part`](#template_part)(E, 1, X);
   - [`template_part`](#template_part)(E, 2, T);
   - [`literal`](#literal)(T, B);
   - unless [`template_part`](#template_part)(E, 3, something);
2. if all of:
   - [`wants_name`](js-prototypes.rofl.md#wants_name)(E);
   - [`binary`](#binary)(E, "+", S, X);
   - [`literal`](#literal)(S, A);
   - `string` is type_of(A);
   - B is "";
3. if all of:
   - [`wants_name`](js-prototypes.rofl.md#wants_name)(E);
   - [`binary`](#binary)(E, "+", X, S);
   - [`literal`](#literal)(S, B);
   - `string` is type_of(B);
   - Y is "".

`described`(D, V) if [`has`](js-jsx.rofl.md#has)(D, "set", V) and [`is_descriptor`](js-prototypes.rofl.md#is_descriptor)(D).

`setter`(F) if [`laid_setter`](#laid_setter)(F).

<a id="laid_setter"></a>`laid_setter`(F) if all of:
  - [`is_descriptor`](js-prototypes.rofl.md#is_descriptor)(D);
  - [`has`](js-jsx.rofl.md#has)(D, "set", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

> (what is written is what such a setter is handed. Of a setter of a class, `set value(v) { this._v = v }`, it is not carried: every object of
> the class would hold what is written to any)

An invocation gets at 0 a node V if all of:
  - [`written`](js-text.rofl.md#written)(it);
  - it [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - [`laid_key`](#laid_key)(K);
  - [`assign`](#assign)(X, it, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign).

<a id="laid_key"></a>`laid_key`(K) if some class [holds for its objects](js-prototypes.rofl.md#field) K and S, and [`laid_setter`](#laid_setter)(S).

> A GETTER LAID BY A DESCRIPTION, `Object.defineProperties(f, { client: { get() { .. } } })`, runs where the name is read

<a id="got_asked"></a>`got_asked`(G, rd(T, K)) if all of:
  - [`by_description`](js-named-calls.rofl.md#by_description)(something, K, D);
  - [`has`](js-jsx.rofl.md#has)(D, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) G;
  - G [is asked](js-bundles.rofl.md#does) rd(T, K).

<a id="read_by"></a>`read_by`(R) if [`got_asked`](#got_asked)(something, R).

`enters`(N, G) if all of:
  - [`got_asked`](#got_asked)(G, R);
  - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
  - unless a member N [is only written](js-controlflow.rofl.md#only_written).

