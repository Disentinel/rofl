---
world: js-taint-checks
books: code, effect, flow, gate, main, taint, tree, value, walk
default: taint
---

# js-taint-checks

> js-taint-checks.rofl — WHAT CLEANS AN INPUT ON ITS WAY. A value that came from outside is no danger where a test of it has
> passed (`if (!/^\d+$/.test(port)) throw ..`), or where a call has taken the danger out (`path.basename(p)`,
> `s.replace(/[^\w]/g, '')`). A check is good for a kind of sink and not for all: `..` looked for makes a path safe and a
> command not. So what is cut is said by kind, and what is left of an input goes on for the other kinds (js-taint.rofl,
> `only(K, L)`).
> 
>   cut[taint](E, K)            what the expression E holds is no danger to a sink of the kind K
>   checked[taint](E, A, K)     because the read E stands where the test or the statement A has settled it
>   cleaned[taint](C, K)        because the call C gives it back without what is dangerous there
>   tells[taint](T, X, How, K)  when the test T comes out How (truthy, falsy), what X holds is no danger to K
>   settles[taint](S, P, K)     when the statement S completes, what stands at the place P is no danger to K
> 
> A test is read by what it lets through, not by its being there. `/^[a-z.]+$/` lets no `;` in and is a check for a command;
> `/^([a-z]+.)*$/`, with a dot nobody escaped, lets anything in and is none, nor is `/[a-z]/`, which asks for one letter.
> A test the model cannot read is no check: the input goes on, and the row stays.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at)
- from js-bundles, in the walk: [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [new_of](js-callgraph.rofl.md#new_of)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [checked](js-concurrency.rofl.md#checked)
- from js-controlflow, in the code: [completes_abruptly](js-controlflow.rofl.md#completes_abruptly)
- from js-dataflow, in the code: [arm_under](js-dataflow.rofl.md#arm_under), [bin_op](js-dataflow.rofl.md#bin_op), [binder_read](js-dataflow.rofl.md#binder_read), [binds_name](js-dataflow.rofl.md#binds_name), [fixed_read](js-dataflow.rofl.md#fixed_read), [free_global](js-dataflow.rofl.md#free_global), [logic_op](js-dataflow.rofl.md#logic_op), [obj_lit](js-dataflow.rofl.md#obj_lit), [truth_of](js-dataflow.rofl.md#truth_of), [un_op](js-dataflow.rofl.md#un_op)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem), [decl_value](js-dataflow.rofl.md#decl_value), [node_of](js-dataflow.rofl.md#node_of), [param_node](js-dataflow.rofl.md#param_node), [param_use](js-dataflow.rofl.md#param_use), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [sure_arm](js-dataflow.rofl.md#sure_arm), [write_of](js-dataflow.rofl.md#write_of)
- from js-fields, in the field: [passes](js-fields.rofl.md#passes)
- from js-guards, in the gate: [after_return](js-guards.rofl.md#after_return), [switched](js-guards.rofl.md#switched), [tells](js-guards.rofl.md#tells)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-named-calls, in the walk: [param](js-named-calls.rofl.md#param), [put_at](js-named-calls.rofl.md#put_at)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of), [seq_at](js-structure.rofl.md#seq_at), [step_in](js-structure.rofl.md#step_in)
- from js-walk-effects, in the walk: [gives](js-walk-effects.rofl.md#gives)
- from js-walk-language, in the main: [strict](js-walk-language.rofl.md#strict)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="async"></a>`async`
  - <a id="awaits"></a>`awaits`
  - <a id="body"></a>`body`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="member"></a>`member`
  - <a id="ref"></a>`ref`
  - <a id="regex"></a>`regex`
  - <a id="repeats"></a>`repeats`
  - <a id="spread_elems"></a>`spread_elems`
  - <a id="template_part"></a>`template_part`

`taint_kind` includes `command`, `argument`, `code`, `path`, `request`.

Declared as facts:

- <a id="taint_kind"></a>`taint_kind` — rows in this file
- <a id="taint_danger"></a>`taint_danger` — rows in this file
- <a id="taint_dangers"></a>`taint_dangers` — rows in this file
- <a id="taint_must"></a>`taint_must` — rows in this file
- <a id="taint_same_text"></a>`taint_same_text` — rows in this file
- <a id="taint_same_order"></a>`taint_same_order` — rows in this file
- <a id="taint_tame_type"></a>`taint_tame_type` — rows in this file
- <a id="taint_says_number"></a>`taint_says_number` — rows in this file
- <a id="taint_turned"></a>`taint_turned` — rows in this file
- <a id="taint_clean_call"></a>`taint_clean_call` — rows in this file
- <a id="taint_whole_path"></a>`taint_whole_path` — rows in this file
- <a id="taint_esc_any"></a>`taint_esc_any` — rows in this file

> WHAT IS DANGEROUS WHERE: a character that, let through, is enough. `\w`, `\s` stand for their class.
> (an address is chosen by its letters: only a list or a number makes a request safe)

`taint_danger` lists:

| arg 1 | arg 2 |
|---|---|
| `command` | ";" |
| `command` | "\|" |
| `command` | "&" |
| `command` | "$" |
| `command` | "`" |
| `command` | ">" |
| `command` | "<" |
| `command` | "\\s" |
| `command` | "\\n" |
| `argument` | "-" |
| `code` | "(" |
| `code` | "`" |
| `code` | "=" |
| `code` | ";" |
| `code` | "'" |
| `code` | "\"" |
| `request` | "\\w" |
| `request` | "a" |
| `request` | "A" |

> a path climbs only by a dot and a slash together

`taint_dangers` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `path` | "." | "/" |
| `path` | "." | "\\" |

> what a list of forbidden characters must hold to be one

`taint_must` lists:

| arg 1 | arg 2 |
|---|---|
| `command` | ";" |
| `command` | "\|" |
| `command` | "&" |
| `command` | "$" |
| `command` | "`" |

> A REGULAR EXPRESSION, READ CHARACTER BY CHARACTER

<a id="rx_is"></a>`rx_is`(R, V) either:

1. if [`regex`](#regex)(R, V, something);
2. if all of:
   - [`rx_made`](#rx_made)(R);
   - R [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - [`literal`](#literal)(X, V);
   - `string` is type_of(V).

<a id="rx_made"></a>`rx_made`(N) if [`callee`](js-jsx.rofl.md#callee)(N, F) in the value and a node F [refers to the free](js-dataflow.rofl.md#free_global) "RegExp" in some file.

<a id="rx_all"></a>`rx_all`(R) either:

1. if [`regex`](#regex)(R, something, F), N is the number of segments of F split by "G", and N > 1;
2. if all of:
   - [`rx_made`](#rx_made)(R);
   - R [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
   - [`literal`](#literal)(X, F);
   - `string` is type_of(F);
   - M is the number of segments of F split by "g";
   - M > 1.

<a id="rx_lines"></a>`rx_lines`(R) if [`regex`](#regex)(R, something, F), N is the number of segments of F split by "M", and N > 1.

<a id="rx_at"></a>`rx_at`(X, R) either:

1. if [`rx_is`](#rx_is)(X, something) and R is X;
2. if [`rx_is`](#rx_is)(R, something) and X [is the value of](js-bundles.rofl.md#takes) R;
3. if [`rx_is`](#rx_is)(R, something) and X [holds the node](js-dataflow.rofl.md#node_of) R.

<a id="rx_text"></a>`rx_text`(V) if [`rx_is`](#rx_is)(something, V), N is the length of V, N > 0, and N < 400.

<a id="rx_ch"></a>`rx_ch`(V, E, C) either:

1. if [`rx_text`](#rx_text)(V), C is the character 0 of V, and E is 0;
2. if all of:
   - [`rx_ch`](#rx_ch)(V, I, something);
   - E is I + 1;
   - N is the length of V;
   - E < N;
   - C is the character E of V.

> the state before the character I: outside a class, after a backslash there, a class just opened, in it, after a
> backslash in it; and how many parentheses are open

<a id="rx_st"></a>`rx_st`(V, N, E, X) either:

1. if [`rx_text`](#rx_text)(V), N is 0, E is `out`, and X is 0;
2. if all of:
   - [`rx_st`](#rx_st)(V, I, S, X);
   - [`rx_ch`](#rx_ch)(V, I, C);
   - [`taint_rx`](#taint_rx)(S, C, E);
   - N is I + 1;
3. if all of:
   - [`rx_st`](#rx_st)(V, I, S, X);
   - [`rx_ch`](#rx_ch)(V, I, C);
   - [`taint_rx_else`](#taint_rx_else)(S, E);
   - N is I + 1;
   - unless [`taint_rx`](#taint_rx)(S, C, something);
   - unless [`taint_rx_deep`](#taint_rx_deep)(S, C, something);
4. if all of:
   - [`rx_st`](#rx_st)(V, I, E, D);
   - [`rx_ch`](#rx_ch)(V, I, C);
   - [`taint_rx_deep`](#taint_rx_deep)(E, C, Up);
   - X is D + Up;
   - X >= 0;
   - N is I + 1.

`taint_rx` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `out` | "\\" | `esc` |
| `out` | "[" | `new` |
| `new` | "^" | `in` |
| `new` | "\\" | `in_esc` |
| `new` | "]" | `out` |
| `in` | "\\" | `in_esc` |
| `in` | "]" | `out` |

`taint_rx_else` lists:

| arg 1 | arg 2 |
|---|---|
| `out` | `out` |
| `esc` | `out` |
| `new` | `in` |
| `in` | `in` |
| `in_esc` | `in` |

`taint_rx_deep` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `out` | "(" | 1 |
| `out` | ")" | -1 |

Declared as facts:

- <a id="taint_rx"></a>`taint_rx` — rows in this file
- <a id="taint_rx_else"></a>`taint_rx_else` — rows in this file
- <a id="taint_rx_deep"></a>`taint_rx_deep` — rows in this file

> a character it lets through where it matches; one after a backslash that stands for a class keeps the backslash

<a id="rx_lets"></a>`rx_lets`(V, C) if all of:
  - [`rx_st`](#rx_st)(V, I, `in`, something);
  - [`rx_ch`](#rx_ch)(V, I, C);
  - C differs from "]";
  - C differs from "\\";
  - unless [`rx_span`](#rx_span)(V, I).

`rx_lets`(V, C) if all of:
  - [`rx_st`](#rx_st)(V, I, `new`, something);
  - [`rx_ch`](#rx_ch)(V, I, C);
  - C differs from "^";
  - C differs from "]";
  - C differs from "\\".

`rx_lets`(V, C) if all of:
  - [`rx_st`](#rx_st)(V, I, `out`, something);
  - [`rx_ch`](#rx_ch)(V, I, C);
  - unless [`taint_rx_sign`](#taint_rx_sign)(C);
  - unless [`rx_group_sign`](#rx_group_sign)(V, I).

`rx_lets`(V, C) if [`rx_esc`](#rx_esc)(V, I, C), unless [`taint_rx_letter`](#taint_rx_letter)(C).

`rx_lets`(V, E) if [`rx_esc`](#rx_esc)(V, I, C), [`taint_rx_letter`](#taint_rx_letter)(C), and E is concat("\\", C).

<a id="rx_esc"></a>`rx_esc`(V, I, C) if [`rx_st`](#rx_st)(V, I, `esc` or `in_esc`, something) and [`rx_ch`](#rx_ch)(V, I, C).

`taint_rx_sign` includes "^", "$", "(", ")", "[", "\\", "|", "*", "+", "?", "{", "}", ".".

`taint_rx_letter` includes "w", "d", "s", "n", "r", "t", "b", "W", "S", "D", "x", "u", "p", "P", "k", "c".

Declared as facts:

- <a id="taint_rx_sign"></a>`taint_rx_sign` — rows in this file
- <a id="taint_rx_letter"></a>`taint_rx_letter` — rows in this file

> `(?:`, `(?=`, `(?!`, `(?<`: the sign after the question mark is no character

<a id="rx_group_sign"></a>`rx_group_sign`(V, I) if all of:
  - [`rx_ch`](#rx_ch)(V, H, "(");
  - [`rx_ch`](#rx_ch)(V, J, "?");
  - J is H + 1;
  - I is H + 2;
  - [`rx_ch`](#rx_ch)(V, I, something).

> `a-z` in a class: the dash is no character, unless it stands first or last

<a id="rx_span"></a>`rx_span`(V, I) if all of:
  - [`rx_st`](#rx_st)(V, I, `in`, something);
  - [`rx_ch`](#rx_ch)(V, I, "-");
  - J is I + 1;
  - [`rx_ch`](#rx_ch)(V, J, D);
  - D differs from "]";
  - H is I - 1;
  - [`rx_st`](#rx_st)(V, H, S, something);
  - [`rx_ch`](#rx_ch)(V, H, C);
  - [`taint_rx_in`](#taint_rx_in)(S);
  - C differs from "^";
  - unless [`rx_spanned`](#rx_spanned)(V, H, C).

<a id="rx_spanned"></a>`rx_spanned`(V, H, "-") if [`rx_st`](#rx_st)(V, H, `new`, something).

`taint_rx_in` includes `new`, `in`, `in_esc`.

Declared as facts:

- <a id="taint_rx_in"></a>`taint_rx_in` — rows in this file

> ... and what it spans is letters of one case or digits, or it is not read

<a id="rx_open"></a>`rx_open`(V) if all of:
  - [`rx_span`](#rx_span)(V, I);
  - H is I - 1;
  - J is I + 1;
  - [`rx_ch`](#rx_ch)(V, H, X);
  - [`rx_ch`](#rx_ch)(V, J, B);
  - unless [`taint_span`](#taint_span)(X, B).

`taint_span` lists:

| arg 1 | arg 2 |
|---|---|
| "a" | "z" |
| "A" | "Z" |
| "0" | "9" |
| "a" | "f" |
| "A" | "F" |
| "1" | "9" |
| "0" | "1" |
| "0" | "2" |
| "0" | "3" |
| "0" | "4" |
| "0" | "5" |
| "0" | "7" |
| "1" | "4" |
| "1" | "5" |
| "1" | "3" |
| "1" | "2" |
| "g" | "z" |
| "b" | "z" |

`rx_open`(V) either:

1. if all of:
   - [`rx_st`](#rx_st)(V, I, `out`, something);
   - [`rx_ch`](#rx_ch)(V, I, ".");
   - unless [`rx_group_sign`](#rx_group_sign)(V, I);
2. if [`rx_not`](#rx_not)(V);
3. if [`rx_esc`](#rx_esc)(V, something, C) and [`taint_esc_any`](#taint_esc_any)(C);
4. if [`rx_st`](#rx_st)(V, I, `out`, 0) and [`rx_ch`](#rx_ch)(V, I, "|").

`taint_esc_any` includes "W", "S", "D", "x", "u", "p", "P", "k", "c".

Declared as facts:

- <a id="taint_span"></a>`taint_span` — rows in this file

> a class turned over, `[^..]`

<a id="rx_not"></a>`rx_not`(V) if [`rx_st`](#rx_st)(V, I, `new`, something) and [`rx_ch`](#rx_ch)(V, I, "^").

> the whole text is what it says, from the first character to the last

<a id="rx_whole"></a>`rx_whole`(V) if all of:
  - [`rx_ch`](#rx_ch)(V, 0, "^");
  - N is the length of V;
  - L is N - 1;
  - [`rx_ch`](#rx_ch)(V, L, "$");
  - [`rx_st`](#rx_st)(V, L, `out`, 0);
  - unless [`rx_open`](#rx_open)(V).

> one class and nothing else, `[;|&$`]+`

<a id="rx_ends"></a>`rx_ends`(V, I) if [`rx_st`](#rx_st)(V, I, `in`, something) and [`rx_ch`](#rx_ch)(V, I, "]").

<a id="rx_one"></a>`rx_one`(V) if [`rx_ch`](#rx_ch)(V, 0, "[") and [`rx_ends`](#rx_ends)(V, I), unless [`rx_more`](#rx_more)(V, I).

<a id="rx_more"></a>`rx_more`(V, I) if all of:
  - [`rx_ends`](#rx_ends)(V, I);
  - [`rx_ch`](#rx_ch)(V, J, C);
  - J > I;
  - C differs from "+";
  - C differs from "*".

<a id="rx_harms"></a>`rx_harms`(V, K) either:

1. if [`rx_lets`](#rx_lets)(V, C) and [`taint_danger`](#taint_danger)(K, C);
2. if all of:
   - [`taint_dangers`](#taint_dangers)(K, X, B);
   - [`rx_lets`](#rx_lets)(V, X);
   - [`rx_lets`](#rx_lets)(V, B).

> what matches is no danger to K

<a id="rx_good"></a>`rx_good`(V, K) if all of:
  - [`rx_whole`](#rx_whole)(V);
  - [`taint_kind`](#taint_kind)(K);
  - unless [`rx_harms`](#rx_harms)(V, K).

> what does not match is none

<a id="rx_bad"></a>`rx_bad`(V, K) if all of:
  - [`rx_one`](#rx_one)(V);
  - [`taint_must`](#taint_must)(K, something);
  - unless [`rx_not`](#rx_not)(V);
  - unless [`rx_lacks`](#rx_lacks)(V, K).

<a id="rx_lacks"></a>`rx_lacks`(V, K) if [`rx_one`](#rx_one)(V) and [`taint_must`](#taint_must)(K, C), unless [`rx_lets`](#rx_lets)(V, C).

`rx_bad`(V, `path`) if [`rx_dots`](#rx_dots)(V), [`rx_ch`](#rx_ch)(V, 0, C), and C differs from "^".

<a id="rx_dots"></a>`rx_dots`(V) either:

1. if [`rx_text`](#rx_text)(V), N is the number of segments of V split by "\\.\\.", and N > 1;
2. if [`rx_text`](#rx_text)(V), N is the number of segments of V split by "\\.{2", and N > 1.

> `^(\.\.[\/\\])+` finds all of them in a path node has put in order

<a id="rx_climbs"></a>`rx_climbs`(V) if [`rx_dots`](#rx_dots)(V) and [`rx_ch`](#rx_ch)(V, 0, "^").

> WHAT A TEST SAYS OF WHAT IT TESTS, by its own text

`tells`(C, X, N, K), in the taint either:

1. if all of:
   - [`rx_asks`](#rx_asks)(C, X, R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_good`](#rx_good)(V, K);
   - N is `truthy`;
   - unless [`rx_lines`](#rx_lines)(R);
2. if all of:
   - [`rx_asks`](#rx_asks)(C, X, R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_bad`](#rx_bad)(V, K);
   - N is `falsy`;
3. if all of:
   - [`rx_asks`](#rx_asks)(C, X, R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_climbs`](#rx_climbs)(V);
   - [`in_order`](#in_order)(X);
   - N is `falsy`;
   - K is `path`.

<a id="rx_asks"></a>`rx_asks`(C, X, R) either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O "test" or "exec";
   - [`rx_at`](#rx_at)(O, R);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "match";
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
   - [`rx_at`](#rx_at)(Y, R).

> it is one of the values written: `x === 'a'`, `typeof x === 'number'`, `['a', 'b'].includes(x)`, `x in { a: 1 }`

`tells`(T, X, How, K), in the taint either:

1. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, Op, X, L);
   - [`taint_same_text`](#taint_same_text)(Op, How);
   - [`truth_of`](js-dataflow.rofl.md#truth_of)(L, something);
   - [`taint_kind`](#taint_kind)(K);
2. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, Op, L, X);
   - [`taint_same_text`](#taint_same_text)(Op, How);
   - [`truth_of`](js-dataflow.rofl.md#truth_of)(L, something);
   - [`taint_kind`](#taint_kind)(K).

`taint_same_text` lists:

| arg 1 | arg 2 |
|---|---|
| "===" | `truthy` |
| "==" | `truthy` |
| "!==" | `falsy` |
| "!=" | `falsy` |

`tells`(T, X, How, K), in the taint if all of:
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, Op, U, L);
  - [`taint_same_text`](#taint_same_text)(Op, How);
  - [`un_op`](js-dataflow.rofl.md#un_op)(U, "typeof", X);
  - [`literal`](#literal)(L, Ty);
  - [`taint_tame_type`](#taint_tame_type)(Ty);
  - [`taint_kind`](#taint_kind)(K).

`taint_tame_type` includes "number", "boolean", "undefined".

`tells`(C, X, `truthy`, K), in the taint if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O "includes";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - O [holds the node](js-dataflow.rofl.md#node_of) Y;
  - [`written_list`](#written_list)(Y);
  - [`taint_kind`](#taint_kind)(K).

`tells`(C, X, `truthy`, K), in the taint if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O "has";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`written_set`](#written_set)(O);
  - [`taint_kind`](#taint_kind)(K).

`tells`(C, X, `truthy`, K), in the taint if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O "hasOwnProperty";
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - O [holds the node](js-dataflow.rofl.md#node_of) Y;
  - Y [is an object literal](js-dataflow.rofl.md#obj_lit);
  - [`taint_kind`](#taint_kind)(K).

`tells`(T, X, `truthy`, K), in the taint if all of:
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, "in", X, O);
  - a node O [holds the node](js-dataflow.rofl.md#node_of) Y;
  - Y [is an object literal](js-dataflow.rofl.md#obj_lit);
  - [`taint_kind`](#taint_kind)(K).

`tells`(T, X, How, K), in the taint if all of:
  - [`found_at`](#found_at)(T, C, Found, How);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O "indexOf";
  - Found is `yes`;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - O [holds the node](js-dataflow.rofl.md#node_of) Y;
  - [`written_list`](#written_list)(Y);
  - [`taint_kind`](#taint_kind)(K).

<a id="written_list"></a>`written_list`(X) if [`array`](#array)(X), unless [`unwritten`](#unwritten)(X).

<a id="unwritten"></a>`unwritten`(Y) either:

1. if all of:
   - [`array`](#array)(Y);
   - a node Y [has the element](js-dataflow.rofl.md#array_elem) at some index a node X;
   - unless [`literal`](#literal)(X, something);
2. if [`spread_elems`](#spread_elems)(Y, something, something).

<a id="written_set"></a>`written_set`(O) if all of:
  - a node O [is the value of](js-bundles.rofl.md#takes) a node N;
  - [`new_of`](js-callgraph.rofl.md#new_of)(N, S, something);
  - [`taint_keeps_list`](#taint_keeps_list)(S);
  - N [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`written_list`](#written_list)(X).

`taint_keeps_list` includes "Set", "Map".

Declared as facts:

- <a id="taint_keeps_list"></a>`taint_keeps_list` — rows in this file

> it is a number, an address by its digits

`tells`(C, X, How, K), in the taint if all of:
  - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and M;
  - [`taint_says_number`](#taint_says_number)(R, M, How);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`taint_kind`](#taint_kind)(K);
  - K differs from `request`.

`taint_says_number` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "net" | "isIP" | `truthy` |
| "net" | "isIPv4" | `truthy` |
| "net" | "isIPv6" | `truthy` |
| "ip" | "isV4Format" | `truthy` |
| "ip" | "isV6Format" | `truthy` |
| "validator" | "isIP" | `truthy` |
| "validator" | "isInt" | `truthy` |
| "validator" | "isNumeric" | `truthy` |
| "validator" | "isAlphanumeric" | `truthy` |
| "validator" | "isUUID" | `truthy` |
| "validator" | "isPort" | `truthy` |

`tells`(C, X, How, K), in the taint if all of:
  - [`says_number`](#says_number)(C, How);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`taint_kind`](#taint_kind)(K).

<a id="says_number"></a>`says_number`(C, How) either:

1. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) G in some file;
   - [`taint_number_test`](#taint_number_test)(G, How);
2. if all of:
   - C [calls a member](js-callgraph.rofl.md#member_call) of a node O a key K;
   - O [refers to the free](js-dataflow.rofl.md#free_global) "Number" in some file;
   - [`taint_number_member`](#taint_number_member)(K);
   - How is `truthy`.

`taint_number_test` lists:

| arg 1 | arg 2 |
|---|---|
| "isNaN" | `falsy` |
| "isFinite" | `truthy` |

`taint_number_member` includes "isInteger", "isFinite", "isSafeInteger".

Declared as facts:

- <a id="taint_number_test"></a>`taint_number_test` — rows in this file
- <a id="taint_number_member"></a>`taint_number_member` — rows in this file

> no `..` in it; or it still stands under a folder, once node has put it in order

`tells`(C, X, `falsy`, `path`), in the taint if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "includes";
  - C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
  - [`literal`](#literal)(Z, D);
  - [`taint_dots`](#taint_dots)(D).

`tells`(T, X, How, `path`), in the taint if all of:
  - [`found_at`](#found_at)(T, C, `no`, How);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "indexOf";
  - C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
  - [`literal`](#literal)(Z, D);
  - [`taint_dots`](#taint_dots)(D).

`tells`(T, X, How, `path`), in the taint if all of:
  - [`found_at`](#found_at)(T, C, `first`, How);
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "indexOf";
  - [`in_order`](#in_order)(X).

`tells`(C, X, `truthy`, `path`), in the taint if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "startsWith" and [`in_order`](#in_order)(X).

`tells`(C, X, `falsy`, `path`), in the taint if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node Y "startsWith";
  - C [passes](js-dataflow.rofl.md#arg_at) a node Z at 0;
  - [`literal`](#literal)(Z, D);
  - [`taint_dots`](#taint_dots)(D);
  - [`from_there`](#from_there)(Y, X).

`taint_dots` includes "..", "../".

Declared as facts:

- <a id="taint_dots"></a>`taint_dots` — rows in this file

> `path.relative(root, x)`, and the name it was given

<a id="from_there"></a>`from_there`(Y, X) either:

1. if an invocation Y [goes to the api](js-api-effects.rofl.md#api_at) "path" and "relative", and Y [passes](js-dataflow.rofl.md#arg_at) a node X at 1;
2. if all of:
   - a node Y [is the value of](js-bundles.rofl.md#takes) a node C;
   - C [goes to the api](js-api-effects.rofl.md#api_at) "path" and "relative";
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at 1.

<a id="in_order"></a>`in_order`(X) either:

1. if [`orders`](#orders)(X);
2. if X [is the value of](js-bundles.rofl.md#takes) a node C and [`orders`](#orders)(C);
3. if all of:
   - X [is the value of](js-bundles.rofl.md#takes) a node Y;
   - [`awaits`](#awaits)(Y, C);
   - [`orders`](#orders)(C);
4. if [`order_in`](#order_in)(F, I) and [`param`](js-named-calls.rofl.md#param)(X, F, I).

<a id="order_in"></a>`order_in`(F, I) if [`order_at`](#order_at)(C, I) and an invocation C [may run](js-answers.rofl.md#may_run) F.

<a id="order_at"></a>`order_at`(C, I) either:

1. if [`orders`](#orders)(Y) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
2. if all of:
   - [`orders`](#orders)(X);
   - a node Y [is the value of](js-bundles.rofl.md#takes) a node X;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) Y at an index I.

> what is said of `path.join(root, p)` is said of p

`tells`(T, Y, How, `path`), in the taint if [`tells`](js-guards.rofl.md#tells)(T, X, How, `path`) in the taint and [`ordered_from`](#ordered_from)(X, Y).

<a id="ordered_from"></a>`ordered_from`(X, Y) either:

1. if [`orders`](#orders)(X) and an invocation X [passes](js-dataflow.rofl.md#arg_at) a node Y at some index;
2. if all of:
   - [`fixed_read`](js-dataflow.rofl.md#fixed_read)(X, C);
   - [`orders`](#orders)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at some index.

<a id="orders"></a>`orders`(C) if an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and K, and [`taint_whole_path`](#taint_whole_path)(R, K).

`taint_whole_path` lists:

| arg 1 | arg 2 |
|---|---|
| "path" | "join" |
| "path" | "resolve" |
| "path" | "normalize" |
| "fs" | "realpathSync" |
| "fs" | "realpath" |
| "fs.promises" | "realpath" |

> `x.indexOf(y)` against -1 and 0: found somewhere (yes), nowhere (no), at the start (first)

<a id="found_at"></a>`found_at`(T, C, F, How) if all of:
  - [`bin_op`](js-dataflow.rofl.md#bin_op)(T, Op, C, N);
  - [`index_call`](#index_call)(C);
  - [`number_of`](#number_of)(N, V);
  - [`taint_same_order`](#taint_same_order)(Op, V, F, How).

<a id="index_call"></a>`index_call`(C) if an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "indexOf".

<a id="number_of"></a>`number_of`(N, V) either:

1. if [`literal`](#literal)(N, V) and `int` is type_of(V);
2. if all of:
   - [`un_op`](js-dataflow.rofl.md#un_op)(N, "-", X);
   - [`literal`](#literal)(X, U);
   - `int` is type_of(U);
   - V is 0 - U.

`taint_same_order` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| "===" | -1 | `no` | `truthy` |
| "==" | -1 | `no` | `truthy` |
| "<" | 0 | `no` | `truthy` |
| "!==" | -1 | `no` | `falsy` |
| "!=" | -1 | `no` | `falsy` |
| ">=" | 0 | `no` | `falsy` |
| ">" | -1 | `no` | `falsy` |
| "===" | -1 | `yes` | `falsy` |
| "==" | -1 | `yes` | `falsy` |
| "<" | 0 | `yes` | `falsy` |
| "!==" | -1 | `yes` | `truthy` |
| "!=" | -1 | `yes` | `truthy` |
| ">=" | 0 | `yes` | `truthy` |
| ">" | -1 | `yes` | `truthy` |
| "===" | 0 | `first` | `truthy` |
| "==" | 0 | `first` | `truthy` |
| "!==" | 0 | `first` | `falsy` |
| "!=" | 0 | `first` | `falsy` |

> A CHECK IN A FUNCTION OF ITS OWN. `isName(x)`: every way it gives back a yes has settled its parameter. `mustBeName(x)`:
> it completes only when it has

<a id="says"></a>`says`(T, X, How, K) either:

1. if [`tells`](js-guards.rofl.md#tells)(T, X, How, K) in the taint;
2. if all of:
   - [`check_call`](#check_call)(T, F);
   - [`fn_tells`](#fn_tells)(F, I, How, K);
   - T [passes](js-dataflow.rofl.md#arg_at) X at an index I;
   - unless [`check_other`](#check_other)(T, F).

<a id="check_call"></a>`check_call`(C, F) either:

1. if [`fn_tells`](#fn_tells)(F, something, something, something) and an invocation C [may run](js-answers.rofl.md#may_run) F;
2. if [`fn_keeps`](#fn_keeps)(F, something, something) and an invocation C [may run](js-answers.rofl.md#may_run) F.

<a id="check_other"></a>`check_other`(C, F) if all of:
  - [`check_call`](#check_call)(C, F);
  - an invocation C [may run](js-answers.rofl.md#may_run) G;
  - G differs from F.

<a id="fn_tells"></a>`fn_tells`(F, I, How, K) if all of:
  - [`fn_asks_of`](#fn_asks_of)(F, I, K);
  - [`taint_turned`](#taint_turned)(How, something);
  - F [returns](js-dataflow.rofl.md#returns) some node;
  - unless [`fn_lets`](#fn_lets)(F, I, How, K).

> it ends without a value, a no: `if (bad(x)) return true;` and nothing after

<a id="fn_lets"></a>`fn_lets`(F, I, `falsy`, K) if all of:
  - [`fn_asks_of`](#fn_asks_of)(F, I, K);
  - [`body`](#body)(F, B);
  - [`strict`](js-walk-language.rofl.md#strict)(B) in the tree;
  - unless a node B [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
  - unless [`end_tells`](#end_tells)(F, I, K).

<a id="end_tells"></a>`end_tells`(F, I, K) if all of:
  - [`body`](#body)(F, B);
  - [`nth`](#nth)(B, something, S);
  - [`parent`](#parent)(S, T);
  - [`tells_in`](#tells_in)(T, X, H, K);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I);
  - [`taint_turned`](#taint_turned)(H, No);
  - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, No);
  - [`parent`](#parent)(S, Y);
  - a node Y [completes abruptly](js-controlflow.rofl.md#completes_abruptly).

`taint_turned` lists:

| arg 1 | arg 2 |
|---|---|
| `truthy` | `falsy` |
| `falsy` | `truthy` |

<a id="fn_asks_of"></a>`fn_asks_of`(F, I, K) if [`tells_in`](#tells_in)(something, X, something, K) and [`param`](js-named-calls.rofl.md#param)(X, F, I).

`fn_lets`(F, I, How, K) if all of:
  - [`fn_asks_of`](#fn_asks_of)(F, I, K);
  - F [returns](js-dataflow.rofl.md#returns) a node E;
  - [`taint_turned`](#taint_turned)(How, something);
  - unless [`ret_tells`](#ret_tells)(F, E, I, How, K).

<a id="ret_tells"></a>`ret_tells`(F, E, I, How, K) either:

1. if all of:
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`tells_in`](#tells_in)(E, X, How, K);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
2. if all of:
   - [`fn_asks_of`](#fn_asks_of)(F, I, K);
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`truth_of`](js-dataflow.rofl.md#truth_of)(E, No);
   - [`taint_turned`](#taint_turned)(No, How);
3. if all of:
   - [`only_when`](#only_when)(E, T, H);
   - F [returns](js-dataflow.rofl.md#returns) a node E;
   - [`tells_of`](#tells_of)(T, F, I, H, K);
   - [`taint_turned`](#taint_turned)(How, something).

<a id="tells_of"></a>`tells_of`(T, F, I, How, K) if [`tells_in`](#tells_in)(T, X, How, K) and [`param`](js-named-calls.rofl.md#param)(X, F, I).

<a id="only_when"></a>`only_when`(E, T, H) either:

1. if all of:
   - [`tells_in`](#tells_in)(T, something, H, something);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(X, T, H);
   - [`inside`](#inside)(X, E);
2. if all of:
   - [`tells_in`](#tells_in)(T, something, H, something);
   - [`after_return`](js-guards.rofl.md#after_return)(S, T, H);
   - a step S [runs within the step](js-structure.rofl.md#step_in) E.

<a id="fn_keeps"></a>`fn_keeps`(F, I, K) if all of:
  - [`body`](#body)(F, B);
  - a node B [runs in order](js-structure.rofl.md#seq_at) at some index a step S;
  - [`throws_unless`](#throws_unless)(S, X, K);
  - [`param`](js-named-calls.rofl.md#param)(X, F, I).

<a id="throws_unless"></a>`throws_unless`(S, X, K) if all of:
  - [`tells_in`](#tells_in)(T, X, H, K);
  - [`taint_turned`](#taint_turned)(H, No);
  - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, No);
  - [`parent`](#parent)(S, T);
  - [`always_leaves`](#always_leaves)(Y).

<a id="always_leaves"></a>`always_leaves`(Y) either:

1. if [`exits`](#exits)(Y, `throw`);
2. if all of:
   - [`strict`](js-walk-language.rofl.md#strict)(Y) in the tree;
   - [`nth`](#nth)(Y, something, X);
   - [`exits`](#exits)(X, `throw`).

> a test made of tests: `!a`; `a && b` true says both, false says what each of them false says; `||` the other way. Once for
> the tests in a function's own text, once with the calls of such functions among them

<a id="tells_in"></a>`tells_in`(T, X, How, K) either:

1. if [`tells`](js-guards.rofl.md#tells)(T, X, How, K) in the taint;
2. if all of:
   - [`un_op`](js-dataflow.rofl.md#un_op)(T, "!", Y);
   - [`tells_in`](#tells_in)(Y, X, H, K);
   - [`taint_turned`](#taint_turned)(H, How);
3. if [`passes`](js-fields.rofl.md#passes)(T, Y) in the value and [`tells_in`](#tells_in)(Y, X, How, K);
4. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(T, Y) and [`tells_in`](#tells_in)(Y, X, How, K);
5. if all of:
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of a node Z and some node;
   - [`taint_both`](#taint_both)(Op, How);
   - [`tells_in`](#tells_in)(Z, X, How, K);
6. if all of:
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of some node and B;
   - [`taint_both`](#taint_both)(Op, How);
   - [`tells_in`](#tells_in)(B, X, How, K);
7. if all of:
   - [`left_tells`](#left_tells)(T, X, How, K);
   - [`param`](js-named-calls.rofl.md#param)(X, F, I);
   - [`right_tells`](#right_tells)(T, F, I, How, K).

<a id="two_tests"></a>`two_tests`(T, X, B, How) if a node T [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of a node X and B, and [`taint_each`](#taint_each)(Op, How).

<a id="left_tells"></a>`left_tells`(T, X, How, K) if [`two_tests`](#two_tests)(T, Y, something, How) and [`tells_in`](#tells_in)(Y, X, How, K).

<a id="right_tells"></a>`right_tells`(T, F, I, How, K) if [`two_tests`](#two_tests)(T, something, B, How) and [`tells_of`](#tells_of)(B, F, I, How, K).

`taint_both`/`taint_each` lists:

| arg 1 | arg 2 |
|---|---|
| "&&" | `truthy`/`falsy` |
| "\|\|" | `falsy`/`truthy` |

Declared as facts:

- <a id="taint_both"></a>`taint_both` — rows in this file
- <a id="taint_each"></a>`taint_each` — rows in this file

> THE PLACE A TEST SPEAKS OF: a name in its scope, `o.k` of such a name; and what the whole test says of it

<a id="place"></a>`place`(X, E) either:

1. if all of:
   - [`spoken`](#spoken)(X);
   - a node D [is read by its name](js-dataflow.rofl.md#binder_read) N in some file at a node X;
   - E is pl(D, N);
2. if [`spoken`](#spoken)(X), F [uses](js-dataflow.rofl.md#param_use) N at a node X, and E is par(F, N);
3. if all of:
   - [`spoken`](#spoken)(X);
   - a node X [reads a key of](js-structure.rofl.md#object_of) a node O;
   - X [selects](js-dataflow.rofl.md#selects) K;
   - [`place`](#place)(O, P);
   - E is of(P, K);
4. if [`spoken`](#spoken)(X), [`taken_as_is`](#taken_as_is)(X, Y), and [`place`](#place)(Y, E).

<a id="spoken"></a>`spoken`(X) if [`says`](#says)(something, X, something, something).

`spoken`(X) if [`call_keeps`](#call_keeps)(something, X, something).

`spoken`(O) if [`spoken`](#spoken)(X) and a node X [reads a key of](js-structure.rofl.md#object_of) a node O.

`spoken`(Y) if [`spoken`](#spoken)(X) and [`taken_as_is`](#taken_as_is)(X, Y).

`spoken`(L) if [`put_at`](js-named-calls.rofl.md#put_at)(something, L, something) in the taint.

`spoken`(X) if [`switched`](js-guards.rofl.md#switched)(something, X) in the taint.

<a id="taken_as_is"></a>`taken_as_is`(X, Y) either:

1. if [`passes`](js-fields.rofl.md#passes)(X, Y) in the value;
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(X, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) "String" in some file;
   - X [passes](js-dataflow.rofl.md#arg_at) Y at 0;
3. if X [calls a member](js-callgraph.rofl.md#member_call) of Y a key K and [`taint_still`](#taint_still)(K).

`taint_still` includes "toString", "toLowerCase", "toUpperCase".

<a id="stands"></a>`stands`(P) if [`place`](#place)(something, P).

<a id="read_at"></a>`read_at`(E, X) either:

1. if all of:
   - [`stands`](#stands)(pl(D, N));
   - a node D [is read by its name](js-dataflow.rofl.md#binder_read) N in some file at a node E;
   - X is pl(D, N);
2. if all of:
   - [`stands`](#stands)(par(F, N));
   - F [uses](js-dataflow.rofl.md#param_use) N at a node E;
   - X is par(F, N);
3. if all of:
   - [`stands`](#stands)(of(P, K));
   - [`read_at`](#read_at)(O, P);
   - a node E [reads a key of](js-structure.rofl.md#object_of) a node O;
   - E [selects](js-dataflow.rofl.md#selects) K;
   - X is of(P, K).

<a id="means"></a>`means`(T, P, How, K) if [`says`](#says)(T, X, How, K) and [`place`](#place)(X, P).

Declared as facts:

- <a id="taint_still"></a>`taint_still` — rows in this file

> a name that holds nothing is no danger: `if (x && bad(x)) throw ..`

`means`(X, P, `falsy`, K) if [`means_of`](#means_of)(P, K), [`read_at`](#read_at)(X, P), and [`in_test`](#in_test)(X).

<a id="means_of"></a>`means_of`(P, K) if [`says`](#says)(something, X, something, K) and [`place`](#place)(X, P).

<a id="in_test"></a>`in_test`(X) either:

1. if [`read_at`](#read_at)(X, something), and some node [is a logical operation](js-dataflow.rofl.md#logic_op) by some operator of a node X and some node;
2. if [`read_at`](#read_at)(X, something) and [`executes_if`](#executes_if)(something, X, something);
3. if [`read_at`](#read_at)(X, something) and [`un_op`](js-dataflow.rofl.md#un_op)(something, "!", X).

> a name that has a value only where the check has passed: `let f; if (ok(p)) f = open(p); if (!f) return;`

`means`(T, P, `truthy`, K) if [`keeps_check`](#keeps_check)(D, N, P, K) and a node D [is read by its name](js-dataflow.rofl.md#binder_read) N in some file at a node T.

<a id="keeps_check"></a>`keeps_check`(D, N, P, K) if all of:
  - [`set_under`](#set_under)(something, D, P, K);
  - [`named_empty`](#named_empty)(D, N);
  - unless [`set_loose`](#set_loose)(D, P, K).

<a id="set_under"></a>`set_under`(W, D, P, K) either:

1. if all of:
   - [`says`](#says)(T, X, How, K);
   - [`place`](#place)(X, P);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, How);
   - [`inside`](#inside)(Y, W);
   - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
2. if all of:
   - [`says`](#says)(T, X, How, K);
   - [`place`](#place)(X, P);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(W, T, How);
   - a node D [is written at](js-dataflow.rofl.md#write_of) a node W.

<a id="set_loose"></a>`set_loose`(D, P, K) if all of:
  - [`set_under`](#set_under)(something, D, P, K);
  - a node D [is written at](js-dataflow.rofl.md#write_of) a node W;
  - unless [`set_under`](#set_under)(W, D, P, K).

<a id="named_empty"></a>`named_empty`(D, N) if all of:
  - [`set_under`](#set_under)(something, D, something, something);
  - D [introduces](js-dataflow.rofl.md#binds_name) N in some file;
  - unless D [takes its value from](js-dataflow.rofl.md#decl_value) some node.

`means`(T, P, How, K) either:

1. if all of:
   - [`un_op`](js-dataflow.rofl.md#un_op)(T, "!", Y);
   - [`means`](#means)(Y, P, H, K);
   - [`taint_turned`](#taint_turned)(H, How);
2. if [`passes`](js-fields.rofl.md#passes)(T, Y) in the value and [`means`](#means)(Y, P, How, K);
3. if [`fixed_read`](js-dataflow.rofl.md#fixed_read)(T, Y) and [`means`](#means)(Y, P, How, K);
4. if all of:
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of a node X and some node;
   - [`taint_both`](#taint_both)(Op, How);
   - [`means`](#means)(X, P, How, K);
5. if all of:
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of some node and B;
   - [`taint_both`](#taint_both)(Op, How);
   - [`means`](#means)(B, P, How, K);
6. if all of:
   - T [is a logical operation](js-dataflow.rofl.md#logic_op) by an operator Op of a node X and B;
   - [`taint_each`](#taint_each)(Op, How);
   - [`means`](#means)(X, P, How, K);
   - [`means`](#means)(B, P, How, K).

> `switch (x) { case 'a': .. }`

`checked`(E, C, K), in the taint if all of:
  - [`switched`](js-guards.rofl.md#switched)(C, X) in the taint;
  - [`read_at`](#read_at)(X, P);
  - [`inside`](#inside)(C, E);
  - [`read_at`](#read_at)(E, P);
  - [`taint_kind`](#taint_kind)(K).

`switched`(C, X), in the taint if all of:
  - [`executes_if`](#executes_if)(C, T, `matches`);
  - [`literal`](#literal)(T, something);
  - [`parent`](#parent)(S, C);
  - [`parent`](#parent)(S, X);
  - unless [`executes_if`](#executes_if)(X, something, something).

> WHERE IT HAS PASSED: under the arm of the test, and after a statement that completes only when it has. An `if` settles a
> place when each of its two ways does: the test said so, the arm leaves (`throw`, `return`), the arm writes the place
> anew, or a statement of the arm settles it

`checked`(E, T, K), in the taint either:

1. if all of:
   - [`means`](#means)(T, P, How, K);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(X, T, How);
   - [`inside`](#inside)(X, E);
   - [`read_at`](#read_at)(E, P);
2. if all of:
   - [`means`](#means)(T, P, How, K);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(E, T, How);
   - [`read_at`](#read_at)(E, P);
3. if [`settled_at`](#settled_at)(B, I, P, T, K), [`read_after`](#read_after)(B, P, J, E), and I < J.

<a id="settled_at"></a>`settled_at`(B, I, P, S, K) if [`settles`](#settles)(S, P, K) and a node B [runs in order](js-structure.rofl.md#seq_at) at an index I a step S.

<a id="settled_in"></a>`settled_in`(P, B) if [`settled_at`](#settled_at)(B, something, P, something, something).

<a id="read_after"></a>`read_after`(B, P, J, E) either:

1. if all of:
   - [`settled_in`](#settled_in)(P, B);
   - [`read_at`](#read_at)(E, P);
   - a step S [runs within the step](js-structure.rofl.md#step_in) E;
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J S;
2. if all of:
   - [`settled_in`](#settled_in)(P, B);
   - [`read_at`](#read_at)(E, P);
   - a node B [runs in order](js-structure.rofl.md#seq_at) at an index J a step E.

<a id="settles"></a>`settles`(S, P, K) if [`way_ok`](#way_ok)(S, `truthy`, P, K) and [`way_ok`](#way_ok)(S, `falsy`, P, K).

<a id="may_settle"></a>`may_settle`(S, T, P, K) either:

1. if [`if_test`](#if_test)(S, T) and [`means`](#means)(T, P, something, K);
2. if all of:
   - [`if_test`](#if_test)(S, T);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, something);
   - [`arm_step`](#arm_step)(Y, X);
   - [`settles`](#settles)(X, P, K);
3. if all of:
   - [`may_settle`](#may_settle)(X, something, P, K);
   - [`arm_step`](#arm_step)(Y, X);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, something);
   - [`if_test`](#if_test)(S, T).

<a id="if_test"></a>`if_test`(S, T) if all of:
  - [`executes_if`](#executes_if)(something, T, `truthy`);
  - [`parent`](#parent)(S, T);
  - unless [`repeats`](#repeats)(S, something);
  - unless [`logical`](#logical)(S, something, something, something);
  - unless [`gives`](js-walk-effects.rofl.md#gives)(S, something) in the value.

<a id="arm_step"></a>`arm_step`(Y, X) either:

1. if [`nth`](#nth)(Y, something, X) and [`strict`](js-walk-language.rofl.md#strict)(Y) in the tree;
2. if all of:
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, something, something);
   - X is Y;
   - unless [`strict`](js-walk-language.rofl.md#strict)(Y) in the tree.

<a id="way_ok"></a>`way_ok`(S, How, P, K) either:

1. if [`may_settle`](#may_settle)(S, T, P, K) and [`means`](#means)(T, P, How, K);
2. if all of:
   - [`may_settle`](#may_settle)(S, T, P, K);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, How);
   - a node Y [completes abruptly](js-controlflow.rofl.md#completes_abruptly);
3. if all of:
   - [`may_settle`](#may_settle)(S, T, P, K);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, How);
   - [`arm_step`](#arm_step)(Y, X);
   - [`settles`](#settles)(X, P, K);
4. if all of:
   - [`may_settle`](#may_settle)(S, T, P, K);
   - [`arm_under`](js-dataflow.rofl.md#arm_under)(Y, T, How);
   - [`sure_arm`](js-dataflow.rofl.md#sure_arm)(D, Y);
   - [`written_as`](#written_as)(D, P).

<a id="written_as"></a>`written_as`(D, E) either:

1. if [`stands`](#stands)(pl(D, N)) and E is pl(D, N);
2. if all of:
   - [`stands`](#stands)(par(F, N));
   - [`param_node`](js-dataflow.rofl.md#param_node)(F, something, N, D);
   - E is par(F, N).

> a loop ends when its test is false: `while (p.includes('..')) p = p.replace('..', '')`

`settles`(S, P, K) if all of:
  - [`means`](#means)(T, P, `falsy`, K);
  - [`loop_test`](#loop_test)(S, T);
  - unless [`loop_left`](#loop_left)(S).

<a id="loop_test"></a>`loop_test`(S, T) if all of:
  - [`repeats`](#repeats)(S, B);
  - [`executes_if`](#executes_if)(B, T, `truthy`);
  - [`parent`](#parent)(S, T).

<a id="loop_left"></a>`loop_left`(S) if all of:
  - [`loop_test`](#loop_test)(S, something);
  - [`inside`](#inside)(S, X);
  - [`exits`](#exits)(X, `break`).

> a call that comes back only if its argument is good

<a id="call_keeps"></a>`call_keeps`(C, X, K) if all of:
  - [`check_call`](#check_call)(C, F);
  - [`fn_keeps`](#fn_keeps)(F, I, K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - unless [`check_other`](#check_other)(C, F).

`settles`(C, P, K) if [`call_keeps`](#call_keeps)(C, X, K), [`place`](#place)(X, P), and [`sync_check`](#sync_check)(C).

`settles`(Y, P, K) if [`call_keeps`](#call_keeps)(C, X, K), [`place`](#place)(X, P), and [`awaits`](#awaits)(Y, C).

<a id="sync_check"></a>`sync_check`(C) if [`check_call`](#check_call)(C, F), unless [`async`](#async)(F).

> `u.pathname = u.pathname.replace(..)`: what stood there is gone, and what was put there is read back

`put_at`(X, L, V), in the taint if all of:
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`ref`](#ref)(O, something).

`settles`(X, P, K) if all of:
  - [`put_at`](js-named-calls.rofl.md#put_at)(X, L, something) in the taint;
  - [`place`](#place)(L, P);
  - [`taint_kind`](#taint_kind)(K).

<a id="put_back"></a>`put_back`(E, V) if all of:
  - [`put_at`](js-named-calls.rofl.md#put_at)(X, L, V) in the taint;
  - [`place`](#place)(L, P);
  - [`read_at`](#read_at)(E, P);
  - E differs from L;
  - unless [`put_later`](#put_later)(X, E).

<a id="put_later"></a>`put_later`(X, E) if all of:
  - [`put_at`](js-named-calls.rofl.md#put_at)(X, L, something) in the taint;
  - [`place`](#place)(L, P);
  - [`read_at`](#read_at)(E, P);
  - F [is nearest to](#nearest_v) a node X;
  - F [is nearest to](#nearest_v) a node E;
  - [`at`](#at)(X, something, LA);
  - [`at`](#at)(E, something, LE);
  - LE <= LA.

> A CALL THAT TAKES THE DANGER OUT

<a id="cleaned"></a>`cleaned`(C, K) either:

1. if all of:
   - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) R and M;
   - [`taint_clean_call`](#taint_clean_call)(R, M, K);
   - unless [`written_elsewhere`](#written_elsewhere)(C, M);
2. if all of:
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - a node N [refers to the free](js-dataflow.rofl.md#free_global) G in some file;
   - [`taint_clean_call`](#taint_clean_call)(G, "", K);
3. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node O a key M;
   - O [refers to the free](js-dataflow.rofl.md#free_global) G in some file;
   - [`taint_clean_call`](#taint_clean_call)(G, M, K);
   - unless [`written_elsewhere`](#written_elsewhere)(C, M).

> (a text of the language is one where it is put into the code at once: handed on, it may end between backticks)

<a id="written_elsewhere"></a>`written_elsewhere`(C, "stringify") if all of:
  - an invocation X [passes](js-dataflow.rofl.md#arg_at) a node C at some index;
  - X [may run](js-answers.rofl.md#may_run) some function;
  - C [calls a member](js-callgraph.rofl.md#member_call) of some node "stringify".

`taint_clean_call` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "path" | "basename" | `path` |
| "encodeURIComponent" | "" | `path` |
| "encodeURIComponent" | "" | `command` |
| "encodeURIComponent" | "" | `request` |

> a text written as a text of the language: no code, though a shell reads what stands in its quotes

`taint_clean_call` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| "JSON" | "stringify" | `code` |

> every one of the characters replaced

`cleaned`(C, K) either:

1. if all of:
   - [`replaces`](#replaces)(C, R);
   - [`rx_all`](#rx_all)(R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_one`](#rx_one)(V);
   - [`rx_not`](#rx_not)(V);
   - [`taint_kind`](#taint_kind)(K);
   - unless [`rx_harms`](#rx_harms)(V, K);
2. if all of:
   - [`replaces`](#replaces)(C, R);
   - [`rx_all`](#rx_all)(R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_one`](#rx_one)(V);
   - [`rx_bad`](#rx_bad)(V, K);
3. if all of:
   - [`replaces`](#replaces)(C, R);
   - [`rx_all`](#rx_all)(R);
   - [`rx_is`](#rx_is)(R, V);
   - [`taint_all_dots`](#taint_all_dots)(V);
   - K is `path`;
4. if all of:
   - [`replaces`](#replaces)(C, R);
   - [`rx_all`](#rx_all)(R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_two_up`](#rx_two_up)(V);
   - K is `path`.

> (two dots and more, by a count that has no upper end)

<a id="rx_two_up"></a>`rx_two_up`(V) if all of:
  - [`rx_text`](#rx_text)(V);
  - N is the length of V;
  - N is 6;
  - H is the prefix of V before "{2";
  - H is "\\.";
  - E is the character 4 of V;
  - E differs from "}".

`cleaned`(C, N) either:

1. if all of:
   - [`replaces`](#replaces)(C, R);
   - [`rx_is`](#rx_is)(R, V);
   - [`rx_climbs`](#rx_climbs)(V);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X some key;
   - [`in_order`](#in_order)(X);
   - N is `path`;
2. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node "replaceAll";
   - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
   - [`literal`](#literal)(Y, "..");
   - N is `path`.

> (`\.\.\/` taken out of `....//` leaves `../`)

`taint_all_dots` includes "\\.\\.", "\\.\\.+", "\\.+".

<a id="replaces"></a>`replaces`(C, R) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key K;
  - [`taint_replaces`](#taint_replaces)(K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`rx_at`](#rx_at)(X, R).

`taint_replaces` includes "replace", "replaceAll".

Declared as facts:

- <a id="taint_all_dots"></a>`taint_all_dots` — rows in this file
- <a id="taint_replaces"></a>`taint_replaces` — rows in this file

> node puts a path that starts at the root in order, and nothing climbs over the root: `path.normalize('/' + p)`, or of the
> path of an address

`cleaned`(C, `path`) if all of:
  - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) "path" and K;
  - [`taint_puts_in_order`](#taint_puts_in_order)(K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`rooted`](#rooted)(X).

`taint_puts_in_order` includes "normalize", "join", "resolve".

<a id="rooted"></a>`rooted`(X) either:

1. if [`literal`](#literal)(X, "/");
2. if all of:
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(X, "+", L, something);
   - [`literal`](#literal)(L, V);
   - `string` is type_of(V);
   - V differs from "";
   - H is the character 0 of V;
   - H is "/";
3. if all of:
   - [`template_part`](#template_part)(X, 0, Q);
   - [`literal`](#literal)(Q, V);
   - `string` is type_of(V);
   - V differs from "";
   - H is the character 0 of V;
   - H is "/";
4. if [`member`](#member)(X, something, "pathname");
5. if X [is the value of](js-bundles.rofl.md#takes) a node M and [`member`](#member)(M, something, "pathname").

<a id="cut"></a>`cut`(E, K) either:

1. if [`checked`](js-concurrency.rofl.md#checked)(E, something, K) in the taint;
2. if [`cleaned`](#cleaned)(E, K).

<a id="cutting"></a>`cutting`(E) if [`cut`](#cut)(E, something).

Declared as facts:

- <a id="taint_puts_in_order"></a>`taint_puts_in_order` — rows in this file

> a value written after the check is not what was checked; one written by the loop is what its test asked of

<a id="fresh"></a>`fresh`(E, X) either:

1. if all of:
   - [`checked`](js-concurrency.rofl.md#checked)(E, Y, something) in the taint;
   - a node E [is the value of](js-bundles.rofl.md#takes) a node X;
   - [`at`](#at)(Y, something, LA);
   - [`at`](#at)(X, something, LX);
   - LX >= LA;
   - unless [`in_the_loop`](#in_the_loop)(Y, X);
2. if [`checked`](js-concurrency.rofl.md#checked)(E, something, something) in the taint and [`put_back`](#put_back)(E, X).

<a id="in_the_loop"></a>`in_the_loop`(S, X) if all of:
  - [`checked`](js-concurrency.rofl.md#checked)(something, S, something) in the taint;
  - [`loop_test`](#loop_test)(S, something);
  - [`inside`](#inside)(S, X).

