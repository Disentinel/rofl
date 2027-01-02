---
world: js-races
books: code, effect, flow, late, main, task, tree, value, walk
default: late
---

# js-races

> js-races.rofl — WHICH RACE IT IS. js-concurrency.rofl says where a turn waits and what two turns share; this file names the
> shapes a race takes there, each read out of races that were found in real packages and mended. One answer:
> 
>   turn_race[task](How, W, A, E)   W is the place that goes wrong, A the wait or the hand-over before it, E what the other
>                                   turn does. How is one of:
> 
>   a flag or an end that one turn does not hear
>     state_set_back        W sets a state ("open") over the one E has just left for ("closing")
>     stand_in_used         W uses as a thing the `true` another turn put in its place for the time of a wait
>     added_after_sweep     W adds to a list E has gone through and closed already: nobody closes the new one
>     loose_timer           W is a timer nobody keeps; what it runs makes anew (A) what E let go of
>     put_off_outlives      W puts work off in a handler, and it runs after the subscription E has ended
>     made_past_the_closer  W makes a thing behind a wait, after the closer E spoke to the one there was then
>     pushed_after_end      W pushes into a stream E has ended
>     one_turn_forgets      two turns behind one question: E asks whether all was called off, W does not
>     begun_again           one listener settles the promise (E), another (A) begins the whole work again
>     kept_callback         a function handed to a thing (A) uses at W what its owner has let go of at E
>     told_too_soon         A tells the one who waits that all is done while the request W is under way, and it ends the client (E)
>   a second asker
>     timer_laid_twice      W lays a timer over one still running: the first is never cleared
>     disk_work_twice       two turns see the flag down (A) and both begin work that writes the disk
>     two_processes_make    W makes on the disk what A saw missing: another process may make it between
>     closed_twice          the last of several under way is seen twice at zero, and the closing work begins twice
>     filled_by_helper      a key is asked in a table, and a helper fills it behind a callback with no second look
>     setting_shared        W sets something for all callers, E sets it back behind the wait A: two at once share one setting
>     disk_change_unwaited  a change of the disk whose promise is dropped: what follows runs before it is done
>   an older answer over a newer one
>     read_as_own           a handler puts its own thing in a place, waits, and reads the place as if it were still its own
>     request_laid_over     W lays a request in a table over one under way, and A takes the answer for its own
>     answer_to_old_ask     W adds an answer to what E has emptied for a new question
>     joined_other_ask      W joins work under way for another question and takes its answer for its own
>     list_laid_over        W starts the parts of a list behind a wait, though a newer list may lie there by then
>     word_of_older_ask     W uses the older question's own word where the object holds the word of the newest one
> 
> What is not said: a race that hangs on a package not in the scan, and a shape not in this list.

Reads:

- from js-answers, in the code: [may_run](js-answers.rofl.md#may_run)
- from js-answers, in the effect: [effect_of](js-answers.rofl.md#effect_of)
- from js-api-effects, in the effect: [api_at](js-api-effects.rofl.md#api_at)
- from js-callgraph, in the code: [call_site](js-callgraph.rofl.md#call_site), [callback_site](js-callgraph.rofl.md#callback_site), [callee_of](js-callgraph.rofl.md#callee_of), [calls_back](js-callgraph.rofl.md#calls_back)
- from js-concurrency, in the main: [chain_word](js-concurrency.rofl.md#chain_word), [changes](js-concurrency.rofl.md#changes), [clears_timer](js-concurrency.rofl.md#clears_timer), [lets_go_by](js-concurrency.rofl.md#lets_go_by), [sets_timer](js-concurrency.rofl.md#sets_timer), [told_to_stop](js-concurrency.rofl.md#told_to_stop)
- from js-concurrency, in the task: [asks_of](js-concurrency.rofl.md#asks_of), [behind](js-concurrency.rofl.md#behind), [empty_table](js-concurrency.rofl.md#empty_table), [field_at](js-concurrency.rofl.md#field_at), [freed_call](js-concurrency.rofl.md#freed_call), [loop_name](js-concurrency.rofl.md#loop_name), [makes_it](js-concurrency.rofl.md#makes_it), [put](js-concurrency.rofl.md#put), [puts_out](js-concurrency.rofl.md#puts_out), [quits](js-concurrency.rofl.md#quits), [raised](js-concurrency.rofl.md#raised), [ranges_over](js-concurrency.rofl.md#ranges_over), [runs_it_now](js-concurrency.rofl.md#runs_it_now), [seen](js-concurrency.rofl.md#seen), [self_name](js-concurrency.rofl.md#self_name), [table_add](js-concurrency.rofl.md#table_add), [timer_cleared](js-concurrency.rofl.md#timer_cleared), [timer_set](js-concurrency.rofl.md#timer_set), [waits_in](js-concurrency.rofl.md#waits_in), [wakes_at](js-concurrency.rofl.md#wakes_at)
- from js-dataflow, in the code: [bin_op](js-dataflow.rofl.md#bin_op), [computed_key](js-dataflow.rofl.md#computed_key), [obj_lit](js-dataflow.rofl.md#obj_lit), [param_wrap](js-dataflow.rofl.md#param_wrap), [sees_binder](js-dataflow.rofl.md#sees_binder), [un_op](js-dataflow.rofl.md#un_op)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [arg_node](js-dataflow.rofl.md#arg_node), [bhome](js-dataflow.rofl.md#bhome), [decl_value](js-dataflow.rofl.md#decl_value), [home_of](js-dataflow.rofl.md#home_of), [member_key](js-dataflow.rofl.md#member_key), [param_node](js-dataflow.rofl.md#param_node), [param_use](js-dataflow.rofl.md#param_use), [read_of](js-dataflow.rofl.md#read_of), [returns](js-dataflow.rofl.md#returns), [selects](js-dataflow.rofl.md#selects), [write_of](js-dataflow.rofl.md#write_of)
- from js-errors, in the error: [throws_on](js-errors.rofl.md#throws_on)
- from js-es-effects, in the main: [api_effect](js-es-effects.rofl.md#api_effect)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee)
- from js-named-calls, in the walk: [picked](js-named-calls.rofl.md#picked)
- from js-structure, in the code: [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_label](js-surface.rofl.md#fn_label), [fn_value](js-surface.rofl.md#fn_value), [param_read](js-surface.rofl.md#param_read)
- from js-walk-lists, in the walk: [has_method](js-walk-lists.rofl.md#has_method)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="parent"></a>`parent`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="binary"></a>`binary`
  - <a id="construct"></a>`construct`
  - <a id="discards"></a>`discards`
  - <a id="executes_if"></a>`executes_if`
  - <a id="exits"></a>`exits`
  - <a id="iterates"></a>`iterates`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="member"></a>`member`
  - <a id="ref"></a>`ref`
  - <a id="throws"></a>`throws`
  - <a id="tries"></a>`tries`
  - <a id="unary"></a>`unary`

`imports` lists:

| book | book |
|---|---|
| `late` | `task` |
| `late` | `value` |
| `late` | `flow` |
| `late` | `code` |
| `late` | `tree` |
| `late` | `walk` |
| `late` | `effect` |
| `late` | `error` |
| `late` | `main` |
| `task` | `late` |
| `task` | `walk` |

`is_eq` includes "===", "==".

`err_word` includes "err", "error", "e".

Declared as facts:

- <a id="is_eq"></a>`is_eq` — rows in this file
- <a id="err_word"></a>`err_word` — rows in this file

> H runs in a later turn C has put it off to: what the model of tasks says, and what `.then(..)` is handed on a receiver nobody knows

<a id="later_fn"></a>`later_fn`(C, H) either:

1. if [`behind`](js-concurrency.rofl.md#behind)(C, H);
2. if [`chain_hand`](#chain_hand)(C, H);
3. if all of:
   - [`chain_hand`](#chain_hand)(C, G);
   - [`inside`](#inside)(G, H);
   - H [is a function value](js-surface.rofl.md#fn_value).

<a id="chain_hand"></a>`chain_hand`(C, G) if all of:
  - [`said`](#said)(C, something, K);
  - [`chain_word`](js-concurrency.rofl.md#chain_word)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
  - G [is a function value](js-surface.rofl.md#fn_value).

> a call by one of the words this file asks for: read out of all the calls once, and not by every rule anew

<a id="said"></a>`said`(C, O, K) if all of:
  - [`heard_word`](#heard_word)(K);
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, O, K);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M.

`picked`(C, K), in the late if all of:
  - [`heard_word`](#heard_word)(K);
  - a node M [selects](js-dataflow.rofl.md#selects) K;
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is M.

<a id="heard_word"></a>`heard_word` includes "push", "bind", "then", "filter".

`heard_word`(K) either:

1. if [`chain_word`](js-concurrency.rofl.md#chain_word)(K);
2. if [`lets_go_by`](js-concurrency.rofl.md#lets_go_by)(K);
3. if [`clears_timer`](js-concurrency.rofl.md#clears_timer)(K);
4. if [`event_word`](#event_word)(K);
5. if [`keeps_hearing`](#keeps_hearing)(K);
6. if [`hears_on`](#hears_on)(K);
7. if [`breaks_if`](#breaks_if)(K);
8. if [`asks_if_there`](#asks_if_there)(K);
9. if [`table_word`](#table_word)(K);
10. if [`ends_word`](#ends_word)(K);
11. if [`begin_word`](#begin_word)(K);
12. if [`ender_word`](#ender_word)(K).

> F asks a flag, or a place, with a way out before the wait; another turn raises it; F wakes and goes on

<a id="flag_up"></a>`flag_up`(W, Q, G) if [`raised`](js-concurrency.rofl.md#raised)(W, Q, G), unless [`makes_it`](js-concurrency.rofl.md#makes_it)(G).

<a id="ask_out"></a>`ask_out`(F, Q, T) if all of:
  - [`flag_up`](#flag_up)(something, Q, G);
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(F, Q, T, N);
  - [`quits`](js-concurrency.rofl.md#quits)(N);
  - F differs from G.

<a id="wake_f"></a>`wake_f`(X, F, N) either:

1. if all of:
   - [`ask_out`](#ask_out)(F, something, something);
   - [`waits_in`](js-concurrency.rofl.md#waits_in)(X, F, something);
   - N is F;
2. if all of:
   - [`ask_out`](#ask_out)(N, something, something);
   - [`later_fn`](#later_fn)(X, F);
   - X [stands in the function](js-dataflow.rofl.md#home_of) N;
   - unless [`runs_it_now`](js-concurrency.rofl.md#runs_it_now)(X).

<a id="deaf"></a>`deaf`(H, Q, X, F, G) if all of:
  - [`ask_out`](#ask_out)(F, Q, T);
  - [`wake_f`](#wake_f)(X, H, F);
  - [`flag_up`](#flag_up)(something, Q, G);
  - G differs from H;
  - [`at`](#at)(T, something, LT);
  - [`at`](#at)(X, something, LA);
  - LT <= LA;
  - unless [`hears_flag`](#hears_flag)(H, X, Q);
  - unless [`later_fn`](#later_fn)(X, G);
  - unless [`own_flag`](#own_flag)(F, Q).

<a id="own_flag"></a>`own_flag`(F, Q) if [`flag_up`](#flag_up)(something, Q, F).

<a id="hears_flag"></a>`hears_flag`(H, X, Q) either:

1. if all of:
   - [`wake_f`](#wake_f)(X, H, F);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q, something, something);
   - [`later_fn`](#later_fn)(X, H);
2. if all of:
   - [`wake_f`](#wake_f)(X, H, F);
   - [`ask_out`](#ask_out)(F, Q, something);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q2, something, N);
   - [`quits`](js-concurrency.rofl.md#quits)(N);
   - [`later_fn`](#later_fn)(X, H);
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q2, H);
3. if all of:
   - [`wake_f`](#wake_f)(X, H, F);
   - [`ask_out`](#ask_out)(F, Q, something);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q2, T, something);
   - X [stands in the function](js-dataflow.rofl.md#home_of) H;
   - [`at`](#at)(T, something, LT);
   - [`at`](#at)(X, something, LA);
   - LA <= LT;
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q2, H).

> a timer laid over one still running

<a id="timer_at"></a>`timer_at`(C, F) either:

1. if [`timer_set`](js-concurrency.rofl.md#timer_set)(C, F);
2. if all of:
   - [`sets_timer`](js-concurrency.rofl.md#sets_timer)(K);
   - [`member_key`](js-dataflow.rofl.md#member_key)(X, something, K);
   - [`callee`](js-jsx.rofl.md#callee)(C, X) in the value;
   - C [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="timer_laid"></a>`timer_laid`(W, C, P, F) either:

1. if all of:
   - [`timer_at`](#timer_at)(C, F);
   - [`assign`](#assign)(W, L, C);
   - [`field_at`](js-concurrency.rofl.md#field_at)(L, P);
2. if all of:
   - [`timer_at`](#timer_at)(C, F);
   - [`assign`](#assign)(W, something, C);
   - P [is written at](js-dataflow.rofl.md#write_of) W;
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(P, F).

<a id="timer_drop"></a>`timer_drop`(O) either:

1. if [`timer_cleared`](js-concurrency.rofl.md#timer_cleared)(O);
2. if all of:
   - [`said`](#said)(C, something, K);
   - [`clears_timer`](js-concurrency.rofl.md#clears_timer)(K);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) O at 0.

<a id="cleared_in"></a>`cleared_in`(O, P, G) if [`timer_drop`](#timer_drop)(O) and [`seen`](js-concurrency.rofl.md#seen)(O, P, G).

> cleared there, or by what it runs, two calls deep

<a id="clears_by"></a>`clears_by`(O, P, G) either:

1. if [`cleared_in`](#cleared_in)(O, P, G) and [`timer_laid`](#timer_laid)(something, something, P, something);
2. if all of:
   - [`cleared_in`](#cleared_in)(something, P, H);
   - [`timer_laid`](#timer_laid)(something, something, P, something);
   - O [may run](js-answers.rofl.md#may_run) H;
   - O [stands in the function](js-dataflow.rofl.md#home_of) G;
   - G differs from H;
3. if all of:
   - [`clears_through`](#clears_through)(P, H);
   - O [may run](js-answers.rofl.md#may_run) H;
   - O [stands in the function](js-dataflow.rofl.md#home_of) G;
   - G differs from H.

<a id="clears_through"></a>`clears_through`(P, G) if all of:
  - [`cleared_in`](#cleared_in)(something, P, H);
  - [`timer_laid`](#timer_laid)(something, something, P, something);
  - an invocation C [may run](js-answers.rofl.md#may_run) H;
  - C [stands in the function](js-dataflow.rofl.md#home_of) G;
  - G differs from H.

<a id="cleared_first"></a>`cleared_first`(W) if all of:
  - [`timer_laid`](#timer_laid)(W, something, P, F);
  - [`clears_by`](#clears_by)(O, P, F);
  - [`at`](#at)(O, something, LO);
  - [`at`](#at)(W, something, LW);
  - LO <= LW.

> it hands another the function that clears it

<a id="hands_clear"></a>`hands_clear`(W) if all of:
  - [`timer_laid`](#timer_laid)(W, something, P, F);
  - [`cleared_in`](#cleared_in)(something, P, G);
  - [`inside`](#inside)(F, G).

<a id="asked_first"></a>`asked_first`(W) if all of:
  - [`timer_laid`](#timer_laid)(W, something, P, F);
  - [`seen`](js-concurrency.rofl.md#seen)(R, P, F);
  - [`at`](#at)(R, something, LO);
  - [`at`](#at)(W, something, LW);
  - LO <= LW;
  - unless [`timer_drop`](#timer_drop)(R).

<a id="bare_lay"></a>`bare_lay`(W, C, P, F) if all of:
  - [`timer_laid`](#timer_laid)(W, C, P, F);
  - [`cleared_in`](#cleared_in)(something, P, G);
  - unless [`cleared_first`](#cleared_first)(W);
  - unless [`hands_clear`](#hands_clear)(W);
  - unless [`asked_first`](#asked_first)(W);
  - unless [`makes_it`](js-concurrency.rofl.md#makes_it)(F).

> who runs F again: a call X in H, no part of the timer's own turn, that has not cleared it first

<a id="runs_lay"></a>`runs_lay`(X, H, W, P, C) if all of:
  - [`bare_lay`](#bare_lay)(W, C, P, F);
  - an invocation X [may run](js-answers.rofl.md#may_run) F;
  - X [stands in the function](js-dataflow.rofl.md#home_of) H;
  - unless [`later_fn`](#later_fn)(C, H);
  - unless [`makes_it`](js-concurrency.rofl.md#makes_it)(H);
  - unless [`freed_before`](#freed_before)(X, P).

<a id="freed_before"></a>`freed_before`(X, P) either:

1. if all of:
   - [`bare_lay`](#bare_lay)(something, something, P, F);
   - an invocation X [may run](js-answers.rofl.md#may_run) F;
   - X [stands in the function](js-dataflow.rofl.md#home_of) H;
   - [`clears_by`](#clears_by)(O, P, H);
   - [`at`](#at)(O, something, LO);
   - [`at`](#at)(X, something, LX);
   - LO <= LX;
2. if all of:
   - [`bare_lay`](#bare_lay)(something, something, P, F);
   - an invocation X [may run](js-answers.rofl.md#may_run) F;
   - X [stands in the function](js-dataflow.rofl.md#home_of) H;
   - [`clears_by`](#clears_by)(O, P, G);
   - [`inside`](#inside)(G, H);
   - [`at`](#at)(O, something, LO);
   - [`at`](#at)(X, something, LX);
   - LO <= LX.

<a id="many"></a>`many`(W) if all of:
  - [`lay_top`](#lay_top)(W, H);
  - [`lay_top`](#lay_top)(W, H2);
  - H differs from H2;
  - unless [`way_leads`](#way_leads)(W, H, H2);
  - unless [`way_leads`](#way_leads)(W, H2, H).

> two ways in are two only where neither is a step of the other

<a id="lay_top"></a>`lay_top`(W, H) if [`runs_lay`](#runs_lay)(something, H, W, something, something), unless [`inner_fn`](#inner_fn)(H).

`lay_top`(W, G) if all of:
  - [`runs_lay`](#runs_lay)(something, H, W, something, something);
  - [`inner_fn`](#inner_fn)(H);
  - [`inside`](#inside)(G, H);
  - G [is a function value](js-surface.rofl.md#fn_value);
  - unless [`inner_fn`](#inner_fn)(G).

> a function in a function; a method is the top of its own, wherever its class is written

<a id="inner_fn"></a>`inner_fn`(H) if all of:
  - [`runs_lay`](#runs_lay)(something, H, something, something, something);
  - [`inside`](#inside)(G, H);
  - G [is a function value](js-surface.rofl.md#fn_value);
  - unless [`has_method`](js-walk-lists.rofl.md#has_method)(something, something, H).

`inner_fn`(G) if all of:
  - [`runs_lay`](#runs_lay)(something, H, something, something, something);
  - [`inside`](#inside)(G, H);
  - G [is a function value](js-surface.rofl.md#fn_value);
  - [`inside`](#inside)(G2, G);
  - G2 [is a function value](js-surface.rofl.md#fn_value);
  - unless [`has_method`](js-walk-lists.rofl.md#has_method)(something, something, G).

<a id="way_leads"></a>`way_leads`(W, H, H2) if all of:
  - [`lay_top`](#lay_top)(W, H);
  - [`lay_top`](#lay_top)(W, H2);
  - H differs from H2;
  - an invocation X [may run](js-answers.rofl.md#may_run) H2;
  - X [stands in the function](js-dataflow.rofl.md#home_of) G;
  - [`within_f`](#within_f)(H, G).

<a id="within_f"></a>`within_f`(H, N) either:

1. if [`lay_top`](#lay_top)(something, H) and N is H;
2. if all of:
   - [`lay_top`](#lay_top)(something, H);
   - [`inside`](#inside)(H, N);
   - N [is a function value](js-surface.rofl.md#fn_value).

In the task:

<a id="turn_race"></a>`turn_race`(`timer_laid_twice`, W, C, C) if [`bare_lay`](#bare_lay)(W, C, P, something) and [`many`](#many)(W).

> a state set over the one another turn has just left for

In the late:

<a id="says_state"></a>`says_state`(W, P, H, S) if all of:
  - [`put`](js-concurrency.rofl.md#put)(W, P, H);
  - [`assign`](#assign)(W, something, V);
  - [`literal`](#literal)(V, S);
  - S differs from `true`;
  - S differs from `false`;
  - S differs from `null`.

<a id="tests_state"></a>`tests_state`(T, P, G, S) either:

1. if all of:
   - [`seen`](js-concurrency.rofl.md#seen)(R, P, G);
   - [`binary`](#binary)(T, Op, R, V);
   - [`is_eq`](#is_eq)(Op);
   - [`literal`](#literal)(V, S);
2. if all of:
   - [`seen`](js-concurrency.rofl.md#seen)(R, P, G);
   - [`binary`](#binary)(T, Op, V, R);
   - [`is_eq`](#is_eq)(Op);
   - [`literal`](#literal)(V, S).

<a id="leaves_state"></a>`leaves_state`(W, N, P, G, S) either:

1. if all of:
   - [`says_state`](#says_state)(W, P, G, S2);
   - [`tests_state`](#tests_state)(T, P, G, S);
   - S differs from S2;
   - [`executes_if`](#executes_if)(N, Q, something);
   - [`inside`](#inside)(N, W);
   - [`under_or`](#under_or)(Q, T);
2. if all of:
   - [`says_state`](#says_state)(W, P, G, S2);
   - [`tests_state`](#tests_state)(T, P, G, S);
   - S differs from S2;
   - [`executes_if`](#executes_if)(W, Q, something);
   - [`under_or`](#under_or)(Q, T);
   - N is W.

<a id="under_or"></a>`under_or`(T, N) either:

1. if [`tests_state`](#tests_state)(T, something, something, something) and N is T;
2. if [`tests_state`](#tests_state)(N, something, something, something) and [`inside`](#inside)(T, N).

In the task:

`turn_race`(`state_set_back`, W, W2, N) if all of:
  - [`state_back`](#state_back)(W, W2, N, P, something, H);
  - [`late_state`](#late_state)(H);
  - unless [`caller_asks`](#caller_asks)(H, P).

In the late:

<a id="caller_asks"></a>`caller_asks`(H, P) if all of:
  - [`state_back`](#state_back)(something, something, something, P, something, H);
  - an invocation X [may run](js-answers.rofl.md#may_run) H;
  - X [stands in the function](js-dataflow.rofl.md#home_of) G;
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(G, P, something, N);
  - [`inside`](#inside)(N, X).

<a id="state_back"></a>`state_back`(W, W2, N, P, G, H) if all of:
  - [`says_state`](#says_state)(W, P, H, S);
  - [`leaves_state`](#leaves_state)(W2, N, P, G, S);
  - [`leaves_state`](#leaves_state)(W2, N, P, G, S0);
  - S0 differs from S;
  - H differs from G;
  - unless [`makes_it`](js-concurrency.rofl.md#makes_it)(H);
  - unless [`asks_st`](#asks_st)(W, P);
  - unless [`state_runs`](#state_runs)(H, G).

<a id="asks_st"></a>`asks_st`(W, P) if all of:
  - [`says_state`](#says_state)(W, P, H, something);
  - [`seen`](js-concurrency.rofl.md#seen)(R, P, H);
  - [`at`](#at)(R, something, LR);
  - [`at`](#at)(W, something, LW);
  - LR <= LW.

> H runs in a turn of its own, by itself or under one that does

<a id="state_up"></a>`state_up`(H, N) either:

1. if [`state_back`](#state_back)(something, something, something, something, something, H) and N is H;
2. if all of:
   - [`state_up`](#state_up)(H, X);
   - an invocation C [may run](js-answers.rofl.md#may_run) X;
   - C [stands in the function](js-dataflow.rofl.md#home_of) N;
   - unless [`makes_it`](js-concurrency.rofl.md#makes_it)(N).

<a id="late_state"></a>`late_state`(H) if [`state_up`](#state_up)(H, G) and [`handed_later`](#handed_later)(something, G).

<a id="handed_later"></a>`handed_later`(C, G) either:

1. if [`state_up`](#state_up)(something, G) and [`later_fn`](#later_fn)(C, G);
2. if [`state_up`](#state_up)(something, G) and C [calls back](js-callgraph.rofl.md#calls_back) G `later`.

<a id="state_runs"></a>`state_runs`(H, G) if all of:
  - [`says_state`](#says_state)(something, P, H, something);
  - [`says_state`](#says_state)(something, P, G, something);
  - an invocation X [may run](js-answers.rofl.md#may_run) H;
  - X [stands in the function](js-dataflow.rofl.md#home_of) G.

> a stand-in taken for the thing

<a id="stand_in"></a>`stand_in`(W, P) if [`raised`](js-concurrency.rofl.md#raised)(W, P, something).

<a id="stood_in_for"></a>`stood_in_for`(P) if all of:
  - [`stand_in`](#stand_in)(something, P);
  - [`put`](js-concurrency.rofl.md#put)(W2, P, something);
  - [`assign`](#assign)(W2, something, V);
  - unless [`bare_value`](#bare_value)(V);
  - unless [`makes_w`](#makes_w)(W2).

<a id="makes_w"></a>`makes_w`(W) if all of:
  - [`stand_in`](#stand_in)(something, P);
  - [`put`](js-concurrency.rofl.md#put)(W, P, G);
  - [`makes_it`](js-concurrency.rofl.md#makes_it)(G).

<a id="bare_value"></a>`bare_value`(V) either:

1. if all of:
   - [`stand_in`](#stand_in)(something, P);
   - [`put`](js-concurrency.rofl.md#put)(W2, P, something);
   - [`assign`](#assign)(W2, something, V);
   - [`literal`](#literal)(V, something);
2. if all of:
   - [`stand_in`](#stand_in)(something, P);
   - [`put`](js-concurrency.rofl.md#put)(W2, P, something);
   - [`assign`](#assign)(W2, something, V);
   - [`un_op`](js-dataflow.rofl.md#un_op)(V, something, something);
3. if all of:
   - [`stand_in`](#stand_in)(something, P);
   - [`put`](js-concurrency.rofl.md#put)(W2, P, something);
   - [`assign`](#assign)(W2, something, V);
   - [`bin_op`](js-dataflow.rofl.md#bin_op)(V, something, something, something).

<a id="used_as_thing"></a>`used_as_thing`(U, P, G) either:

1. if all of:
   - [`stood_in_for`](#stood_in_for)(P);
   - [`seen`](js-concurrency.rofl.md#seen)(U, P, G);
   - a node M [reads a key of](js-structure.rofl.md#object_of) a node U;
   - [`callee`](js-jsx.rofl.md#callee)(something, M) in the value;
2. if all of:
   - [`stood_in_for`](#stood_in_for)(P);
   - [`seen`](js-concurrency.rofl.md#seen)(U, P, G);
   - some invocation [passes](js-dataflow.rofl.md#arg_at) a node U at some index.

<a id="knows_stand_in"></a>`knows_stand_in`(P, G) either:

1. if all of:
   - [`stood_in_for`](#stood_in_for)(P);
   - [`seen`](js-concurrency.rofl.md#seen)(R, P, G);
   - [`binary`](#binary)(something, something, R, V);
   - [`literal`](#literal)(V, something);
2. if all of:
   - [`stood_in_for`](#stood_in_for)(P);
   - [`seen`](js-concurrency.rofl.md#seen)(R, P, G);
   - [`un_op`](js-dataflow.rofl.md#un_op)(something, "typeof", R).

In the task:

`turn_race`(`stand_in_used`, U, W, W) if all of:
  - [`stand_in`](#stand_in)(W, P);
  - [`used_as_thing`](#used_as_thing)(U, P, G);
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(G, P, T, N);
  - [`inside`](#inside)(N, U);
  - unless [`knows_stand_in`](#knows_stand_in)(P, G);
  - unless [`stood_in_here`](#stood_in_here)(P, G).

In the late:

<a id="stood_in_here"></a>`stood_in_here`(P, G) if [`stand_in`](#stand_in)(W, P) and a node W [stands in the function](js-dataflow.rofl.md#home_of) G.

> added to a list already swept

<a id="sweeps"></a>`sweeps`(O, P, G) if all of:
  - [`said`](#said)(something, O, K);
  - [`lets_go_by`](js-concurrency.rofl.md#lets_go_by)(K);
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`iterates`](#iterates)(something, X, V);
  - [`loop_name`](js-concurrency.rofl.md#loop_name)(X, D);
  - [`ranges_over`](js-concurrency.rofl.md#ranges_over)(V, P);
  - a node V [stands in the function](js-dataflow.rofl.md#home_of) G.

In the task:

`turn_race`(`added_after_sweep`, W, X, O) if [`swept_add`](#swept_add)(W, X, O, LA), unless [`later_wait`](#later_wait)(W, LA).

In the late:

<a id="later_wait"></a>`later_wait`(W, LA) if all of:
  - [`swept_add`](#swept_add)(W, something, something, LA);
  - [`swept_add`](#swept_add)(W, something, something, LB);
  - LA < LB.

<a id="swept_add"></a>`swept_add`(W, X, O, LA) if all of:
  - [`sweeps`](#sweeps)(O, P, G);
  - [`table_add`](js-concurrency.rofl.md#table_add)(W, P, F, something);
  - [`wakes_at`](js-concurrency.rofl.md#wakes_at)(X, F, LA);
  - [`at`](#at)(W, something, LW);
  - LA <= LW;
  - F differs from G;
  - unless [`aware`](#aware)(F, P, G);
  - unless a node X [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="aware"></a>`aware`(F, P, G) either:

1. if all of:
   - [`sweeps`](#sweeps)(something, P, G);
   - [`table_add`](js-concurrency.rofl.md#table_add)(something, P, F, something);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(F, Q, something, something);
   - [`put`](js-concurrency.rofl.md#put)(something, Q, G);
2. if all of:
   - [`sweeps`](#sweeps)(something, P, G);
   - [`table_add`](js-concurrency.rofl.md#table_add)(something, P, F, something);
   - [`stop_at`](#stop_at)(F);
3. if all of:
   - [`sweeps`](#sweeps)(something, P, G);
   - [`table_add`](js-concurrency.rofl.md#table_add)(something, P, F, something);
   - [`member_key`](js-dataflow.rofl.md#member_key)(X, something, K);
   - [`says_gone`](#says_gone)(K);
   - a node X [stands in the function](js-dataflow.rofl.md#home_of) F.

`says_gone` includes "isDisposed", "disposed", "destroyed".

<a id="stop_at"></a>`stop_at`(F) if all of:
  - [`told_to_stop`](js-concurrency.rofl.md#told_to_stop)(K);
  - [`member_key`](js-dataflow.rofl.md#member_key)(X, something, K);
  - a node X [stands in the function](js-dataflow.rofl.md#home_of) F.

Declared as facts:

- <a id="says_gone"></a>`says_gone` — rows in this file

> a method handed on: `this.f`, `this.f.bind(this)`

<a id="handed_on"></a>`handed_on`(X) if [`on_an_event`](#on_an_event)(C) and an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index.

`handed_on`(B) if [`handed_on`](#handed_on)(X) and [`said`](#said)(X, B, "bind").

<a id="own_fn"></a>`own_fn`(X, F) either:

1. if all of:
   - [`handed_on`](#handed_on)(X);
   - [`member_key`](js-dataflow.rofl.md#member_key)(X, T, K);
   - [`self_name`](js-concurrency.rofl.md#self_name)(T, CD);
   - [`has_method`](js-walk-lists.rofl.md#has_method)(CD, K, F);
2. if [`handed_on`](#handed_on)(X), [`said`](#said)(X, B, "bind"), and [`own_fn`](#own_fn)(B, F).

<a id="hands_method"></a>`hands_method`(C, F) if all of:
  - [`on_an_event`](#on_an_event)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at some index;
  - [`own_fn`](#own_fn)(X, F).

<a id="on_an_event"></a>`on_an_event`(C) either:

1. if [`picked`](js-named-calls.rofl.md#picked)(C, K) in the late and [`event_word`](#event_word)(K);
2. if [`timer_at`](#timer_at)(C, something).

`event_word` includes "on", "once", "addListener", "addEventListener", "subscribe".

`handed_later`(C, G) if [`state_up`](#state_up)(something, G) and [`hands_method`](#hands_method)(C, G).

Declared as facts:

- <a id="event_word"></a>`event_word` — rows in this file

> a timer nobody keeps makes a thing anew behind the one who let go of it

<a id="named_of"></a>`named_of`(D, P, G) if D [takes its value from](js-dataflow.rofl.md#decl_value) a node R and [`seen`](js-concurrency.rofl.md#seen)(R, P, G).

<a id="ends_it"></a>`ends_it`(C, P, G) either:

1. if [`freed_call`](js-concurrency.rofl.md#freed_call)(C, P, G);
2. if all of:
   - [`said`](#said)(C, O, K);
   - [`lets_go_by`](js-concurrency.rofl.md#lets_go_by)(K);
   - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
   - [`named_of`](#named_of)(D, P, G);
3. if [`cleared_in`](#cleared_in)(C, P, G).

<a id="loose_at"></a>`loose_at`(C, F) if all of:
  - [`timer_at`](#timer_at)(C, F);
  - [`discards`](#discards)(something, C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) some node at 1.

<a id="loose_runs"></a>`loose_runs`(C, H) either:

1. if [`loose_at`](#loose_at)(C, something) and [`hands_method`](#hands_method)(C, H);
2. if [`loose_at`](#loose_at)(C, something) and [`later_fn`](#later_fn)(C, H);
3. if all of:
   - [`loose_at`](#loose_at)(C, something);
   - [`later_fn`](#later_fn)(C, H0);
   - an invocation X [may run](js-answers.rofl.md#may_run) H;
   - X [stands in the function](js-dataflow.rofl.md#home_of) H0;
   - unless [`asks_outside`](#asks_outside)(H0).

<a id="asks_outside"></a>`asks_outside`(H) either:

1. if all of:
   - [`loose_at`](#loose_at)(C, something);
   - [`later_fn`](#later_fn)(C, H);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q, something, something);
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, H);
2. if all of:
   - [`loose_at`](#loose_at)(C, something);
   - [`later_fn`](#later_fn)(C, H);
   - [`inside`](#inside)(H2, H);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H2, Q, something, something);
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, H2).

<a id="makes_new"></a>`makes_new`(W, P, H) if all of:
  - [`loose_runs`](#loose_runs)(something, H);
  - [`put`](js-concurrency.rofl.md#put)(W, P, H);
  - [`assign`](#assign)(W, something, V);
  - [`makes_thing`](#makes_thing)(V).

<a id="makes_thing"></a>`makes_thing`(V) either:

1. if all of:
   - [`loose_runs`](#loose_runs)(something, H);
   - [`put`](js-concurrency.rofl.md#put)(W, something, H);
   - [`assign`](#assign)(W, something, V);
   - [`construct`](#construct)(V);
2. if all of:
   - [`loose_runs`](#loose_runs)(something, H);
   - [`put`](js-concurrency.rofl.md#put)(W, something, H);
   - [`assign`](#assign)(W, something, V);
   - V [is a call site](js-callgraph.rofl.md#call_site) in some file;
3. if all of:
   - [`loose_runs`](#loose_runs)(something, H);
   - [`put`](js-concurrency.rofl.md#put)(W, something, H);
   - [`assign`](#assign)(W, something, V);
   - [`assign`](#assign)(V, something, V2);
   - [`construct`](#construct)(V2).

In the task:

`turn_race`(`loose_timer`, C, W, E) if all of:
  - [`loose_runs`](#loose_runs)(C, H);
  - [`makes_new`](#makes_new)(W, P, H);
  - [`ends_it`](#ends_it)(E, P, G);
  - G differs from H;
  - unless a node C [stands in the function](js-dataflow.rofl.md#home_of) G;
  - unless [`hears_end`](#hears_end)(H, G);
  - unless [`run_by_h`](#run_by_h)(C, G).

In the late:

<a id="hears_end"></a>`hears_end`(H, G) if all of:
  - [`makes_new`](#makes_new)(something, P, H);
  - [`ends_it`](#ends_it)(something, P, G);
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q, something, something);
  - [`put`](js-concurrency.rofl.md#put)(something, Q, G).

<a id="run_by_h"></a>`run_by_h`(C, G) if all of:
  - [`loose_runs`](#loose_runs)(C, H);
  - [`makes_new`](#makes_new)(something, P, H);
  - [`ends_it`](#ends_it)(something, P, G);
  - [`makes_it`](js-concurrency.rofl.md#makes_it)(G).

> what a handler puts off outlives its subscription

<a id="sub_end"></a>`sub_end`(U) if all of:
  - [`callee`](js-jsx.rofl.md#callee)(something, R) in the value;
  - a node U [is read at](js-dataflow.rofl.md#read_of) a node R;
  - [`assign`](#assign)(W, something, something);
  - U [is written at](js-dataflow.rofl.md#write_of) a node W.

<a id="sub_of"></a>`sub_of`(S, U) either:

1. if all of:
   - [`sub_end`](#sub_end)(U);
   - a node U [is written at](js-dataflow.rofl.md#write_of) a node W;
   - [`assign`](#assign)(W, something, S);
   - a call S [is a call site](js-callgraph.rofl.md#call_site) in some file;
2. if all of:
   - [`sub_of`](#sub_of)(V, U);
   - an invocation V [may run](js-answers.rofl.md#may_run) G;
   - G [returns](js-dataflow.rofl.md#returns) a node S;
   - S [is a call site](js-callgraph.rofl.md#call_site) in some file.

<a id="sub_handler"></a>`sub_handler`(H, U) if all of:
  - [`sub_of`](#sub_of)(S, U);
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node H at some index;
  - H [is a function value](js-surface.rofl.md#fn_value).

`putter` includes "queueMicrotask", "setTimeout", "setImmediate", "requestAnimationFrame".

In the task:

`turn_race`(`put_off_outlives`, C, R, W) if all of:
  - [`sub_handler`](#sub_handler)(H, U);
  - [`putter`](#putter)(K);
  - [`ref`](#ref)(X, K);
  - [`callee`](js-jsx.rofl.md#callee)(C, X) in the value;
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`discards`](#discards)(something, C);
  - [`later_fn`](#later_fn)(C, H2);
  - a call R [is a call site](js-callgraph.rofl.md#call_site) in some file;
  - R [stands in the function](js-dataflow.rofl.md#home_of) H2;
  - a node U [is written at](js-dataflow.rofl.md#write_of) a node W;
  - unless [`asks_after_end`](#asks_after_end)(H2).

In the late:

<a id="asks_after_end"></a>`asks_after_end`(H2) if all of:
  - [`sub_handler`](#sub_handler)(H, something);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`later_fn`](#later_fn)(C, H2);
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(H2, Q, something, something);
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, H2).

Declared as facts:

- <a id="putter"></a>`putter` — rows in this file

> made behind a wait where the closer spoke to the one before it, if there was one, and raised a flag

<a id="closer_speaks"></a>`closer_speaks`(C, P, G) if all of:
  - [`deaf`](#deaf)(H, something, something, something, something);
  - [`put`](js-concurrency.rofl.md#put)(something, P, H);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`seen`](js-concurrency.rofl.md#seen)(O, P, G);
  - G differs from H.

<a id="closes_on"></a>`closes_on`(G, Q) if [`deaf`](#deaf)(something, Q, something, something, G).

`closes_on`(G2, Q) if all of:
  - [`deaf`](#deaf)(something, Q, something, something, G);
  - an invocation C [may run](js-answers.rofl.md#may_run) G;
  - C [stands in the function](js-dataflow.rofl.md#home_of) G2.

In the task:

`turn_race`(`made_past_the_closer`, W, X, C) if all of:
  - [`deaf`](#deaf)(H, Q, X, F, something);
  - [`put`](js-concurrency.rofl.md#put)(W, P, H);
  - [`assign`](#assign)(W, something, V);
  - a call V [is a call site](js-callgraph.rofl.md#call_site) in some file;
  - [`at`](#at)(W, something, LW);
  - [`at`](#at)(X, something, LA);
  - LA < LW;
  - [`closes_on`](#closes_on)(G2, Q);
  - [`closer_speaks`](#closer_speaks)(C, P, G2);
  - [`asks_if_there_is`](#asks_if_there_is)(C, P).

In the late:

<a id="asks_if_there_is"></a>`asks_if_there_is`(C, P) either:

1. if all of:
   - [`closer_speaks`](#closer_speaks)(C, P, G);
   - [`executes_if`](#executes_if)(N, T, something);
   - [`inside`](#inside)(N, C);
   - [`seen`](js-concurrency.rofl.md#seen)(T, P, G);
2. if all of:
   - [`closer_speaks`](#closer_speaks)(C, P, G);
   - [`executes_if`](#executes_if)(C, T, something);
   - [`seen`](js-concurrency.rofl.md#seen)(T, P, G).

> pushed after the end

<a id="ends_stream"></a>`ends_stream`(C, G) if all of:
  - [`said`](#said)(C, T, "push");
  - [`self_name`](js-concurrency.rofl.md#self_name)(T, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node V at 0;
  - [`literal`](#literal)(V, `null`);
  - C [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="ends_stream_in"></a>`ends_stream_in`(G, N) either:

1. if [`ends_stream`](#ends_stream)(something, G) and N is G;
2. if all of:
   - [`ends_stream_in`](#ends_stream_in)(G, H);
   - [`later_fn`](#later_fn)(C, H);
   - a node C [stands in the function](js-dataflow.rofl.md#home_of) N.

In the task:

`turn_race`(`pushed_after_end`, C, X, E) if all of:
  - [`deaf`](#deaf)(H, Q, X, something, G);
  - [`said`](#said)(C, T, "push");
  - [`self_name`](js-concurrency.rofl.md#self_name)(T, something);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`ends_stream_in`](#ends_stream_in)(G3, G);
  - [`ends_stream`](#ends_stream)(E, G3);
  - unless [`ends_stream`](#ends_stream)(C, H).

> of two turns behind the same question one looks and the other forgets
> a flag of an object handed in: p(Param, Key)

In the late:

<a id="flag_of_param"></a>`flag_of_param`(N, q(P, K)) if all of:
  - [`told_to_stop`](js-concurrency.rofl.md#told_to_stop)(K);
  - [`member_key`](js-dataflow.rofl.md#member_key)(N, O, K);
  - F [uses](js-dataflow.rofl.md#param_use) Nm at a node O;
  - [`param_node`](js-dataflow.rofl.md#param_node)(F, something, Nm, P).

<a id="tests_param_flag"></a>`tests_param_flag`(T, N, Q, F) either:

1. if all of:
   - [`flag_of_param`](#flag_of_param)(X, Q);
   - [`executes_if`](#executes_if)(N, T, something);
   - [`inside`](#inside)(T, X);
   - a node X [stands in the function](js-dataflow.rofl.md#home_of) F;
2. if all of:
   - [`flag_of_param`](#flag_of_param)(T, Q);
   - [`executes_if`](#executes_if)(N, T, something);
   - T [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="leaves_on_flag"></a>`leaves_on_flag`(T, Q, F) if [`tests_param_flag`](#tests_param_flag)(T, N, Q, F) and [`leaves_arm`](#leaves_arm)(N).

<a id="leaves_arm"></a>`leaves_arm`(N) either:

1. if [`tests_param_flag`](#tests_param_flag)(something, N, something, something) and [`quits`](js-concurrency.rofl.md#quits)(N);
2. if all of:
   - [`tests_param_flag`](#tests_param_flag)(something, N, something, something);
   - [`parent`](#parent)(N, J);
   - [`exits`](#exits)(J, something).

<a id="woken_by"></a>`woken_by`(C, K, H) if all of:
  - [`later_fn`](#later_fn)(C, H);
  - [`chained_call`](#chained_call)(C, X);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call X [selects](js-dataflow.rofl.md#selects) K.

<a id="chained_call"></a>`chained_call`(C, X) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - M [selects](js-dataflow.rofl.md#selects) "then";
  - M [reads a key of](js-structure.rofl.md#object_of) a node X;
  - X [is a call site](js-callgraph.rofl.md#call_site) in some file.

In the task:

`turn_race`(`one_turn_forgets`, C, C2, T) if all of:
  - [`woken_by`](#woken_by)(C2, K, H2);
  - [`leaves_on_flag`](#leaves_on_flag)(T, Q, H2);
  - [`woken_by`](#woken_by)(C, K, H);
  - H differs from H2;
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`leaves_on_flag`](#leaves_on_flag)(something, Q, F);
  - unless [`tests_param_flag`](#tests_param_flag)(something, something, Q, H);
  - unless [`on_error`](#on_error)(H).

In the late:

<a id="on_error"></a>`on_error`(H) if [`woken_by`](#woken_by)(something, something, H) and some invocation [passes](js-dataflow.rofl.md#arg_at) a node H at 1.

> a handler's own thing put at a place, a wait, and the place read as if it were still its own

<a id="event_fn"></a>`event_fn`(F) if [`handler_of`](#handler_of)(something, F).

`keeps_hearing` includes "on", "addListener", "addEventListener".

<a id="event_call"></a>`event_call`(C, H) if all of:
  - [`said`](#said)(C, something, K);
  - [`keeps_hearing`](#keeps_hearing)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
  - H [is a function value](js-surface.rofl.md#fn_value).

<a id="handler_of"></a>`handler_of`(H, N) either:

1. if [`event_call`](#event_call)(something, H) and N is H;
2. if all of:
   - [`event_call`](#event_call)(something, H);
   - H [uses](js-dataflow.rofl.md#param_use) some name at a node U;
   - an invocation X [passes](js-dataflow.rofl.md#arg_at) U at some index;
   - X [stands in the function](js-dataflow.rofl.md#home_of) H;
   - X [may run](js-answers.rofl.md#may_run) N.

<a id="event_put"></a>`event_put`(W, P, F) if all of:
  - [`put`](js-concurrency.rofl.md#put)(W, P, F);
  - [`assign`](#assign)(W, something, V);
  - [`event_fn`](#event_fn)(F);
  - [`of_its_event`](#of_its_event)(V, F);
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(P, F).

<a id="of_its_event"></a>`of_its_event`(V, F) if all of:
  - [`event_fn`](#event_fn)(F);
  - F [uses](js-dataflow.rofl.md#param_use) some name at a node U;
  - [`inside`](#inside)(V, U);
  - [`put`](js-concurrency.rofl.md#put)(W, something, F);
  - [`assign`](#assign)(W, something, V).

<a id="read_back"></a>`read_back`(R, X, W, P, F) if all of:
  - [`event_put`](#event_put)(W, P, F);
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(X, F, LA);
  - [`at`](#at)(W, something, LW);
  - LW <= LA;
  - [`seen`](js-concurrency.rofl.md#seen)(R, P, F);
  - [`at`](#at)(R, something, LR);
  - LA < LR;
  - unless [`inside`](#inside)(W, X);
  - unless [`inside`](#inside)(X, R);
  - unless [`read_in_test`](#read_in_test)(R).

<a id="read_in_test"></a>`read_in_test`(R) either:

1. if all of:
   - [`event_put`](#event_put)(something, P, F);
   - [`seen`](js-concurrency.rofl.md#seen)(R, P, F);
   - [`executes_if`](#executes_if)(something, T, something);
   - [`inside`](#inside)(T, R);
2. if all of:
   - [`event_put`](#event_put)(something, P, F);
   - [`seen`](js-concurrency.rofl.md#seen)(R, P, F);
   - [`executes_if`](#executes_if)(something, R, something).

<a id="looks_mid"></a>`looks_mid`(R, X) if all of:
  - [`read_back`](#read_back)(R, X, something, P, F);
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(F, Q, T, N);
  - [`quits`](js-concurrency.rofl.md#quits)(N);
  - [`at`](#at)(T, something, LT);
  - [`at`](#at)(X, something, LA);
  - [`at`](#at)(R, something, LR);
  - LA <= LT;
  - LT <= LR;
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, F);
  - unless [`test_waits`](#test_waits)(T, X).

<a id="test_waits"></a>`test_waits`(T, X) either:

1. if all of:
   - [`read_back`](#read_back)(something, X, something, something, something);
   - [`executes_if`](#executes_if)(something, T, something);
   - [`inside`](#inside)(T, X);
2. if all of:
   - [`read_back`](#read_back)(something, T, something, something, something);
   - [`executes_if`](#executes_if)(something, T, something);
   - X is T.

`looks_mid`(R, X) if all of:
  - [`read_back`](#read_back)(R, X, something, P, F);
  - [`put`](js-concurrency.rofl.md#put)(W2, P, F);
  - [`at`](#at)(W2, something, L2);
  - [`at`](#at)(X, something, LA);
  - [`at`](#at)(R, something, LR);
  - LA < L2;
  - L2 <= LR.

In the task:

`turn_race`(`read_as_own`, R, X, W) if [`read_back`](#read_back)(R, X, W, something, something), unless [`looks_mid`](#looks_mid)(R, X).

Declared as facts:

- <a id="keeps_hearing"></a>`keeps_hearing` — rows in this file

> work that writes the disk, begun twice

In the late:

<a id="flag_low"></a>`flag_low`(T, P, F, Y) if all of:
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(F, P, T, N);
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(Y, F, something);
  - [`inside`](#inside)(N, Y);
  - [`unary`](#unary)(T, "!", X);
  - [`seen`](js-concurrency.rofl.md#seen)(X, P, F).

<a id="does_work"></a>`does_work`(Y, X, F) if all of:
  - [`flag_low`](#flag_low)(something, something, F, Y);
  - [`awaits`](#awaits)(Y, X);
  - a call X [is a call site](js-callgraph.rofl.md#call_site) in some file.

<a id="raises_it"></a>`raises_it`(X, P) if all of:
  - [`does_work`](#does_work)(Y, X, F);
  - [`flag_low`](#flag_low)(something, P, F, Y);
  - [`raised`](js-concurrency.rofl.md#raised)(W, P, G);
  - [`work_runs`](#work_runs)(X, G);
  - G differs from F;
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(something, G, LA);
  - [`at`](#at)(W, something, LW);
  - LA < LW.

<a id="work_runs"></a>`work_runs`(X, G) either:

1. if [`does_work`](#does_work)(something, X, something) and an invocation X [may run](js-answers.rofl.md#may_run) G;
2. if all of:
   - [`does_work`](#does_work)(something, X, something);
   - an invocation X [may run](js-answers.rofl.md#may_run) H;
   - a call Y [is a call site](js-callgraph.rofl.md#call_site) in some file;
   - Y [stands in the function](js-dataflow.rofl.md#home_of) H;
   - Y [may run](js-answers.rofl.md#may_run) G.

<a id="writes_disk"></a>`writes_disk`(X) if all of:
  - [`work_runs`](#work_runs)(X, G);
  - [`changes`](js-concurrency.rofl.md#changes)(E);
  - [the effect](js-answers.rofl.md#effect_of) of G is an effect E.

In the task:

`turn_race`(`disk_work_twice`, Y, T, T) if all of:
  - [`flag_low`](#flag_low)(T, P, F, Y);
  - [`does_work`](#does_work)(Y, X, F);
  - [`raises_it`](#raises_it)(X, P);
  - [`writes_disk`](#writes_disk)(X);
  - unless [`marked`](#marked)(F, Y).

In the late:

<a id="marked"></a>`marked`(F, X) if all of:
  - [`flag_low`](#flag_low)(T, something, F, X);
  - [`put`](js-concurrency.rofl.md#put)(W, something, F);
  - [`at`](#at)(W, something, LW);
  - [`at`](#at)(X, something, LA);
  - LW <= LA.

> asked of the disk and changed in one turn, where another process may come between; the change breaks where the file is there

`breaks_if` includes "mkdirSync", "symlinkSync", "linkSync".

`asks_if_there` includes "existsSync", "statSync", "lstatSync", "accessSync".

<a id="asked_on_disk"></a>`asked_on_disk`(C, D) if all of:
  - [`picked`](js-named-calls.rofl.md#picked)(C, K) in the late;
  - [`asks_if_there`](#asks_if_there)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`path_name`](#path_name)(X, D).

<a id="makes_on_disk"></a>`makes_on_disk`(C, D) if all of:
  - [`picked`](js-named-calls.rofl.md#picked)(C, K) in the late;
  - [`breaks_if`](#breaks_if)(K);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`path_name`](#path_name)(X, D);
  - unless C [passes](js-dataflow.rofl.md#arg_at) some node at 1.

<a id="path_name"></a>`path_name`(X, D) either:

1. if all of:
   - [`disk_call`](#disk_call)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - X [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - [`disk_call`](#disk_call)(C);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
   - F [uses](js-dataflow.rofl.md#param_use) N at X;
   - D is p(F, N).

<a id="disk_call"></a>`disk_call`(C) either:

1. if [`picked`](js-named-calls.rofl.md#picked)(C, K) in the late and [`asks_if_there`](#asks_if_there)(K);
2. if [`picked`](js-named-calls.rofl.md#picked)(C, K) in the late and [`breaks_if`](#breaks_if)(K).

In the task:

`turn_race`(`two_processes_make`, C, L, L) if all of:
  - [`asked_on_disk`](#asked_on_disk)(L, D);
  - [`makes_on_disk`](#makes_on_disk)(C, D);
  - [`executes_if`](#executes_if)(N, T, something);
  - [`inside`](#inside)(T, L);
  - [`inside`](#inside)(N, C);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - a node L [stands in the function](js-dataflow.rofl.md#home_of) F;
  - unless [`make_tried`](#make_tried)(C).

In the late:

<a id="make_tried"></a>`make_tried`(C) if all of:
  - [`makes_on_disk`](#makes_on_disk)(C, something);
  - [`tries`](#tries)(something, B);
  - [`inside`](#inside)(B, C);
  - [`executes_if`](#executes_if)(H, B, `thrown`);
  - unless [`throws_on`](js-errors.rofl.md#throws_on)(H) in the late.

`throws_on`(H), in the late if all of:
  - [`executes_if`](#executes_if)(H, something, `thrown`);
  - [`inside`](#inside)(H, N);
  - [`throws`](#throws)(N, something).

Declared as facts:

- <a id="breaks_if"></a>`breaks_if` — rows in this file
- <a id="asks_if_there"></a>`asks_if_there` — rows in this file

> a place some function of the program writes again

<a id="moves"></a>`moves`(Q) if [`put`](js-concurrency.rofl.md#put)(something, Q, G), unless [`makes_it`](js-concurrency.rofl.md#makes_it)(G).

<a id="looks_out"></a>`looks_out`(H) if all of:
  - [`starts_again`](#starts_again)(H);
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q, something, N);
  - [`quits`](js-concurrency.rofl.md#quits)(N);
  - [`moves`](#moves)(Q);
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, H).

> begun again after the promise was settled: one listener of X settles it, another runs the whole again

<a id="listens"></a>`listens`(S, D, H, F) if all of:
  - [`said`](#said)(S, O, K);
  - [`hears_on`](#hears_on)(K);
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node H at 1;
  - H [is a function value](js-surface.rofl.md#fn_value);
  - S [stands in the function](js-dataflow.rofl.md#home_of) F.

`hears_on` includes "on", "once", "addListener".

<a id="settles_at"></a>`settles_at`(C, H) if all of:
  - [`listens`](#listens)(something, something, H, something);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`callee`](js-jsx.rofl.md#callee)(C, R) in the value;
  - a node E [reads the parameter](js-surface.rofl.md#param_read) at an index I a node R;
  - I <= 1;
  - an invocation P [passes](js-dataflow.rofl.md#arg_at) E at 0;
  - [`construct`](#construct)(P).

<a id="starts_again"></a>`starts_again`(H2) if all of:
  - [`listens`](#listens)(something, D, H1, F);
  - [`settles_at`](#settles_at)(something, H1);
  - [`listens`](#listens)(something, D, H2, F);
  - H1 differs from H2;
  - an invocation X [may run](js-answers.rofl.md#may_run) F;
  - X [stands in the function](js-dataflow.rofl.md#home_of) H2.

In the task:

`turn_race`(`begun_again`, X, S, C) if all of:
  - [`listens`](#listens)(something, D, H1, F);
  - [`settles_at`](#settles_at)(C, H1);
  - [`listens`](#listens)(S, D, H2, F);
  - H1 differs from H2;
  - an invocation X [may run](js-answers.rofl.md#may_run) F;
  - X [stands in the function](js-dataflow.rofl.md#home_of) H2;
  - unless [`looks_out`](#looks_out)(H2).

Declared as facts:

- <a id="hears_on"></a>`hears_on` — rows in this file

> a function kept by a thing it was made for uses what the owner has let go of since

In the late:

<a id="fn_kept_by"></a>`fn_kept_by`(C, H, F) if all of:
  - [`construct`](#construct)(C);
  - an invocation C [is handed](js-dataflow.rofl.md#arg_node) at some index a node H;
  - H [is a function value](js-surface.rofl.md#fn_value);
  - C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`inside`](#inside)(F, H);
  - unless C [is a callback site](js-callgraph.rofl.md#callback_site) of "Promise" at some key.

<a id="kept_use"></a>`kept_use`(R, H, F, P, C) if all of:
  - [`fn_kept_by`](#fn_kept_by)(C, H, F);
  - [`seen`](js-concurrency.rofl.md#seen)(R, P, H);
  - some node [reads a key of](js-structure.rofl.md#object_of) a node R;
  - [`asks_of`](js-concurrency.rofl.md#asks_of)(F, P, T, something);
  - [`at`](#at)(T, something, LT);
  - [`at`](#at)(C, something, LC);
  - LT <= LC.

In the task:

`turn_race`(`kept_callback`, R, C, W) if all of:
  - [`kept_use`](#kept_use)(R, H, F, P, C);
  - [`puts_out`](js-concurrency.rofl.md#puts_out)(W, P, G);
  - G differs from F;
  - unless [`asks_kept`](#asks_kept)(H, P).

In the late:

<a id="asks_kept"></a>`asks_kept`(H, P) if [`kept_use`](#kept_use)(something, H, something, P, something) and [`asks_of`](js-concurrency.rofl.md#asks_of)(H, P, something, something).

> a request laid in a table over one under way, and its answer taken for the last

<a id="table_cell"></a>`table_cell`(L, D, K) if all of:
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) X;
  - L [reads a key of](js-structure.rofl.md#object_of) a node O;
  - [`table_id`](#table_id)(O, D);
  - [`key_id`](#key_id)(X, K).

<a id="table_id"></a>`table_id`(O, D) either:

1. if all of:
   - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
   - L [reads a key of](js-structure.rofl.md#object_of) a node O;
   - O [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
   - L [reads a key of](js-structure.rofl.md#object_of) a node O;
   - [`ref`](#ref)(O, N);
   - [`at`](#at)(O, Fl, something);
   - D is from(Fl, N);
   - unless O [sees](js-dataflow.rofl.md#sees_binder) some declarator or some function [uses](js-dataflow.rofl.md#param_use) N at O.

<a id="key_id"></a>`key_id`(X, D) either:

1. if some node [has the computed key](js-dataflow.rofl.md#computed_key) X and X [sees](js-dataflow.rofl.md#sees_binder) D;
2. if all of:
   - some node [has the computed key](js-dataflow.rofl.md#computed_key) X;
   - F [uses](js-dataflow.rofl.md#param_use) N at X;
   - D is p(F, N).

<a id="flight"></a>`flight`(W, D, K, F, X) if all of:
  - [`table_cell`](#table_cell)(L, D, K);
  - [`assign`](#assign)(W, L, V);
  - a call V [is a call site](js-callgraph.rofl.md#call_site) in some file;
  - a node W [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`awaits`](#awaits)(X, L2);
  - [`table_cell`](#table_cell)(L2, D, K);
  - a node X [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`at`](#at)(W, something, LW);
  - [`at`](#at)(X, something, LA);
  - LW <= LA;
  - L2 differs from L.

> asked with a way out, the question alone (`a && table[k]` leaves the way open where a does not hold), or filled under the question

<a id="flight_asked"></a>`flight_asked`(W) either:

1. if all of:
   - [`flight`](#flight)(W, D, K, F, something);
   - [`table_cell`](#table_cell)(L, D, K);
   - [`executes_if`](#executes_if)(N, T, something);
   - [`same_or_sub`](#same_or_sub)(T, L);
   - [`quits`](js-concurrency.rofl.md#quits)(N);
   - a node N [stands in the function](js-dataflow.rofl.md#home_of) F;
   - a node L [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`at`](#at)(L, something, LL);
   - [`at`](#at)(W, something, LW);
   - LL <= LW;
   - unless [`half_asked`](#half_asked)(T, L);
2. if all of:
   - [`flight`](#flight)(W, D, K, F, something);
   - [`table_cell`](#table_cell)(L, D, K);
   - [`executes_if`](#executes_if)(N, T, something);
   - [`same_or_sub`](#same_or_sub)(T, L);
   - a node L [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`at`](#at)(L, something, LL);
   - [`at`](#at)(W, something, LW);
   - LL <= LW;
   - [`filled_under`](#filled_under)(N, W).

<a id="half_asked"></a>`half_asked`(T, L) if [`same_or_sub`](#same_or_sub)(T, L) and [`and_part`](#and_part)(T, L).

<a id="and_part"></a>`and_part`(X, L) either:

1. if [`table_cell`](#table_cell)(L, something, something) and [`logical`](#logical)(X, "&&", L, something);
2. if [`table_cell`](#table_cell)(L, something, something) and [`logical`](#logical)(X, "&&", something, L).

`flight_asked`(W) if all of:
  - [`flight`](#flight)(W, D, K, F, something);
  - [`table_cell`](#table_cell)(L, D, K);
  - B [takes its value from](js-dataflow.rofl.md#decl_value) a node L;
  - L [stands in the function](js-dataflow.rofl.md#home_of) F;
  - a node R [sees](js-dataflow.rofl.md#sees_binder) B;
  - [`executes_if`](#executes_if)(something, R, something).

<a id="filled_under"></a>`filled_under`(N, W) if all of:
  - [`flight`](#flight)(W, something, something, F, something);
  - [`executes_if`](#executes_if)(N, something, something);
  - a node N [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`assign`](#assign)(X, something, something);
  - [`inside`](#inside)(N, X);
  - [`at`](#at)(X, something, LX);
  - [`at`](#at)(W, something, LW);
  - LX <= LW.

<a id="same_or_sub"></a>`same_or_sub`(L, N) either:

1. if [`table_cell`](#table_cell)(L, something, something) and N is L;
2. if all of:
   - [`table_cell`](#table_cell)(N, something, something);
   - [`executes_if`](#executes_if)(something, L, something);
   - [`inside`](#inside)(L, N).

In the task:

`turn_race`(`request_laid_over`, W, X, W) if [`flight`](#flight)(W, something, something, something, X), unless [`flight_asked`](#flight_asked)(W).

> an answer added to what another function has emptied for a new asking

In the late:

<a id="empty_value"></a>`empty_value`(V) either:

1. if [`empty_table`](js-concurrency.rofl.md#empty_table)(V);
2. if V [is an object literal](js-dataflow.rofl.md#obj_lit), unless [`has_props`](#has_props)(V).

<a id="has_props"></a>`has_props`(V) if a node V [is an object literal](js-dataflow.rofl.md#obj_lit) and [`parent`](#parent)(V, something).

<a id="blanks"></a>`blanks`(W, P, G) if all of:
  - [`put`](js-concurrency.rofl.md#put)(W, P, G);
  - [`assign`](#assign)(W, something, V);
  - [`empty_value`](#empty_value)(V);
  - unless [`makes_it`](js-concurrency.rofl.md#makes_it)(G);
  - unless [`bhome`](js-dataflow.rofl.md#bhome)(P, G).

<a id="answer_told"></a>`answer_told`(C, H, M, Y) if all of:
  - [`then_cb`](#then_cb)(C, H);
  - H [uses](js-dataflow.rofl.md#param_use) some name at a node U;
  - an invocation Y [passes](js-dataflow.rofl.md#arg_at) U at an index I;
  - Y [stands in the function](js-dataflow.rofl.md#home_of) H;
  - Y [may run](js-answers.rofl.md#may_run) M.

<a id="then_cb"></a>`then_cb`(C, H) if all of:
  - [`said`](#said)(C, something, "then");
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node H at 0;
  - H [is a function value](js-surface.rofl.md#fn_value).

<a id="answer_laid"></a>`answer_laid`(W, C, P, H, N) either:

1. if [`then_cb`](#then_cb)(C, H), [`puts_answer`](#puts_answer)(W, P, H), and N is H;
2. if [`answer_told`](#answer_told)(C, N, H, something) and [`puts_answer`](#puts_answer)(W, P, H).

<a id="puts_answer"></a>`puts_answer`(W, P, M) either:

1. if all of:
   - [`put`](js-concurrency.rofl.md#put)(W, P, M);
   - [`blanks`](#blanks)(something, P, something);
   - [`assign`](#assign)(W, something, V);
   - unless [`empty_value`](#empty_value)(V);
   - unless [`literal`](#literal)(V, something);
2. if all of:
   - [`table_add`](js-concurrency.rofl.md#table_add)(W, P, M, K);
   - [`blanks`](#blanks)(something, P, something);
   - K differs from `key`;
   - K differs from "set".

In the task:

`turn_race`(`answer_to_old_ask`, W, C, E) if all of:
  - [`answer_laid`](#answer_laid)(W, C, P, M, H);
  - [`blanks`](#blanks)(E, P, G);
  - G differs from M;
  - G differs from H;
  - unless a node C [stands in the function](js-dataflow.rofl.md#home_of) G;
  - unless [`asks_moved`](#asks_moved)(M);
  - unless [`asks_moved`](#asks_moved)(H).

In the late:

<a id="asks_moved"></a>`asks_moved`(H) either:

1. if all of:
   - [`answer_laid`](#answer_laid)(something, something, something, H, something);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q, something, something);
   - [`moves`](#moves)(Q);
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, H);
2. if all of:
   - [`answer_laid`](#answer_laid)(something, something, something, something, H);
   - [`asks_of`](js-concurrency.rofl.md#asks_of)(H, Q, something, something);
   - [`moves`](#moves)(Q);
   - unless [`bhome`](js-dataflow.rofl.md#bhome)(Q, H).

> the last of several under way starts the closing work, and nothing says it was started: two that see zero start it twice

<a id="zero_ask"></a>`zero_ask`(F, N, T, K) if all of:
  - [`executes_if`](#executes_if)(N, T, something);
  - [`binary`](#binary)(B, Op, L, R);
  - [`is_eq`](#is_eq)(Op);
  - [`literal`](#literal)(R, 0);
  - [`member_key`](js-dataflow.rofl.md#member_key)(L, something, K);
  - [`counted_down`](#counted_down)(K);
  - [`zero_in`](#zero_in)(T, B);
  - a node N [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="counted_down"></a>`counted_down`(K) if [`unary`](#unary)(something, "--", X) and [`member_key`](js-dataflow.rofl.md#member_key)(X, something, K).

<a id="zero_in"></a>`zero_in`(B, N) either:

1. if [`zero_test`](#zero_test)(B) and N is B;
2. if all of:
   - [`zero_test`](#zero_test)(N);
   - [`executes_if`](#executes_if)(something, B, something);
   - [`inside`](#inside)(B, N).

<a id="zero_test"></a>`zero_test`(B) if all of:
  - [`binary`](#binary)(B, Op, L, R);
  - [`is_eq`](#is_eq)(Op);
  - [`literal`](#literal)(R, 0);
  - [`member_key`](js-dataflow.rofl.md#member_key)(L, something, K);
  - [`counted_down`](#counted_down)(K).

<a id="starts_in"></a>`starts_in`(C, F, N) if all of:
  - [`zero_ask`](#zero_ask)(F, N, something, something);
  - [`inside`](#inside)(N, C);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`takes_an_answer`](#takes_an_answer)(C).

<a id="takes_an_answer"></a>`takes_an_answer`(C) if all of:
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, something, something);
  - C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - [`param_node`](js-dataflow.rofl.md#param_node)(G, 0, E, something);
  - [`err_word`](#err_word)(E);
  - unless C [calls back](js-callgraph.rofl.md#calls_back) G `at_once`.

<a id="zero_key"></a>`zero_key`(F, K) either:

1. if all of:
   - [`zero_ask`](#zero_ask)(F, something, T, something);
   - [`zero_part`](#zero_part)(T, L);
   - [`member_key`](js-dataflow.rofl.md#member_key)(L, something, K);
2. if all of:
   - [`zero_ask`](#zero_ask)(F, something, something, something);
   - [`executes_if`](#executes_if)(N, L, something);
   - [`member_key`](js-dataflow.rofl.md#member_key)(L, something, K);
   - [`quits`](js-concurrency.rofl.md#quits)(N);
   - a node N [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="zero_part"></a>`zero_part`(T, L) either:

1. if all of:
   - [`zero_ask`](#zero_ask)(something, something, T, something);
   - [`inside`](#inside)(T, L);
   - [`member_key`](js-dataflow.rofl.md#member_key)(L, something, something);
2. if [`zero_ask`](#zero_ask)(something, something, T, something) and L is T.

<a id="says_begun"></a>`says_begun`(F) if all of:
  - [`zero_ask`](#zero_ask)(F, something, something, something);
  - [`zero_key`](#zero_key)(F, K);
  - [`assign`](#assign)(W, L, something);
  - [`member_key`](js-dataflow.rofl.md#member_key)(L, something, K);
  - a node W [stands in the function](js-dataflow.rofl.md#home_of) F.

<a id="ways_in"></a>`ways_in`(F, G) if all of:
  - [`zero_ask`](#zero_ask)(F, something, something, something);
  - an invocation C [may run](js-answers.rofl.md#may_run) F;
  - C [stands in the function](js-dataflow.rofl.md#home_of) G.

In the task:

`turn_race`(`closed_twice`, C, T, T) if all of:
  - [`zero_ask`](#zero_ask)(F, N, T, something);
  - [`starts_in`](#starts_in)(C, F, N);
  - [`ways_in`](#ways_in)(F, G1);
  - [`ways_in`](#ways_in)(F, G2);
  - G1 differs from G2;
  - unless [`says_begun`](#says_begun)(F).

> joined to a work under way for another question: its answer is handed on as the answer to this one

In the late:

<a id="joins_ask"></a>`joins_ask`(C, F, N, T, CB) if all of:
  - F [uses](js-dataflow.rofl.md#param_use) CB at a node U;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) U at 1;
  - [the callee](js-callgraph.rofl.md#callee_of) of C is a node M;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, something, Kv);
  - [`hears_on`](#hears_on)(Kv);
  - C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`executes_if`](#executes_if)(N, T, `truthy`);
  - [`inside`](#inside)(N, C);
  - a node N [stands in the function](js-dataflow.rofl.md#home_of) F;
  - unless [`unary`](#unary)(T, something, something).

<a id="asked_for"></a>`asked_for`(F, K) if all of:
  - [`joins_ask`](#joins_ask)(something, F, something, something, something);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) X;
  - F [uses](js-dataflow.rofl.md#param_use) K at X;
  - L [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`executes_if`](#executes_if)(something, L, something).

<a id="same_ask"></a>`same_ask`(C, K) either:

1. if all of:
   - [`joins_ask`](#joins_ask)(C, F, something, something, something);
   - [`asked_for`](#asked_for)(F, K);
   - F [uses](js-dataflow.rofl.md#param_use) K at a node U;
   - [`inside`](#inside)(C, U);
2. if all of:
   - [`joins_ask`](#joins_ask)(C, F, something, T, something);
   - [`asked_for`](#asked_for)(F, K);
   - F [uses](js-dataflow.rofl.md#param_use) K at a node U;
   - [`inside`](#inside)(T, U).

In the task:

`turn_race`(`joined_other_ask`, C, T, T) if all of:
  - [`joins_ask`](#joins_ask)(C, F, something, T, something);
  - [`asked_for`](#asked_for)(F, K);
  - unless [`same_ask`](#same_ask)(C, K).

> a change of the disk nobody waits for, in a package that gives a promise of it

`turn_race`(`disk_change_unwaited`, C, C, C) if all of:
  - [`disk_later`](#disk_later)(C);
  - [`discards`](#discards)(something, C);
  - unless [`takes_a_fn`](#takes_a_fn)(C).

In the late:

<a id="disk_later"></a>`disk_later`(C) if all of:
  - an invocation C [goes to the api](js-api-effects.rofl.md#api_at) "fs-extra" or "fs/promises" and K;
  - [`api_effect`](js-es-effects.rofl.md#api_effect)(`javascript`, "fs/promises", K, E);
  - [`changes`](js-concurrency.rofl.md#changes)(E).

<a id="takes_a_fn"></a>`takes_a_fn`(C) if all of:
  - [`disk_later`](#disk_later)(C);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
  - G [is a function value](js-surface.rofl.md#fn_value).

> a key asked in a table, and filled behind a callback by a helper that does not ask again

<a id="key_call"></a>`key_call`(C, H, P, X) if all of:
  - [`said`](#said)(C, O, H);
  - [`table_word`](#table_word)(H);
  - [`member_key`](js-dataflow.rofl.md#member_key)(O, something, P);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

`table_word` includes "has", "get", "set".

<a id="key_look"></a>`key_look`(C, P, X) if [`key_call`](#key_call)(C, H, P, X) and H differs from "set".

<a id="has_ask"></a>`has_ask`(F, P, K, L) if all of:
  - [`key_look`](#key_look)(C, P, X);
  - F [uses](js-dataflow.rofl.md#param_use) K at a node X;
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`executes_if`](#executes_if)(N, C, something);
  - [`quits`](js-concurrency.rofl.md#quits)(N);
  - [`at`](#at)(C, something, L).

<a id="fills_key"></a>`fills_key`(W, P, H, J) if all of:
  - [`key_call`](#key_call)(W, "set", P, X);
  - H [uses](js-dataflow.rofl.md#param_use) N at a node X;
  - [`param_node`](js-dataflow.rofl.md#param_node)(H, J, N, something).

<a id="looks_again"></a>`looks_again`(H, P) if [`key_look`](#key_look)(C, P, something) and a node C [stands in the function](js-dataflow.rofl.md#home_of) H.

<a id="helped_key"></a>`helped_key`(P) if [`has_ask`](#has_ask)(something, P, something, something) and [`fills_key`](#fills_key)(something, P, something, something).

<a id="answer_cb"></a>`answer_cb`(H) either:

1. if all of:
   - [`key_handed`](#key_handed)(something, something, F, something);
   - [`inside`](#inside)(F, G);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
   - G [is a function value](js-surface.rofl.md#fn_value);
   - [`param_node`](js-dataflow.rofl.md#param_node)(G, 0, E, something);
   - [`err_word`](#err_word)(E);
   - [`inside`](#inside)(G, H);
   - unless C [calls back](js-callgraph.rofl.md#calls_back) G `at_once`;
2. if all of:
   - [`key_handed`](#key_handed)(something, something, F, something);
   - [`inside`](#inside)(F, H);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) H at some index;
   - H [is a function value](js-surface.rofl.md#fn_value);
   - [`param_node`](js-dataflow.rofl.md#param_node)(H, 0, E, something);
   - [`err_word`](#err_word)(E);
   - unless C [calls back](js-callgraph.rofl.md#calls_back) H `at_once`.

<a id="key_handed"></a>`key_handed`(P, C, G, J) if all of:
  - [`has_ask`](#has_ask)(F, P, K, L);
  - [`helped_key`](#helped_key)(P);
  - F [uses](js-dataflow.rofl.md#param_use) K at a node X;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) X at an index J;
  - C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - C [may run](js-answers.rofl.md#may_run) G;
  - [`at`](#at)(C, something, LC);
  - L < LC.

<a id="hands_key_late"></a>`hands_key_late`(P, C, G2, J2) if all of:
  - [`key_handed`](#key_handed)(P, something, G, J);
  - [`param_node`](js-dataflow.rofl.md#param_node)(G, J, N, something);
  - G [uses](js-dataflow.rofl.md#param_use) N at a node X;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) X at an index J2;
  - C [may run](js-answers.rofl.md#may_run) G2;
  - C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`answer_cb`](#answer_cb)(H);
  - [`inside`](#inside)(G, H);
  - unless [`looks_again`](#looks_again)(H, P).

In the task:

`turn_race`(`filled_by_helper`, W, C, C) if all of:
  - [`hands_key_late`](#hands_key_late)(P, C, H, J);
  - [`fills_key`](#fills_key)(W, P, H, J);
  - unless [`looks_again`](#looks_again)(H, P).

Declared as facts:

- <a id="table_word"></a>`table_word` — rows in this file

> one list laid over another, those of the old one ended, and behind the wait those of the new begun, though a third may be laid by then

In the late:

<a id="list_laid"></a>`list_laid`(F, P, B, W) if all of:
  - [`said`](#said)(W, O, "set");
  - [`seen`](js-concurrency.rofl.md#seen)(O, P, F);
  - an invocation W [passes](js-dataflow.rofl.md#arg_at) a node V at 1;
  - [`member_key`](js-dataflow.rofl.md#member_key)(V, R, something);
  - a node R [sees](js-dataflow.rofl.md#sees_binder) B.

<a id="list_part"></a>`list_part`(X, B, K) if all of:
  - [`list_laid`](#list_laid)(something, something, B, something);
  - a node R [sees](js-dataflow.rofl.md#sees_binder) B;
  - [`member_key`](js-dataflow.rofl.md#member_key)(X, R, K).

<a id="works_on"></a>`works_on`(C, B, F, L) if all of:
  - [`list_part`](#list_part)(X, B, something);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, X0, Kf);
  - [`each_word`](#each_word)(Kf);
  - [`same_or_over`](#same_or_over)(X0, X);
  - C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`at`](#at)(C, something, L).

`each_word` includes "map", "forEach".

<a id="same_or_over"></a>`same_or_over`(X, N) either:

1. if [`list_part`](#list_part)(X, something, something) and N is X;
2. if all of:
   - [`list_part`](#list_part)(N, something, something);
   - [the callee](js-callgraph.rofl.md#callee_of) of X is a node M;
   - [`member_key`](js-dataflow.rofl.md#member_key)(M, N, "filter").

<a id="ends_old"></a>`ends_old`(C, B, F, L) if all of:
  - [`works_on`](#works_on)(C, B, F, L);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at 0;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - G [uses](js-dataflow.rofl.md#param_use) some name at a node U;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, U, E);
  - [`ends_word`](#ends_word)(E);
  - [the callee](js-callgraph.rofl.md#callee_of) of some call is a node M;
  - [`inside`](#inside)(G, M).

`ends_word` includes "disable", "dispose", "close", "stop", "end", "destroy", "remove".

In the task:

`turn_race`(`list_laid_over`, C2, X, W) if all of:
  - [`list_laid`](#list_laid)(F, P, B, W);
  - [`ends_old`](#ends_old)(something, B, F, L1);
  - [`works_on`](#works_on)(C2, B, F, L2);
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(X, F, LA);
  - [`at`](#at)(W, something, LW);
  - LW < LA;
  - L1 <= LA;
  - LA < L2;
  - [`begins_new`](#begins_new)(C2);
  - unless [`looked_mid`](#looked_mid)(F, P, LA, L2).

In the late:

<a id="begins_new"></a>`begins_new`(C) if all of:
  - [`works_on`](#works_on)(C, something, something, something);
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at 0;
  - G [is a function value](js-surface.rofl.md#fn_value);
  - G [uses](js-dataflow.rofl.md#param_use) some name at a node U;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, U, E);
  - [`begin_word`](#begin_word)(E);
  - [the callee](js-callgraph.rofl.md#callee_of) of some call is a node M;
  - [`inside`](#inside)(G, M).

`begin_word` includes "enable", "start", "open", "connect", "run".

<a id="looked_mid"></a>`looked_mid`(F, P, LA, L2) if all of:
  - [`list_laid`](#list_laid)(F, P, B, something);
  - [`works_on`](#works_on)(something, B, F, L2);
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(something, F, LA);
  - [`seen`](js-concurrency.rofl.md#seen)(R, P, F);
  - [`at`](#at)(R, something, L);
  - LA < L;
  - L <= L2.

Declared as facts:

- <a id="each_word"></a>`each_word` — rows in this file
- <a id="ends_word"></a>`ends_word` — rows in this file
- <a id="begin_word"></a>`begin_word` — rows in this file

> what an older ask brought is laid in the object by the older ask's own word, where the object holds the word of the newest ask

<a id="own_word"></a>`own_word`(G, J, P, K) if all of:
  - [`param_wrap`](js-dataflow.rofl.md#param_wrap)(G, J, Wr, something);
  - [`assign`](#assign)(Wr, something, D);
  - [`field_at`](js-concurrency.rofl.md#field_at)(D, P);
  - [`member`](#member)(D, something, K).

<a id="brings_word"></a>`brings_word`(C, G, M, P, K) if all of:
  - [`own_word`](#own_word)(G, J, P, K);
  - an invocation C [may run](js-answers.rofl.md#may_run) G;
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
  - [`member_key`](js-dataflow.rofl.md#member_key)(X, U, K);
  - M [uses](js-dataflow.rofl.md#param_use) some name at a node U;
  - C [stands in the function](js-dataflow.rofl.md#home_of) H;
  - [`word_in_fn`](#word_in_fn)(M, H).

<a id="word_in_fn"></a>`word_in_fn`(H, N) either:

1. if all of:
   - [`own_word`](#own_word)(G, something, something, something);
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
   - C [stands in the function](js-dataflow.rofl.md#home_of) H;
   - N is H;
2. if all of:
   - [`own_word`](#own_word)(G, something, something, something);
   - an invocation C [may run](js-answers.rofl.md#may_run) G;
   - C [stands in the function](js-dataflow.rofl.md#home_of) N;
   - [`inside`](#inside)(H, N);
   - H [is a function value](js-surface.rofl.md#fn_value).

<a id="lays_down"></a>`lays_down`(G) if [`own_word`](#own_word)(G, something, something, something) and [`put`](js-concurrency.rofl.md#put)(something, something, G).

<a id="renewed"></a>`renewed`(P) if all of:
  - [`own_word`](#own_word)(something, something, P, something);
  - [`put`](js-concurrency.rofl.md#put)(something, P, F);
  - unless [`makes_it`](js-concurrency.rofl.md#makes_it)(F).

<a id="knows_word"></a>`knows_word`(M, P) either:

1. if [`brings_word`](#brings_word)(something, something, M, P, something) and [`seen`](js-concurrency.rofl.md#seen)(something, P, M);
2. if all of:
   - [`brings_word`](#brings_word)(something, something, M, P, something);
   - [`inside`](#inside)(M, H);
   - [`seen`](js-concurrency.rofl.md#seen)(something, P, H).

In the task:

`turn_race`(`word_of_older_ask`, C, C2, C2) if all of:
  - [`brings_word`](#brings_word)(C, G, M, P, something);
  - [`lays_down`](#lays_down)(G);
  - [`renewed`](#renewed)(P);
  - [`answer_up`](#answer_up)(M, H2);
  - [`answer_fn`](#answer_fn)(H2);
  - an invocation C2 [may run](js-answers.rofl.md#may_run) M;
  - unless [`knows_word`](#knows_word)(M, P).

> climbed from the function that takes the answer up to one a promise runs

In the late:

<a id="answer_up"></a>`answer_up`(M, N) either:

1. if [`brings_word`](#brings_word)(something, something, M, something, something) and N is M;
2. if all of:
   - [`answer_up`](#answer_up)(M, H);
   - an invocation C [may run](js-answers.rofl.md#may_run) H;
   - C [stands in the function](js-dataflow.rofl.md#home_of) N.

<a id="answer_fn"></a>`answer_fn`(H) either:

1. if [`answer_up`](#answer_up)(something, H) and [`later_fn`](#later_fn)(something, H);
2. if [`answer_up`](#answer_up)(something, H) and [`then_arg`](#then_arg)(H).

<a id="then_arg"></a>`then_arg`(H) if [`said`](#said)(C, something, "then") and an invocation C [is handed](js-dataflow.rofl.md#arg_node) at some index a node H.

> the one who waits is told it is done while a request of this function's own is under way, and, told, ends what the request runs on

<a id="ender_word"></a>`ender_word` includes "quit", "end", "close", "destroy", "disconnect".

<a id="ends_key"></a>`ends_key`(E, K, G) if all of:
  - [`said`](#said)(E, O, W);
  - [`ender_word`](#ender_word)(W);
  - [`member_key`](js-dataflow.rofl.md#member_key)(O, something, K);
  - a node E [stands in the function](js-dataflow.rofl.md#home_of) G.

<a id="told_call"></a>`told_call`(Y, F, FN) either:

1. if all of:
   - [`own_ask`](#own_ask)(something, something, F);
   - a node Y [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`callee`](js-jsx.rofl.md#callee)(Y, R) in the value;
   - F0 [uses](js-dataflow.rofl.md#param_use) FN at a node R;
   - [`inside`](#inside)(F0, F);
2. if all of:
   - [`own_ask`](#own_ask)(something, something, F);
   - a node Y [stands in the function](js-dataflow.rofl.md#home_of) F;
   - [`callee`](js-jsx.rofl.md#callee)(Y, R) in the value;
   - F [uses](js-dataflow.rofl.md#param_use) FN at a node R.

<a id="own_ask"></a>`own_ask`(C, K, F) if all of:
  - [`asks_on`](#asks_on)(C, K);
  - a node C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - unless [`takes_callback`](#takes_callback)(C);
  - unless C [may run](js-answers.rofl.md#may_run) some function.

<a id="asks_on"></a>`asks_on`(C, K) if all of:
  - [`ends_key`](#ends_key)(something, K, something);
  - [`member_key`](js-dataflow.rofl.md#member_key)(O, something, K);
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, O, W);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
  - [`discards`](#discards)(something, C);
  - unless [`ender_word`](#ender_word)(W).

<a id="takes_callback"></a>`takes_callback`(C) either:

1. if all of:
   - [`asks_on`](#asks_on)(C, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
   - G [is a function value](js-surface.rofl.md#fn_value);
2. if all of:
   - [`asks_on`](#asks_on)(C, something);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node G at some index;
   - some function [uses](js-dataflow.rofl.md#param_use) N at G;
   - [`cb_name`](#cb_name)(N).

<a id="cb_name"></a>`cb_name` includes "fn", "cb", "callback", "done", "next".

<a id="told_pair"></a>`told_pair`(C, Y, K, F) if all of:
  - [`own_ask`](#own_ask)(C, K, F);
  - [`told_call`](#told_call)(Y, F, something);
  - [`at`](#at)(C, something, LC);
  - [`at`](#at)(Y, something, LY);
  - LC < LY.

<a id="told_runs"></a>`told_runs`(Y, K, G) either:

1. if [`told_pair`](#told_pair)(something, Y, K, something) and an invocation Y [may run](js-answers.rofl.md#may_run) G;
2. if all of:
   - [`told_pair`](#told_pair)(something, Y, K, F);
   - [`told_call`](#told_call)(Y, F, FN);
   - [`param_node`](js-dataflow.rofl.md#param_node)(F0, J, FN, something);
   - [`told_within`](#told_within)(F0, F);
   - [`has_method`](js-walk-lists.rofl.md#has_method)(something, Kf, F0);
   - [the callee](js-callgraph.rofl.md#callee_of) of a call C is a node M;
   - [`member_key`](js-dataflow.rofl.md#member_key)(M, something, Kf);
   - C [is handed](js-dataflow.rofl.md#arg_node) at an index J G;
   - G [is a function value](js-surface.rofl.md#fn_value);
   - unless C [may run](js-answers.rofl.md#may_run) some function.

<a id="told_within"></a>`told_within`(F, N) either:

1. if [`told_pair`](#told_pair)(something, something, something, F) and N is F;
2. if all of:
   - [`told_pair`](#told_pair)(something, something, something, N);
   - [`inside`](#inside)(F, N);
   - F [is a function value](js-surface.rofl.md#fn_value).

`told_runs`(Y, K, G) if all of:
  - [`told_runs`](#told_runs)(Y, K, H);
  - [`ends_key`](#ends_key)(something, K, G);
  - a node X [stands in the function](js-dataflow.rofl.md#home_of) H;
  - X [may run](js-answers.rofl.md#may_run) G.

In the task:

`turn_race`(`told_too_soon`, C, Y, E) if all of:
  - [`told_pair`](#told_pair)(C, Y, K, something);
  - [`told_runs`](#told_runs)(Y, K, G);
  - [`ends_key`](#ends_key)(E, K, G).

> a thing shared by all callers set for the time of one's own work and set back behind the wait: two at once work under each other's setting

<a id="set_pair"></a>`set_pair` lists:

| arg 1 | arg 2 |
|---|---|
| "force" | "reset" |
| "set" | "reset" |
| "set" | "clear" |
| "enable" | "disable" |
| "start" | "stop" |
| "push" | "pop" |
| "lock" | "unlock" |

In the late:

<a id="command_to"></a>`command_to`(C, V, O, F) if all of:
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`literal`](#literal)(X, V);
  - [the callee](js-callgraph.rofl.md#callee_of) of C is a node M;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, T, something);
  - [`field_at`](js-concurrency.rofl.md#field_at)(T, O);
  - C [stands in the function](js-dataflow.rofl.md#home_of) F;
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(something, F, something).

<a id="set_back"></a>`set_back`(C1, C2, F) if all of:
  - [`command_to`](#command_to)(C2, V2, O, F);
  - [`command_to`](#command_to)(C1, V1, O, F);
  - V1 differs from V2;
  - [`set_pair`](#set_pair)(X, B);
  - [`undoes`](#undoes)(V1, V2, X, B).

<a id="undoes"></a>`undoes`(V1, V2, X, B) if all of:
  - [`command_to`](#command_to)(something, V1, O, F);
  - [`command_to`](#command_to)(something, V2, O, F);
  - V1 differs from V2;
  - [`set_pair`](#set_pair)(X, B);
  - N is the number of segments of V1 split by X;
  - N > 1;
  - N2 is the number of segments of V2 split by B;
  - N2 > 1;
  - P is the prefix of V1 before X;
  - P is the prefix of V2 before B;
  - Q is the segment 1 of V1 split by X;
  - Q is the segment 1 of V2 split by B.

In the task:

`turn_race`(`setting_shared`, C1, X, C2) if all of:
  - [`set_back`](#set_back)(C1, C2, F);
  - [`at`](#at)(C1, something, L1);
  - [`at`](#at)(C2, something, L2);
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(X, F, LA);
  - L1 < LA;
  - LA < L2;
  - unless [`waits_for_set`](#waits_for_set)(X, C1);
  - unless [`in_line`](#in_line)(F).

In the late:

<a id="waits_for_set"></a>`waits_for_set`(X, C1) if all of:
  - [`set_back`](#set_back)(C1, something, F);
  - [`waits_in`](js-concurrency.rofl.md#waits_in)(X, F, something);
  - [`inside`](#inside)(X, C1).

> one that is begun only when the one before is done is no two at once

<a id="in_line"></a>`in_line`(F) if all of:
  - [`set_back`](#set_back)(something, something, F);
  - [`fn_label`](js-surface.rofl.md#fn_label)(F, something);
  - [`has_method`](js-walk-lists.rofl.md#has_method)(CD, K, F);
  - [`put`](js-concurrency.rofl.md#put)(W, P, something);
  - [`assign`](#assign)(W, something, V);
  - [the callee](js-callgraph.rofl.md#callee_of) of a call V is a node M;
  - [`member_key`](js-dataflow.rofl.md#member_key)(M, O, "then");
  - [`field_at`](js-concurrency.rofl.md#field_at)(O, P);
  - [`member_key`](js-dataflow.rofl.md#member_key)(R, T, K);
  - [`self_name`](js-concurrency.rofl.md#self_name)(T, CD);
  - [`inside`](#inside)(V, R).

