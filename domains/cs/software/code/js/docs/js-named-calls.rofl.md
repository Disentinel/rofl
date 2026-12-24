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

- from js-callgraph, in the code: [fn_node](js-callgraph.rofl.md#fn_node), [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [destructures_at](js-dataflow.rofl.md#destructures_at), [obj_method](js-dataflow.rofl.md#obj_method), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [decl_value](js-dataflow.rofl.md#decl_value), [is_param](js-dataflow.rofl.md#is_param), [key_at](js-dataflow.rofl.md#key_at), [lit_of](js-dataflow.rofl.md#lit_of), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [node_of](js-dataflow.rofl.md#node_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [known](js-jsx.rofl.md#known), [mem](js-jsx.rofl.md#mem), [runs_plain](js-jsx.rofl.md#runs_plain)
- from js-libraries: [does](js-libraries.rofl.md#does), [rd_t](js-libraries.rofl.md#rd_t)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [created_from](js-prototypes.rofl.md#created_from), [ctor](js-prototypes.rofl.md#ctor), [described](js-prototypes.rofl.md#described), [fn_class](js-prototypes.rofl.md#fn_class), [in_class](js-prototypes.rofl.md#in_class), [key_text_of](js-prototypes.rofl.md#key_text_of), [names_in](js-prototypes.rofl.md#names_in), [new_said](js-prototypes.rofl.md#new_said), [one_name](js-prototypes.rofl.md#one_name), [one_of](js-prototypes.rofl.md#one_of), [proto](js-prototypes.rofl.md#proto)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [elof](js-text.rofl.md#elof), [is_fn](js-text.rofl.md#is_fn), [rest](js-text.rofl.md#rest), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written)
- from js-walk: [above](js-walk.rofl.md#above), [asked](js-walk.rofl.md#asked), [class_of](js-walk.rofl.md#class_of), [ends_at](js-walk.rofl.md#ends_at), [in_literal](js-walk.rofl.md#in_literal), [inner](js-walk.rofl.md#inner), [j_full](js-walk.rofl.md#j_full), [leads](js-walk.rofl.md#leads), [makes](js-walk.rofl.md#makes), [of](js-walk.rofl.md#of), [of_scope](js-walk.rofl.md#of_scope), [open](js-walk.rofl.md#open), [own_mem](js-walk.rofl.md#own_mem), [put_on](js-walk.rofl.md#put_on), [src](js-walk.rofl.md#src), [tok_b](js-walk.rofl.md#tok_b)
- from js-walk-effects: [busy](js-walk-effects.rofl.md#busy)
- from js-walk-throws: [tok](js-walk-throws.rofl.md#tok)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at)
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

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="jobs"></a>Kt(K, By, T) hands on kept(K, By, T) if some node [is asked](js-libraries.rofl.md#does) els(kt(K, By, T)).

<a id="key_open"></a>`key_open`(N, KN) if all of:
  - a node N [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - [`run_as`](#run_as)(N);
  - unless N [selects](js-dataflow.rofl.md#selects) some key.

<a id="run_as"></a>`run_as`(N) either:

1. if [`call`](#call)(C) and an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
2. if [`construct`](#construct)(C) and [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
3. if all of:
   - [`run_as`](#run_as)(U);
   - a node U [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) a node N.

A node reads the key of a node O a key K if all of:
  - [`key_open`](#key_open)(it, KN);
  - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, K);
  - it [reads a key of](js-structure.rofl.md#object_of) O.

<a id="named_near"></a>`named_near`(KN) if [`key_open`](#key_open)(something, KN) and [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, something).

`key_at`(KN), in the walk if [`key_open`](#key_open)(something, KN).

In the flow:

`value_asked`(KN) if [`for_a_call`](#for_a_call)(KN) and [`key_at`](js-dataflow.rofl.md#key_at)(KN) in the walk.

In the walk:

<a id="key_came"></a>`key_came`(N, K) if all of:
  - [`key_open`](#key_open)(N, KN);
  - a node KN [is found to be](js-walk-values.rofl.md#lit_at) K;
  - K [is asked for](js-jsx.rofl.md#known);
  - unless [`named_near`](#named_near)(KN).

A node is asked at(K, to(a node N)) if all of:
  - [`key_came`](#key_came)(N, K);
  - N [reads a key of](js-structure.rofl.md#object_of) it;
  - N [is asked something](js-walk-effects.rofl.md#busy);
  - unless it [is the this of some class](js-walk.rofl.md#of_scope).

<a id="need"></a>`need`(any(CD), K, to(N)) if all of:
  - [`key_came`](#key_came)(N, K);
  - a node N [reads a key of](js-structure.rofl.md#object_of) a node O;
  - O [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - N [is asked something](js-walk-effects.rofl.md#busy).

> WHAT A LIST HOLDS, asked where a name is looked for in it: `for (const q of this.queue) this[q.method]()`,
> `queue[i].method`. `els(T)` asks of each element what T asks; it goes back with the list to the literal that lists them, or
> to the field that keeps the list, whose elements stand at `el(K)` beside it (js-walk.rofl, A LIST OR A MAP KEPT IN A FIELD).
> Only of a list whose element names what a call runs: every list asked everything is the whole walk again

A node is asked els(to(E)) if [`names_a`](#names_a)(to(E)) and [`element_of`](#element_of)(E, it).

<a id="asker"></a>`asker`(E) if [`element_of`](#element_of)(E, something).

<a id="element_of"></a>`element_of`(E, X) either:

1. if [`one_of`](js-prototypes.rofl.md#one_of)(E, X);
2. if E [is an element of](js-text.rofl.md#elof) X.

A node is asked at(el(a key K), T) if all of:
  - a node X [reads the key](js-jsx.rofl.md#mem) of it K;
  - X [is asked](js-libraries.rofl.md#does) els(T);
  - unless it [is the this of some class](js-walk.rofl.md#of_scope).

`need`(any(CD), el(K), T) if a class CD [reads its own key](js-walk.rofl.md#own_mem) X and K, and X [is asked](js-libraries.rofl.md#does) els(T).

<a id="els_at"></a>`els_at`(L, T) if a node L [is asked](js-libraries.rofl.md#does) els(T).

`els_at`(L, T) if a node L [opens](js-walk.rofl.md#open) a job U and [`j_els`](#j_els)(U, T).

`els_at`(L, X) if a node L [meets](#at_obj) a job T and [`els_in`](#els_in)(T, X).

<a id="els_in"></a>`els_in`(T, X) either:

1. if [`j_els`](#j_els)(T, X);
2. if T [holds the job](js-walk.rofl.md#j_full) U and [`els_in`](#els_in)(U, X).

<a id="j_els"></a>`j_els`(U, T) if a job U [is a door](js-walk.rofl.md#tok_b) and U [hands on](#jobs) els(T).

<a id="full"></a>A job holds work if [`j_els`](#j_els)(it, something).

<a id="free"></a>`free`(els(T)) if some node [is asked](js-libraries.rofl.md#does) els(T).

`lands`(V, T), in the walk if [`els_at`](#els_at)(L, T) and [`elem`](js-jsx.rofl.md#elem)(L, V).

> the names stand in the list itself, `this.parts = ["a", "b"]`

<a id="born"></a>`born`(L) if [`names_in`](js-prototypes.rofl.md#names_in)(L, something).

<a id="value_of"></a>`value_of`(X, N, K) either:

1. if all of:
   - [`els_at`](#els_at)(L, T);
   - a job T [hands on](#jobs) what(A);
   - [`names_in`](js-prototypes.rofl.md#names_in)(L, K);
   - N is `lit`;
2. if all of:
   - a node E [is asked](js-libraries.rofl.md#does) what(A);
   - [`one_name`](js-prototypes.rofl.md#one_name)(E, K);
   - N is `lit`.

<a id="value_end"></a>`value_end`(E) if [`one_name`](js-prototypes.rofl.md#one_name)(E, something).

> a list made of the elements of another

A node is asked els(T) if [`picked`](#picked)(C, it) and [`given_back`](#given_back)(C, els(T)).

<a id="picked"></a>`picked`(C, X) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X a key W;
  - [`picks_elements`](#picks_elements)(W);
  - C [passes](js-dataflow.rofl.md#arg_at) some node at 0.

<a id="picks_elements"></a>`picks_elements` includes "filter", "slice", "sort", "concat".

> `groupBy(list, "kind")`: under a key K of what it gives stands a list of the elements whose `kind` is K, `kt(K, "kind", T)`.
> An element written with another name there is not in it

A node L is asked a job N either:

1. if all of:
   - [`grouped_by`](#grouped_by)(C, L, By);
   - [`given_back`](#given_back)(C, at(K, U));
   - a job U [hands on](#jobs) els(T);
   - N is els(kt(K, By, T));
2. if all of:
   - [`grouped_freely`](#grouped_freely)(C, L);
   - [`given_back`](#given_back)(C, at(something, U));
   - a job U [hands on](#jobs) els(T);
   - N is els(T).

`looked`(R) if [`grouped`](#grouped)(C, something) and [`given_back`](#given_back)(C, at(something, R)).

<a id="grouped_by"></a>`grouped_by`(C, L, By) if all of:
  - [`grouped`](#grouped)(C, L);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node B at 1;
  - B [holds the literal](js-dataflow.rofl.md#lit_of) By.

<a id="grouped_freely"></a>`grouped_freely`(C, L) if [`grouped`](#grouped)(C, L), unless [`grouped_by`](#grouped_by)(C, L, something).

A node E is asked a job J either:

1. if all of:
   - [`sorted`](#sorted)(E, K, By, T);
   - [`kind_is`](#kind_is)(E, By, K);
   - a job T [hands on](#jobs) J;
2. if all of:
   - [`sorted`](#sorted)(E, something, By, T);
   - [`has`](js-jsx.rofl.md#has)(E, By, V);
   - a job T [hands on](#jobs) J;
   - unless a node V [holds the literal](js-dataflow.rofl.md#lit_of) some literal.

<a id="sorted"></a>`sorted`(E, K, By, T) either:

1. if a node E [is asked](js-libraries.rofl.md#does) kept(K, By, T) and [`has`](js-jsx.rofl.md#has)(E, By, something);
2. if all of:
   - a node E [opens](js-walk.rofl.md#open) a job U;
   - [`j_kept`](#j_kept)(U, K, By, T);
   - [`has`](js-jsx.rofl.md#has)(E, By, something).

`free`(kept(K, By, T)) if some node [is asked](js-libraries.rofl.md#does) els(kt(K, By, T)).

`sorted`(E, K, By, X) if all of:
  - [`has`](js-jsx.rofl.md#has)(E, By, something);
  - a node E [meets](#at_obj) a job T;
  - [`kept_in`](#kept_in)(T, K, By, X).

<a id="kept_in"></a>`kept_in`(T, K, By, X) either:

1. if [`j_kept`](#j_kept)(T, K, By, X);
2. if T [holds the job](js-walk.rofl.md#j_full) U and [`kept_in`](#kept_in)(U, K, By, X).

<a id="j_kept"></a>`j_kept`(U, K, By, T) if a job U [hands on](#jobs) kept(K, By, T) and U [is a door](js-walk.rofl.md#tok_b).

A job holds work if [`j_kept`](#j_kept)(it, something, something, something).

<a id="kind_is"></a>`kind_is`(E, By, K) if [`has`](js-jsx.rofl.md#has)(E, By, V) and a node V [holds the literal](js-dataflow.rofl.md#lit_of) K.

<a id="grouped"></a>`grouped`(C, L) if all of:
  - [`call`](#call)(C);
  - [`groups_a_list`](#groups_a_list)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node L at 0.

<a id="groups_a_list"></a>`groups_a_list`(C) either:

1. if [`callee`](js-jsx.rofl.md#callee)(C, F) in the value and [`ref`](#ref)(F, "groupBy");
2. if [`callee`](js-jsx.rofl.md#callee)(C, F) in the value and a node F [names the key](js-structure.rofl.md#prop_name) of some node "groupBy".

<a id="given_back"></a>`given_back`(C, J) either:

1. if a node C [is asked](js-libraries.rofl.md#does) a job J and [`by_table`](#by_table)(C);
2. if an invocation C [is asked of its result](#result) J and [`by_table`](#by_table)(C).

<a id="by_table"></a>`by_table`(C) either:

1. if [`grouped`](#grouped)(C, something);
2. if [`picked`](#picked)(C, something);
3. if [`small_of`](#small_of)(C, something).

> the jobs in which a name is looked for, however deep

<a id="names_a"></a>`names_a`(T) if [`for_a_call`](#for_a_call)(X) and a job T [hands on](#jobs) what(X).

<a id="for_a_call"></a>`for_a_call`(KN) either:

1. if [`key_at`](js-dataflow.rofl.md#key_at)(KN) in the walk, unless [`named_near`](#named_near)(KN);
2. if all of:
   - [`small_of`](#small_of)(C, KN);
   - a node C [is asked](js-libraries.rofl.md#does) what(X);
   - [`for_a_call`](#for_a_call)(X).

`names_a`(T) if [`names_a`](#names_a)(U) and [`asks_at`](#asks_at)(T, something, U).

`names_a`(T) if [`names_a`](#names_a)(U) and a job T [hands on](#jobs) a job U.

`names_a`(T) if a job T [hands on](#jobs) els(something).

`names_a`(rd(T, K)) if rd(T, K) [waits on a key](js-libraries.rofl.md#rd_t) and [`names_k`](#names_k)(T, K).

<a id="names_k"></a>`names_k`(T, K) either:

1. if [`names_a`](#names_a)(U) and [`asks_at`](#asks_at)(T, K, U);
2. if T [holds the job](js-walk.rofl.md#j_full) U and [`names_k`](#names_k)(U, K).

<a id="asks_at"></a>`asks_at`(T, K, U) if a job T [hands on](#jobs) at(K, U).

> `kind.toLowerCase()` of a name is the name in small letters

A node is asked what(C) if [`given_back`](#given_back)(C, what(something)) and [`small_of`](#small_of)(C, it).

`value_of`(X, `lit`, K) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - N is the length of S;
  - [`small_to`](#small_to)(S, K, N).

<a id="small_of"></a>`small_of`(C, X) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "toLowerCase".

> a name with no capital in it is its own small form

`value_of`(X, `lit`, S) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(a key S);
  - [`no_capital`](#no_capital)(S);
  - S [is asked for](js-jsx.rofl.md#known).

<a id="no_capital"></a>`no_capital`(S) if all of:
  - [`to_small`](#to_small)(S);
  - 1 is the number of segments of S split by "A";
  - 1 is the number of segments of S split by "B";
  - 1 is the number of segments of S split by "C";
  - 1 is the number of segments of S split by "D";
  - 1 is the number of segments of S split by "E";
  - 1 is the number of segments of S split by "F";
  - 1 is the number of segments of S split by "G";
  - 1 is the number of segments of S split by "H";
  - 1 is the number of segments of S split by "I";
  - 1 is the number of segments of S split by "J";
  - 1 is the number of segments of S split by "K";
  - 1 is the number of segments of S split by "L";
  - 1 is the number of segments of S split by "M";
  - 1 is the number of segments of S split by "N";
  - 1 is the number of segments of S split by "O";
  - 1 is the number of segments of S split by "P";
  - 1 is the number of segments of S split by "Q";
  - 1 is the number of segments of S split by "R";
  - 1 is the number of segments of S split by "S";
  - 1 is the number of segments of S split by "T";
  - 1 is the number of segments of S split by "U";
  - 1 is the number of segments of S split by "V";
  - 1 is the number of segments of S split by "W";
  - 1 is the number of segments of S split by "X";
  - 1 is the number of segments of S split by "Y";
  - 1 is the number of segments of S split by "Z".

<a id="to_small"></a>`to_small`(S) if all of:
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - S differs from "".

> of one with a capital it is a name the members have, as long, with the same first and last letter, and then met letter by letter

<a id="small_to"></a>`small_to`(S, K, E) either:

1. if [`small_key`](#small_key)(S, N, L, Z), [`known_as`](#known_as)(N, L, Z, K), and E is 1;
2. if all of:
   - [`small_to`](#small_to)(S, K, I);
   - N is the length of S;
   - I < N;
   - H is the character I of S;
   - L is the character I of K;
   - [`small`](#small)(H, L);
   - E is I + 1.

<a id="small_key"></a>`small_key`(S, N, L, Z) if all of:
  - [`capital_in`](#capital_in)(S);
  - N is the length of S;
  - H is the character 0 of S;
  - [`small`](#small)(H, L);
  - E is N - 1;
  - G is the character E of S;
  - [`small`](#small)(G, Z).

<a id="capital_in"></a>`capital_in`(S) if all of:
  - [`to_small`](#to_small)(S);
  - [`small_letter`](#small_letter)(H, something);
  - N is the number of segments of S split by H;
  - N > 1.

<a id="known_as"></a>`known_as`(N, L, Z, K) if all of:
  - a key K [is asked for](js-jsx.rofl.md#known);
  - `string` is type_of(K);
  - K differs from "";
  - N is the length of K;
  - L is the character 0 of K;
  - E is N - 1;
  - Z is the character E of K.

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

<a id="invokes"></a>An invocation C runs through a node F by a name W either:

1. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) F;
   - N [names the key](js-structure.rofl.md#prop_name) of some node W;
   - [`fn_invoker`](#fn_invoker)(W);
   - unless C [resolves to](js-callgraph.rofl.md#resolves) some function;
   - unless [`a_method_too`](#a_method_too)(W);
2. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) F;
   - N [names the key](js-structure.rofl.md#prop_name) of some node W;
   - [`fn_invoker`](#fn_invoker)(W);
   - [`a_method_too`](#a_method_too)(W);
   - F [has the computed key](js-dataflow.rofl.md#computed_key) some node;
3. if all of:
   - [`call`](#call)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) F;
   - N [names the key](js-structure.rofl.md#prop_name) of some node W;
   - [`fn_invoker`](#fn_invoker)(W);
   - [`a_method_too`](#a_method_too)(W);
   - F [holds the node](js-dataflow.rofl.md#node_of) G;
   - G is a [function](js-callgraph.rofl.md#fn_node).

> a class of the program with a method so named, `channel.call(command, arg)`: only what the text shows to be a function is run

<a id="a_method_too"></a>`a_method_too`(W) if all of:
  - [`fn_invoker`](#fn_invoker)(W);
  - a node M [spells](js-structure.rofl.md#key_name) W;
  - some class [has the method](js-dataflow.rofl.md#class_method_of) M.

An invocation calls what is at a node F if it [runs through](#invokes) F by some name.

An invocation C gets at an index J a node X either:

1. if all of:
   - C [runs through](#invokes) some node by "call";
   - C [passes](js-dataflow.rofl.md#arg_at) X at an index I;
   - I > 0;
   - J is I - 1;
2. if all of:
   - C [runs through](#invokes) some node by "apply";
   - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
   - L [holds the node](js-dataflow.rofl.md#node_of) R;
   - R [has the element](js-dataflow.rofl.md#array_elem) at J X;
   - [`array`](#array)(R);
3. if all of:
   - C [runs through](#invokes) some node by some name;
   - C [passes](js-dataflow.rofl.md#arg_at) X at 0;
   - J is -1;
4. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [reads a key of](js-structure.rofl.md#object_of) X;
   - [`given_member`](#given_member)(N);
   - J is -1;
   - unless C [runs through](#invokes) some node by some name.

> a function put on an object by a write, `api.send = function () { this.x }`: `this` is what the member is read from

<a id="given_member"></a>`given_member`(N) either:

1. if all of:
   - [`given_this`](#given_this)(F);
   - [`assign`](#assign)(something, M, F);
   - a node M [names the key](js-structure.rofl.md#prop_name) of some node a key K;
   - a node N [reads the key](js-jsx.rofl.md#mem) of some node K;
2. if all of:
   - [`given_this`](#given_this)(F);
   - [`assign`](#assign)(something, M, F);
   - a node M [reads the key](js-jsx.rofl.md#mem) of some node a key K;
   - a node N [reads the key](js-jsx.rofl.md#mem) of some node K.

<a id="param"></a>`param`(T, F, -1) if [`given_this`](#given_this)(F) and a node T [is the this of](js-text.rofl.md#this_of) F.

> ...and with no call in sight, of the object it was put on: `res.json = function () { this.send() }`

A node is asked as(F, -1) if [`put_at`](#put_at)(F, it) and as(F, -1) [is a job of its own](js-walk-throws.rofl.md#tok).

<a id="put_at"></a>`put_at`(F, O) if all of:
  - [`given_this`](#given_this)(F);
  - [`assign`](#assign)(something, M, F);
  - a node M [reads a key of](js-structure.rofl.md#object_of) a node O.

> ...or put there by its name, `app.start = start`, `const app = { start }`

`put_at`(F, O) if [`by_name`](#by_name)(F, something, O).

`given_member`(N) if [`by_name`](#by_name)(something, K, something) and a node N [reads the key](js-jsx.rofl.md#mem) of some node a key K.

<a id="by_name"></a>`by_name`(F, K, O) either:

1. if all of:
   - [`given_this`](#given_this)(F);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - V differs from F;
2. if all of:
   - [`given_this`](#given_this)(F);
   - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
   - [`assign`](#assign)(something, M, V);
   - V differs from F;
   - a node M [reads a key of](js-structure.rofl.md#object_of) O;
   - M [names the key](js-structure.rofl.md#prop_name) of some node K.

> `Object.defineProperties(o, { k: { get() { this.x } } })`: a member of o by a description; `this` in it is o

`put_at`(F, O) if [`describes`](#describes)(F, O).

`param`(T, F, -1) if [`describes`](#describes)(F, something) and a node T [is the this of](js-text.rofl.md#this_of) F.

<a id="describes"></a>`describes`(F, O) if all of:
  - [`description`](#description)(O, D);
  - [`described`](js-prototypes.rofl.md#described)(D, V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) F;
  - F [is a function value](js-surface.rofl.md#fn_value).

<a id="description"></a>`description`(O, D) either:

1. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - unless O [names the key](js-structure.rofl.md#prop_name) of some node "prototype";
2. if [`described_by`](#described_by)(C, O, something, D), unless a node O [names the key](js-structure.rofl.md#prop_name) of some node "prototype".

> the descriptions of `Object.defineProperties(o, L)`: written in place, or in a constant and filled later, `L[m] = { value: f }`

<a id="described_by"></a>`described_by`(C, O, K, D) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - L [holds the node](js-dataflow.rofl.md#node_of) N;
  - [`described_in`](#described_in)(N, K, D).

<a id="described_in"></a>`described_in`(N, K, D) either:

1. if [`list_of_these`](#list_of_these)(N) and [`has`](js-jsx.rofl.md#has)(N, K, D);
2. if all of:
   - [`list_of_these`](#list_of_these)(N);
   - a node X [holds the node](js-dataflow.rofl.md#node_of) N;
   - [`named_store`](#named_store)(X, K, D).

<a id="list_of_these"></a>`list_of_these`(N) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - L [holds the node](js-dataflow.rofl.md#node_of) N.

> `o[m] = v`, the names m is by the text around it

<a id="named_store"></a>`named_store`(O, K, V) if all of:
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) KN;
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, K).

`puts`(O, K, V) if [`by_description`](#by_description)(O, K, D) and [`described`](js-prototypes.rofl.md#described)(D, V).

> a function put on o is run, too, on what is made from o: `const res = Object.create(base)`, `this` in `base.send` is res

`put_at`(F, C) if all of:
  - [`put_at`](#put_at)(F, O);
  - a node O [holds the node](js-dataflow.rofl.md#node_of) N;
  - [`base_node`](#base_node)(C, N).

<a id="base_node"></a>`base_node`(C, N) if [`created_from`](js-prototypes.rofl.md#created_from)(C, P) and a node P [holds the node](js-dataflow.rofl.md#node_of) N.

<a id="by_description"></a>`by_description`(C, K, D) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`has`](js-jsx.rofl.md#has)(L, K, D).

<a id="getter"></a>A node is a getter if all of:
  - [`by_description`](#by_description)(something, something, D);
  - [`has`](js-jsx.rofl.md#has)(D, "get", V);
  - a node V [holds the node](js-dataflow.rofl.md#node_of) it;
  - it [is a function value](js-surface.rofl.md#fn_value).

`by_description`(O, K, D) either:

1. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) a node N at 1;
   - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(N, K);
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - unless [`proto`](js-prototypes.rofl.md#proto)(O, something);
2. if [`described_as`](#described_as)(O, K, D), unless [`proto`](js-prototypes.rofl.md#proto)(O, something).

<a id="described_as"></a>`described_as`(O, K, D) if [`described_by`](#described_by)(something, O, K, D).

`puts`(O, K, V) if [`named_store`](#named_store)(O, K, V).

<a id="given_this"></a>`given_this`(F) if all of:
  - [`says_this`](#says_this)(F);
  - unless some class [has the open method](js-dataflow.rofl.md#class_method) F;
  - unless [`obj_method`](js-dataflow.rofl.md#obj_method)(something, F);
  - unless [`fn_class`](js-prototypes.rofl.md#fn_class)(F).

<a id="says_this"></a>`says_this`(F) if some node [is the this of](js-text.rofl.md#this_of) F.

> WHAT A FUNCTION WAS HANDED IS HANDED ON WHOLE: `g(...args)` with its rest parameter, `g.apply(this, arguments)`. The
> argument I of the inner call is what stood at I of the outer one, `nth(F, I)`

An invocation gets at an index J nth(F, N) if [`hands_on`](#hands_on)(it, D, F, P), [`place_no`](#place_no)(K), J is D + K, and N is P + K.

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
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - unless [`invoker`](#invoker)(N);
2. if all of:
   - [`hands_all`](#hands_all)(C, something, something, something);
   - [`construct`](#construct)(C);
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

<a id="invoker"></a>`invoker`(N) if an invocation C [runs through](#invokes) some node by some name and [`callee`](js-jsx.rofl.md#callee)(C, N) in the value.

> (`list.push(...items)` is no such call: it fills a list, js-text.rofl, A CONTAINER BY KEY)

<a id="names_whom"></a>`names_whom`(N) if all of:
  - [`runs_what`](#runs_what)(something, N);
  - a node N [reads a key of](js-structure.rofl.md#object_of) some node;
  - unless [`fills`](#fills)(N).

<a id="fills"></a>`fills`(N) if a node N [names the key](js-structure.rofl.md#prop_name) of some node a key W and [`adds`](js-text.rofl.md#adds)(W, something).

`names_whom`(N) either:

1. if all of:
   - [`runs_what`](#runs_what)(something, N);
   - a node N [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a function value](js-surface.rofl.md#fn_value);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at N;
2. if all of:
   - [`runs_what`](#runs_what)(something, N);
   - a node N [holds the node](js-dataflow.rofl.md#node_of) G;
   - G [is a class](js-dataflow.rofl.md#class_like);
   - unless some function [uses](js-dataflow.rofl.md#param_use) some name at N;
3. if [`runs_what`](#runs_what)(something, N) and a class N [stands as a class](js-prototypes.rofl.md#cls).

<a id="hands_all"></a>`hands_all`(C, D, F, P) if all of:
  - [`spread_args`](#spread_args)(C, D, X);
  - [`rest`](js-text.rofl.md#rest)(X, F, P);
  - unless an invocation C [runs through](#invokes) some node by some name.

`hands_all`(C, D, F, 0) if all of:
  - [`spread_args`](#spread_args)(C, D, X);
  - [`ref`](#ref)(X, "arguments");
  - F [is nearest to](#nearest_v) a node C;
  - unless C [runs through](#invokes) some node by some name.

`hands_all`(C, 0, F, P) if all of:
  - an invocation C [runs through](#invokes) some node by "apply";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`hands_all`(C, 0, F, 0) if all of:
  - an invocation C [runs through](#invokes) some node by "apply";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`ref`](#ref)(X, "arguments");
  - F [is nearest to](#nearest_v) C.

`hands_all`(C, J, F, P) if all of:
  - an invocation C [runs through](#invokes) some node by "call";
  - [`spread_args`](#spread_args)(C, D, X);
  - D > 0;
  - J is D - 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`place_no` includes 0, 1, 2, 3, 4, 5.

Declared as facts:

- <a id="place_no"></a>`place_no` — rows in this file

> THE CLASS OF A `new` THAT CAME FROM FURTHER: `new context.Reply(res)`, `new this.runnerClass(suite)`, `new this.constructor(x)`. The
> walk asks what is made as it asks what is run

An invocation calls what is at a node X if [`new_open`](#new_open)(it, X).

`new_at`(E) if [`new_open`](#new_open)(E, something), unless [`made_as_this`](#made_as_this)(E, something).

> `new this.constructor(this.client)` is another object of the class of `this`, asked as `this` is

<a id="takes"></a>A node is the value of a node T if [`made_as_this`](#made_as_this)(it, T).

<a id="made_as_this"></a>`made_as_this`(E, T) if all of:
  - [`new_open`](#new_open)(E, X);
  - a node X [names the key](js-structure.rofl.md#prop_name) of a node T "constructor";
  - T [is the this of](js-text.rofl.md#this_of) some function.

> ...and what it is handed of `this` is what `this` was made with

<a id="own_again"></a>`own_again`(E, X) if all of:
  - [`made_as_this`](#made_as_this)(E, something);
  - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - X [reads a key of](js-structure.rofl.md#object_of) a node T;
  - T [is the this of](js-text.rofl.md#this_of) some function.

<a id="new_open"></a>`new_open`(E, X) either:

1. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
   - a node X [reads a key of](js-structure.rofl.md#object_of) some node;
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
2. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D;
   - D [takes its value from](js-dataflow.rofl.md#decl_value) some node;
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
3. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](js-jsx.rofl.md#callee)(E, X) in the value;
   - [`param`](#param)(X, something, something);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E).

A node

- makes an object of a class CD if CD [is asked](js-libraries.rofl.md#does) run(it) and CD [stands as a class](js-prototypes.rofl.md#cls).
- is asked a job J if all of:
  - [`need`](#need)(O, "constructor", J);
  - an object O [is made of](js-walk.rofl.md#class_of) a class B;
  - [`stands_as`](#stands_as)(O, B, it).

<a id="stands_as"></a>`stands_as`(O, B, N) either:

1. if an object O [is made of](js-walk.rofl.md#class_of) a class B and N is B;
2. if N [stands on](js-walk.rofl.md#above) a class B and O is any(B).

> A FUNCTION WITH FUNCTIONS OF ITS OWN: `create.match = (a) => ..`, `Object.assign(reducer, { peek })`. What is written on a function is
> read off it as off any object

<a id="thing"></a>`thing`(F) if [`filled_fn`](#filled_fn)(F).

<a id="filled_fn"></a>`filled_fn`(F) if a node F [is asked](js-libraries.rofl.md#does) put(something, something) and F [is a function](js-text.rofl.md#is_fn).

<a id="at_obj"></a>A node meets a job T if all of:
  - [`filled_fn`](#filled_fn)(it);
  - it [is asked](js-libraries.rofl.md#does) T;
  - T [holds work](#full).

> MEMBERS COPIED FROM ONE OBJECT ONTO ANOTHER: `Object.assign(api.util, { reset }, more)`. A member asked of the first is asked of
> each of the others. A function of the program that only copies what it is handed is, at each call of it, that copy

`puts`(T, `copied`, S) if [`copies`](#copies)(something, T, S).

<a id="copies"></a>`copies`(C, T, S) either:

1. if all of:
   - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, C);
   - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(S, C);
   - unless [`copier`](#copier)(C);
2. if all of:
   - [`copier_of`](#copier_of)(something, F, I, J);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) T at an index I;
   - C [passes](js-dataflow.rofl.md#arg_at) S at an index N;
   - N >= J;
3. if all of:
   - [`copier_one`](#copier_one)(something, F, I, J);
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) T at an index I;
   - C [passes](js-dataflow.rofl.md#arg_at) S at an index J.

<a id="copier"></a>`copier`(M) either:

1. if [`copier_of`](#copier_of)(M, something, something, something);
2. if [`copier_one`](#copier_one)(M, something, something, something).

<a id="copier_of"></a>`copier_of`(M, F, I, J) if all of:
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, M);
  - [`param`](#param)(T, F, I);
  - [`spread_args`](#spread_args)(M, something, X);
  - [`rest`](js-text.rofl.md#rest)(X, F, J).

<a id="copier_one"></a>`copier_one`(M, F, I, J) if all of:
  - [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, M);
  - [`param`](#param)(T, F, I);
  - [`merge_from_arg`](js-dataflow.rofl.md#merge_from_arg)(X, M);
  - [`param`](#param)(X, F, J).

A node S is asked a job N either:

1. if all of:
   - [`written`](js-text.rofl.md#written)(O, `copied`, S);
   - [`asked`](js-walk.rofl.md#asked)(O, K, J);
   - N is at(K, J);
2. if [`put_on`](js-walk.rofl.md#put_on)(O, `copied`, S), [`need`](#need)(O, K, J), and N is at(K, J);
3. if all of:
   - [`copied_on`](#copied_on)(S);
   - S [meets](#at_obj) a job T;
   - T [leads to the key](js-walk.rofl.md#leads) K;
   - N is at(K, rd(T, K)).

<a id="copied_on"></a>`copied_on`(E) if a node E [is asked](js-libraries.rofl.md#does) put(`copied`, something) and [`born`](#born)(E).

<a id="all_at"></a>`all_at`(E, R) if [`copied_on`](#copied_on)(E) and a node E [ends at](js-walk.rofl.md#ends_at) a job R.

> A LIST GIVEN BACK AND TAKEN APART BY PLACE: `const [map, extra] = build(cb)`, where build ends in `return [map, extra]`

A node reads the key of a node C nth(an index I) if all of:
  - [`apart`](#apart)(D, C);
  - a node D [destructures](js-dataflow.rofl.md#destructures_at) L at I in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) L in File at it.

Nth(an index I) is asked for if [`apart`](#apart)(D, something) and D [destructures](js-dataflow.rofl.md#destructures_at) some name at I in some file.

<a id="apart"></a>`apart`(D, C) if all of:
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node C;
  - C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [returns](js-dataflow.rofl.md#returns) a node X;
  - [`array`](#array)(X).

> `f.bind(o)` IS f, and `this` in it is o whoever runs it; `f.bind(o, a)` is f with its first arguments said: a call C of it runs f as
> the call `bd(C, B)`, whose arguments are those of the bind B and then those of C

A node is the value of a node F if [`binds_fn`](#binds_fn)(it, F, N) and N < 2.

`put_at`(F, O) if all of:
  - [`binds_fn`](#binds_fn)(B, X, something);
  - a node X [holds the node](js-dataflow.rofl.md#node_of) F;
  - [`given_this`](#given_this)(F);
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node O at 0.

<a id="binds_fn"></a>`binds_fn`(B, F, N) if an invocation B [calls a member](js-callgraph.rofl.md#member_call) of a node F "bind" and B [has the number of arguments](js-surface.rofl.md#arg_count) N.

`born`(B) if [`says_args`](#says_args)(B, something, something).

<a id="says_args"></a>`says_args`(B, F, S) if [`binds_fn`](#binds_fn)(B, F, N), N > 1, and S is N - 1.

A node is asked run(bd(C, B)) if [`bound_call`](#bound_call)(C, B) and [`says_args`](#says_args)(B, it, something).

<a id="bound_call"></a>`bound_call`(C, B) either:

1. if all of:
   - a node B [is asked](js-libraries.rofl.md#does) run(an invocation C);
   - [`says_args`](#says_args)(B, something, something);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - a node B [is asked within](js-walk.rofl.md#inner) some frame and run(an invocation C);
   - [`says_args`](#says_args)(B, something, something);
   - C [calls what is at](js-jsx.rofl.md#callee) some node.

<a id="lent"></a>`lent`(N, J, X) either:

1. if all of:
   - [`bound_call`](#bound_call)(C, B);
   - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - J is I - 1;
   - N is bd(C, B);
2. if all of:
   - [`bound_call`](#bound_call)(C, B);
   - [`says_args`](#says_args)(B, something, S);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - J is S + I;
   - N is bd(C, B).

<a id="handed_by"></a>`handed_by`(F, J, Y) if [`lent`](#lent)(X, J, Y) and [`runs_plain`](js-jsx.rofl.md#runs_plain)(X, F).

<a id="result"></a>Bd(an invocation C, B) is asked of its result J if [`bound_call`](#bound_call)(C, B) and C [is asked of its result](#result) J.

<a id="enters"></a>`enters`(C, F) if [`runs`](js-callgraph.rofl.md#runs)(bd(C, something), F) in the walk.

> `Object.assign(create(), { more })` is the object it copied onto

A node is the value of a node T if [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, it).

> `this` in a method written in an object that is copied is what it was copied onto: `Object.assign(o, { m() { this.x } })`

A node is asked a job J if [`copied_this`](#copied_this)(X, it) and a node X [is asked](js-libraries.rofl.md#does) J.

<a id="copied_this"></a>`copied_this`(X, T) if all of:
  - [`copies`](#copies)(something, T, S);
  - a node S [holds the node](js-dataflow.rofl.md#node_of) O;
  - [`in_literal`](js-walk.rofl.md#in_literal)(X, O).

> A FIELD FILLED FROM AN OBJECT OF OPTIONS: `constructor({ server }) { this.server = server }`, `this.server = opts.server`. What one
> object holds there is what the call that made it handed under that key

<a id="fed"></a>`fed`(O, M, I, th(read(K), J)) if all of:
  - an object O [is asked of the object](js-walk.rofl.md#of) P and J;
  - [`from_option`](#from_option)(P, M, I, K);
  - O [is made of](js-walk.rofl.md#class_of) a class CD;
  - [`makes`](js-walk.rofl.md#makes)(CD, M).

<a id="th"></a>`th`(read(K), J) if some object [is asked of the object](js-walk.rofl.md#of) P and J, and [`from_option`](#from_option)(P, something, something, K).

<a id="from_option"></a>`from_option`(key(A, F), M, I, K) if all of:
  - key(A, F) [is filled from](js-walk.rofl.md#src) a node E;
  - E [reads the key](js-jsx.rofl.md#mem) of a node R a key K;
  - [`is_param`](js-dataflow.rofl.md#is_param)(R, M, I) in the walk;
  - some class [is built by](js-prototypes.rofl.md#ctor) M.

<a id="bound"></a>`bound`(M) if [`from_option`](#from_option)(something, M, something, something).

