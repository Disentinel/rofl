---
world: js-walk-container
books: code, flow, value, walk
default: walk
---

# js-walk-container

> js-walk-container.rofl — WHAT A CONTAINER MAKES OF THE CLASS IT IS HANDED: `box.createInstance(Foo, a)`, `register(IFoo, Foo)`, where the
> class goes through functions of the container to one `Reflect.construct(ctor, args)` that makes everything. A caller meets its own class
> and no other: the object is made at the call that hands the class in, and nothing is followed through the place they all share. The
> keys, the bindings and the calls whose class stands in the text are js-text.rofl, A CONTAINER BY KEY.
> 
>   makes_of(F, I)       the function F makes an object of the class it is handed in its place I
>   box_call(S, I, A)    the call S hands A, in the place I, to a method that has the name of such a function
>   box_open(S, A)       ...and which class A is only the walk can say: `createInstance(desc.ctor, x)`, `createInstance(pick(Foo))`

Reads:

- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem)
- from js-callgraph, in the code: [callback_site](js-callgraph.rofl.md#callback_site), [new_of](js-callgraph.rofl.md#new_of), [runs](js-callgraph.rofl.md#runs)
- from js-dataflow, in the flow: [arg_at](js-dataflow.rofl.md#arg_at), [array_elem](js-dataflow.rofl.md#array_elem)
- from js-jsx: [callee](js-jsx.rofl.md#callee), [new](js-jsx.rofl.md#new)
- from js-named-calls: [class_met](js-named-calls.rofl.md#class_met), [param](js-named-calls.rofl.md#param)
- from js-prototypes: [cls](js-prototypes.rofl.md#cls), [field](js-prototypes.rofl.md#field)
- from js-text: [cref](js-text.rofl.md#cref), [di_create](js-text.rofl.md#di_create), [di_made](js-text.rofl.md#di_made), [near_ctor](js-text.rofl.md#near_ctor), [this_of](js-text.rofl.md#this_of)
- from js-walk-literals: [builds](js-walk-literals.rofl.md#builds)
- from js-walk-objects: [above](js-walk-objects.rofl.md#above), [met](js-walk-objects.rofl.md#met), [own_mem](js-walk-objects.rofl.md#own_mem)
- from js-walk-questions: [jobs_in](js-walk-questions.rofl.md#jobs_in)
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="spread_elems"></a>`spread_elems`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- An invocation runs before it returns M if [`made_by_box`](#made_by_box)(it, M).
- An invocation may run M if [`made_by_box`](#made_by_box)(it, M).

<a id="box_site"></a>`box_site`(R, X) if a call R [is a callback site](js-callgraph.rofl.md#callback_site) of "Reflect" at "construct" and R [passes](js-dataflow.rofl.md#arg_at) a node X at 0.

<a id="makes_of"></a>`makes_of`(F, I) if [`box_site`](#box_site)(something, X) and [`param`](js-named-calls.rofl.md#param)(X, F, I).

`makes_of`(G, J) if all of:
  - [`makes_of`](#makes_of)(F, I);
  - a class CD [holds for its objects](js-prototypes.rofl.md#field) K and F;
  - CD [reads its own key](js-walk-objects.rofl.md#own_mem) N and K;
  - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
  - an invocation C [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - [`param`](js-named-calls.rofl.md#param)(Y, G, J).

<a id="box_name"></a>`box_name`(K, I) if [`makes_of`](#makes_of)(F, I), and some class [holds for its objects](js-prototypes.rofl.md#field) K and F.

> (not on `this`, and not of what itself came in: inside, the container hands on what was asked of it, `this._parent.make(ctor, args)`)

<a id="box_call"></a>`box_call`(S, I, Y) if all of:
  - [`box_name`](#box_name)(K, I);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
  - an invocation S [passes](js-dataflow.rofl.md#arg_at) a node Y at an index I;
  - unless X [is the this of](js-text.rofl.md#this_of) some function;
  - unless [`box_in`](#box_in)(Y).

<a id="box_in"></a>`box_in`(X) if [`makes_of`](#makes_of)(F, I) and [`param`](js-named-calls.rofl.md#param)(X, F, I).

> Two run at S, the function of the box and the constructor, and what S hands over is for the constructor, counted from behind the class:
> the function of the box runs with nothing in its hands

<a id="in_box"></a>`in_box`(S, F) if all of:
  - [`box_call`](#box_call)(S, something, something);
  - [`callee`](js-jsx.rofl.md#callee)(S, N) in the value;
  - a node N [reads the key](js-bundles.rofl.md#mem) of some node a key K;
  - some class [holds for its objects](js-prototypes.rofl.md#field) K and F;
  - [`makes_of`](#makes_of)(F, something).

`runs`(S, F), in the walk if all of:
  - [`met`](js-walk-objects.rofl.md#met)(F, T);
  - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(S));
  - [`in_box`](#in_box)(S, F).

<a id="box_said"></a>`box_said`(S) if [`box_call`](#box_call)(S, something, X) and [`cref`](js-text.rofl.md#cref)(X, something).

<a id="box_open"></a>`box_open`(S, X) if [`box_call`](#box_call)(S, something, X), unless [`box_said`](#box_said)(S).

<a id="box_class"></a>`box_class`(S, C) if all of:
  - [`box_call`](#box_call)(S, something, X);
  - [`cref`](js-text.rofl.md#cref)(X, C);
  - unless [`di_create`](js-text.rofl.md#di_create)(S, something).

`new_seen`(S, C) if [`box_class`](#box_class)(S, C).

`new_at`(S) if [`box_class`](#box_class)(S, something).

`runs_plain`(S, M) if [`box_class`](#box_class)(S, C) and [`near_ctor`](js-text.rofl.md#near_ctor)(C, M).

An invocation gets at an index J a node X if all of:
  - [`box_call`](#box_call)(it, I, something);
  - [`box_class`](#box_class)(it, something);
  - it [passes](js-dataflow.rofl.md#arg_at) X at an index N;
  - N > I;
  - J is N - I - 1;
  - unless [`box_described`](#box_described)(it).

> `box.createInstance(new SyncDescriptor(Foo, [a]), b)`: the class is said by the descriptor, and its list comes before what S hands over

<a id="box_desc"></a>`box_desc`(S, D, C) if all of:
  - [`box_call`](#box_call)(S, something, D);
  - [`new_of`](js-callgraph.rofl.md#new_of)(D, something) in the flow;
  - an invocation D [passes](js-dataflow.rofl.md#arg_at) a node X at 0;
  - [`cref`](js-text.rofl.md#cref)(X, C).

<a id="box_described"></a>`box_described`(S) if [`box_desc`](#box_desc)(S, something, something).

`box_said`(S) if [`box_described`](#box_described)(S).

`box_class`(S, C) if [`box_desc`](#box_desc)(S, something, C), unless [`di_create`](js-text.rofl.md#di_create)(S, something).

<a id="box_list"></a>`box_list`(S, L) if all of:
  - [`box_desc`](#box_desc)(S, D, something);
  - an invocation D [passes](js-dataflow.rofl.md#arg_at) a node L at 1;
  - [`array`](#array)(L).

An invocation gets at an index J a node X if all of:
  - [`box_list`](#box_list)(it, L);
  - a node L [has the element](js-dataflow.rofl.md#array_elem) at J X;
  - unless [`spread_elems`](#spread_elems)(L, J, X).

<a id="box_listed"></a>`box_listed`(S, K) either:

1. if [`box_list`](#box_list)(S, L) and K is the number of J such that (a node L [has the element](js-dataflow.rofl.md#array_elem) at J some node);
2. if all of:
   - [`box_desc`](#box_desc)(S, D, something);
   - K is 0;
   - unless an invocation D [passes](js-dataflow.rofl.md#arg_at) some node at 1.

An invocation gets at an index J a node X if all of:
  - [`box_listed`](#box_listed)(it, K);
  - [`box_call`](#box_call)(it, I, something);
  - it [passes](js-dataflow.rofl.md#arg_at) X at an index N;
  - N > I;
  - J is N - I - 1 + K.

> A CLASS KNOWN ONLY AT RUN TIME, `createInstance(desc.ctor, this.editor)`: whose constructors run there is said, and no more. What is made
> is no object of the walk, and the constructor is handed nothing: one such call makes all 86 contributions of vscode's editor, and through
> the editor each asked for all the settings, whose keys are not known, and the whole did not end. A call on what it gave is said unknown
> (w_js_object_made_from_a_descriptor)

<a id="box_at"></a>`box_at`(S) if [`box_open`](#box_open)(S, something).

A node is asked run(S) if all of:
  - [`box_open`](#box_open)(S, it);
  - [`runs`](js-callgraph.rofl.md#runs)(S, F) in the walk;
  - [`makes_of`](#makes_of)(F, something).

<a id="box_meets"></a>`box_meets`(S, CD) either:

1. if all of:
   - [`box_at`](#box_at)(S);
   - a node CD [is asked](js-bundles.rofl.md#does) run(S);
   - CD [stands as a class](js-prototypes.rofl.md#cls);
2. if all of:
   - [`class_met`](js-named-calls.rofl.md#class_met)(CD, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(S));
   - [`box_at`](#box_at)(S).

`runs`(S, M), in the walk if [`box_meets`](#box_meets)(S, CD) and [`builds`](js-walk-literals.rofl.md#builds)(CD, M).

> `box.createInstance(Foo)` runs a function of the box AND the constructor of Foo: two that both run and no choice between them. Of
> several classes, `createInstance(desc.ctor)`, one is made, and which is not said here

<a id="box_calls"></a>`box_calls`(S) if [`box_call`](#box_call)(S, something, something).

<a id="box_makes"></a>`box_makes`(S, CD) either:

1. if [`box_calls`](#box_calls)(S) and a node S [makes an object of](js-jsx.rofl.md#new) a class CD;
2. if [`box_meets`](#box_meets)(S, CD).

<a id="box_builds"></a>`box_builds`(S, X) either:

1. if [`box_makes`](#box_makes)(S, CD) and a class CD [stands on](js-walk-objects.rofl.md#above) a class X;
2. if [`box_makes`](#box_makes)(S, CD) and [`builds`](js-walk-literals.rofl.md#builds)(CD, X).

<a id="open_run"></a>`open_run`(S) if all of:
  - [`box_calls`](#box_calls)(S);
  - N is the number of CD such that ([`box_makes`](#box_makes)(S, CD));
  - N > 1.

> THE PLACE ITSELF: it runs the constructor of every class the program hands in or binds to a key. That it runs is known; what each
> constructor is handed and gives back is said at the call that asked for it, as one place answers for every class

In the code:

In the walk:

<a id="made_by_box"></a>`made_by_box`(R, M) if all of:
  - [`box_site`](#box_site)(R, X);
  - [`param`](js-named-calls.rofl.md#param)(X, something, something);
  - [`of_box`](#of_box)(CD);
  - [`builds`](js-walk-literals.rofl.md#builds)(CD, M).

<a id="of_box"></a>`of_box`(CD) either:

1. if [`di_made`](js-text.rofl.md#di_made)(something, CD);
2. if [`box_class`](#box_class)(something, CD);
3. if [`box_meets`](#box_meets)(something, CD).

