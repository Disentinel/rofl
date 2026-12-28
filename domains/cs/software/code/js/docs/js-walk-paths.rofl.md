---
world: js-walk-paths
books: code, flow, tree, value, walk
default: walk
---

# js-walk-paths

> js-walk-paths.rofl — A TREE READ AND WRITTEN BY A PATH, `getValue("editor.font.size")`, for the walk of values: what is
> asked of one path meets only what was put under it, above it or below it, and what was put under a path nobody can read.
>   path_get[walk](F, I)        F gives back what stands in a tree under the path in its parameter I
>   path_put[walk](F, I, J)     F puts its parameter J into a tree under the path in its parameter I
>   by_p(K, P)                    the job: what the reads of the path K ask of that which stands at P
>   in_p(K, F, J)                 the job: what F asks of its parameter J, at a call that puts it under the path K

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [literal_obj](js-bundles.rofl.md#literal_obj), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [resolves](js-callgraph.rofl.md#resolves), [runs](js-callgraph.rofl.md#runs)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [sees_binder](js-dataflow.rofl.md#sees_binder)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [plain_assign](js-dataflow.rofl.md#plain_assign), [returns](js-dataflow.rofl.md#returns)
- from js-jsx: [result](js-jsx.rofl.md#result)
- from js-named-calls: [asker](js-named-calls.rofl.md#asker), [jobs](js-named-calls.rofl.md#jobs), [part_read](js-named-calls.rofl.md#part_read)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of)
- from js-surface, in the flow: [fn_value](js-surface.rofl.md#fn_value)
- from js-text: [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of)
- from js-walk-arms: [handed_by](js-walk-arms.rofl.md#handed_by)
- from js-walk-closures: [hangs](js-walk-closures.rofl.md#hangs)
- from js-walk-lists: [tok_b](js-walk-lists.rofl.md#tok_b)
- from js-walk-literals: [ret_lit](js-walk-literals.rofl.md#ret_lit)
- from js-walk-objects: [goes_down](js-walk-objects.rofl.md#goes_down), [kept_fn](js-walk-objects.rofl.md#kept_fn)
- from js-walk-questions: [leads](js-walk-questions.rofl.md#leads), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [inner](js-walk-sources.rofl.md#inner)
- from outside these files, in the tree:
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- A key S is asked for if [`limb`](#limb)(something, S, something).

<a id="cut_by_dots"></a>`cut_by_dots`(F, I) if all of:
  - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node X "split";
  - C [passes](js-dataflow.rofl.md#arg_at) a node Y at 0;
  - Y [holds the literal](js-dataflow.rofl.md#lit_of) ".";
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk.

> `current = current[component]`: the way down

<a id="step_down"></a>`step_down`(N) if all of:
  - [`steps_of`](#steps_of)(N, O);
  - a node O [sees](js-dataflow.rofl.md#sees_binder) D;
  - [`assign`](#assign)(something, T, N);
  - a node T [sees](js-dataflow.rofl.md#sees_binder) D.

<a id="steps_of"></a>`steps_of`(N, O) if [`part_read`](js-named-calls.rofl.md#part_read)(N, O).

`steps_of`(N, X) if [`steps_of`](#steps_of)(N, O) and a node O [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="path_get"></a>`path_get`(F, I) if all of:
  - [`cut_by_dots`](#cut_by_dots)(F, I);
  - [`inside`](#inside)(F, N);
  - [`step_down`](#step_down)(N);
  - F [gives back](js-text.rofl.md#ret) some node.

<a id="path_put"></a>`path_put`(F, I, J) if all of:
  - [`cut_by_dots`](#cut_by_dots)(F, I);
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, J) in the walk;
  - [`assign`](#assign)(X, L, V);
  - X [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node.

> a function that hands its path on, `getValue(k) { return this.model.getValue(k) }`: whose method it is, is read by its name.
> One named so that keeps no tree loses nothing: `of_p(K)` is opened there as any job is

`path_get`(F, I) either:

1. if all of:
   - [`gets_as`](#gets_as)(W, J);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key W;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - [`ret_lit`](js-walk-literals.rofl.md#ret_lit)(F, C);
2. if all of:
   - [`path_get`](#path_get)(G, J);
   - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - [`ret_lit`](js-walk-literals.rofl.md#ret_lit)(F, C).

`path_put`(F, I, J) either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key W;
   - [`puts_as`](#puts_as)(W, K, M);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index K;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index M;
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, J) in the walk;
2. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) G;
   - [`path_put`](#path_put)(G, K, M);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index K;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
   - C [passes](js-dataflow.rofl.md#arg_at) a node V at an index M;
   - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, J) in the walk.

<a id="gets_as"></a>`gets_as`(W, I) if [`get_by`](#get_by)(W, something, I).

<a id="puts_as"></a>`puts_as`(W, I, J) if [`put_by`](#put_by)(W, something, I, J).

<a id="get_by"></a>`get_by`(W, F, I) if [`path_get`](#path_get)(F, I) and [`named_so`](#named_so)(F, W).

<a id="put_by"></a>`put_by`(W, F, I, J) if [`path_put`](#path_put)(F, I, J) and [`named_so`](#named_so)(F, W).

<a id="named_so"></a>`named_so`(F, W) if some class [has the open method](js-dataflow.rofl.md#class_method) F and F [spells](js-structure.rofl.md#key_name) W.

> the call C of the getter F reads the path K; the argument A is put under the path K by F, at its parameter J

<a id="path_at"></a>`path_at`(C, F, K) either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key W;
   - [`get_by`](#get_by)(W, F, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - X [holds the literal](js-dataflow.rofl.md#lit_of) K;
   - `string` is type_of(K);
2. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`path_get`](#path_get)(F, I);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - X [holds the literal](js-dataflow.rofl.md#lit_of) K;
   - `string` is type_of(K).

<a id="by_path"></a>`by_path`(C) if [`path_at`](#path_at)(C, something, something).

<a id="path_val"></a>`path_val`(X, F, J, K) either:

1. if all of:
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of some node a key W;
   - [`put_by`](#put_by)(W, F, I, J);
   - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index I;
   - B [holds the literal](js-dataflow.rofl.md#lit_of) K;
   - `string` is type_of(K);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J;
2. if all of:
   - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
   - [`path_put`](#path_put)(F, I, J);
   - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index I;
   - B [holds the literal](js-dataflow.rofl.md#lit_of) K;
   - `string` is type_of(K);
   - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J.

<a id="at_path"></a>`at_path`(X, F, J) if [`path_val`](#path_val)(X, F, J, something).

> the jobs of the functions of the tree, and the steps they make in it from node to node

<a id="way_job"></a>`way_job`(E) either:

1. if [`path_put`](#path_put)(F, something, J) and E is as(F, J);
2. if [`path_get`](#path_get)(F, something) and E is rt(F);
3. if all of:
   - [`cut_by_dots`](#cut_by_dots)(F, something);
   - [`inside`](#inside)(F, G);
   - G [is a function value](js-surface.rofl.md#fn_value);
   - [`inside`](#inside)(G, N);
   - [`step_down`](#step_down)(N);
   - E is rt(G).

<a id="way_step"></a>`way_step`(E) either:

1. if all of:
   - [`cut_by_dots`](#cut_by_dots)(F, something);
   - [`inside`](#inside)(F, N);
   - a node N [has the computed key](js-dataflow.rofl.md#computed_key) some node;
   - E is to(N);
2. if [`way_step`](#way_step)(to(L)), [`assign`](#assign)(something, L, V), and E is put(`each`, V).

<a id="path_job"></a>`path_job`(of_p(K)) if [`path_at`](#path_at)(something, something, K).

> the stems of a path: "a.b.c" has "a", "a.b" and itself; `next_part("a", "b", "a.b")`

<a id="said_path"></a>`said_path`(K) either:

1. if [`path_at`](#path_at)(something, something, K);
2. if [`path_val`](#path_val)(something, something, something, K).

<a id="in_path"></a>`in_path`(K, E) either:

1. if [`said_path`](#said_path)(K), K differs from "", and E is 0;
2. if [`in_path`](#in_path)(K, I), E is I + 1, N is the length of K, and E < N.

<a id="path_stem"></a>`path_stem`(K, P) either:

1. if all of:
   - [`in_path`](#in_path)(K, I);
   - "." is the character I of K;
   - P is the substring of K from 0 of length I;
2. if [`said_path`](#said_path)(K) and P is K.

<a id="next_part"></a>`next_part`(P, S, Q) if all of:
  - [`path_stem`](#path_stem)(something, Q);
  - N is the number of segments of Q split by ".";
  - N > 1;
  - M is N - 1;
  - S is the segment M of Q split by ".";
  - X is the length of Q;
  - B is the length of S;
  - D is X - B;
  - L is D - 1;
  - P is the substring of Q from 0 of length L.

> the read of K meets what is put under P

<a id="path_near"></a>`path_near`(K, P) either:

1. if all of:
   - [`path_job`](#path_job)(of_p(K));
   - [`path_stem`](#path_stem)(K, P);
   - [`path_val`](#path_val)(something, something, something, P);
2. if all of:
   - [`path_val`](#path_val)(something, something, something, P);
   - [`path_stem`](#path_stem)(P, K);
   - [`path_job`](#path_job)(of_p(K)).

> from what is put at P down to K, part by part; and from K down to what is put

<a id="goes_part"></a>`goes_part`(K, P, S, Q) either:

1. if all of:
   - [`path_near`](#path_near)(K, P);
   - [`next_part`](#next_part)(P, S, Q);
   - [`path_stem`](#path_stem)(K, Q);
2. if all of:
   - [`goes_part`](#goes_part)(K, something, something, P);
   - [`next_part`](#next_part)(P, S, Q);
   - [`path_stem`](#path_stem)(K, Q).

<a id="below_part"></a>`below_part`(K, P, S, Q) either:

1. if all of:
   - [`path_near`](#path_near)(K, Q);
   - [`next_part`](#next_part)(P, S, Q);
   - [`path_stem`](#path_stem)(P, K);
2. if all of:
   - [`below_part`](#below_part)(K, Q, something, something);
   - [`next_part`](#next_part)(P, S, Q);
   - [`path_stem`](#path_stem)(P, K).

> the job of the reads of K at a place P of its way

<a id="job_of"></a>`job_of`(K, N, E) either:

1. if [`path_job`](#path_job)(of_p(K)), N is K, and E is of_p(K);
2. if [`goes_part`](#goes_part)(K, N, something, something), N differs from K, and E is by_p(K, P);
3. if [`below_part`](#below_part)(K, something, something, N), N differs from K, and E is by_p(K, P).

> WHAT THE READS OF K ASK IS ONE JOB

<a id="asked_at"></a>`asked_at`(C, K, J) either:

1. if [`path_at`](#path_at)(C, something, K) and an invocation C [is asked of its result](js-jsx.rofl.md#result) J;
2. if [`path_at`](#path_at)(C, something, K), and a node C [is asked within](js-walk-sources.rofl.md#inner) some frame and J.

A job N hands on a job E either:

1. if all of:
   - [`asked_at`](#asked_at)(C, K, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
   - N is rt(F);
   - E is of_p(K);
2. if all of:
   - [`asked_at`](#asked_at)(C, K, something);
   - [`returns`](js-dataflow.rofl.md#returns)(C) in the walk;
   - N is rs(C);
   - E is of_p(K);
3. if all of:
   - [`asked_at`](#asked_at)(C, K, something);
   - [`asker`](js-named-calls.rofl.md#asker)(C);
   - N is to(C);
   - E is of_p(K);
4. if all of:
   - [`asked_at`](#asked_at)(C, K, something);
   - [`hangs`](js-walk-closures.rofl.md#hangs)(C, something, something);
   - N is fr(C);
   - E is of_p(K);
5. if [`asked_at`](#asked_at)(something, K, E) and N is of_p(K).

Of_p(K) is a door if [`asked_at`](#asked_at)(something, K, something).

<a id="base_t"></a>`base_t`(of_p(K)) if of_p(K) [is a door](js-walk-lists.rofl.md#tok_b).

`list_deep`(of_p(K)) if of_p(K) [is a door](js-walk-lists.rofl.md#tok_b).

<a id="not_at"></a>`not_at`(of_p(K)) if some job [hands on](js-named-calls.rofl.md#jobs) of_p(K).

`base_t`(by_p(K, P)) if by_p(K, P) [is a door](js-walk-lists.rofl.md#tok_b).

`list_deep`(by_p(K, P)) if by_p(K, P) [is a door](js-walk-lists.rofl.md#tok_b).

`not_at`(by_p(K, P)) if some job [hands on](js-named-calls.rofl.md#jobs) by_p(K, P).

> what stands above K is asked for the next part of it, and what stands below it what the value of K is asked under that part

A job T is a door either:

1. if all of:
   - [`goes_part`](#goes_part)(K, P, something, something);
   - [`job_of`](#job_of)(K, P, T);
   - of_p(K) [is a door](js-walk-lists.rofl.md#tok_b);
2. if all of:
   - [`below_part`](#below_part)(K, something, something, P);
   - [`job_of`](#job_of)(K, P, T);
   - of_p(K) [is a door](js-walk-lists.rofl.md#tok_b).

A job hands on at(S, U) if all of:
  - [`goes_part`](#goes_part)(K, P, S, Q);
  - [`job_of`](#job_of)(K, P, it);
  - [`job_of`](#job_of)(K, Q, U);
  - of_p(K) [is a door](js-walk-lists.rofl.md#tok_b).

`obj_key`(S) if [`below_part`](#below_part)(something, something, S, something).

Rd(a job T, a key S) waits on a key if all of:
  - [`below_part`](#below_part)(K, P, S, something);
  - [`job_of`](#job_of)(K, P, T);
  - T [leads to the key](js-walk-questions.rofl.md#leads) S.

A job hands on rd(a job T, a key S) if all of:
  - [`below_part`](#below_part)(K, P, S, Q);
  - [`job_of`](#job_of)(K, P, T);
  - [`job_of`](#job_of)(K, Q, it);
  - T [leads to the key](js-walk-questions.rofl.md#leads) S.

> WHAT IS PUT UNDER A PATH IS ASKED WHAT THE READS OF THAT PATH ASK, and what is asked with no path said. The way through
> the functions of the tree is the one job of each, `T`; here it is that job as the path K sees it, `in_p(K, T)`

A node is asked in_p(K, as(F, J)) if all of:
  - as(F, J) [is a job of its own](js-walk-questions.rofl.md#tok);
  - [`path_val`](#path_val)(it, F, J, K);
  - [`handed_by`](js-walk-arms.rofl.md#handed_by)(F, J, it);
  - unless F [is kept](js-walk-objects.rofl.md#kept_fn).

A job N is a door either:

1. if some node [is asked](js-bundles.rofl.md#does) in_p(K, T) and N is in_p(K, T);
2. if [`not_at`](#not_at)(in_p(K, T)) and N is in_p(K, T).

`base_t`(in_p(K, T)) if in_p(K, T) [is a door](js-walk-lists.rofl.md#tok_b).

`list_deep`(in_p(K, T)) if in_p(K, T) [is a door](js-walk-lists.rofl.md#tok_b).

`not_at`(in_p(K, T)) if some job [hands on](js-named-calls.rofl.md#jobs) in_p(K, T).

<a id="on_way"></a>`on_way`(T, K) if in_p(K, T) [is a door](js-walk-lists.rofl.md#tok_b).

In_p(K, a job T)

- hands on a job X if all of:
  - [`on_way`](#on_way)(T, K);
  - T [hands on](js-named-calls.rofl.md#jobs) X;
  - [`not_at`](#not_at)(X);
  - unless [`path_job`](#path_job)(X);
  - unless [`way_job`](#way_job)(X);
  - unless [`way_step`](#way_step)(X).
- hands on at(S, X) if all of:
  - [`on_way`](#on_way)(T, K);
  - T [hands on](js-named-calls.rofl.md#jobs) at(S, X);
  - unless [`path_job`](#path_job)(X);
  - unless [`way_step`](#way_step)(X).
- hands on in_p(K, a job U) if all of:
  - [`on_way`](#on_way)(T, K);
  - T [hands on](js-named-calls.rofl.md#jobs) U;
  - [`way_job`](#way_job)(U).
- hands on a job U if all of:
  - [`on_way`](#on_way)(T, K);
  - T [hands on](js-named-calls.rofl.md#jobs) of_p(Q);
  - [`path_near`](#path_near)(Q, K);
  - [`job_of`](#job_of)(Q, K, U).

> A TREE FILLED BY A PATH AND READ BY ITS NAMES, `add(root, "a.b", f); root.a.b()`: the path is written at the call, so `f` stands under
> `b` of what stands under `a`, and under no other name. `under(C, P)` is the branch the call C makes at the stem P of its path
>   tree_val[walk](C, R, K, A)   the call C puts A into the tree R under the path K

<a id="limb"></a>`limb`(N, S, E) either:

1. if all of:
   - [`tree_val`](#tree_val)(C, something, K, something);
   - [`path_stem`](#path_stem)(K, P);
   - [`next_part`](#next_part)(P, S, Q);
   - [`path_stem`](#path_stem)(K, Q);
   - Q differs from K;
   - N is under(C, P);
   - E is under(C, Q);
2. if all of:
   - [`tree_val`](#tree_val)(C, something, K, E);
   - [`next_part`](#next_part)(P, S, K);
   - N is under(C, P).

`lands`(V, J), in the walk if [`asked`](js-concurrency.rofl.md#asked)(B, S, J) in the walk and [`limb`](#limb)(B, S, V).

`born`(B) if [`limb`](#limb)(B, something, something).

`thing`(B) if [`limb`](#limb)(B, something, something).

`puts`(R, P, E) either:

1. if all of:
   - [`tree_val`](#tree_val)(C, R, K, something);
   - [`path_stem`](#path_stem)(K, P);
   - P differs from K;
   - N is the number of segments of P split by ".";
   - N is 1;
   - E is under(C, P);
2. if [`tree_val`](#tree_val)(C, R, P, E), N is the number of segments of P split by ".", and N is 1.

<a id="tree_val"></a>`tree_val`(C, R, K, X) either:

1. if all of:
   - [`fills_tree`](#fills_tree)(C, F, K, X);
   - [`path_root`](#path_root)(F, M);
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node R at an index M;
2. if all of:
   - [`fills_tree`](#fills_tree)(C, F, K, X);
   - [`top_of`](#top_of)(F, R);
   - a node R [reads a key of](js-structure.rofl.md#object_of) a node T;
   - T [is the this of](js-text.rofl.md#this_of) some function;
3. if all of:
   - [`fills_tree`](#fills_tree)(C, F, K, X);
   - [`top_of`](#top_of)(F, R);
   - [`literal_obj`](js-bundles.rofl.md#literal_obj)(R).

<a id="fills_tree"></a>`fills_tree`(C, F, K, X) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`goes_down`](js-walk-objects.rofl.md#goes_down)(F);
  - [`path_put`](#path_put)(F, I, J);
  - C [passes](js-dataflow.rofl.md#arg_at) a node B at an index I;
  - B [holds the literal](js-dataflow.rofl.md#lit_of) K;
  - `string` is type_of(K);
  - C [passes](js-dataflow.rofl.md#arg_at) a node X at an index J.

> the root is what the way down starts from: a parameter, a field, an object in sight

`goes_down`(F) if all of:
  - [`cut_by_dots`](#cut_by_dots)(F, something);
  - [`inside`](#inside)(F, N);
  - [`step_down`](#step_down)(N).

<a id="top_of"></a>`top_of`(F, O) if all of:
  - [`goes_down`](js-walk-objects.rofl.md#goes_down)(F);
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, F, something) in the walk;
  - [`assign`](#assign)(Y, L, V);
  - Y [is plain](js-dataflow.rofl.md#plain_assign);
  - a node L [has the computed key](js-dataflow.rofl.md#computed_key) some node;
  - L [reads a key of](js-structure.rofl.md#object_of) a node O.

`top_of`(F, X) if [`top_of`](#top_of)(F, O) and a node O [is the value of](js-bundles.rofl.md#takes) a node X.

<a id="path_root"></a>`path_root`(F, M) if [`top_of`](#top_of)(F, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, M) in the walk.

