---
world: js-walk-copies
books: code, flow, value, walk
default: walk
---

# js-walk-copies

> js-walk-copies.rofl — A COPY IS ASKED AS THE ORIGINAL. A part of the walk (js-walk.rofl says what a job is).

> A COPY IS ASKED AS THE ORIGINAL. `clone(o)` that fills a new object with parts of `o` (`r[k] = o[k]`, `r[k] = clone(o[k])`,
> `for (const e of o) r.push(clone(e))`) gives back what `o` holds at the key it is asked at: of the call's own argument,
> not of every object ever cloned, and not of every key of it.

Reads:

- from js-bundles: [mem](js-bundles.rofl.md#mem), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [resolves](js-callgraph.rofl.md#resolves)
- from js-callgraph, in the flow: [member_call](js-callgraph.rofl.md#member_call)
- from js-concurrency, in the task: [asked](js-concurrency.rofl.md#asked)
- from js-dataflow, in the code: [class_method](js-dataflow.rofl.md#class_method), [computed_key](js-dataflow.rofl.md#computed_key), [entry_write](js-dataflow.rofl.md#entry_write)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [is_param](js-dataflow.rofl.md#is_param), [part_of](js-dataflow.rofl.md#part_of)
- from js-declared-host: [is_host](js-declared-host.rofl.md#is_host)
- from js-guards, in the gate: [written](js-guards.rofl.md#written)
- from js-jsx: [has](js-jsx.rofl.md#has)
- from js-named-calls: [copies](js-named-calls.rofl.md#copies), [put_in](js-named-calls.rofl.md#put_in)
- from js-structure, in the code: [key_name](js-structure.rofl.md#key_name), [object_of](js-structure.rofl.md#object_of)
- from js-taint-checks, in the taint: [put_back](js-taint-checks.rofl.md#put_back)
- from js-text: [elof](js-text.rofl.md#elof), [ret](js-text.rofl.md#ret), [this_of](js-text.rofl.md#this_of)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-lists: [bag](js-walk-lists.rofl.md#bag), [in_bag](js-walk-lists.rofl.md#in_bag)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param)
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="call"></a>`call`

`part_of`(U, F, I), in the walk either:

1. if a node U [is an element of](js-text.rofl.md#elof) a node X and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
2. if [`far_el`](js-walk-forms.rofl.md#far_el)(U, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, F, I) in the walk;
3. if a node U [is the value of](js-bundles.rofl.md#takes) a node X and [`part_of`](js-dataflow.rofl.md#part_of)(X, F, I) in the walk.

<a id="copied_again"></a>`copied_again`(C, X, F, I) either:

1. if all of:
   - [`part_of`](js-dataflow.rofl.md#part_of)(X, F, I) in the walk;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - C [resolves to](js-callgraph.rofl.md#resolves) F;
2. if all of:
   - [`part_of`](js-dataflow.rofl.md#part_of)(X, F, I) in the walk;
   - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
   - [`kin_call`](#kin_call)(C, F);
   - F [is nearest to](#nearest_v) C.

<a id="copy_of"></a>`copy_of`(V, F, I) either:

1. if [`part_of`](js-dataflow.rofl.md#part_of)(V, F, I) in the walk;
2. if [`copied_again`](#copied_again)(V, something, F, I);
3. if V [is the value of](js-bundles.rofl.md#takes) a node X and [`copy_of`](#copy_of)(X, F, I).

`copies`(F, I) if all of:
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, B);
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, B);
  - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
  - [`copy_of`](#copy_of)(V, F, I);
  - unless [`renamed`](#renamed)(X, V).

> (`r[name_of(x)] = x` puts them under other names than they had: a table made of `o`, and no copy)

<a id="renamed"></a>`renamed`(X, V) either:

1. if all of:
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - [`assign`](#assign)(something, L, V);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
   - L [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - [`call`](#call)(N);
2. if all of:
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - [`assign`](#assign)(something, L, V);
   - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
   - L [has the computed key](js-dataflow.rofl.md#computed_key) N;
   - N [reads the key](js-bundles.rofl.md#mem) of some node some key.

`copies`(F, I) if all of:
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, B);
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, B);
  - a node L [reads a key of](js-structure.rofl.md#object_of) a node X;
  - [`entry_write`](js-dataflow.rofl.md#entry_write)(L, Y);
  - [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

`gives_back`(F, I), in the walk if [`copies`](js-named-calls.rofl.md#copies)(F, I).

> ...and where the function lays nothing of its own on it, the copy is an object made at the call C: what is written on it
> (`Object.assign(clone(base), more)`) is written there, and the function is not told what is done with every copy

<a id="pure_copy"></a>`pure_copy`(F) if [`copies`](js-named-calls.rofl.md#copies)(F, something), unless [`adds_own`](#adds_own)(F).

<a id="adds_own"></a>`adds_own`(F) either:

1. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - unless [`copied`](#copied)(E);
2. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, B);
   - [`has`](js-jsx.rofl.md#has)(B, something, something);
3. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, B);
   - [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, B);
   - a node L [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`assign`](#assign)(something, L, something);
4. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, something);
   - F [gives back](js-text.rofl.md#ret) a node E;
   - [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, B);
   - [`in_bag`](js-walk-lists.rofl.md#in_bag)(X, B);
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - unless [`copy_part`](#copy_part)(V).

<a id="copied"></a>`copied`(E) either:

1. if [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, something);
2. if [`a_param`](js-walk-objects.rofl.md#a_param)(E);
3. if [`copy_part`](#copy_part)(E).

<a id="copy_part"></a>`copy_part`(V) if [`copy_of`](#copy_of)(V, something, something).

<a id="copy_call"></a>`copy_call`(C, F) if all of:
  - a call C [resolves to](js-callgraph.rofl.md#resolves) F;
  - [`pure_copy`](#pure_copy)(F);
  - unless [`laid_back`](#laid_back)(C).

<a id="laid_back"></a>`laid_back`(C) if [`put_back`](js-taint-checks.rofl.md#put_back)(C, something) in the walk.

`born`(C) if [`copy_call`](#copy_call)(C, something).

`thing`(C) if [`copy_call`](#copy_call)(C, something).

`is_host`(C, G) if all of:
  - [`copy_call`](#copy_call)(C, F);
  - F [gives back](js-text.rofl.md#ret) a node E;
  - [`in_bag`](js-walk-lists.rofl.md#in_bag)(E, B);
  - [`is_host`](js-declared-host.rofl.md#is_host)(B, G).

<a id="part_out"></a>`part_out`(X, V) either:

1. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, I);
   - [`part_of`](js-dataflow.rofl.md#part_of)(V, F, I) in the walk;
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
2. if all of:
   - [`copies`](js-named-calls.rofl.md#copies)(F, I);
   - [`copied_again`](#copied_again)(V, something, F, I);
   - [`laid_open`](#laid_open)(V);
   - [`put_in`](js-named-calls.rofl.md#put_in)(X, V);
   - unless [`renamed`](#renamed)(X, V).

`put_back`(C, X), in the walk if [`copied_again`](#copied_again)(C, X, something, something).

<a id="empty_object"></a>`empty_object`(C) if a call C [is a callback site](js-callgraph.rofl.md#callback_site) of "Object" at "create".

`thing`(B) if [`bag`](js-walk-lists.rofl.md#bag)(B).

`born`(B) if [`bag`](js-walk-lists.rofl.md#bag)(B).

`lands`(V, J), in the walk if [`asked`](js-concurrency.rofl.md#asked)(B, nth(something), J) in the walk and [`written`](js-guards.rofl.md#written)(B, `each`, V) in the walk.

> A TREE REBUILT NODE BY NODE, `out[key] = build(desc[key])`, `build` going on into itself: what lies under a name nobody said is asked of what
> the call was handed, and not of whatever `build` ever gave back. There every node would be every other, under any name

<a id="of_tree"></a>`of_tree`(C) if all of:
  - [`put_in`](js-named-calls.rofl.md#put_in)(something, C);
  - [`kin_call`](#kin_call)(C, F);
  - [`rebuilds`](#rebuilds)(F).

<a id="rebuilds"></a>`rebuilds`(F) if all of:
  - [`part_of`](js-dataflow.rofl.md#part_of)(X, F, I) in the walk;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node X at an index I;
  - [`kin_call`](#kin_call)(C, F);
  - F [is nearest to](#nearest_v) C.

<a id="kin_call"></a>`kin_call`(C, F) either:

1. if [`laid_open`](#laid_open)(C) and a call C [resolves to](js-callgraph.rofl.md#resolves) F;
2. if all of:
   - [`laid_open`](#laid_open)(C);
   - an invocation C [calls a member](js-callgraph.rofl.md#member_call) of a node T a key K;
   - T [is the this of](js-text.rofl.md#this_of) M;
   - a class X [has the open method](js-dataflow.rofl.md#class_method) M;
   - X [has the open method](js-dataflow.rofl.md#class_method) F;
   - F [spells](js-structure.rofl.md#key_name) K.

<a id="laid_open"></a>`laid_open`(C) if [`put_in`](js-named-calls.rofl.md#put_in)(something, C) and [`assign`](#assign)(something, something, C).

