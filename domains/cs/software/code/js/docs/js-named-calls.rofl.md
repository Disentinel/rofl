---
world: js-named-calls
books: code, flow, main, tree, value, walk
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
- from js-dataflow, in the code: [binder_read](js-dataflow.rofl.md#binder_read), [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [counts](js-dataflow.rofl.md#counts), [declarator_id](js-dataflow.rofl.md#declarator_id), [destructures_at](js-dataflow.rofl.md#destructures_at), [obj_method](js-dataflow.rofl.md#obj_method), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [class_like](js-dataflow.rofl.md#class_like), [class_method_of](js-dataflow.rofl.md#class_method_of), [decl_value](js-dataflow.rofl.md#decl_value), [ext_call](js-dataflow.rofl.md#ext_call), [is_param](js-dataflow.rofl.md#is_param), [key_at](js-dataflow.rofl.md#key_at), [lit_of](js-dataflow.rofl.md#lit_of), [member_at](js-dataflow.rofl.md#member_at), [merge_from_arg](js-dataflow.rofl.md#merge_from_arg), [merge_to_arg](js-dataflow.rofl.md#merge_to_arg), [mwrite_at](js-dataflow.rofl.md#mwrite_at), [node_of](js-dataflow.rofl.md#node_of), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-globals, in the code: [es_static_call](js-globals.rofl.md#es_static_call)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [created_from](js-prototypes.rofl.md#created_from), [ctor](js-prototypes.rofl.md#ctor), [described](js-prototypes.rofl.md#described), [fn_class](js-prototypes.rofl.md#fn_class), [in_class](js-prototypes.rofl.md#in_class), [key_text_of](js-prototypes.rofl.md#key_text_of), [names_in](js-prototypes.rofl.md#names_in), [new_said](js-prototypes.rofl.md#new_said), [one_name](js-prototypes.rofl.md#one_name), [one_of](js-prototypes.rofl.md#one_of), [proto](js-prototypes.rofl.md#proto), [walks_all](js-prototypes.rofl.md#walks_all)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of), [prop_name](js-structure.rofl.md#prop_name)
- from js-surface, in the code: [arg_count](js-surface.rofl.md#arg_count)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value), [store_sym](js-surface.rofl.md#store_sym)
- from js-text, in the main: [adds](js-text.rofl.md#adds)
- from js-text: [elem](js-text.rofl.md#elem), [elof](js-text.rofl.md#elof), [has](js-text.rofl.md#has), [is_fn](js-text.rofl.md#is_fn), [literal_obj](js-text.rofl.md#literal_obj), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [runs_plain](js-text.rofl.md#runs_plain), [says_symbol](js-text.rofl.md#says_symbol), [this_of](js-text.rofl.md#this_of), [written](js-text.rofl.md#written)
- from js-walk: [a_param](js-walk.rofl.md#a_param), [above](js-walk.rofl.md#above), [asked](js-walk.rofl.md#asked), [asks_by](js-walk.rofl.md#asks_by), [back_to](js-walk.rofl.md#back_to), [base_t](js-walk.rofl.md#base_t), [by_kind](js-walk.rofl.md#by_kind), [doors_in](js-walk.rofl.md#doors_in), [ends_at](js-walk.rofl.md#ends_at), [far_el](js-walk.rofl.md#far_el), [handed_to](js-walk.rofl.md#handed_to), [hands_rd](js-walk.rofl.md#hands_rd), [in_bag](js-walk.rofl.md#in_bag), [in_literal](js-walk.rofl.md#in_literal), [inner](js-walk.rofl.md#inner), [j_at](js-walk.rofl.md#j_at), [j_full](js-walk.rofl.md#j_full), [jobs_in](js-walk.rofl.md#jobs_in), [list_op](js-walk.rofl.md#list_op), [look](js-walk.rofl.md#look), [makes](js-walk.rofl.md#makes), [of](js-walk.rofl.md#of), [of_fn_kind](js-walk.rofl.md#of_fn_kind), [of_scope](js-walk.rofl.md#of_scope), [open](js-walk.rofl.md#open), [open_h](js-walk.rofl.md#open_h), [own_mem](js-walk.rofl.md#own_mem), [put_on](js-walk.rofl.md#put_on), [puts_in](js-walk.rofl.md#puts_in), [rd_at](js-walk.rofl.md#rd_at), [row_of](js-walk.rofl.md#row_of), [src](js-walk.rofl.md#src), [stood](js-walk.rofl.md#stood), [tok](js-walk.rofl.md#tok), [tok_b](js-walk.rofl.md#tok_b), [used_here](js-walk.rofl.md#used_here)
- from js-walk-values, in the flow: [lit_at](js-walk-values.rofl.md#lit_at)
- from js-walk-values: [busy](js-walk-values.rofl.md#busy)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A [function](js-callgraph.rofl.md#fn_node) F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the main:
  - <a id="fn_invoker"></a>`fn_invoker`
- from outside these files, in the tree:
  - <a id="edge"></a>`edge`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="binary"></a>`binary`
  - <a id="call"></a>`call`
  - <a id="construct"></a>`construct`
  - <a id="decl"></a>`decl`
  - <a id="enumerates"></a>`enumerates`
  - <a id="iterates"></a>`iterates`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="ref"></a>`ref`
  - <a id="spread_args"></a>`spread_args`
  - <a id="static"></a>`static`
  - <a id="template"></a>`template`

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

`key_at`(KN), in the walk if [`key_open`](#key_open)(something, KN).

In the flow:

`value_asked`(KN) if [`for_a_call`](#for_a_call)(KN) and [`key_at`](js-dataflow.rofl.md#key_at)(KN) in the walk.

In the walk:

<a id="key_came"></a>`key_came`(N, K) if all of:
  - [`key_open`](#key_open)(N, KN);
  - a node KN [is found to be](js-walk-values.rofl.md#lit_at) K;
  - [`known`](#known)(K);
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

<a id="els_at"></a>`els_at`(L, T) if [`does`](#does)(L, els(T)).

`els_at`(L, T) if [`open`](js-walk.rofl.md#open)(L, U) and [`j_els`](#j_els)(U, T).

`els_at`(L, X) if [`at_obj`](#at_obj)(L, T) and [`els_in`](#els_in)(T, X).

<a id="els_in"></a>`els_in`(T, X) either:

1. if [`j_els`](#j_els)(T, X);
2. if [`j_full`](js-walk.rofl.md#j_full)(T, U) and [`els_in`](#els_in)(U, X).

<a id="j_els"></a>`j_els`(U, T) if [`tok_b`](js-walk.rofl.md#tok_b)(U) and [`jobs`](#jobs)(U, els(T)).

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

<a id="looked"></a>`looked`(R) if [`grouped`](#grouped)(C, something) and [`given_back`](#given_back)(C, at(something, R)).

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

`sorted`(E, K, By, X) if all of:
  - [`has`](js-text.rofl.md#has)(E, By, something);
  - [`at_obj`](#at_obj)(E, T);
  - [`kept_in`](#kept_in)(T, K, By, X).

<a id="kept_in"></a>`kept_in`(T, K, By, X) either:

1. if [`j_kept`](#j_kept)(T, K, By, X);
2. if [`j_full`](js-walk.rofl.md#j_full)(T, U) and [`kept_in`](#kept_in)(U, K, By, X).

<a id="j_kept"></a>`j_kept`(U, K, By, T) if [`jobs`](#jobs)(U, kept(K, By, T)) and [`tok_b`](js-walk.rofl.md#tok_b)(U).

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
2. if [`result`](#result)(C, J) and [`by_table`](#by_table)(C).

<a id="by_table"></a>`by_table`(C) either:

1. if [`grouped`](#grouped)(C, something);
2. if [`picked`](#picked)(C, something);
3. if [`small_of`](#small_of)(C, something).

> the jobs in which a name is looked for, however deep

<a id="names_a"></a>`names_a`(T) if [`for_a_call`](#for_a_call)(X) and [`jobs`](#jobs)(T, what(X)).

<a id="for_a_call"></a>`for_a_call`(KN) either:

1. if [`key_at`](js-dataflow.rofl.md#key_at)(KN) in the walk, unless [`named_near`](#named_near)(KN);
2. if [`small_of`](#small_of)(C, KN), [`does`](#does)(C, what(X)), and [`for_a_call`](#for_a_call)(X).

`names_a`(T) if [`names_a`](#names_a)(U) and [`asks_at`](#asks_at)(T, something, U).

`names_a`(T) if [`names_a`](#names_a)(U) and [`jobs`](#jobs)(T, U).

`names_a`(T) if [`jobs`](#jobs)(T, els(something)).

`names_a`(rd(T, K)) if [`rd_t`](#rd_t)(rd(T, K)) and [`names_k`](#names_k)(T, K).

<a id="names_k"></a>`names_k`(T, K) either:

1. if [`names_a`](#names_a)(U) and [`asks_at`](#asks_at)(T, K, U);
2. if [`j_full`](js-walk.rofl.md#j_full)(T, U) and [`names_k`](#names_k)(U, K).

<a id="asks_at"></a>`asks_at`(T, K, U) if [`jobs`](#jobs)(T, at(K, U)).

> `kind.toLowerCase()` of a name is the name in small letters

`does`(X, what(C)) if [`given_back`](#given_back)(C, what(something)) and [`small_of`](#small_of)(C, X).

`value_of`(X, `lit`, K) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - N is the length of S;
  - [`small_to`](#small_to)(S, K, N).

<a id="small_of"></a>`small_of`(C, X) if [`member_call`](js-callgraph.rofl.md#member_call)(C, X, "toLowerCase").

> a name with no capital in it is its own small form

`value_of`(X, `lit`, S) if all of:
  - [`given_back`](#given_back)(C, what(X));
  - [`small_of`](#small_of)(C, something);
  - [`value_of`](#value_of)(C, `lit`, S);
  - `string` is type_of(S);
  - [`no_capital`](#no_capital)(S);
  - [`known`](#known)(S).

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
  - [`known`](#known)(K);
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

> `this` of a static method is the class the call names: `Value.extend('Lit')` hands Value to `static extend(n) { return mk(this, n) }`

`param`(T, F, -1) if [`static_fn`](#static_fn)(F, something) and [`this_of`](js-text.rofl.md#this_of)(T, F).

`given_member`(N) if [`static_fn`](#static_fn)(something, K) and [`mem`](#mem)(N, something, K).

<a id="static_fn"></a>`static_fn`(F, K) if all of:
  - [`class_method`](js-dataflow.rofl.md#class_method)(something, F);
  - [`static`](#static)(F);
  - a node F [spells](js-structure.rofl.md#key_name) K.

> ...and with no call in sight, of the object it was put on: `res.json = function () { this.send() }`

`does`(O, as(F, -1)) if [`put_at`](#put_at)(F, O) and [`tok`](js-walk.rofl.md#tok)(as(F, -1)).

<a id="put_at"></a>`put_at`(F, O) if all of:
  - [`given_this`](#given_this)(F);
  - [`assign`](#assign)(something, M, F);
  - [`object_of`](js-structure.rofl.md#object_of)(M, O).

> ...or put there by its name, `app.start = start`, `const app = { start }`

`put_at`(F, O) if [`by_name`](#by_name)(F, something, O).

`given_member`(N) if [`by_name`](#by_name)(something, K, something) and [`mem`](#mem)(N, something, K).

<a id="by_name"></a>`by_name`(F, K, O) either:

1. if all of:
   - [`given_this`](#given_this)(F);
   - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
   - [`has`](js-text.rofl.md#has)(O, K, V);
   - V differs from F;
2. if all of:
   - [`given_this`](#given_this)(F);
   - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
   - [`assign`](#assign)(something, M, V);
   - V differs from F;
   - [`object_of`](js-structure.rofl.md#object_of)(M, O);
   - [`prop_name`](js-structure.rofl.md#prop_name)(M, something, K).

> `Object.defineProperties(o, { k: { get() { this.x } } })`: a member of o by a description; `this` in it is o

`put_at`(F, O) if [`describes`](#describes)(F, O).

`param`(T, F, -1) if [`describes`](#describes)(F, something) and [`this_of`](js-text.rofl.md#this_of)(T, F).

<a id="describes"></a>`describes`(F, O) if all of:
  - [`description`](#description)(O, D);
  - [`described`](js-prototypes.rofl.md#described)(D, V);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

<a id="description"></a>`description`(O, D) either:

1. if all of:
   - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
   - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - C [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
   - unless [`prop_name`](js-structure.rofl.md#prop_name)(O, something, "prototype");
2. if [`described_by`](#described_by)(C, O, something, D), unless [`prop_name`](js-structure.rofl.md#prop_name)(O, something, "prototype").

> the descriptions of `Object.defineProperties(o, L)`: written in place, or in a constant and filled later, `L[m] = { value: f }`

<a id="described_by"></a>`described_by`(C, O, K, D) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`node_of`](js-dataflow.rofl.md#node_of)(L, N);
  - [`described_in`](#described_in)(N, K, D).

<a id="described_in"></a>`described_in`(N, K, D) either:

1. if [`list_of_these`](#list_of_these)(N) and [`has`](js-text.rofl.md#has)(N, K, D);
2. if all of:
   - [`list_of_these`](#list_of_these)(N);
   - [`node_of`](js-dataflow.rofl.md#node_of)(X, N);
   - [`named_store`](#named_store)(X, K, D).

<a id="list_of_these"></a>`list_of_these`(N) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "defineProperties" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`node_of`](js-dataflow.rofl.md#node_of)(L, N).

> `o[m] = v`, the names m is by the text around it

<a id="named_store"></a>`named_store`(O, K, V) if all of:
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, KN);
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - [`object_of`](js-structure.rofl.md#object_of)(L, O);
  - [`key_text_of`](js-prototypes.rofl.md#key_text_of)(KN, K);
  - `string` is type_of(K).

<a id="puts"></a>`puts`(O, K, V) if [`by_description`](#by_description)(O, K, D) and [`described`](js-prototypes.rofl.md#described)(D, V).

> a function that only describes what it is handed, `function getter(o, name, get) { Object.defineProperty(o, name, { get }) }`, is at
> each call of it that description, of that call's object under that call's name

<a id="describer"></a>`describer`(H, I, N, J, P) if all of:
  - [`describes_with`](#describes_with)(M, D);
  - [`has`](js-text.rofl.md#has)(D, P, V);
  - [`param`](#param)(V, H, J);
  - an invocation M [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
  - [`param`](#param)(O, H, I);
  - M [passes](js-dataflow.rofl.md#arg_at) a node KN at 1;
  - [`param`](#param)(KN, H, N).

<a id="describes_with"></a>`describes_with`(M, D) if a call M [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release and M [passes](js-dataflow.rofl.md#arg_at) a node D at 2.

<a id="said_by_call"></a>`said_by_call`(O, K, V, P) if all of:
  - [`describer`](#describer)(H, I, N, J, P);
  - a call C [resolves to](js-callgraph.rofl.md#resolves) H;
  - C [passes](js-dataflow.rofl.md#arg_at) a node O at an index I;
  - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index N;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(B, K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index J.

`puts`(O, K, V) if [`said_by_call`](#said_by_call)(O, K, V, something).

`describes`(F, O) if all of:
  - [`said_by_call`](#said_by_call)(O, something, V, something);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

<a id="getter"></a>`getter`(F) if all of:
  - [`said_by_call`](#said_by_call)(something, something, V, "get");
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

> a function put on o is run, too, on what is made from o: `const res = Object.create(base)`, `this` in `base.send` is res

`put_at`(F, C) if all of:
  - [`put_at`](#put_at)(F, O);
  - [`node_of`](js-dataflow.rofl.md#node_of)(O, N);
  - [`base_node`](#base_node)(C, N).

<a id="base_node"></a>`base_node`(C, N) if [`created_from`](js-prototypes.rofl.md#created_from)(C, P) and [`node_of`](js-dataflow.rofl.md#node_of)(P, N).

<a id="by_description"></a>`by_description`(C, K, D) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`has`](js-text.rofl.md#has)(L, K, D).

`getter`(F) if all of:
  - [`by_description`](#by_description)(something, something, D);
  - [`has`](js-text.rofl.md#has)(D, "get", V);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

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

`puts`(O, K, V) if [`named_store`](#named_store)(O, K, V), unless [`one_of_each`](#one_of_each)(V).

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

`hands_all`(C, 0, F, P) if all of:
  - [`invokes`](#invokes)(C, something, "apply");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`hands_all`(C, J, F, P) if all of:
  - [`invokes`](#invokes)(C, something, "call");
  - [`spread_args`](#spread_args)(C, D, X);
  - D > 0;
  - J is D - 1;
  - [`rest`](js-text.rofl.md#rest)(X, F, P).

`place_no` includes 0, 1, 2, 3, 4, 5.

Declared as facts:

- <a id="place_no"></a>`place_no` — rows in this file

> THE CLASS OF A `new` THAT CAME FROM FURTHER: `new context.Reply(res)`, `new this.runnerClass(suite)`, `new this.constructor(x)`. The
> walk asks what is made as it asks what is run

`callee`(E, X) if [`new_open`](#new_open)(E, X).

<a id="new_at"></a>`new_at`(E) if [`new_open`](#new_open)(E, something), unless [`made_as_this`](#made_as_this)(E, something).

> `new this.constructor(this.client)` is another object of the class of `this`, asked as `this` is

<a id="takes"></a>`takes`(E, T) if [`made_as_this`](#made_as_this)(E, T).

<a id="made_as_this"></a>`made_as_this`(E, T) if all of:
  - [`new_open`](#new_open)(E, X);
  - [`prop_name`](js-structure.rofl.md#prop_name)(X, T, "constructor");
  - [`this_of`](js-text.rofl.md#this_of)(T, something).

> `Object.create(Object.getPrototypeOf(x))` is another object as x is

`takes`(C, T) if [`twin_of`](#twin_of)(C, T).

<a id="twin_of"></a>`twin_of`(C, T) if all of:
  - a call C [calls the static](js-globals.rofl.md#es_static_call) "create" of "Object" from some release;
  - C [passes](js-dataflow.rofl.md#arg_at) a node P at 0;
  - [`got_proto`](#got_proto)(P, T).

<a id="got_proto"></a>`got_proto`(P, T) either:

1. if a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release and P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
2. if [`takes`](#takes)(P, X) and [`got_proto`](#got_proto)(X, T).

> ...and what is asked of the prototype itself is asked of x

`does`(T, N) either:

1. if all of:
   - a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
   - [`does`](#does)(P, at(K, J));
   - N is at(K, J);
2. if all of:
   - a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
   - [`does`](#does)(P, N);
   - [`full`](#full)(N);
3. if all of:
   - a call P [calls the static](js-globals.rofl.md#es_static_call) "getPrototypeOf" of some name from some release;
   - P [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
   - [`does`](#does)(P, N);
   - [`rd_t`](#rd_t)(N).

> ...and what it is handed of `this` is what `this` was made with

<a id="own_again"></a>`own_again`(E, X) if all of:
  - [`made_as_this`](#made_as_this)(E, something);
  - an invocation E [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`object_of`](js-structure.rofl.md#object_of)(X, T);
  - [`this_of`](js-text.rofl.md#this_of)(T, something).

<a id="new_open"></a>`new_open`(E, X) either:

1. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](#callee)(E, X) in the value;
   - [`object_of`](js-structure.rofl.md#object_of)(X, something);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
2. if all of:
   - [`construct`](#construct)(E);
   - [`callee`](#callee)(E, X) in the value;
   - X [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`decl`](#decl)(D, How);
   - [`of_a_name`](#of_a_name)(How);
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E).

`of_a_name` includes `const`, `let`, `var`.

`new_open`(E, X) if all of:
  - [`construct`](#construct)(E);
  - [`callee`](#callee)(E, X) in the value;
  - [`param`](#param)(X, something, something);
  - unless [`new_said`](js-prototypes.rofl.md#new_said)(E).

<a id="new_seen"></a>`new_seen`(E, CD) if [`does`](#does)(CD, run(E)) and [`cls`](js-prototypes.rofl.md#cls)(CD).

<a id="new"></a>`new`(E, CD) if [`new_seen`](#new_seen)(E, CD).

Declared as facts:

- <a id="of_a_name"></a>`of_a_name` — rows in this file

> ...or it came by way of a parameter, a result or a field, and the `new` lies behind the question asked there. One such `new`
> makes things of many classes, `register(ctor) { new ctor() }`: what it makes of each class is an object of its own, `m(E, CD)`,
> so that no class is asked for a field of its neighbour

<a id="new_met"></a>`new_met`(E, CD) if all of:
  - [`class_met`](#class_met)(CD, T);
  - [`jobs_in`](js-walk.rofl.md#jobs_in)(T, run(E));
  - [`construct`](#construct)(E).

`new`(E, CD) if [`new_met`](#new_met)(E, CD).

<a id="inst"></a>`inst`(m(E, CD), J) if [`new_met`](#new_met)(E, CD) and [`made_one`](#made_one)(E, J).

<a id="made_one"></a>`made_one`(E, J) if [`inst`](#inst)(o(something, something, E), J).

<a id="class_of"></a>`class_of`(m(E, CD), CD) if [`new_met`](#new_met)(E, CD).

`lands`(X, J), in the walk if all of:
  - [`fed`](#fed)(m(E, something), M, I, J);
  - [`runs`](js-callgraph.rofl.md#runs)(E, M) in the walk;
  - [`arg`](#arg)(E, I, X).

<a id="class_met"></a>`class_met`(CD, T) if all of:
  - [`does`](#does)(CD, T);
  - [`cls`](js-prototypes.rofl.md#cls)(CD);
  - [`tok`](js-walk.rofl.md#tok)(T).

`looked`(T) if [`class_met`](#class_met)(something, T).

`does`(CD, J) if all of:
  - [`need`](#need)(O, "constructor", J);
  - [`class_of`](#class_of)(O, B);
  - [`stands_as`](#stands_as)(O, B, CD).

<a id="stands_as"></a>`stands_as`(O, B, N) either:

1. if [`class_of`](#class_of)(O, B) and N is B;
2. if [`above`](js-walk.rofl.md#above)(N, B) and O is any(B).

> A FUNCTION WITH FUNCTIONS OF ITS OWN: `create.match = (a) => ..`, `Object.assign(reducer, { peek })`. What is written on a function is
> read off it as off any object

<a id="thing"></a>`thing`(F) if [`filled_fn`](#filled_fn)(F).

<a id="filled_fn"></a>`filled_fn`(F) either:

1. if [`does`](#does)(F, put(something, something)) and [`is_fn`](js-text.rofl.md#is_fn)(F);
2. if all of:
   - [`does`](#does)(F, T);
   - [`is_fn`](js-text.rofl.md#is_fn)(F);
   - [`puts_in`](js-walk.rofl.md#puts_in)(T, something, something).

<a id="at_obj"></a>`at_obj`(F, T) if [`filled_fn`](#filled_fn)(F), [`does`](#does)(F, T), and [`full`](#full)(T).

> MEMBERS COPIED FROM ONE OBJECT ONTO ANOTHER: `Object.assign(api.util, { reset }, more)`. A member asked of the first is asked of
> each of the others. A function of the program that only copies what it is handed is, at each call of it, that copy

`puts`(T, `copied`, S) if [`copies`](#copies)(something, T, S), unless [`far_thing`](#far_thing)(T).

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

> ...by descriptions, one name at a time: `Object.defineProperty(to, k, Object.getOwnPropertyDescriptor(from, k))`

`copies`(M, T, S) if [`copies_described`](#copies_described)(M, T, S), unless [`copier`](#copier)(M).

`copier_one`(M, F, I, J) if all of:
  - [`copies_described`](#copies_described)(M, T, S);
  - [`param`](#param)(T, F, I);
  - [`param`](#param)(S, F, J).

<a id="copies_described"></a>`copies_described`(M, T, S) if all of:
  - a call M [calls the static](js-globals.rofl.md#es_static_call) "defineProperty" of "Object" from some release;
  - M [passes](js-dataflow.rofl.md#arg_at) a node D at 2;
  - [`described_at`](#described_at)(D, S);
  - M [passes](js-dataflow.rofl.md#arg_at) a node T at 0.

<a id="described_at"></a>`described_at`(D, S) either:

1. if a call D [calls the static](js-globals.rofl.md#es_static_call) "getOwnPropertyDescriptor" of "Object" from some release and D [passes](js-dataflow.rofl.md#arg_at) a node S at 0;
2. if [`takes`](#takes)(D, X) and [`described_at`](#described_at)(X, S).

> ...or by a plain write under the name in turn: `for (const k of Object.keys(from)) to[k] = from[k]`, `Object.keys(from).forEach(k => ..)`

`copies_described`(M, T, S) if all of:
  - [`under_name`](#under_name)(M, T, B);
  - [`row_at`](#row_at)(M, V);
  - [`object_of`](js-structure.rofl.md#object_of)(V, S);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(V, N);
  - [`name_of`](#name_of)(N, B);
  - S differs from T;
  - unless [`merges_deep`](#merges_deep)(M).

> (a function that goes on into itself merges whole trees, `merge(to, from.extends)`: there everything ever merged would meet)

<a id="merges_deep"></a>`merges_deep`(M) if all of:
  - [`under_name`](#under_name)(M, something, something);
  - F [is nearest to](#nearest_v) a node M;
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [is nearest to](#nearest_v) C.

<a id="under_name"></a>`under_name`(M, T, B) if all of:
  - [`assign`](#assign)(M, L, something);
  - M [is plain](js-dataflow.rofl.md#plain_assign);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, N);
  - [`object_of`](js-structure.rofl.md#object_of)(L, T);
  - [`name_of`](#name_of)(N, B).

> ...onto an object the text shows. A loop that fills what the function was handed, or what a call gave back (`mixin(data, common)`),
> puts every member at once, by no name, wherever that object was made: there all who fill one another's objects would meet.
> `mixin(to[key], from[key])` inside mixin is that again: a member of anything, for a member of anything

<a id="far_thing"></a>`far_thing`(T) either:

1. if [`filled_here`](#filled_here)(T) and [`a_param`](js-walk.rofl.md#a_param)(T);
2. if all of:
   - [`filled_here`](#filled_here)(T);
   - [`ref`](#ref)(T, something);
   - unless [`in_the_text`](#in_the_text)(T);
3. if all of:
   - [`filled_here`](#filled_here)(T);
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(T, N);
   - [`name_of`](#name_of)(N, something).

<a id="in_the_text"></a>`in_the_text`(T) if [`filled_here`](#filled_here)(T) and [`node_of`](js-dataflow.rofl.md#node_of)(T, something).

<a id="filled_here"></a>`filled_here`(T) either:

1. if [`under_name`](#under_name)(something, T, something);
2. if all of:
   - [`copier_one`](#copier_one)(M, F, I, something);
   - [`under_name`](#under_name)(M, something, something);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - C [passes](js-dataflow.rofl.md#arg_at) T at an index I.

<a id="row_at"></a>`row_at`(M, V) if [`under_name`](#under_name)(M, something, something) and [`assign`](#assign)(M, something, V).

`row_at`(M, X) if [`row_at`](#row_at)(M, V) and [`takes`](#takes)(V, X).

<a id="name_of"></a>`name_of`(N, D) if [`in_turn`](#in_turn)(N) and a node N [sees](js-dataflow.rofl.md#sees_binder) D.

> (a function handed one name, `get(target, key) { target[key] = made[key] }`, copies one member and no object)

`name_of`(N, at(F, 0)) if all of:
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(something, N);
  - [`param`](#param)(N, F, 0);
  - [`run_for_each`](#run_for_each)(F).

<a id="run_for_each"></a>`run_for_each`(F) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, W);
  - [`walks_all`](js-prototypes.rofl.md#walks_all)(W);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

> ...or one member of each: `for (const name of Object.keys(rules)) proto[name] = rules[name].method`. What is asked of `proto.min` is
> asked of `rules.min`, at `method`

`puts`(T, each_at(M), S) if [`copies_member`](#copies_member)(something, T, M, S).

<a id="by_member"></a>`by_member`(X) if [`copies_member`](#copies_member)(X, something, something, something).

<a id="copies_member"></a>`copies_member`(X, T, M, S) if all of:
  - [`under_name`](#under_name)(X, T, B);
  - [`member_at`](js-dataflow.rofl.md#member_at)(X, M, S, N) in the walk;
  - [`name_of`](#name_of)(N, B).

<a id="one_of_each"></a>`one_of_each`(V) if [`by_member`](#by_member)(X) and [`assign`](#assign)(X, something, V).

`member_at`(X, M, S, N), in the walk if all of:
  - [`part_at`](#part_at)(X, M, R);
  - [`object_of`](js-structure.rofl.md#object_of)(R, S);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(R, N).

<a id="part_at"></a>`part_at`(Y, M, R) either:

1. if [`row_at`](#row_at)(Y, V), [`mem`](#mem)(V, R, M), and `string` is type_of(M);
2. if [`part_at`](#part_at)(Y, M, X) and [`takes`](#takes)(X, R).

> (the table is found first, once: `rows(O, M)` goes from O to where the table is written, and only the names it holds are asked of O)

`does`(S, put(rows(O, M), S)) if [`each_put`](#each_put)(O, M, S).

<a id="rows_of"></a>`rows_of`(O, M, K, V) if [`does`](#does)(B, put(rows(O, M), something)) and [`has`](js-text.rofl.md#has)(B, K, V).

`lands`(V, pk(O, M, K)), in the walk if [`rows_of`](#rows_of)(O, M, K, V) and [`each_asked`](#each_asked)(O, K, something).

`jobs`(pk(O, M, K), at(M, J)) if [`each_asked`](#each_asked)(O, K, J) and [`rows_of`](#rows_of)(O, M, K, something).

<a id="each_asked"></a>`each_asked`(O, K, J) either:

1. if [`rows_of`](#rows_of)(O, something, K, something) and [`asked`](js-walk.rofl.md#asked)(O, K, J);
2. if [`rows_of`](#rows_of)(O, something, K, something) and [`does`](#does)(O, at(K, J)).

<a id="each_put"></a>`each_put`(O, M, S) if [`does`](#does)(O, put(each_at(M), S)) and [`born`](#born)(O).

> ...and `this` in such a member is whoever it is called on

`does`(R, N) either:

1. if all of:
   - [`picked`](#picked)(F, M);
   - [`this_of`](js-text.rofl.md#this_of)(X, F);
   - [`does`](#does)(X, at(K2, J));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`member_called`](#member_called)(C, R, K);
   - K differs from M;
   - N is at(K2, J);
2. if all of:
   - [`picked`](#picked)(F, M);
   - [`this_of`](js-text.rofl.md#this_of)(X, F);
   - [`does`](#does)(X, as(G, I));
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - [`member_called`](#member_called)(C, R, K);
   - K differs from M;
   - N is as(G, I).

`picked`(F, M) if all of:
  - [`each_put`](#each_put)(something, M, something);
  - [`has`](js-text.rofl.md#has)(something, M, V);
  - [`node_of`](js-dataflow.rofl.md#node_of)(V, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F).

<a id="member_called"></a>`member_called`(C, R, K) if [`callee`](#callee)(C, N) and [`mem`](#mem)(N, R, K).

> ...or by a package that does nothing else

`copies`(C, T, S) if all of:
  - [`copying_package`](#copying_package)(P);
  - [`node_of`](js-dataflow.rofl.md#node_of)(N, P);
  - [`callee`](#callee)(C, N) in the value;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node T at 0;
  - C [passes](js-dataflow.rofl.md#arg_at) a node S at an index I;
  - I > 0.

`copying_package` includes "merge-descriptors", "utils-merge", "object-assign", "lodash.assign".

Declared as facts:

- <a id="copying_package"></a>`copying_package` — rows in this file

> (a question that came whole goes on whole, as `ro(T)`; here is what was asked of the copy in place)

`does`(S, N) either:

1. if all of:
   - [`written`](js-text.rofl.md#written)(O, `copied`, S);
   - [`asked_in_place`](#asked_in_place)(O, K, J);
   - N is at(K, J);
2. if all of:
   - [`put_on`](js-walk.rofl.md#put_on)(O, `copied`, S);
   - [`asked_in_place`](#asked_in_place)(O, K, J);
   - N is at(K, J).

<a id="at_copy"></a>`at_copy`(O, K, J) either:

1. if [`written`](js-text.rofl.md#written)(O, `copied`, something) and [`asked`](js-walk.rofl.md#asked)(O, K, J);
2. if [`put_on`](js-walk.rofl.md#put_on)(O, `copied`, something) and [`need`](#need)(O, K, J).

<a id="asked_in_place"></a>`asked_in_place`(O, K, E) either:

1. if [`at_copy`](#at_copy)(O, K, to(N)) and E is to(N);
2. if [`at_copy`](#at_copy)(O, K, back(T)) and E is back(T);
3. if [`at_copy`](#at_copy)(O, K, rs(C)) and E is rs(C);
4. if [`at_copy`](#at_copy)(O, K, th(W, T)) and E is th(W, T);
5. if [`at_copy`](#at_copy)(O, K, ea(T)) and E is ea(T);
6. if [`at_copy`](#at_copy)(O, K, fr(C)) and E is fr(C);
7. if [`at_copy`](#at_copy)(O, K, by(X)) and E is by(X);
8. if [`at_copy`](#at_copy)(O, K, fm(A, B)) and E is fm(A, B);
9. if [`at_copy`](#at_copy)(O, K, ob(A, B)) and E is ob(A, B);
10. if [`at_copy`](#at_copy)(O, K, cp(A, B)) and E is cp(A, B);
11. if [`at_copy`](#at_copy)(O, K, ks(A, B)) and E is ks(A, B);
12. if [`at_copy`](#at_copy)(O, K, as(A, B)) and E is as(A, B);
13. if [`at_copy`](#at_copy)(O, K, rt(A)) and E is rt(A);
14. if [`at_copy`](#at_copy)(O, K, fd(A)) and E is fd(A).

<a id="copied_on"></a>`copied_on`(E) if [`does`](#does)(E, put(`copied`, something)) and [`born`](#born)(E).

<a id="all_at"></a>`all_at`(E, R) if [`copied_on`](#copied_on)(E) and [`ends_at`](js-walk.rofl.md#ends_at)(E, R).

> A LIST GIVEN BACK AND TAKEN APART BY PLACE: `const [map, extra] = build(cb)`, where build ends in `return [map, extra]`

`mem`(U, C, nth(I)) if all of:
  - [`apart`](#apart)(D, C);
  - D [destructures](js-dataflow.rofl.md#destructures_at) L at an index I in File;
  - [`binder_read`](js-dataflow.rofl.md#binder_read)(D, L, File, U).

<a id="known"></a>`known`(nth(I)) if [`apart`](#apart)(D, something) and D [destructures](js-dataflow.rofl.md#destructures_at) some name at an index I in some file.

<a id="apart"></a>`apart`(D, C) if all of:
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node C;
  - C [resolves to](js-callgraph.rofl.md#resolves) F;
  - F [returns](js-dataflow.rofl.md#returns) a node X;
  - [`array`](#array)(X).

> `f.bind(o)` IS f, and `this` in it is o whoever runs it; `f.bind(o, a)` is f with its first arguments said: a call C of it runs f as
> the call `bd(C, B)`, whose arguments are those of the bind B and then those of C

`takes`(B, F) if [`binds_fn`](#binds_fn)(B, F, N) and N < 2.

`put_at`(F, O) if all of:
  - [`binds_fn`](#binds_fn)(B, X, something);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`given_this`](#given_this)(F);
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node O at 0.

<a id="binds_fn"></a>`binds_fn`(B, F, N) if [`member_call`](js-callgraph.rofl.md#member_call)(B, F, "bind") and [`arg_count`](js-surface.rofl.md#arg_count)(B, N).

> a function that is only ever bound keeps that `this`, whatever `f.apply(o, args)` says of it later

<a id="bound_so"></a>`bound_so`(F, -1) if all of:
  - [`binds_fn`](#binds_fn)(something, X, something);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - unless [`unbound`](#unbound)(F).

<a id="unbound"></a>`unbound`(F) if all of:
  - [`takes`](#takes)(Y, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - [`ref`](#ref)(Y, something);
  - unless [`object_bound`](#object_bound)(Y).

<a id="object_bound"></a>`object_bound`(Y) if [`binds_fn`](#binds_fn)(something, Y, something).

`born`(B) if [`says_args`](#says_args)(B, something, something).

<a id="says_args"></a>`says_args`(B, F, S) if [`binds_fn`](#binds_fn)(B, F, N), N > 1, and S is N - 1.

`does`(F, run(bd(C, B))) if [`bound_call`](#bound_call)(C, B) and [`says_args`](#says_args)(B, F, something).

<a id="bound_call"></a>`bound_call`(C, B) either:

1. if all of:
   - [`does`](#does)(B, run(C));
   - [`says_args`](#says_args)(B, something, something);
   - [`callee`](#callee)(C, something);
2. if all of:
   - [`inner`](js-walk.rofl.md#inner)(B, something, run(C));
   - [`says_args`](#says_args)(B, something, something);
   - [`callee`](#callee)(C, something);
3. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - [`jobs_in`](js-walk.rofl.md#jobs_in)(T, run(C));
   - [`callee`](#callee)(C, something).

<a id="bind_asks"></a>`bind_asks`(B, T) either:

1. if all of:
   - [`does`](#does)(B, T);
   - [`says_args`](#says_args)(B, something, something);
   - [`tok`](js-walk.rofl.md#tok)(T);
2. if all of:
   - [`inner`](js-walk.rofl.md#inner)(B, something, T);
   - [`says_args`](#says_args)(B, something, something);
   - [`tok`](js-walk.rofl.md#tok)(T).

`looked`(T) if [`bind_asks`](#bind_asks)(something, T).

> a bound function is of the kind of what it binds

`does`(B, N) either:

1. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - [`doors_in`](js-walk.rofl.md#doors_in)(T, U);
   - [`binds_kind`](#binds_kind)(B, How);
   - [`by_kind`](js-walk.rofl.md#by_kind)(U, How);
   - N is gu(U);
2. if all of:
   - [`bind_asks`](#bind_asks)(B, T);
   - [`jobs_in`](js-walk.rofl.md#jobs_in)(T, gd(U));
   - [`binds_kind`](#binds_kind)(B, How);
   - [`by_kind`](js-walk.rofl.md#by_kind)(U, How);
   - N is gu(U).

<a id="binds_kind"></a>`binds_kind`(B, How) if all of:
  - [`says_args`](#says_args)(B, X, something);
  - [`node_of`](js-dataflow.rofl.md#node_of)(X, F);
  - [`of_fn_kind`](js-walk.rofl.md#of_fn_kind)(F, How).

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

<a id="handed_by"></a>`handed_by`(F, J, Y) if [`lent`](#lent)(X, J, Y) and [`runs_plain`](js-text.rofl.md#runs_plain)(X, F).

<a id="result"></a>`result`(bd(C, B), J) if [`bound_call`](#bound_call)(C, B) and [`result`](#result)(C, J).

<a id="enters"></a>`enters`(C, F) if [`runs`](js-callgraph.rofl.md#runs)(bd(C, something), F) in the walk.

> A FUNCTION WRAPPED IN ANOTHER: `const map = awaitify(plain, 3)`, where awaitify gives back `(...args) => f.apply(this, args)`. What
> `map(xs, cb)` is handed, `plain` gets, of that call alone: `wr(C)`, whose arguments are those of C. (That the wrapper runs
> `plain` is said where it does; to join the two there would give each wrapped function what every other one was called with)

<a id="wrapper"></a>`wrapper`(F, I) if all of:
  - [`hands_all`](#hands_all)(M, 0, G, 0);
  - [`hands_to`](#hands_to)(M, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
  - [`gives_fn`](#gives_fn)(F, G);
  - unless [`shortened`](#shortened)(G).

> `(...args) => { const cb = args.pop(); .. f.apply(this, args) }`: f is not handed the last

<a id="shortened"></a>`shortened`(G) if all of:
  - [`rest`](js-text.rofl.md#rest)(X, G, something);
  - [`list_op`](js-walk.rofl.md#list_op)(something, X, W);
  - [`takes_out`](#takes_out)(W).

`takes_out` includes "pop", "shift", "splice", "unshift".

Declared as facts:

- <a id="takes_out"></a>`takes_out` — rows in this file

> `wrap = (f) => slow(f) ? awaitify(f) : f`: a wrapper too

`wrapper`(F, I) if all of:
  - [`gives_written`](#gives_written)(F, S);
  - [`wraps_fn`](#wraps_fn)(S, X);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

<a id="within_wrapper"></a>`within_wrapper`(X) if all of:
  - [`wraps_fn`](#wraps_fn)(S, X);
  - [`gives_written`](#gives_written)(F, S);
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, something) in the walk.

<a id="gives_written"></a>`gives_written`(F, E) if [`ret`](js-text.rofl.md#ret)(F, E).

`gives_written`(F, S) if [`gives_written`](#gives_written)(F, E) and [`takes`](#takes)(E, S).

<a id="hands_to"></a>`hands_to`(M, X) either:

1. if [`invokes`](#invokes)(M, X, "apply");
2. if [`runs_what`](#runs_what)(M, X).

<a id="gives_fn"></a>`gives_fn`(F, a [function](js-callgraph.rofl.md#fn_node) G) if [`ret`](js-text.rofl.md#ret)(F, E) and [`node_of`](js-dataflow.rofl.md#node_of)(E, G).

<a id="wraps_fn"></a>`wraps_fn`(S, X) if all of:
  - [`wrapper`](#wrapper)(F, I);
  - a call S [resolves to](js-callgraph.rofl.md#resolves) F;
  - S [passes](js-dataflow.rofl.md#arg_at) a node X at an index I.

<a id="wrapped_call"></a>`wrapped_call`(C, S) either:

1. if all of:
   - [`does`](#does)(S, run(C));
   - [`wraps_fn`](#wraps_fn)(S, something);
   - [`callee`](#callee)(C, something);
2. if all of:
   - [`inner`](js-walk.rofl.md#inner)(S, something, run(C));
   - [`wraps_fn`](#wraps_fn)(S, something);
   - [`callee`](#callee)(C, something);
3. if all of:
   - [`wrap_asks`](#wrap_asks)(S, T);
   - [`jobs_in`](js-walk.rofl.md#jobs_in)(T, run(C));
   - [`callee`](#callee)(C, something).

<a id="wrap_asks"></a>`wrap_asks`(S, T) either:

1. if [`does`](#does)(S, T), [`wraps_fn`](#wraps_fn)(S, something), and [`tok`](js-walk.rofl.md#tok)(T);
2. if all of:
   - [`inner`](js-walk.rofl.md#inner)(S, something, T);
   - [`wraps_fn`](#wraps_fn)(S, something);
   - [`tok`](js-walk.rofl.md#tok)(T).

`looked`(T) if [`wrap_asks`](#wrap_asks)(something, T).

`does`(X, N) either:

1. if all of:
   - [`wrapped_call`](#wrapped_call)(C, S);
   - [`wraps_fn`](#wraps_fn)(S, X);
   - N is run(wr(C));
   - unless [`within_wrapper`](#within_wrapper)(X);
2. if all of:
   - [`does`](#does)(S, run(wr(C)));
   - [`wraps_fn`](#wraps_fn)(S, X);
   - N is run(wr(C));
   - unless [`within_wrapper`](#within_wrapper)(X).

`lent`(wr(C), J, X) if [`wrapped_call`](#wrapped_call)(C, something) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J.

> `Object.assign(create(), { more })` is the object it copied onto

`takes`(C, T) if [`merge_to_arg`](js-dataflow.rofl.md#merge_to_arg)(T, C).

> `this` in a method written in an object that is copied is what it was copied onto: `Object.assign(o, { m() { this.x } })`

`does`(T, J) if [`copied_this`](#copied_this)(X, T) and [`does`](#does)(X, J).

<a id="copied_this"></a>`copied_this`(X, T) if all of:
  - [`copies`](#copies)(something, T, S);
  - [`node_of`](js-dataflow.rofl.md#node_of)(S, O);
  - [`in_literal`](js-walk.rofl.md#in_literal)(X, O).

> A FIELD FILLED FROM AN OBJECT OF OPTIONS: `constructor({ server }) { this.server = server }`, `this.server = opts.server`. What one
> object holds there is what the call that made it handed under that key

<a id="fed"></a>`fed`(O, M, I, th(read(K), J)) if all of:
  - [`of`](js-walk.rofl.md#of)(O, P, J);
  - [`from_option`](#from_option)(P, M, I, K);
  - [`class_of`](#class_of)(O, CD);
  - [`makes`](js-walk.rofl.md#makes)(CD, M).

<a id="th"></a>`th`(read(K), J) if [`of`](js-walk.rofl.md#of)(something, P, J) and [`from_option`](#from_option)(P, something, something, K).

<a id="from_option"></a>`from_option`(key(A, F), M, I, K) if all of:
  - [`src`](js-walk.rofl.md#src)(key(A, F), E);
  - [`mem`](#mem)(E, R, K);
  - [`is_param`](js-dataflow.rofl.md#is_param)(R, M, I) in the walk;
  - [`ctor`](js-prototypes.rofl.md#ctor)(something, M).

<a id="bound"></a>`bound`(M) if [`from_option`](#from_option)(something, M, something, something).

> A TABLE FILLED UNDER NAMES THAT CAME: `made[name] = f` in a function, `made.reset()` far from there. What was put under a name not
> said may stand under any the table does not say itself

`lands`(V, J), in the walk if all of:
  - [`tabled`](#tabled)(B, V);
  - [`asked`](js-walk.rofl.md#asked)(B, K, J);
  - `string` is type_of(K);
  - unless [`says_key`](#says_key)(B, K).

`does`(B, at(K, R)) if all of:
  - [`said_table`](#said_table)(B);
  - [`at_obj`](#at_obj)(B, T);
  - [`asks_by`](js-walk.rofl.md#asks_by)(T, K, R);
  - `string` is type_of(K);
  - unless [`says_key`](#says_key)(B, K).

`all_at`(B, R) if [`tabled`](#tabled)(B, something) and [`ends_at`](js-walk.rofl.md#ends_at)(B, R).

> A TABLE THAT SAYS NO NAME ITSELF gives what it holds to every reader under every name: one question, `rd(T, named)`, for all the
> names T is read by, not a question for each of them

<a id="said_table"></a>`said_table`(B) if [`tabled`](#tabled)(B, something) and [`says_key`](#says_key)(B, something).

<a id="bare_table"></a>`bare_table`(B) if [`tabled`](#tabled)(B, something), unless [`says_some`](#says_some)(B).

<a id="says_some"></a>`says_some`(B) if [`says_key`](#says_key)(B, something).

`lands`(V, rd(T, `named`)), in the walk if [`tabled`](#tabled)(B, V) and [`bare_at`](#bare_at)(B, T).

<a id="rd_t"></a>`rd_t`(rd(T, `named`)) if [`bare_at`](#bare_at)(something, T).

<a id="bare_at"></a>`bare_at`(B, T) either:

1. if all of:
   - [`bare_table`](#bare_table)(B);
   - [`at_obj`](#at_obj)(B, T);
   - [`base_t`](js-walk.rofl.md#base_t)(T);
2. if all of:
   - [`bare_table`](#bare_table)(B);
   - [`at_obj`](#at_obj)(B, ro(T));
   - [`base_t`](js-walk.rofl.md#base_t)(T).

`rd_t`(rd(U, `named`)) if [`goes_to_rd`](#goes_to_rd)(something, rd(U, `named`)).

`by_name`(T, X) if all of:
  - [`stood`](js-walk.rofl.md#stood)(T, `named`);
  - [`j_at`](js-walk.rofl.md#j_at)(T, K, X);
  - `string` is type_of(K).

<a id="rd_in"></a>`rd_in`(N, J) either:

1. if [`by_name`](#by_name)(T, X), [`jobs`](#jobs)(X, J), and N is rd(T, `named`);
2. if [`by_name`](#by_name)(T, back(X)), N is rd(T, `named`), and J is back(X).

<a id="goes_to_rd"></a>`goes_to_rd`(N, E) either:

1. if all of:
   - [`stood`](js-walk.rofl.md#stood)(T, `named`);
   - [`handed_to`](js-walk.rofl.md#handed_to)(T, U);
   - N is rd(T, `named`);
   - E is rd(U, `named`);
2. if [`by_name`](#by_name)(T, E), [`rd_t`](#rd_t)(E), and N is rd(T, `named`);
3. if all of:
   - [`by_name`](#by_name)(T, X);
   - [`hands_rd`](js-walk.rofl.md#hands_rd)(X, E);
   - N is rd(T, `named`).

> (a table's names are written nowhere: any name the program reads may be one)

<a id="obj_key"></a>`obj_key`(K) if all of:
  - [`at_table`](#at_table)(T);
  - [`j_at`](js-walk.rofl.md#j_at)(T, K, something);
  - `string` is type_of(K).

<a id="at_table"></a>`at_table`(T) if [`said_table`](#said_table)(B) and [`at_obj`](#at_obj)(B, T).

`at_table`(U) if [`at_table`](#at_table)(T) and [`j_full`](js-walk.rofl.md#j_full)(T, U).

<a id="tabled"></a>`tabled`(B, V) if all of:
  - [`written`](js-text.rofl.md#written)(B, `each`, V);
  - [`under_a_name`](#under_a_name)(V);
  - [`literal_obj`](js-text.rofl.md#literal_obj)(B);
  - unless [`literal`](#literal)(V, something);
  - unless [`computed_key`](js-dataflow.rofl.md#computed_key)(V, something);
  - unless [`copied_row`](#copied_row)(V).

> (`const v = from[k]; to[k] = v`: said once already, as the copy of from)

<a id="copied_row"></a>`copied_row`(V) if [`copies_described`](#copies_described)(M, something, something) and [`assign`](#assign)(M, something, V).

> (`client[kQueue] = q` names its key, a constant of the program: only a key a call or a loop brought is not said)

<a id="under_a_name"></a>`under_a_name`(V) either:

1. if [`name_came`](#name_came)(something, V);
2. if [`key_open_put`](#key_open_put)(something, V).

<a id="name_came"></a>`name_came`(X, V) if all of:
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, N);
  - [`key_came`](#key_came)(N);
  - [`assign`](#assign)(Y, L, V);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - unless [`store_sym`](js-surface.rofl.md#store_sym)(Y);
  - unless L [selects](js-dataflow.rofl.md#selects) some key;
  - unless [`by_member`](#by_member)(Y).

`key_came`(N) either:

1. if [`a_param`](js-walk.rofl.md#a_param)(N);
2. if [`elof`](js-text.rofl.md#elof)(N, something);
3. if [`far_el`](js-walk.rofl.md#far_el)(N, something);
4. if [`template`](#template)(N);
5. if [`binary`](#binary)(N, something, something, something);
6. if [`call`](#call)(N).

<a id="says_key"></a>`says_key`(B, K) either:

1. if [`literal_obj`](js-text.rofl.md#literal_obj)(B) and [`has`](js-text.rofl.md#has)(B, K, something);
2. if [`in_bag`](js-walk.rofl.md#in_bag)(X, B) and [`mwrite_at`](js-dataflow.rofl.md#mwrite_at)(X, K, something).

> ...the table a member of another object, `ctx.made[name] = f`, `api.ends[name] ??= {}`

`puts`(X, `each`, V) if all of:
  - [`name_came`](#name_came)(X, V);
  - [`in_sight_of`](#in_sight_of)(X, V);
  - [`mem`](#mem)(X, something, something);
  - [`put_in`](#put_in)(X, V);
  - unless [`in_bag`](js-walk.rofl.md#in_bag)(X, something);
  - unless [`of_scope`](js-walk.rofl.md#of_scope)(X).

> `o[k] ??= {}` is what lay there or what is put there now
> (only where the object that holds the table is written in sight, or the table's entry is made at that very place: a member of what
> anyone hands in, `el.props[key] = v`, is a table of no one object, and every value of the program would meet there)

<a id="in_sight_of"></a>`in_sight_of`(X, V) either:

1. if [`name_came`](#name_came)(X, V) and [`owner_seen`](#owner_seen)(X);
2. if [`name_came`](#name_came)(X, V) and [`or_assign`](#or_assign)(something, something, V).

<a id="owner_seen"></a>`owner_seen`(X) if all of:
  - [`mem`](#mem)(X, R, something);
  - [`in_bag`](js-walk.rofl.md#in_bag)(R, B);
  - [`literal_obj`](js-text.rofl.md#literal_obj)(B).

<a id="put_in"></a>`put_in`(X, V) if all of:
  - [`or_assign`](#or_assign)(Y, L, V);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, something);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X).

`takes`(X, V) either:

1. if [`or_assign`](#or_assign)(X, something, V);
2. if [`or_assign`](#or_assign)(X, V, something).

<a id="or_assign"></a>`or_assign`(X, L, V) if [`logical`](#logical)(X, something, something, something) and [`assign`](#assign)(X, L, V).

> `this.use = (h) => { .. return this }` gives back the object it is a member of: its `this` is the one it was put on

<a id="gives_self"></a>`gives_self`(F) if all of:
  - [`put_on_self`](#put_on_self)(F, M);
  - [`src`](js-walk.rofl.md#src)(ret(F), T);
  - [`this_of`](js-text.rofl.md#this_of)(T, M).

<a id="put_on_self"></a>`put_on_self`(F, M) if all of:
  - [`assign`](#assign)(something, L, F);
  - [`fn_value`](js-surface.rofl.md#fn_value)(F);
  - [`object_of`](js-structure.rofl.md#object_of)(L, T);
  - [`this_of`](js-text.rofl.md#this_of)(T, M).

> A NAME THE CALL SAYS: `set(name, v) { this.settings[name] = v }`, `get(name) { return this.settings[name] }`. What `set('view', View)`
> puts lies under 'view', what `get('view')` gives back is what lies there; a function that only hands its name on says it at its own calls

<a id="stores_key"></a>`stores_key`(F, J, I, X) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, N);
  - [`param`](#param)(N, F, J);
  - [`param`](#param)(V, F, I);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - [`one_table`](#one_table)(X);
  - unless [`is_param`](js-dataflow.rofl.md#is_param)(X, something, something) in the walk;
  - unless [`walks_down`](#walks_down)(F).

> (a table held in a field or written in sight; `const t = this.byRoot.get(root); t[name] = v` is any table that was ever kept)

<a id="one_table"></a>`one_table`(X) either:

1. if [`mem`](#mem)(X, something, something);
2. if [`node_of`](js-dataflow.rofl.md#node_of)(X, something).

`stores_key`(G, N, M, X) if all of:
  - [`stores_key`](#stores_key)(F, J, I, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`arg`](#arg)(C, J, B);
  - [`is_param`](js-dataflow.rofl.md#is_param)(B, G, N) in the walk;
  - [`arg`](#arg)(C, I, V);
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, G, M) in the walk.

> (put there once for all the calls, `said(X)`, and told apart by their names at the table itself)

`does`(X, put(`each`, said(X))) if [`put_said`](#put_said)(X, something, something).

<a id="put_said"></a>`put_said`(X, K, V) if [`key_put`](#key_put)(X, B, V) and [`lit_of`](js-dataflow.rofl.md#lit_of)(B, K).

`lands`(V, J), in the walk if all of:
  - [`keeps_said`](#keeps_said)(B, X);
  - [`asked`](js-walk.rofl.md#asked)(B, K, J);
  - [`put_said`](#put_said)(X, K, V).

> (asked under a name nobody said: whatever was put there)

`lands`(V, rs(C)), in the walk if all of:
  - [`keeps_said`](#keeps_said)(B, X);
  - [`asked`](js-walk.rofl.md#asked)(B, `each`, rs(C));
  - [`put_said`](#put_said)(X, something, V).

<a id="keeps_said"></a>`keeps_said`(B, X) if [`written`](js-text.rofl.md#written)(B, `each`, said(X)).

<a id="has_k"></a>`has_k`(B, K) if [`keeps_said`](#keeps_said)(B, X) and [`put_said`](#put_said)(X, K, something).

<a id="outside_put"></a>`outside_put`(C, K, V) if [`outside_put`](#outside_put)(C, `each`, said(X)) and [`put_said`](#put_said)(X, K, V).

`does`(X, put(`each`, V)) if [`key_open_put`](#key_open_put)(X, V).

<a id="names_it"></a>`names_it`(B) if [`lit_of`](js-dataflow.rofl.md#lit_of)(B, K) and K differs from `undefined`.

<a id="key_open_put"></a>`key_open_put`(X, V) either:

1. if all of:
   - [`owner_seen`](#owner_seen)(X);
   - [`key_put`](#key_put)(X, B, V);
   - unless [`names_it`](#names_it)(B);
   - unless [`a_param`](js-walk.rofl.md#a_param)(B);
2. if all of:
   - [`owner_seen`](#owner_seen)(X);
   - [`key_put`](#key_put)(X, B, V);
   - [`a_param`](js-walk.rofl.md#a_param)(B);
   - unless [`a_param`](js-walk.rofl.md#a_param)(V).

<a id="key_put"></a>`key_put`(X, B, V) if all of:
  - [`stores_key`](#stores_key)(F, J, I, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`arg`](#arg)(C, J, B);
  - [`arg`](#arg)(C, I, V).

<a id="reads_key"></a>`reads_key`(F, J, X) if all of:
  - [`src`](js-walk.rofl.md#src)(ret(F), E);
  - [`under_param`](#under_param)(E, F, J);
  - [`elof`](js-text.rofl.md#elof)(E, X);
  - unless [`walks_down`](#walks_down)(F).

> (no table: `read(at, path) { return more ? read(at[first], rest) : at[path] }` goes down into any object whatever)

<a id="walks_down"></a>`walks_down`(F) if [`goes_deep`](#goes_deep)(N) and F [is nearest to](#nearest_v) a node N.

`reads_key`(G, N, X) if all of:
  - [`reads_key`](#reads_key)(F, J, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`src`](js-walk.rofl.md#src)(ret(G), C);
  - [`arg`](#arg)(C, J, B);
  - [`is_param`](js-dataflow.rofl.md#is_param)(B, G, N) in the walk.

<a id="under_param"></a>`under_param`(E, F, J) if [`computed_key`](js-dataflow.rofl.md#computed_key)(E, N) and [`param`](#param)(N, F, J).

<a id="by_key"></a>`by_key`(E) if [`under_param`](#under_param)(E, F, something) and [`gives_written`](#gives_written)(F, E).

> (asked once for all the calls, `by(X)`, and told apart by their names only at the table itself, for the names it has)

`does`(X, at(`each`, by(X))) if [`reads_by`](#reads_by)(C, something, X) and [`result`](#result)(C, something).

`does`(B, at(`each`, by(X))) if [`at_obj`](#at_obj)(B, T), [`by_in`](#by_in)(T, X), and [`thing`](#thing)(B).

`does`(B, at(`each`, by(X))) if all of:
  - [`ends_at`](js-walk.rofl.md#ends_at)(B, R);
  - [`rd_at`](js-walk.rofl.md#rd_at)(R, `each`, by(X));
  - [`thing`](#thing)(B).

<a id="by_in"></a>`by_in`(T, X) either:

1. if [`j_at`](js-walk.rofl.md#j_at)(T, `each`, by(X));
2. if [`j_full`](js-walk.rofl.md#j_full)(T, U) and [`by_in`](#by_in)(U, X).

<a id="holds"></a>`holds`(B, N) either:

1. if all of:
   - [`open_h`](js-walk.rofl.md#open_h)(B, T);
   - [`j_at`](js-walk.rofl.md#j_at)(T, `each`, by(X));
   - N is at(`each`, by(X));
2. if all of:
   - [`asked`](js-walk.rofl.md#asked)(B, `each`, by(X));
   - [`reads_name`](#reads_name)(X, K, C);
   - [`has_k`](#has_k)(B, K);
   - N is at(K, rs(C));
3. if all of:
   - [`asked`](js-walk.rofl.md#asked)(B, `each`, by(X));
   - [`reads_any`](#reads_any)(X, C);
   - N is at(`each`, rs(C)).

<a id="reads_name"></a>`reads_name`(X, K, C) if all of:
  - [`reads_by`](#reads_by)(C, B, X);
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(B, K);
  - [`result`](#result)(C, something).

<a id="reads_any"></a>`reads_any`(X, C) either:

1. if all of:
   - [`reads_by`](#reads_by)(C, B, X);
   - [`result`](#result)(C, something);
   - unless [`names_it`](#names_it)(B);
   - unless [`a_param`](js-walk.rofl.md#a_param)(B);
2. if all of:
   - [`reads_by`](#reads_by)(C, B, X);
   - [`a_param`](js-walk.rofl.md#a_param)(B);
   - [`result`](#result)(C, something);
   - unless [`ret`](js-text.rofl.md#ret)(something, C).

<a id="reads_by"></a>`reads_by`(C, B, X) if all of:
  - [`reads_key`](#reads_key)(F, J, X);
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`arg`](#arg)(C, J, B).

`jobs`(rs(C), T) if [`reads_by`](#reads_by)(C, something, something) and [`result`](#result)(C, T).

`known`(K) if [`put_said`](#put_said)(something, K, something).

> A FUNCTION RUN UNDER A NAME THAT IS NOT SAID, FROM A TABLE WITH NAMES OF ITS OWN: `const methods = { info: (h) => .. }`, far from
> there `methods[key](h)`: any of them

`does`(V, run(C)) if all of:
  - [`asked`](js-walk.rofl.md#asked)(B, `each`, to(N));
  - [`by_a_name`](#by_a_name)(N);
  - [`literal_obj`](js-text.rofl.md#literal_obj)(B);
  - [`jobs`](#jobs)(to(N), run(C));
  - [`has`](js-text.rofl.md#has)(B, something, V);
  - [`is_fn`](js-text.rofl.md#is_fn)(V).

> ...or a list from a table of lists: `on[ev].forEach(h => h())`

`lands`(X, to(N)), in the walk if all of:
  - [`asked`](js-walk.rofl.md#asked)(B, `each`, to(N));
  - [`row_of`](js-walk.rofl.md#row_of)(B, X);
  - [`used_here`](js-walk.rofl.md#used_here)(N);
  - [`by_a_name`](#by_a_name)(N);
  - [`literal_obj`](js-text.rofl.md#literal_obj)(B).

> ...or an object from a table of objects: `types[name].parse(v)`

`lands`(V, to(N)), in the walk if all of:
  - [`asked`](js-walk.rofl.md#asked)(B, `each`, to(N));
  - [`at_hand`](#at_hand)(N);
  - [`by_a_name`](#by_a_name)(N);
  - [`literal_obj`](js-text.rofl.md#literal_obj)(B);
  - [`has`](js-text.rofl.md#has)(B, something, V);
  - unless [`is_fn`](js-text.rofl.md#is_fn)(V).

<a id="by_a_name"></a>`by_a_name`(N) if all of:
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(N, P);
  - unless [`says_symbol`](js-text.rofl.md#says_symbol)(P);
  - unless [`lit_of`](js-dataflow.rofl.md#lit_of)(P, something);
  - unless [`counts`](js-dataflow.rofl.md#counts)(P);
  - unless [`reckoned`](#reckoned)(P);
  - unless [`goes_deep`](#goes_deep)(N).

> (`xs[xs.length - 1]`, `xs[i + 1]` are places, no names)

<a id="reckoned"></a>`reckoned`(P) either:

1. if all of:
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(something, P);
   - [`binary`](#binary)(P, Op, something, something);
   - [`number_op`](#number_op)(Op);
2. if all of:
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(something, P);
   - [`binary`](#binary)(P, "+", something, X);
   - [`literal`](#literal)(X, I);
   - `int` is type_of(I).

`number_op` includes "-", "*", "/", "%".

Declared as facts:

- <a id="number_op"></a>`number_op` — rows in this file

> (no table: `equals(a[k], b[k])` inside equals, `at = at[part]` in a loop, which go into any object whatever)

<a id="goes_deep"></a>`goes_deep`(N) either:

1. if all of:
   - [`itself_on`](#itself_on)(F, E);
   - [`of_member`](#of_member)(E, N);
   - F [is nearest to](#nearest_v) a node N;
2. if all of:
   - [`part_read`](#part_read)(N, X);
   - [`holds_read`](#holds_read)(V, N);
   - [`assign`](#assign)(something, L, V);
   - a node L [sees](js-dataflow.rofl.md#sees_binder) D;
   - a node X [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="part_read"></a>`part_read`(N, X) if [`computed_key`](js-dataflow.rofl.md#computed_key)(N, something) and [`object_of`](js-structure.rofl.md#object_of)(N, X).

`part_read`(N, Y) if [`part_read`](#part_read)(N, X) and [`passes`](js-fields.rofl.md#passes)(X, Y) in the value.

<a id="holds_read"></a>`holds_read`(N, E) either:

1. if [`computed_key`](js-dataflow.rofl.md#computed_key)(N, something) and E is N;
2. if [`passes`](js-fields.rofl.md#passes)(N, X) in the value and [`holds_read`](#holds_read)(X, E).

<a id="itself_on"></a>`itself_on`(F, E) if a call C [resolves to](js-callgraph.rofl.md#resolves) F and C [passes](js-dataflow.rofl.md#arg_at) a node E at some index.

<a id="of_member"></a>`of_member`(N, X) either:

1. if [`computed_key`](js-dataflow.rofl.md#computed_key)(N, something) and X is N;
2. if [`takes`](#takes)(N, X) and [`computed_key`](js-dataflow.rofl.md#computed_key)(X, something).

<a id="at_hand"></a>`at_hand`(N) either:

1. if [`mem`](#mem)(something, N, something);
2. if [`ret`](js-text.rofl.md#ret)(something, N);
3. if [`back_to`](js-walk.rofl.md#back_to)(something, N).

> ...and the same of an object made by `new`: `const r = new Renderer()`, `const was = r[name]`, `r[name] = (...a) => was.apply(r, a)`
> (the object made in sight of the read: what a program merges by its keys, `into[k] = merge(into[k], from[k])`, holds things of any class)

`does`(M, X) either:

1. if all of:
   - [`made_near`](#made_near)(N, CD);
   - [`jobs`](#jobs)(to(N), run(C));
   - [`look`](js-walk.rofl.md#look)(CD, something, M);
   - [`is_fn`](js-text.rofl.md#is_fn)(M);
   - X is run(C);
2. if all of:
   - [`read_off`](#read_off)(N, E);
   - [`jobs`](#jobs)(to(N), run(C));
   - [`swapped`](#swapped)(E, M);
   - X is run(C).

<a id="made_near"></a>`made_near`(N, CD) if [`read_off`](#read_off)(N, E) and [`new`](#new)(E, CD).

<a id="read_off"></a>`read_off`(N, O) either:

1. if all of:
   - [`computed_key`](js-dataflow.rofl.md#computed_key)(N, P);
   - [`in_turn`](#in_turn)(P);
   - [`object_of`](js-structure.rofl.md#object_of)(N, O);
2. if [`read_off`](#read_off)(N, X) and [`takes`](#takes)(X, O).

`lands`(V, J), in the walk if all of:
  - [`swapped`](#swapped)(E, V);
  - [`need`](#need)(o(something, something, E), K, J);
  - `string` is type_of(K).

<a id="swapped"></a>`swapped`(E, V) if [`does`](#does)(E, swap(V)) and [`new_at`](#new_at)(E).

`does`(X, swap(V)) if [`set_in_turn`](#set_in_turn)(X, V).

<a id="set_in_turn"></a>`set_in_turn`(X, V) if all of:
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - [`computed_key`](js-dataflow.rofl.md#computed_key)(L, N);
  - [`in_turn`](#in_turn)(N);
  - [`object_of`](js-structure.rofl.md#object_of)(L, X);
  - [`fn_value`](js-surface.rofl.md#fn_value)(V).

> a name the loop walks: `for (const k in o)`, and its second name, `const p = k`

<a id="in_turn"></a>`in_turn`(N) either:

1. if [`walked_name`](#walked_name)(D) and [`binder_read`](js-dataflow.rofl.md#binder_read)(D, something, something, N);
2. if [`second_name`](#second_name)(N, M) and [`in_turn`](#in_turn)(M).

<a id="second_name"></a>`second_name`(N, M) either:

1. if [`computed_key`](js-dataflow.rofl.md#computed_key)(something, N) and [`takes`](#takes)(N, M);
2. if [`second_name`](#second_name)(something, N) and [`takes`](#takes)(N, M).

<a id="walked_name"></a>`walked_name`(D) either:

1. if all of:
   - [`enumerates`](#enumerates)(something, T, something);
   - [`edge`](#edge)(T, D);
   - [`declarator_id`](js-dataflow.rofl.md#declarator_id)(D, something);
2. if all of:
   - [`iterates`](#iterates)(S, T, something);
   - [`edge`](#edge)(T, D);
   - [`declarator_id`](js-dataflow.rofl.md#declarator_id)(D, something).

> AN OBJECT THAT KEEPS LISTENERS (`EventEmitter` of node, and what extends it). `s.on('open', h)` keeps h in s under the event's name,
> `s.emit('open', a)` on that same object runs it with a: the call `em(C)`, whose arguments are those of C past the name.
> `const tell = s.emit.bind(s, 'open')`: each call of `tell` is such an emit

`listening_verb` includes "on", "once", "addListener", "prependListener", "prependOnceListener".

<a id="hears"></a>`hears`(C, X, E, H) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, W);
  - [`listening_verb`](#listening_verb)(W);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(Y, E);
  - C [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
  - unless C [resolves to](js-callgraph.rofl.md#resolves) some function.

`puts`(X, ev(E), H) if [`hears`](#hears)(something, X, E, H).

`takes`(C, X) if [`hears`](#hears)(C, X, something, something).

`put_at`(F, X) if all of:
  - [`hears`](#hears)(something, X, something, H);
  - [`node_of`](js-dataflow.rofl.md#node_of)(H, F);
  - [`given_this`](#given_this)(F).

<a id="tells"></a>`tells`(C, X, E) if all of:
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, "emit");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(Y, E).

`tells`(bd(C, B), X, E) if [`bound_emit`](#bound_emit)(B, X, E) and [`bound_call`](#bound_call)(C, B).

<a id="bound_emit"></a>`bound_emit`(B, X, E) if all of:
  - [`says_args`](#says_args)(B, F, something);
  - [`mem`](#mem)(F, something, "emit");
  - an invocation B [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - B [passes](js-dataflow.rofl.md#arg_at) a node Y at 1;
  - [`lit_of`](js-dataflow.rofl.md#lit_of)(Y, E).

`does`(X, at(ev(E), tl(C))) if all of:
  - [`tells`](#tells)(C, X, E);
  - [`known`](#known)(ev(E));
  - unless [`of_scope`](js-walk.rofl.md#of_scope)(X).

`need`(any(CD), ev(E), tl(C)) if all of:
  - [`tells`](#tells)(C, X, E);
  - [`in_class`](js-prototypes.rofl.md#in_class)(X, CD);
  - [`known`](#known)(ev(E)).

`jobs`(tl(C), run(em(C))) if [`tells`](#tells)(C, something, something).

`lent`(N, J, X) either:

1. if all of:
   - [`tells`](#tells)(C, something, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - I > 0;
   - J is I - 1;
   - N is em(C);
2. if all of:
   - [`tells`](#tells)(bd(C, B), something, something);
   - [`lent`](#lent)(bd(C, B), I, X);
   - I > 0;
   - J is I - 1;
   - N is em(bd(C, B)).

<a id="told_at"></a>`told_at`(N, C) either:

1. if all of:
   - [`tells`](#tells)(C, something, something);
   - [`member_call`](js-callgraph.rofl.md#member_call)(C, something, something);
   - N is em(C);
2. if [`tells`](#tells)(bd(C, B), something, something) and N is em(bd(C, B)).

`enters`(C, F) if [`told_at`](#told_at)(X, C) and [`runs`](js-callgraph.rofl.md#runs)(X, F) in the walk.

Declared as facts:

- <a id="listening_verb"></a>`listening_verb` — rows in this file

> A QUEUE OF A PACKAGE RUNS ITS WORKER ON WHAT IS PUSHED: `const q = fastq(o, work, 1)`, `q.push(job, cb)` runs `work.call(o, job, ..)`.
> The run is `qu(C)`, C the call that made this queue: its worker gets what is pushed into it and into no other

`queue_package` includes "fastq".

<a id="queue_of"></a>`queue_of`(C, W, I) if all of:
  - an invocation C [is an external call of](js-dataflow.rofl.md#ext_call) a module P;
  - [`queue_package`](#queue_package)(P);
  - [`arg_count`](js-surface.rofl.md#arg_count)(C, N);
  - an index I is N - 2;
  - C [passes](js-dataflow.rofl.md#arg_at) a node W at I.

`does`(W, run(qu(C))) if [`queue_of`](#queue_of)(C, W, something).

`born`(C) if [`queue_of`](#queue_of)(C, something, something).

`does`(C, J) if [`queue_of`](#queue_of)(C, something, something) and [`result`](#result)(C, J).

`lent`(N, E, O) either:

1. if all of:
   - [`queue_of`](#queue_of)(C, something, 1);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node O at 0;
   - N is qu(C);
   - E is -1;
2. if all of:
   - [`queue_of`](#queue_of)(C, something, something);
   - [`does`](#does)(C, put(`queued`, O));
   - N is qu(C);
   - E is 0.

`puts`(X, `queued`, V) if all of:
  - [`queue_of`](#queue_of)(something, something, something);
  - [`member_call`](js-callgraph.rofl.md#member_call)(C, X, W);
  - [`enqueues`](#enqueues)(W);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 0.

`enqueues` includes "push", "unshift".

Declared as facts:

- <a id="queue_package"></a>`queue_package` — rows in this file
- <a id="enqueues"></a>`enqueues` — rows in this file

