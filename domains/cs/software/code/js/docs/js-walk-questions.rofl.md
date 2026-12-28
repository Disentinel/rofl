---
world: js-walk-questions
books: flow, value, walk
default: walk
---

# js-walk-questions

> js-walk-questions.rofl — THE OBJECT KEEPS THE JOB AS IT CAME, and each question is answered once: `rd(T, K)`, who reads K behind T. A part of the walk (js-walk.rofl says what a job is).

> THE OBJECT KEEPS THE JOB AS IT CAME. Of all that lies behind T it is asked one thing for each key K it has: who reads K
> there. That is one job, `rd(T, K)`, the same for every object T came to, and it is opened where a value ends.

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does)
- from js-concurrency, in the race: [guard](js-concurrency.rofl.md#guard)
- from js-controlflow, in the code: [guarded](js-controlflow.rofl.md#guarded)
- from js-dataflow, in the flow: [elem_at](js-dataflow.rofl.md#elem_at)
- from js-globals, in the flow: [es_instance](js-globals.rofl.md#es_instance)
- from js-guards, in the gate: [comes_in](js-guards.rofl.md#comes_in), [shut](js-guards.rofl.md#shut), [written](js-guards.rofl.md#written)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [new](js-jsx.rofl.md#new), [spread](js-jsx.rofl.md#spread)
- from js-libraries: [looked](js-libraries.rofl.md#looked), [obj_key](js-libraries.rofl.md#obj_key), [rd_t](js-libraries.rofl.md#rd_t)
- from js-named-calls: [all_at](js-named-calls.rofl.md#all_at), [at_obj](js-named-calls.rofl.md#at_obj), [born](js-named-calls.rofl.md#born), [class_k](js-named-calls.rofl.md#class_k), [full](js-named-calls.rofl.md#full), [goes_to_rd](js-named-calls.rofl.md#goes_to_rd), [has_k](js-named-calls.rofl.md#has_k), [holds](js-named-calls.rofl.md#holds), [inst](js-named-calls.rofl.md#inst), [jobs](js-named-calls.rofl.md#jobs), [param](js-named-calls.rofl.md#param), [rd_in](js-named-calls.rofl.md#rd_in)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [field](js-prototypes.rofl.md#field), [new_said](js-prototypes.rofl.md#new_said)
- from js-taint, in the main: [puts_in](js-taint.rofl.md#puts_in)
- from js-taint-checks, in the taint: [place](js-taint-checks.rofl.md#place)
- from js-text: [elof_at](js-text.rofl.md#elof_at), [is_fn](js-text.rofl.md#is_fn), [modm](js-text.rofl.md#modm)
- from js-walk: [door](js-walk.rofl.md#door), [host_class](js-walk.rofl.md#host_class), [host_door](js-walk.rofl.md#host_door), [kept_out](js-walk.rofl.md#kept_out), [let_in](js-walk.rofl.md#let_in), [no_list](js-walk.rofl.md#no_list), [of_a_kind](js-walk.rofl.md#of_a_kind), [past_guard](js-walk.rofl.md#past_guard)
- from js-walk-arms: [by_call](js-walk-arms.rofl.md#by_call), [no_call](js-walk-arms.rofl.md#no_call), [socket](js-walk-arms.rofl.md#socket)
- from js-walk-derived: [above_said](js-walk-derived.rofl.md#above_said)
- from js-walk-effects: [pkg](js-walk-effects.rofl.md#pkg)
- from js-walk-language: [kept](js-walk-language.rofl.md#kept), [of](js-walk-language.rofl.md#of)
- from js-walk-lists: [bag](js-walk-lists.rofl.md#bag), [read_open](js-walk-lists.rofl.md#read_open), [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-literals: [by_fn_kind](js-walk-literals.rofl.md#by_fn_kind), [in_literal](js-walk-literals.rofl.md#in_literal), [per_call](js-walk-literals.rofl.md#per_call)
- from js-walk-objects: [above](js-walk-objects.rofl.md#above), [brought](js-walk-objects.rofl.md#brought), [class_of](js-walk-objects.rofl.md#class_of), [keeper_fn](js-walk-objects.rofl.md#keeper_fn), [kept_fn](js-walk-objects.rofl.md#kept_fn), [met](js-walk-objects.rofl.md#met), [put_on](js-walk-objects.rofl.md#put_on)
- from js-walk-origins: [read_by](js-walk-origins.rofl.md#read_by)
- from js-walk-paths: [base_t](js-walk-paths.rofl.md#base_t), [not_at](js-walk-paths.rofl.md#not_at)
- from js-walk-rows: [k_apart](js-walk-rows.rofl.md#k_apart), [row_apart](js-walk-rows.rofl.md#row_apart), [row_key](js-walk-rows.rofl.md#row_key)
- from js-walk-sources: [at_door](js-walk-sources.rofl.md#at_door), [back_door](js-walk-sources.rofl.md#back_door)
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="mark"></a>`mark`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- Ro(T) is a door if [`ro_of`](#ro_of)(something, ro(T)).
- <a id="tok"></a>A job is a job of its own if it [waits on a key](js-libraries.rofl.md#rd_t).

A node meets a job T if all of:
  - it [is asked](js-bundles.rofl.md#does) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - [`born`](js-named-calls.rofl.md#born)(it);
  - unless it [is a function](js-text.rofl.md#is_fn).

`obj_key`(K) either:

1. if [`has_k`](js-named-calls.rofl.md#has_k)(something, K);
2. if [`class_k`](js-named-calls.rofl.md#class_k)(something, K).

<a id="leads"></a>A job T leads to the key K either:

1. if T [asks the key](#j_at) K and some job, and [`obj_key`](js-libraries.rofl.md#obj_key)(K);
2. if [`handed_to`](#handed_to)(T, U) and a job U [leads to the key](#leads) K.

> (a copy of a copy: what it is handed as, `ro(U)`, asks what U asks)

<a id="handed_to"></a>`handed_to`(T, U) either:

1. if all of:
   - a job T [holds the job](#j_full) U;
   - [`base_t`](js-walk-paths.rofl.md#base_t)(T);
   - [`base_t`](js-walk-paths.rofl.md#base_t)(U);
2. if a job T [holds the job](#j_full) ro(U) and [`base_t`](js-walk-paths.rofl.md#base_t)(T).

> the question asked by a job under a key; a copy asks it as the thing itself does

`asks_by` of T, K and R is read through its rules and never stored.

<a id="asks_by"></a>`asks_by`(T, K, rd(T, K)) if [`base_t`](js-walk-paths.rofl.md#base_t)(T) and a job T [leads to the key](#leads) K.

`asks_by`(ro(T), K, rd(T, K)) if [`ro_from`](#ro_from)(T) and a job T [leads to the key](#leads) K.

`puts_in`(T, K, V), in the walk either:

1. if [`j_put`](#j_put)(T, K, V);
2. if all of:
   - T [holds the job](#j_full) U;
   - [`base_t`](js-walk-paths.rofl.md#base_t)(T);
   - [`puts_in`](js-taint.rofl.md#puts_in)(U, K, V) in the walk.

> WHAT IS COPIED FROM IS ASKED WHAT THE COPY IS ASKED, whole, as the one job `ro(T)`: T, but what T writes stays on the copy

A node S is asked a job R either:

1. if all of:
   - [`written`](js-guards.rofl.md#written)(O, `copied`, S) in the walk;
   - a node O [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`ro_of`](#ro_of)(T, R);
2. if all of:
   - [`written`](js-guards.rofl.md#written)(O, `copied`, S) in the walk;
   - [`open_h`](#open_h)(O, T);
   - [`ro_of`](#ro_of)(T, R);
3. if all of:
   - [`put_on`](js-walk-objects.rofl.md#put_on)(O, `copied`, S);
   - [`at_job`](#at_job)(O, T);
   - [`ro_of`](#ro_of)(T, R).

<a id="at_job"></a>`at_job`(O, T) if an object O [asks of the object](js-named-calls.rofl.md#inst) T and T [holds work](js-named-calls.rofl.md#full).

<a id="ro_from"></a>`ro_from`(T) either:

1. if [`written`](js-guards.rofl.md#written)(O, `copied`, something) in the walk and a node O [meets](js-named-calls.rofl.md#at_obj) a job T;
2. if [`written`](js-guards.rofl.md#written)(O, `copied`, something) in the walk and [`open_h`](#open_h)(O, T);
3. if [`put_on`](js-walk-objects.rofl.md#put_on)(O, `copied`, something) and [`at_job`](#at_job)(O, T).

<a id="ro_of"></a>`ro_of`(T, ro(T)) if [`ro_from`](#ro_from)(T) and [`base_t`](js-walk-paths.rofl.md#base_t)(T).

`ro_of`(ro(T), ro(T)) if [`ro_from`](#ro_from)(ro(T)).

Ro(a job T) hands on T if [`ro_of`](#ro_of)(T, ro(T)) and [`base_t`](js-walk-paths.rofl.md#base_t)(T).

`base_t`(N) either:

1. if gd(U) [is a door](js-walk-lists.rofl.md#tok_b) and N is gd(U);
2. if gu(U) [is a door](js-walk-lists.rofl.md#tok_b) and N is gu(U);
3. if lo(F) [is a door](js-walk-lists.rofl.md#tok_b) and N is lo(F);
4. if fd(P) [is a door](js-walk-lists.rofl.md#tok_b) and N is fd(P);
5. if rt(F) [is a door](js-walk-lists.rofl.md#tok_b) and N is rt(F);
6. if as(F, I) [is a door](js-walk-lists.rofl.md#tok_b) and N is as(F, I);
7. if ea(J) [is a door](js-walk-lists.rofl.md#tok_b) and N is ea(J).

A job N waits on a key either:

1. if some node [is asked](js-bundles.rofl.md#does) at(K, rd(T, K)) and N is rd(T, K);
2. if some object [asks of the object](js-named-calls.rofl.md#inst) at(K, rd(T, K)) and N is rd(T, K);
3. if [`holds`](js-named-calls.rofl.md#holds)(something, at(K, rd(T, K))) and N is rd(T, K).

`plain_t`(R) if a job R [waits on a key](js-libraries.rofl.md#rd_t).

A job hands on it if it [waits on a key](js-libraries.rofl.md#rd_t).

> what stands behind it is read there only: a value on its way is given the question, not its list
> a function there is run, given back from, or handed on: only that is kept of all behind the question

<a id="jobs_in"></a>`jobs_in`(T, J) if [`looked`](js-libraries.rofl.md#looked)(T) and [`runs_in`](#runs_in)(T, J).

> (looked for through the jobs only from where a function came, `wants_run`)

<a id="wants_run"></a>`wants_run`(T) if [`looked`](js-libraries.rofl.md#looked)(T).

`wants_run`(R) if [`comes_in`](js-guards.rofl.md#comes_in)(R) in the walk.

`wants_run`(U) if [`in_job`](#in_job)(something, U).

`wants_run`(T) if a node E [opens](#open) a job T and E [is a function](js-text.rofl.md#is_fn).

`wants_run`(U) if all of:
  - [`wants_run`](#wants_run)(T);
  - [`j_tok`](#j_tok)(T, U);
  - unless [`shut`](js-guards.rofl.md#shut)(T) in the walk.

`wants_run`(U) if all of:
  - [`wants_run`](#wants_run)(R);
  - [`rd_un`](#rd_un)(R, U);
  - a job U [is a door](js-walk-lists.rofl.md#tok_b).

<a id="runs_in"></a>`runs_in`(R, N) either:

1. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, run(C)), and N is run(C);
2. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, run_on(O, C)), and N is run_on(O, C);
3. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, back(J)), and N is back(J);
4. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, hrun(M, I)), and N is hrun(M, I);
5. if [`wants_run`](#wants_run)(R), [`rd_un`](#rd_un)(R, U), and [`runs_in`](#runs_in)(U, N).

`jobs_in`(T, J) if [`looked`](js-libraries.rofl.md#looked)(T) and a job T [hands on](js-named-calls.rofl.md#jobs) a job J.

<a id="looked_for"></a>`looked_for`(T, R) if all of:
  - [`looked`](js-libraries.rofl.md#looked)(T);
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t).

`comes_in`(R), in the walk if [`looked_for`](#looked_for)(something, R).

`jobs_in`(T, J) if [`looked_for`](#looked_for)(T, R) and [`runs_in`](#runs_in)(R, J).

<a id="ends_at"></a>A node E ends at a job R either:

1. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`born`](js-named-calls.rofl.md#born)(E);
2. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`modm`](js-text.rofl.md#modm)(E, something, something);
3. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`pkg`](js-walk-effects.rofl.md#pkg)(E, something);
4. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`by_call`](js-walk-arms.rofl.md#by_call)(E, something, something).

> a parameter of a function kept in a field, or of the one that keeps it: there a run of the object's own body goes by the object

A node E ends at a job R either:

1. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`param`](js-named-calls.rofl.md#param)(E, F, something);
   - F [is kept](js-walk-objects.rofl.md#kept_fn);
2. if all of:
   - E [is asked](js-bundles.rofl.md#does) R;
   - R [waits on a key](js-libraries.rofl.md#rd_t);
   - [`param`](js-named-calls.rofl.md#param)(E, F, something);
   - [`keeper_fn`](js-walk-objects.rofl.md#keeper_fn)(F).

<a id="in_tok"></a>`in_tok`(T, R) if all of:
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job R;
  - T [is a door](js-walk-lists.rofl.md#tok_b);
  - R [waits on a key](js-libraries.rofl.md#rd_t).

`read_open`(R) either:

1. if some node [ends at](#ends_at) a job R;
2. if [`looked`](js-libraries.rofl.md#looked)(R) and a job R [waits on a key](js-libraries.rofl.md#rd_t);
3. if [`in_tok`](#in_tok)(something, R);
4. if [`inst_rd`](#inst_rd)(something, R).

<a id="inst_rd"></a>`inst_rd`(O, R) if an object O [asks of the object](js-named-calls.rofl.md#inst) R and R [waits on a key](js-libraries.rofl.md#rd_t).

`read_open`(R) either:

1. if [`comes_in`](js-guards.rofl.md#comes_in)(R) in the walk;
2. if [`at_this`](#at_this)(something, R).

<a id="stood"></a>`stood`(T, K) if [`read_open`](js-walk-lists.rofl.md#read_open)(rd(T, K)).

`step_k` of T, K and U is read through its rules and never stored.

<a id="step_k"></a>`step_k`(T, K, U) if all of:
  - [`handed_to`](#handed_to)(T, U);
  - a job U [leads to the key](#leads) K;
  - [`stood`](#stood)(T, K).

A job N hands on under its key J either:

1. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and X;
   - X [hands on](js-named-calls.rofl.md#jobs) J;
   - N is rd(T, K);
2. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and back(X);
   - N is rd(T, K);
   - J is back(X).

> which reads ask it: only where that is looked at

`read_by`(R) if [`looked`](js-libraries.rofl.md#looked)(R) and a job R [waits on a key](js-libraries.rofl.md#rd_t).

> (the steps are in goes_to_rd already)

`read_by`(rd(U, K)) if all of:
  - [`read_by`](js-walk-origins.rofl.md#read_by)(rd(T, K));
  - [`handed_to`](#handed_to)(T, U);
  - [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(rd(T, K), rd(U, K));
  - [`stood`](#stood)(T, K).

<a id="reader"></a>`reader`(E, N) either:

1. if all of:
   - [`read_by`](js-walk-origins.rofl.md#read_by)(rd(T, K));
   - a job T [asks the key](#j_at) K and to(N);
   - E is rd(T, K);
2. if all of:
   - [`reader`](#reader)(rd(U, K), N);
   - [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(rd(T, K), rd(U, K));
   - [`read_by`](js-walk-origins.rofl.md#read_by)(rd(T, K));
   - [`handed_to`](#handed_to)(T, U);
   - [`stood`](#stood)(T, K);
   - E is rd(T, K).

<a id="rd_at"></a>`rd_at`(R, K, J) if a job R [hands on under its key](js-named-calls.rofl.md#rd_in) at(K, J).

> A QUESTION THAT LEADS TO ANOTHER ONE HOLDS THE ANSWERS OF BOTH, so what is given it is given the answers, and never the other
> question to open again: in a ring of questions each would open all the others
> (and a job that holds another whole asks what that one is asked: one step, so that a ring of jobs keeps its list once)

`goes_to_rd`(N, E) either:

1. if [`step_k`](#step_k)(T, K, U), N is rd(T, K), and E is rd(U, K);
2. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and E;
   - E [waits on a key](js-libraries.rofl.md#rd_t);
   - N is rd(T, K);
3. if all of:
   - [`stood`](#stood)(T, K);
   - a job T [asks the key](#j_at) K and X;
   - [`hands_rd`](#hands_rd)(X, E);
   - N is rd(T, K).

> (what is not opened where the job is told: `tok_b` has the answers already)

<a id="hands_rd"></a>`hands_rd`(N, U) either:

1. if all of:
   - to(A) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is to(A);
2. if all of:
   - rs(A) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is rs(A);
3. if all of:
   - fr(A) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is fr(A);
4. if all of:
   - fm(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is fm(A, B);
5. if all of:
   - ks(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is ks(A, B);
6. if all of:
   - ob(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is ob(A, B);
7. if all of:
   - par(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is par(A, B);
8. if all of:
   - cp(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is cp(A, B);
9. if all of:
   - dp(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is dp(A, B);
10. if all of:
   - th(A, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is th(A, B);
11. if all of:
   - me(A, B, C) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is me(A, B, C);
12. if all of:
   - kt(A, B, C) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - N is kt(A, B, C);
13. if all of:
   - as(X, B) [hands on](js-named-calls.rofl.md#jobs) a job U;
   - U [waits on a key](js-libraries.rofl.md#rd_t);
   - X [is kept](js-walk-objects.rofl.md#kept_fn);
   - N is as(X, B).

`read_open`(U) if [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(something, U).

`rd_at`(R, K, J) if [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(R, U) and [`rd_at`](#rd_at)(U, K, J).

<a id="rd_un"></a>`rd_un`(R, J) if [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(R, U) and [`rd_un`](#rd_un)(U, J).

`not_at`(N) either:

1. if some job [hands on](js-named-calls.rofl.md#jobs) to(A) and N is to(A);
2. if some job [hands on](js-named-calls.rofl.md#jobs) rs(A) and N is rs(A);
3. if some job [hands on](js-named-calls.rofl.md#jobs) fr(A) and N is fr(A);
4. if some job [hands on](js-named-calls.rofl.md#jobs) fm(A, B) and N is fm(A, B);
5. if some job [hands on](js-named-calls.rofl.md#jobs) ks(A, B) and N is ks(A, B);
6. if some job [hands on](js-named-calls.rofl.md#jobs) ob(A, B) and N is ob(A, B);
7. if some job [hands on](js-named-calls.rofl.md#jobs) par(A, B) and N is par(A, B);
8. if some job [hands on](js-named-calls.rofl.md#jobs) cp(A, B) and N is cp(A, B);
9. if some job [hands on](js-named-calls.rofl.md#jobs) dp(A, B) and N is dp(A, B);
10. if some job [hands on](js-named-calls.rofl.md#jobs) me(A, B, C) and N is me(A, B, C);
11. if some job [hands on](js-named-calls.rofl.md#jobs) kw(A) and N is kw(A);
12. if some job [hands on](js-named-calls.rofl.md#jobs) th(A, B) and N is th(A, B);
13. if some job [hands on](js-named-calls.rofl.md#jobs) as(A, B) and N is as(A, B);
14. if some job [hands on](js-named-calls.rofl.md#jobs) rt(A) and N is rt(A);
15. if some job [hands on](js-named-calls.rofl.md#jobs) fd(A) and N is fd(A);
16. if some job [hands on](js-named-calls.rofl.md#jobs) run(A) and N is run(A);
17. if some job [hands on](js-named-calls.rofl.md#jobs) run_on(A, B) and N is run_on(A, B);
18. if some job [hands on](js-named-calls.rofl.md#jobs) back(A) and N is back(A);
19. if some job [hands on](js-named-calls.rofl.md#jobs) hrun(A, B) and N is hrun(A, B);
20. if some job [hands on](js-named-calls.rofl.md#jobs) put(A, B) and N is put(A, B);
21. if some job [hands on](js-named-calls.rofl.md#jobs) own(A, B) and N is own(A, B);
22. if some job [hands on](js-named-calls.rofl.md#jobs) gd(A) and N is gd(A);
23. if some job [hands on](js-named-calls.rofl.md#jobs) gu(A) and N is gu(A);
24. if some job [hands on](js-named-calls.rofl.md#jobs) what(A) and N is what(A);
25. if some job [hands on](js-named-calls.rofl.md#jobs) wait(A) and N is wait(A);
26. if some job [hands on](js-named-calls.rofl.md#jobs) els(A) and N is els(A);
27. if some job [hands on](js-named-calls.rofl.md#jobs) ea(A) and N is ea(A);
28. if some job [hands on](js-named-calls.rofl.md#jobs) said(A) and N is said(A);
29. if some job [hands on](js-named-calls.rofl.md#jobs) by(A) and N is by(A);
30. if some job [hands on](js-named-calls.rofl.md#jobs) swap(A) and N is swap(A);
31. if some job [hands on](js-named-calls.rofl.md#jobs) kept(A, B, C) and N is kept(A, B, C);
32. if some job [hands on](js-named-calls.rofl.md#jobs) kt(A, B, C) and N is kt(A, B, C);
33. if some job [asks the key](#j_at) some key and back(X), and N is back(X).

`rd_un`(R, J) if a job R [hands on under its key](js-named-calls.rofl.md#rd_in) J and [`not_at`](js-walk-paths.rofl.md#not_at)(J).

A node

- is asked a job J if it [ends at](#ends_at) a job R and [`rd_un`](#rd_un)(R, J).
- is asked at(K, J) if all of:
  - it [ends at](#ends_at) a job R;
  - [`rd_at`](#rd_at)(R, K, J);
  - [`has_k`](js-named-calls.rofl.md#has_k)(it, K).
- is asked at(K, J) if [`all_at`](js-named-calls.rofl.md#all_at)(it, R) and [`rd_at`](#rd_at)(R, K, J).

`all_at`(E, R) either:

1. if a node E [ends at](#ends_at) a job R and [`pkg`](js-walk-effects.rofl.md#pkg)(E, something);
2. if a node E [ends at](#ends_at) a job R and [`by_call`](js-walk-arms.rofl.md#by_call)(E, something, something);
3. if a node E [ends at](#ends_at) a job R and [`param`](js-named-calls.rofl.md#param)(E, something, something);
4. if a node E [ends at](#ends_at) a job R and E [is a function](js-text.rofl.md#is_fn).

A job

- hands on a job J if [`in_tok`](#in_tok)(it, R) and [`rd_un`](#rd_un)(R, J).
- hands on at(K, J) if [`in_tok`](#in_tok)(it, R) and [`rd_at`](#rd_at)(R, K, J).

An object

- asks of the object J if [`inst_rd`](#inst_rd)(it, R) and [`rd_un`](#rd_un)(R, J).
- asks of the object at(K, J) if all of:
  - [`inst_rd`](#inst_rd)(it, R);
  - [`rd_at`](#rd_at)(R, K, J);
  - it [is made of](js-walk-objects.rofl.md#class_of) a class CD;
  - [`class_k`](js-named-calls.rofl.md#class_k)(CD, K).

Any(CD) asks of the object at(K, J) if [`inst_rd`](#inst_rd)(any(CD), R), [`rd_at`](#rd_at)(R, K, J), and [`below_k`](#below_k)(CD, K).

<a id="at_this"></a>`at_this`(X, R) if all of:
  - [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, something);
  - a node X [is asked](js-bundles.rofl.md#does) a job R;
  - R [waits on a key](js-libraries.rofl.md#rd_t).

<a id="of_this"></a>`of_this`(X, J) if [`at_this`](#at_this)(X, R) and [`rd_un`](#rd_un)(R, J).

`of_this`(X, at(K, J)) if [`at_this`](#at_this)(X, R) and [`rd_at`](#rd_at)(R, K, J).

`holds`(O, J) if [`of_this`](#of_this)(X, J) and [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`asks_by`](#asks_by)(T, K, R);
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, K);
   - N is at(K, R);
   - unless [`k_apart`](js-walk-rows.rofl.md#k_apart)(E, K);
2. if all of:
   - [`row_key`](js-walk-rows.rofl.md#row_key)(something, E, K);
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, K);
   - [`asks_by`](#asks_by)(T, K, R);
   - N is at(K, R);
   - unless [`per_call`](js-walk-literals.rofl.md#per_call)(E, K);
   - unless [`row_apart`](js-walk-rows.rofl.md#row_apart)(E, K, T);
3. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`puts_in`](js-taint.rofl.md#puts_in)(T, K, V) in the walk;
   - N is put(K, V).

<a id="open"></a>A node opens a job U if all of:
  - it [opens](#open) a job T;
  - T [holds the job](#j_full) U;
  - unless it [is a function](js-text.rofl.md#is_fn).

> through a door: what was made by `new` by its class, a literal and a list only where the test says "not of the class"

A node E opens a job N either:

1. if all of:
   - E [opens](#open) a job T;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - E neither [is a function](js-text.rofl.md#is_fn) nor [calls what is at](js-jsx.rofl.md#callee) some node;
2. if all of:
   - E [opens](#open) a job T;
   - T [holds the door](#doors_in) U;
   - [`host_door`](js-walk.rofl.md#host_door)(U);
   - N is gu(U);
   - unless E [is a function](js-text.rofl.md#is_fn).

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`of_host_class`](#of_host_class)(E);
   - T [holds the door](#doors_in) U;
   - [`host_door`](js-walk.rofl.md#host_door)(U);
   - N is gu(U);
2. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - E [makes an object of](js-jsx.rofl.md#new) a class CD;
   - T [holds the door](#doors_in) U;
   - [`let_in`](js-walk.rofl.md#let_in)(CD, U);
   - N is gu(U);
3. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - E [makes an object of](js-jsx.rofl.md#new) a class CD;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - unless [`kept_out`](js-walk.rofl.md#kept_out)(CD, U);
4. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - E neither [is a function](js-text.rofl.md#is_fn) nor [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless [`no_list`](js-walk.rofl.md#no_list)(U);
5. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - E neither [is a function](js-text.rofl.md#is_fn) nor [calls what is at](js-jsx.rofl.md#callee) some node;
   - unless [`new_said`](js-prototypes.rofl.md#new_said)(E);
   - unless [`array`](#array)(E);
6. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - E [is a function](js-text.rofl.md#is_fn);
   - T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - N is gu(U);
   - unless [`no_call`](js-walk-arms.rofl.md#no_call)(U);
7. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`array`](#array)(E);
   - T [holds the door](#doors_in) U;
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, `list`) in the walk;
   - N is gu(U).

<a id="of_host_class"></a>`of_host_class`(E) either:

1. if E [is an instance](js-globals.rofl.md#es_instance) of some name from some release;
2. if E [makes an object of](js-jsx.rofl.md#new) a class CD and [`host_class`](js-walk.rofl.md#host_class)(CD).

<a id="plain_door"></a>`plain_door`(U) if [`guarded`](js-controlflow.rofl.md#guarded)(U) in the walk, unless [`of_a_kind`](js-walk.rofl.md#of_a_kind)(U).

<a id="doors_in"></a>A job N holds the door U either:

1. if [`past_guard`](js-walk.rofl.md#past_guard)(U, gd(U)) and N is gd(U);
2. if N [holds the job](#j_full) V and V [holds the door](#doors_in) U.

`shut`(N), in the walk either:

1. if [`of_a_kind`](js-walk.rofl.md#of_a_kind)(U) and N is gd(U);
2. if [`by_fn_kind`](js-walk-literals.rofl.md#by_fn_kind)(U) and N is gd(U).

A node is asked gu(a node U) if all of:
  - [`fn_came`](#fn_came)(it, T);
  - a job T [holds the door](#doors_in) U;
  - [`lets_fn`](#lets_fn)(it, U).

<a id="fn_came"></a>`fn_came`(F, T) if all of:
  - a node F [is asked](js-bundles.rofl.md#does) a job T;
  - F [is a function](js-text.rofl.md#is_fn);
  - T [is a job of its own](#tok).

<a id="lets_fn"></a>`lets_fn`(F, U) if [`by_kind`](#by_kind)(U, How) and [`of_fn_kind`](#of_fn_kind)(F, How).

<a id="by_kind"></a>`by_kind`(U, How) either:

1. if [`guard`](js-concurrency.rofl.md#guard)(U, How, `async_fn`) in the walk;
2. if [`back_door`](js-walk-sources.rofl.md#back_door)(something, bk(C, How), C, How) and U is bk(C, How).

<a id="of_fn_kind"></a>`of_fn_kind`(F, N) either:

1. if all of:
   - F [is a function](js-text.rofl.md#is_fn);
   - [`mark`](#mark)(F, `async`);
   - N is `truthy`;
   - unless [`mark`](#mark)(F, `generator`);
2. if F [is a function](js-text.rofl.md#is_fn) and N is `falsy`, unless [`mark`](#mark)(F, `async`);
3. if [`mark`](#mark)(F, `async`), [`mark`](#mark)(F, `generator`), and N is `falsy`.

> a job that holds nothing to do with a thing is not opened

A job T holds work either:

1. if T [asks the key](#j_at) some key and some job;
2. if [`j_put`](#j_put)(T, something, something);
3. if [`j_run`](#j_run)(T, something);
4. if [`j_run_on`](#j_run_on)(T, something, something);
5. if [`j_own`](#j_own)(T, something).

<a id="j_own"></a>`j_own`(T, own(O, S)) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) own(O, S).

<a id="owns_in"></a>`owns_in`(T, J) either:

1. if [`j_own`](#j_own)(T, J);
2. if T [holds the job](#j_full) U and [`owns_in`](#owns_in)(U, J).

A node is asked a job J if all of:
  - it [is asked](js-bundles.rofl.md#does) a job T;
  - [`born`](js-named-calls.rofl.md#born)(it);
  - [`owns_in`](#owns_in)(T, J).

A job T holds work either:

1. if [`j_back`](#j_back)(T, something);
2. if [`j_hrun`](#j_hrun)(T, something, something);
3. if [`j_tok`](#j_tok)(T, U) and a job U [holds work](js-named-calls.rofl.md#full).

<a id="j_full"></a>A job holds the job U if all of:
  - [`j_tok`](#j_tok)(it, U);
  - U [holds work](js-named-calls.rofl.md#full);
  - unless [`door`](js-walk.rofl.md#door)(it, something, something).

<a id="j_lit"></a>`j_lit`(T, U) either:

1. if a job T [holds the job](#j_full) U;
2. if all of:
   - [`door`](js-walk.rofl.md#door)(T, U, X);
   - a job U [holds work](js-named-calls.rofl.md#full);
   - unless [`of_a_kind`](js-walk.rofl.md#of_a_kind)(X).

<a id="j_fn"></a>`j_fn`(T, U) if [`j_tok`](#j_tok)(T, U) and [`fn_tok`](#fn_tok)(U).

> a function is only run or given back from: few jobs hold that

A node opens a job T if all of:
  - it [is asked](js-bundles.rofl.md#does) T;
  - [`fn_tok`](#fn_tok)(T);
  - it [is a function](js-text.rofl.md#is_fn).

<a id="fn_tok"></a>`fn_tok`(T) either:

1. if [`j_back`](#j_back)(T, something);
2. if [`j_hrun`](#j_hrun)(T, something, something);
3. if [`j_run`](#j_run)(T, something);
4. if [`at_door`](js-walk-sources.rofl.md#at_door)(T, U, something) and [`fn_tok`](#fn_tok)(gu(U));
5. if [`j_run_on`](#j_run_on)(T, something, something);
6. if all of:
   - [`j_tok`](#j_tok)(T, U);
   - [`fn_tok`](#fn_tok)(U);
   - unless [`shut`](js-guards.rofl.md#shut)(T) in the walk.

A node E is asked a job N either:

1. if E [opens](#open) a job T, [`j_run`](#j_run)(T, C), and N is run(C);
2. if all of:
   - E [opens](#open) a job T;
   - E [is a function](js-text.rofl.md#is_fn);
   - [`runs_in`](#runs_in)(T, N);
3. if E [opens](#open) a job T, [`j_run_on`](#j_run_on)(T, O, C), and N is run_on(O, C);
4. if E [opens](#open) a job T, [`j_back`](#j_back)(T, J), and N is back(J);
5. if E [opens](#open) a job T, [`j_hrun`](#j_hrun)(T, M, I), and N is hrun(M, I).

> `{ ...meta, k: v }`: meta is given the job as it came, not every job inside it, or each such function would hold a copy of all

A node X is asked a job T either:

1. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) T;
   - T [holds work](js-named-calls.rofl.md#full);
   - [`spread`](js-jsx.rofl.md#spread)(E, X);
2. if all of:
   - a node E [is asked](js-bundles.rofl.md#does) T;
   - T [waits on a key](js-libraries.rofl.md#rd_t);
   - [`spread`](js-jsx.rofl.md#spread)(E, X).

`has_k`(E, K) either:

1. if [`has`](js-jsx.rofl.md#has)(E, K, something);
2. if [`modm`](js-text.rofl.md#modm)(E, K, something);
3. if [`elem`](js-jsx.rofl.md#elem)(E, something) and K is `each`;
4. if [`bag`](js-walk-lists.rofl.md#bag)(E) and K is `each`.

> what lies in it at no place said may be the one at any place
> (asked of the job, not kept with each list)

A node E is asked a job N either:

1. if all of:
   - E [meets](js-named-calls.rofl.md#at_obj) a job T;
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, `each`);
   - [`asks_by`](#asks_by)(T, nth(K), R);
   - N is at(nth(K), R);
2. if all of:
   - E [ends at](#ends_at) a job R;
   - [`rd_at`](#rd_at)(R, nth(K), J);
   - [`has_k`](js-named-calls.rofl.md#has_k)(E, `each`);
   - N is at(nth(K), J).

`holds`(O, at(nth(K), R)) if all of:
  - [`open_h`](#open_h)(O, T);
  - [`has_k`](js-named-calls.rofl.md#has_k)(O, `each`);
  - [`asks_by`](#asks_by)(T, nth(K), R).

`obj_key`(nth(K)) if [`elof_at`](js-text.rofl.md#elof_at)(something, K).

`has_k`(E, N) either:

1. if [`elem_at`](js-dataflow.rofl.md#elem_at)(E, K, something) in the walk and N is nth(K);
2. if E [is asked](js-bundles.rofl.md#does) put(N, something);
3. if E [makes an object of](js-jsx.rofl.md#new) a class CD and [`class_k`](js-named-calls.rofl.md#class_k)(CD, N);
4. if E [stands as a class](js-prototypes.rofl.md#cls) and [`class_k`](js-named-calls.rofl.md#class_k)(E, N).

`class_k`(CD, K) either:

1. if a class CD [stands on](js-walk-objects.rofl.md#above) a class X, and X [holds for its objects](js-prototypes.rofl.md#field) K and some node;
2. if a class CD [stands on](js-walk-objects.rofl.md#above) a class X and [`place`](js-taint-checks.rofl.md#place)(X, K) in the walk;
3. if [`put_on`](js-walk-objects.rofl.md#put_on)(O, K, something) and an object O [is made of](js-walk-objects.rofl.md#class_of) a class CD.

<a id="below_k"></a>`below_k`(CD, K) if a class B [stands on](js-walk-objects.rofl.md#above) a class CD and [`class_k`](js-named-calls.rofl.md#class_k)(B, K).

> which keys, the class says: every object of it is asked the same of the same job

<a id="class_at"></a>`class_at`(CD, T) if all of:
  - an object O [asks of the object](js-named-calls.rofl.md#inst) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - O [is made of](js-walk-objects.rofl.md#class_of) a class CD.

<a id="class_asks"></a>`class_asks`(CD, T, K, R) if all of:
  - [`class_at`](#class_at)(CD, T);
  - [`class_k`](js-named-calls.rofl.md#class_k)(CD, K);
  - [`asks_by`](#asks_by)(T, K, R).

An object asks of the object at(K, R) if all of:
  - it [asks of the object](js-named-calls.rofl.md#inst) T;
  - it [is made of](js-walk-objects.rofl.md#class_of) a class CD;
  - [`class_asks`](#class_asks)(CD, T, K, R).

<a id="any_asks"></a>`any_asks`(CD, K, R) if all of:
  - any(CD) [asks of the object](js-named-calls.rofl.md#inst) T;
  - T [holds work](js-named-calls.rofl.md#full);
  - [`below_k`](#below_k)(CD, K);
  - [`asks_by`](#asks_by)(T, K, R).

An object N asks of the object E either:

1. if [`any_asks`](#any_asks)(CD, K, R), N is any(CD), and E is at(K, R);
2. if all of:
   - N [asks of the object](js-named-calls.rofl.md#inst) T;
   - T [holds work](js-named-calls.rofl.md#full);
   - [`puts_in`](js-taint.rofl.md#puts_in)(T, K, V) in the walk;
   - E is put(K, V).

<a id="open_h"></a>`open_h`(O, T) either:

1. if all of:
   - a node O [is asked](js-bundles.rofl.md#does) a job T;
   - T [holds work](js-named-calls.rofl.md#full);
   - [`modm`](js-text.rofl.md#modm)(O, something, something);
2. if [`lit_full`](#lit_full)(O, T).

<a id="lit_full"></a>`lit_full`(O, T) if all of:
  - [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O);
  - a node X [is asked](js-bundles.rofl.md#does) a job T;
  - T [holds work](js-named-calls.rofl.md#full).

`open_h`(O, T) if all of:
  - [`of_this`](#of_this)(X, T);
  - a job T [holds work](js-named-calls.rofl.md#full);
  - [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O).

`holds`(O, at(K, R)) if all of:
  - [`open_h`](#open_h)(O, T);
  - [`has_k`](js-named-calls.rofl.md#has_k)(O, K);
  - [`asks_by`](#asks_by)(T, K, R).

> which doors, the class says too

<a id="class_door"></a>`class_door`(CD, T, U) either:

1. if all of:
   - [`class_at`](#class_at)(CD, T);
   - a job T [holds the door](#doors_in) U;
   - [`let_in`](js-walk.rofl.md#let_in)(CD, U);
2. if all of:
   - [`class_at`](#class_at)(CD, T);
   - [`host_class`](js-walk.rofl.md#host_class)(CD);
   - a job T [holds the door](#doors_in) U;
   - [`host_door`](js-walk.rofl.md#host_door)(U);
3. if all of:
   - [`class_at`](#class_at)(CD, T);
   - a job T [holds the door](#doors_in) U;
   - [`plain_door`](#plain_door)(U);
   - unless [`kept_out`](js-walk.rofl.md#kept_out)(CD, U).

An object O asks of the object N either:

1. if all of:
   - O [asks of the object](js-named-calls.rofl.md#inst) T;
   - O [is made of](js-walk-objects.rofl.md#class_of) a class CD;
   - [`class_door`](#class_door)(CD, T, U);
   - N is gu(U);
2. if all of:
   - any(a class CD) [asks of the object](js-named-calls.rofl.md#inst) T;
   - T [holds the door](#doors_in) U;
   - [`guard`](js-concurrency.rofl.md#guard)(U, `truthy`, X) in the walk;
   - a class X [is said to stand on](js-walk-derived.rofl.md#above_said) CD;
   - O is any(CD);
   - N is gu(U).

`open_h`(O, gu(U)) if all of:
  - [`open_h`](#open_h)(O, T);
  - a job T [holds the door](#doors_in) U;
  - [`plain_door`](#plain_door)(U).

A node is asked a job T if all of:
  - [`in_literal`](js-walk-literals.rofl.md#in_literal)(X, O);
  - a node X [is asked](js-bundles.rofl.md#does) T;
  - T [is a job of its own](#tok);
  - [`spread`](js-jsx.rofl.md#spread)(O, it).

`holds`(O, put(K, V)) if [`open_h`](#open_h)(O, T) and [`puts_in`](js-taint.rofl.md#puts_in)(T, K, V) in the walk.

`passes`(F, I, T), in the walk if all of:
  - F [is asked of its argument](js-walk-arms.rofl.md#socket) at an index I a job T;
  - T [is a door](js-walk-lists.rofl.md#tok_b);
  - F [is kept](js-walk-objects.rofl.md#kept_fn).

<a id="in_job"></a>`in_job`(T, U) if all of:
  - [`looked`](js-libraries.rofl.md#looked)(T);
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job U;
  - U [is a door](js-walk-lists.rofl.md#tok_b).

`jobs_in`(T, J) if [`in_job`](#in_job)(T, U) and [`runs_in`](#runs_in)(U, J).

`runs_in`(T, N) either:

1. if [`wants_run`](#wants_run)(T), [`j_run`](#j_run)(T, C), and N is run(C);
2. if [`wants_run`](#wants_run)(T), [`j_run_on`](#j_run_on)(T, O, C), and N is run_on(O, C);
3. if [`wants_run`](#wants_run)(T), [`j_back`](#j_back)(T, J), and N is back(J);
4. if [`wants_run`](#wants_run)(T), [`j_hrun`](#j_hrun)(T, M, I), and N is hrun(M, I);
5. if all of:
   - [`wants_run`](#wants_run)(T);
   - [`j_tok`](#j_tok)(T, U);
   - [`runs_in`](#runs_in)(U, N);
   - unless [`shut`](js-guards.rofl.md#shut)(T) in the walk.

> a door by the kind of a function goes along as it is: each function that comes to it goes in or not

`runs_in`(T, gd(U)) if all of:
  - [`wants_run`](#wants_run)(T);
  - [`j_tok`](#j_tok)(T, gd(U));
  - [`by_kind`](#by_kind)(U, something).

`looked`(T) either:

1. if [`met`](js-walk-objects.rofl.md#met)(something, T);
2. if all of:
   - some object [is asked of the object](js-walk-language.rofl.md#of) key(a class X, a key K) and T;
   - X [keeps](js-walk-language.rofl.md#kept) K and F;
   - F [is kept](js-walk-objects.rofl.md#kept_fn);
3. if [`brought`](js-walk-objects.rofl.md#brought)(something, something, something, T).

> a job inside a job, by its kind and key

<a id="j_at"></a>A job asks the key K and J if it [is a door](js-walk-lists.rofl.md#tok_b) and it [hands on](js-named-calls.rofl.md#jobs) at(K, J).

<a id="j_run"></a>`j_run`(T, C) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) run(C).

<a id="j_run_on"></a>`j_run_on`(T, O, C) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) run_on(O, C).

<a id="j_back"></a>`j_back`(T, J) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) back(J).

<a id="j_hrun"></a>`j_hrun`(T, M, I) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) hrun(M, I).

<a id="j_put"></a>`j_put`(T, K, V) if a job T [is a door](js-walk-lists.rofl.md#tok_b) and T [hands on](js-named-calls.rofl.md#jobs) put(K, V).

<a id="j_tok"></a>`j_tok`(T, U) if all of:
  - a job T [hands on](js-named-calls.rofl.md#jobs) a job U;
  - U [is a door](js-walk-lists.rofl.md#tok_b);
  - T [is a door](js-walk-lists.rofl.md#tok_b).

