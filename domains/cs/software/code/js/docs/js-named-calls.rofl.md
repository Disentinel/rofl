---
world: js-named-calls
books: code, flow, main, value, walk
default: walk
---

# js-named-calls

> js-named-calls.rofl — A METHOD CALLED BY A NAME THAT IS A VALUE, for the walk of values: the name is found by the walk,
> through lists of names and lists of records; and a function run by `call` or `apply`, or with the arguments its caller was
> handed.
>   key_came[walk](N, K)      the member N is read under the name K, which came from further than its text
>   invokes[walk](C, F, W)    the call C runs F by F's own member W, `call` or `apply`
>   hands_on[walk](C, D, F, P) C hands on from its place D what the function F was handed from its place P
> A METHOD CALLED BY A NAME THAT IS A VALUE: `this[part](x)`, `this[query.method].apply(this, query.args)`. The names the
> text around the key gives are read there; a name that came from further (a record's field, a parameter) is asked of the
> walk, and only a name the object's members have is one

Reads:

- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node), [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [obj_method](js-dataflow.rofl.md#obj_method), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [decl_value](js-dataflow.rofl.md#decl_value), [lit_of](js-dataflow.rofl.md#lit_of), [node_of](js-dataflow.rofl.md#node_of), [param_use](js-dataflow.rofl.md#param_use), [selects](js-dataflow.rofl.md#selects)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [fn_class](js-prototypes.rofl.md#fn_class), [in_class](js-prototypes.rofl.md#in_class), [key_text_of](js-prototypes.rofl.md#key_text_of), [names_in](js-prototypes.rofl.md#names_in), [one_name](js-prototypes.rofl.md#one_name), [one_of](js-prototypes.rofl.md#one_of)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [elem](js-text.rofl.md#elem), [elof](js-text.rofl.md#elof), [has](js-text.rofl.md#has), [rest](js-text.rofl.md#rest), [this_of](js-text.rofl.md#this_of)
- from js-walk: [of_scope](js-walk.rofl.md#of_scope), [open](js-walk.rofl.md#open), [own_mem](js-walk.rofl.md#own_mem), [result](js-walk.rofl.md#result), [tok](js-walk.rofl.md#tok)
- from js-walk-effects: [known](js-walk-effects.rofl.md#known)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at)
- from js-walk-values: [busy](js-walk-values.rofl.md#busy)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="fn_invoker"></a>`fn_invoker`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="ref"></a>`ref`
  - <a id="spread_args"></a>`spread_args`

## Words

What this file calls a node, and what each word stands for:

| word | stands for |
|---|---|
| a function | a node [`fn_node`](js-callgraph.rofl.md#fn_node) holds of |

<a id="key_open"></a>`key_open`(N, KN) if all of:
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(N, KN);
  - [`run_as`](#run_as)(N);
  - unless N [selects](js-dataflow.rofl.md#selects) some key.

<a id="run_as"></a>`run_as`(N) either:

1. if [`call`](#call)(C) and [`callee`](#callee)(C, N);
2. if [`construct`](#construct)(C) and [`callee`](#callee)(C, N) in the value;
3. if all of:
   - [`run_as`](#run_as)(U);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) N.

<a id="mem"></a>`mem`(N, O, K) if all of:
  - [`key_open`](#key_open)(N, KN);
  - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, K);
  - [`object_of`](js-structure.rofl.md#object_of)(N, O).

<a id="named_near"></a>`named_near`(KN) if [`key_open`](#key_open)(something, KN) and [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, something).

<a id="key_at"></a>`key_at`(KN) if [`key_open`](#key_open)(something, KN).

In the flow:

`value_asked`(KN) if [`for_a_call`](#for_a_call)(KN) and [`key_at`](#key_at)(KN).

In the walk:

<a id="key_came"></a>`key_came`(N, K) if all of:
  - [`key_open`](#key_open)(N, KN);
  - a node KN [is found to be](js-walk-values.rofl.md#lit_at) K;
  - [`known`](js-walk-effects.rofl.md#known)(K);
  - unless [`named_near`](#named_near)(KN).

<a id="does"></a>`does`(O, at(K, to(N))) if all of:
  - [`key_came`](#key_came)(N, K);
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`busy`](js-walk-values.rofl.md#busy)(N);
  - unless [`of_scope`](js-walk.rofl.md#of_scope)(O).

<a id="need"></a>`need`(any(CD), K, to(N)) if all of:
  - [`key_came`](#key_came)(N, K);
  - [`object_of`](js-structure.rofl.md#object_of)(N, O);
  - [`in_class`](js-prototypes.rofl.md#in_class)(O, CD);
  - [`busy`](js-walk-values.rofl.md#busy)(N).

> WHAT A LIST HOLDS, asked where a name is looked for in it: `for (const q of this.queue) this[q.method]()`,
> `queue[i].method`. `els(T)` asks of each element what T asks; it goes back with the list to the literal that lists them, or
> to the field that keeps the list, whose elements stand at `el(K)` beside it (js-walk.rofl, A LIST OR A MAP KEPT IN A FIELD).
> Only of a list whose element names what a call runs: every list asked everything is the whole walk again

`does`(X, els(to(E))) if [`names_a`](#names_a)(to(E)) and [`element_of`](#element_of)(E, X).

<a id="asker"></a>`asker`(E) if [`element_of`](#element_of)(E, something).

<a id="element_of"></a>`element_of`(E, X) either:

1. if [`one_of`](js-prototypes.rofl.md#one_of)(E, X);
2. if [`elof`](js-text.rofl.md#elof)(E, X).

`does`(O, at(el(K), T)) if all of:
  - [`mem`](#mem)(X, O, K);
  - [`does`](#does)(X, els(T));
  - unless [`of_scope`](js-walk.rofl.md#of_scope)(O).

`need`(any(CD), el(K), T) if [`own_mem`](js-walk.rofl.md#own_mem)(CD, X, K) and [`does`](#does)(X, els(T)).

<a id="els_at"></a>`els_at`(L, T) either:

1. if [`does`](#does)(L, els(T));
2. if [`open`](js-walk.rofl.md#open)(L, U) and [`j_els`](#j_els)(U, T).

<a id="j_els"></a>`j_els`(U, T) if [`tok`](js-walk.rofl.md#tok)(U) and [`jobs`](#jobs)(U, els(T)).

<a id="full"></a>`full`(U) if [`j_els`](#j_els)(U, something).

<a id="free"></a>`free`(els(T)) if [`does`](#does)(something, els(T)).

`lands`(V, T), in the walk if [`els_at`](#els_at)(L, T) and [`elem`](js-text.rofl.md#elem)(L, V).

> the names stand in the list itself, `this.parts = ["a", "b"]`

<a id="born"></a>`born`(L) if [`names_in`](js-prototypes.rofl.md#names_in)(L, something).

<a id="value_of"></a>`value_of`(X, N, K) either:

1. if all of:
   - [`els_at`](#els_at)(L, T);
   - [`jobs`](#jobs)(T, what(A));
   - [`names_in`](js-prototypes.rofl.md#names_in)(L, K);
   - N is `lit`;
2. if [`does`](#does)(E, what(A)), [`one_name`](js-prototypes.rofl.md#one_name)(E, K), and N is `lit`.

<a id="value_end"></a>`value_end`(E) if [`one_name`](js-prototypes.rofl.md#one_name)(E, something).

> a list made of the elements of another

`does`(X, els(T)) if [`picked`](#picked)(C, X) and [`given_back`](#given_back)(C, els(T)).

<a id="picked"></a>`picked`(C, X) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, W);
  - [`picks_elements`](#picks_elements)(W);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) some node at 0.

<a id="picks_elements"></a>`picks_elements` includes "filter", "slice", "sort", "concat".

> `groupBy(list, "kind")`: under a key K of what it gives stands a list of the elements whose `kind` is K, `kt(K, "kind", T)`.
> An element written with another name there is not in it

`does`(L, N) either:

1. if all of:
   - [`grouped_by`](#grouped_by)(C, L, By);
   - [`given_back`](#given_back)(C, at(K, U));
   - [`jobs`](#jobs)(U, els(T));
   - N is els(kt(K, By, T));
2. if all of:
   - [`grouped_freely`](#grouped_freely)(C, L);
   - [`given_back`](#given_back)(C, at(something, U));
   - [`jobs`](#jobs)(U, els(T));
   - N is els(T).

<a id="jobs"></a>`jobs`(kt(K, By, T), kept(K, By, T)) if [`does`](#does)(something, els(kt(K, By, T))).

<a id="grouped_by"></a>`grouped_by`(C, L, By) if all of:
  - [`grouped`](#grouped)(C, L);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node B at 1;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(B, By).

<a id="grouped_freely"></a>`grouped_freely`(C, L) if [`grouped`](#grouped)(C, L), unless [`grouped_by`](#grouped_by)(C, L, something).

`does`(E, J) either:

1. if [`sorted`](#sorted)(E, K, By, T), [`kind_is`](#kind_is)(E, By, K), and [`jobs`](#jobs)(T, J);
2. if all of:
   - [`sorted`](#sorted)(E, something, By, T);
   - [`has`](js-text.rofl.md#has)(E, By, V);
   - [`jobs`](#jobs)(T, J);
   - unless [`lit_of`](js-dataflow.rofl.md#lit_of)(V, something).

<a id="sorted"></a>`sorted`(E, K, By, T) either:

1. if [`does`](#does)(E, kept(K, By, T)) and [`has`](js-text.rofl.md#has)(E, By, something);
2. if all of:
   - [`open`](js-walk.rofl.md#open)(E, U);
   - [`j_kept`](#j_kept)(U, K, By, T);
   - [`has`](js-text.rofl.md#has)(E, By, something).

`free`(kept(K, By, T)) if [`does`](#does)(something, els(kt(K, By, T))).

<a id="j_kept"></a>`j_kept`(U, K, By, T) if [`jobs`](#jobs)(U, kept(K, By, T)) and [`tok`](js-walk.rofl.md#tok)(U).

`full`(U) if [`j_kept`](#j_kept)(U, something, something, something).

<a id="kind_is"></a>`kind_is`(E, By, K) if [`has`](js-text.rofl.md#has)(E, By, V) and [`lit_of`](js-dataflow.rofl.md#lit_of)(V, K).

<a id="grouped"></a>`grouped`(C, L) if all of:
  - [`call`](#call)(C);
  - [`groups_a_list`](#groups_a_list)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node L at 0.

<a id="groups_a_list"></a>`groups_a_list`(C) either:

1. if [`callee`](#callee)(C, F) in the value and [`ref`](#ref)(F, "groupBy");
2. if [`callee`](#callee)(C, F) in the value and [`prop_name`](js-structure.rofl.md#prop_name)(F, something, "groupBy").

<a id="given_back"></a>`given_back`(C, J) either:

1. if [`does`](#does)(C, J) and [`by_table`](#by_table)(C);
2. if [`result`](js-walk.rofl.md#result)(C, J) and [`by_table`](#by_table)(C).

<a id="by_table"></a>`by_table`(C) either:

1. if [`grouped`](#grouped)(C, something);
2. if [`picked`](#picked)(C, something);
3. if [`small_of`](#small_of)(C, something).

> the jobs in which a name is looked for, however deep

<a id="names_a"></a>`names_a`(T) if [`for_a_call`](#for_a_call)(X) and [`jobs`](#jobs)(T, what(X)).

<a id="for_a_call"></a>`for_a_call`(KN) either:

1. if [`key_at`](#key_at)(KN), unless [`named_near`](#named_near)(KN);
2. if [`small_of`](#small_of)(C, KN), [`does`](#does)(C, what(X)), and [`for_a_call`](#for_a_call)(X).

`names_a`(T) either:

1. if [`names_a`](#names_a)(U) and [`asks_at`](#asks_at)(T, something, U);
2. if [`names_a`](#names_a)(U) and [`jobs`](#jobs)(T, U);
3. if [`jobs`](#jobs)(T, els(something)).

<a id="asks_at"></a>`asks_at`(T, K, U) if [`jobs`](#jobs)(T, at(K, U)).

> `kind.toLowerCase()` of a name is the name in small letters

`does`(X, what(C)) if [`given_back`](#given_back)(C, what(something)) and [`small_of`](#small_of)(C, X).

`value_of`(X, `lit`, K) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - N is the length of S;
  - [`small_to`](#small_to)(S, K, N);
  - N is the length of K.

<a id="small_of"></a>`small_of`(C, X) if [`member_call`](js-callgraph.rofl.md#member_call)(C, X, "toLowerCase").

> the name in small letters is one the members have, met letter by letter

<a id="small_to"></a>`small_to`(S, K, E) either:

1. if all of:
   - [`small_of`](#small_of)(C, something);
   - [`value_of`](#value_of)(C, `lit`, S);
   - `string` is type_of(S);
   - S differs from "";
   - H is the character 0 of S;
   - [`small`](#small)(H, L);
   - [`known_from`](#known_from)(L, K);
   - E is 1;
2. if all of:
   - [`small_to`](#small_to)(S, K, I);
   - N is the length of S;
   - I < N;
   - M is the length of K;
   - I < M;
   - H is the character I of S;
   - L is the character I of K;
   - [`small`](#small)(H, L);
   - E is I + 1.

<a id="known_from"></a>`known_from`(L, K) if [`known`](js-walk-effects.rofl.md#known)(K), K differs from "", and L is the character 0 of K.

<a id="small"></a>`small`(H, L) either:

1. if [`small_letter`](#small_letter)(H, L);
2. if [`small_letter`](#small_letter)(something, H) and L is H;
3. if [`digit_char`](#digit_char)(H) and L is H.

`digit_char` includes "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "_".

`small_letter` lists:

| arg 1 | arg 2 |
|---|---|
| "A" | "a" |
| "B" | "b" |
| "C" | "c" |
| "D" | "d" |
| "E" | "e" |
| "F" | "f" |
| "G" | "g" |
| "H" | "h" |
| "I" | "i" |
| "J" | "j" |
| "K" | "k" |
| "L" | "l" |
| "M" | "m" |
| "N" | "n" |
| "O" | "o" |
| "P" | "p" |
| "Q" | "q" |
| "R" | "r" |
| "S" | "s" |
| "T" | "t" |
| "U" | "u" |
| "V" | "v" |
| "W" | "w" |
| "X" | "x" |
| "Y" | "y" |
| "Z" | "z" |

Declared as facts:

- <a id="digit_char"></a>`digit_char` — rows in this file
- <a id="small_letter"></a>`small_letter` — rows in this file

> `f.call(o, a)`, `f.apply(o, [a])` RUN f WITH `this` SAID BY HAND. The call is a call of f: its arguments are those after
> the first, and the first is what `this` is in a function that belongs to no class, a parameter written `self`

<a id="invokes"></a>`invokes`(C, F, W) either:

1. if all of:
   - [`call`](#call)(C);
   - [`callee`](#callee)(C, N) in the value;
   - [`object_of`](js-structure.rofl.md#object_of)(N, F);
   - [`prop_name`](js-structure.rofl.md#prop_name)(N, something, W);
   - [`fn_invoker`](#fn_invoker)(W);
   - unless a call C [resolves to](js-callgraph.rofl.md#resolves) some function;
   - unless [`a_method_too`](#a_method_too)(W);
2. if all of:
   - [`call`](#call)(C);
   - [`callee`](#callee)(C, N) in the value;
   - [`object_of`](js-structure.rofl.md#object_of)(N, F);
   - [`prop_name`](js-structure.rofl.md#prop_name)(N, something, W);
   - [`fn_invoker`](#fn_invoker)(W);
   - [`a_method_too`](#a_method_too)(W);
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(F, something);
3. if all of:
   - [`call`](#call)(C);
   - [`callee`](#callee)(C, N) in the value;
   - [`object_of`](js-structure.rofl.md#object_of)(N, F);
   - [`prop_name`](js-structure.rofl.md#prop_name)(N, something, W);
   - [`fn_invoker`](#fn_invoker)(W);
   - [`a_method_too`](#a_method_too)(W);
   - [`node_of`](js-dataflow.rofl.md#node_of)(F, a [function](js-callgraph.rofl.md#fn_node) G).

> a class of the program with a method so named, `channel.call(command, arg)`: only what the text shows to be a function is run

<a id="a_method_too"></a>`a_method_too`(W) if all of:
  - [`fn_invoker`](#fn_invoker)(W);
  - a node M [spells](js-structure.rofl.md#key_name) W;
  - some class [has the method](js-dataflow.rofl.md#class_method_of) M.

<a id="callee"></a>`callee`(C, F) if [`invokes`](#invokes)(C, F, something).

<a id="arg"></a>`arg`(C, J, X) either:

1. if all of:
   - [`invokes`](#invokes)(C, something, "call");
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - I > 0;
   - J is I - 1;
2. if all of:
   - [`invokes`](#invokes)(C, something, "apply");
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
   - [`node_of`](js-dataflow.rofl.md#node_of)(L, R);
   - [`array_elem`](js-dataflow.rofl.md#array_elem)(R, J, X);
   - [`array`](#array)(R);
3. if all of:
   - [`invokes`](#invokes)(C, something, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - J is -1;
4. if all of:
   - [`callee`](#callee)(C, N) in the value;
   - [`object_of`](js-structure.rofl.md#object_of)(N, X);
   - [`given_member`](#given_member)(N);
   - J is -1;
   - unless [`invokes`](#invokes)(C, something, something).

> a function put on an object by a write, `api.send = function () { this.x }`: `this` is what the member is read from

<a id="given_member"></a>`given_member`(N) either:

1. if all of:
   - [`given_this`](#given_this)(F);
   - [`assign`](#assign)(something, M, F);
   - [`prop_name`](js-structure.rofl.md#prop_name)(M, something, K);
   - [`mem`](#mem)(N, something, K);
2. if all of:
   - [`given_this`](#given_this)(F);
   - [`assign`](#assign)(something, M, F);
   - [`mem`](#mem)(M, something, K);
   - [`mem`](#mem)(N, something, K).

<a id="param"></a>`param`(T, F, -1) if [`given_this`](#given_this)(F) and [`this_of`](js-text.rofl.md#this_of)(T, F).

> ...and with no call in sight, of the object it was put on: `res.json = function () { this.send() }`

`does`(O, as(F, -1)) if [`put_at`](#put_at)(F, O) and [`tok`](js-walk.rofl.md#tok)(as(F, -1)).

<a id="put_at"></a>`put_at`(F, O) if all of:
  - [`given_this`](#given_this)(F);
  - [`assign`](#assign)(something, M, F);
  - [`object_of`](js-structure.rofl.md#object_of)(M, O).

<a id="given_this"></a>`given_this`(F) if all of:
  - [`says_this`](#says_this)(F);
  - unless [`class_method`](js-dataflow.rofl.md#class_method)(something, F);
  - unless [`obj_method`](js-dataflow.rofl.md#obj_method)(something, F);
  - unless [`fn_class`](js-prototypes.rofl.md#fn_class)(F).

<a id="says_this"></a>`says_this`(F) if [`this_of`](js-text.rofl.md#this_of)(something, F).

> WHAT A FUNCTION WAS HANDED IS HANDED ON WHOLE: `g(...args)` with its rest parameter, `g.apply(this, arguments)`. The
> argument I of the inner call is what stood at I of the outer one, `nth(F, I)`

`arg`(C, J, nth(F, N)) if [`hands_on`](#hands_on)(C, D, F, P), [`place_no`](#place_no)(K), J is D + K, and N is P + K.

`param`(nth(F, N), F, N) if [`hands_on`](#hands_on)(something, something, F, P), [`place_no`](#place_no)(K), and N is P + K.

> only where the call says whom it runs: a function that is itself handed in (`run(fn, ...args) { fn(...args) }`) runs with
> the arguments of its own call and no other's, and this one name for all of them would mix the calls of `run`

<a id="hands_on"></a>`hands_on`(C, D, F, P) if all of:
  - [`hands_all`](#hands_all)(C, D, F, P);
  - [`runs_what`](#runs_what)(C, N);
  - [`names_whom`](#names_whom)(N).

<a id="runs_what"></a>`runs_what`(C, N) either:

1. if all of:
   - [`hands_all`](#hands_all)(C, something, something, something);
   - [`callee`](#callee)(C, N);
   - unless [`invoker`](#invoker)(N);
2. if all of:
   - [`hands_all`](#hands_all)(C, something, something, something);
   - [`construct`](#construct)(C);
   - [`callee`](#callee)(C, N) in the value.

<a id="invoker"></a>`invoker`(N) if [`invokes`](#invokes)(C, something, something) and [`callee`](#callee)(C, N) in the value.

> (`list.push(...items)` is no such call: it fills a list, js-text.rofl, A CONTAINER BY KEY)

<a id="names_whom"></a>`names_whom`(N) if all of:
  - [`runs_what`](#runs_what)(something, N);
  - [`object_of`](js-structure.rofl.md#object_of)(N, something);
  - unless [`fills`](#fills)(N).

<a id="fills"></a>`fills`(N) if [`prop_name`](js-structure.rofl.md#prop_name)(N, something, W) and [`adds`](js-text.rofl.md#adds)(W, something).

`names_whom`(N) either:

1. if all of:
   - [`runs_what`](#runs_what)(something, N);
   - [`node_of`](js-dataflow.rofl.md#node_of)(N, G);
   - [`fn_value`](js-surface.rofl.md#fn_value)(G);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at a node N;
2. if all of:
   - [`runs_what`](#runs_what)(something, N);
   - [`node_of`](js-dataflow.rofl.md#node_of)(N, G);
   - a node G [is a class](js-dataflow.rofl.md#class_like);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at a node N;
3. if [`runs_what`](#runs_what)(something, N) and [`cls`](js-prototypes.rofl.md#cls)(N).

<a id="hands_all"></a>`hands_all`(C, D, F, P) if all of:
  - [`spread_args`](#spread_args)(C, D, X);
  - [`rest`](js-text.rofl.md#rest)(X, F, P);
  - unless [`invokes`](#invokes)(C, something, something).

`hands_all`(C, D, F, 0) if all of:
  - [`spread_args`](#spread_args)(C, D, X);
  - [`ref`](#ref)(X, "arguments");
  - F [is nearest to](#nearest_v) a node C;
  - unless [`invokes`](#invokes)(C, something, something).

`hands_all`(C, 0, F, P) if all of:
  - [`invokes`](#invokes)(C, something, "apply");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`hands_all`(C, 0, F, 0) if all of:
  - [`invokes`](#invokes)(C, something, "apply");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`ref`](#ref)(X, "arguments");
  - F [is nearest to](#nearest_v) C.

`hands_all`(C, J, F, P) if all of:
  - [`invokes`](#invokes)(C, something, "call");
  - [`spread_args`](#spread_args)(C, D, X);
  - D > 0;
  - J is D - 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`place_no` includes 0, 1, 2, 3, 4, 5.

Declared as facts:

- <a id="place_no"></a>`place_no` — rows in this file

