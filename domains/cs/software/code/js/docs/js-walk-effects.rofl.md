---
world: js-walk-effects
books: ast_oxc, code, effect, flow, tree, value, walk
default: walk
---

# js-walk-effects

> WHAT A FUNCTION DOES OUTSIDE: `de(F, E)` by a call written in it, `te(F, E)` by a function it runs or waits for, `fe` either.
> A name of the host is where a use may end: `this.fs.readFile(..)` walks back to `fs`.

Reads:

- from js-answers, in the code: [given_run](js-answers.rofl.md#given_run)
- from js-answers, in the effect: [handed_run](js-answers.rofl.md#handed_run), [open_call](js-answers.rofl.md#open_call)
- from js-api-effects, in the effect: [call_effect](js-api-effects.rofl.md#call_effect), [promised](js-api-effects.rofl.md#promised)
- from js-api-effects, in the flow: [may_be](js-api-effects.rofl.md#may_be)
- from js-bundles: [does](js-bundles.rofl.md#does), [mem](js-bundles.rofl.md#mem), [puts](js-bundles.rofl.md#puts), [takes](js-bundles.rofl.md#takes)
- from js-callgraph, in the code: [new_of](js-callgraph.rofl.md#new_of), [runs](js-callgraph.rofl.md#runs), [top_call](js-callgraph.rofl.md#top_call)
- from js-callgraph, in the flow: [handed_fn](js-callgraph.rofl.md#handed_fn), [literal_part](js-callgraph.rofl.md#literal_part)
- from js-controlflow, in the code: [after_abrupt](js-controlflow.rofl.md#after_abrupt), [after_exit](js-controlflow.rofl.md#after_exit), [guard_arm](js-controlflow.rofl.md#guard_arm)
- from js-dataflow, in the code: [obj_lit](js-dataflow.rofl.md#obj_lit), [pat_in](js-dataflow.rofl.md#pat_in)
- from js-dataflow, in the flow: [external_value](js-dataflow.rofl.md#external_value), [is_param](js-dataflow.rofl.md#is_param), [lit_of](js-dataflow.rofl.md#lit_of), [made_of](js-dataflow.rofl.md#made_of), [node_of](js-dataflow.rofl.md#node_of), [own_key](js-dataflow.rofl.md#own_key), [param_use](js-dataflow.rofl.md#param_use), [selects](js-dataflow.rofl.md#selects)
- from js-declared-host: [is_host](js-declared-host.rofl.md#is_host)
- from js-effect-under, in the effect: [each_of](js-effect-under.rofl.md#each_of)
- from js-fields, in the field: [handed_at](js-fields.rofl.md#handed_at)
- from js-guards, in the gate: [may](js-guards.rofl.md#may), [under_test](js-guards.rofl.md#under_test)
- from js-guards, in the main: [hands_key](js-guards.rofl.md#hands_key)
- from js-jsx: [arg](js-jsx.rofl.md#arg), [callee](js-jsx.rofl.md#callee), [elem](js-jsx.rofl.md#elem), [has](js-jsx.rofl.md#has), [jsx_value](js-jsx.rofl.md#jsx_value), [new](js-jsx.rofl.md#new), [own_call](js-jsx.rofl.md#own_call), [props_of](js-jsx.rofl.md#props_of), [result](js-jsx.rofl.md#result), [settled](js-jsx.rofl.md#settled)
- from js-libraries: [gives_member](js-libraries.rofl.md#gives_member), [jobs](js-libraries.rofl.md#jobs), [same](js-libraries.rofl.md#same), [x_cb](js-libraries.rofl.md#x_cb)
- from js-modules, in the code: [makes_require](js-modules.rofl.md#makes_require)
- from js-named-calls: [could_enter](js-named-calls.rofl.md#could_enter), [element_of](js-named-calls.rofl.md#element_of), [full](js-named-calls.rofl.md#full), [getter](js-named-calls.rofl.md#getter), [goes_to_rd](js-named-calls.rofl.md#goes_to_rd), [param](js-named-calls.rofl.md#param), [rd_in](js-named-calls.rofl.md#rd_in)
- from js-prototypes: [ctor](js-prototypes.rofl.md#ctor), [field](js-prototypes.rofl.md#field), [in_class](js-prototypes.rofl.md#in_class), [in_sight](js-prototypes.rofl.md#in_sight)
- from js-taint, in the taint: [brought_in](js-taint.rofl.md#brought_in), [gives_handed](js-taint.rofl.md#gives_handed), [made_with](js-taint.rofl.md#made_with)
- from js-text: [cat](js-text.rofl.md#cat), [e_eff](js-text.rofl.md#e_eff), [e_made](js-text.rofl.md#e_made), [e_name](js-text.rofl.md#e_name), [e_root](js-text.rofl.md#e_root), [elof](js-text.rofl.md#elof), [imp](js-text.rofl.md#imp), [is_fn](js-text.rofl.md#is_fn), [rest](js-text.rofl.md#rest), [ret](js-text.rofl.md#ret), [sets_this](js-text.rofl.md#sets_this), [this_of](js-text.rofl.md#this_of), [x_await](js-text.rofl.md#x_await), [x_exec](js-text.rofl.md#x_exec), [x_fn](js-text.rofl.md#x_fn), [x_iter](js-text.rofl.md#x_iter), [x_pdef](js-text.rofl.md#x_pdef), [x_ret](js-text.rofl.md#x_ret), [x_then](js-text.rofl.md#x_then)
- from js-walk: [enters](js-walk.rofl.md#enters), [host_door](js-walk.rofl.md#host_door), [hruns](js-walk.rofl.md#hruns)
- from js-walk-container: [box_builds](js-walk-container.rofl.md#box_builds)
- from js-walk-forms: [far_el](js-walk-forms.rofl.md#far_el)
- from js-walk-language: [kept](js-walk-language.rofl.md#kept), [super_call](js-walk-language.rofl.md#super_call)
- from js-walk-literals: [builds](js-walk-literals.rofl.md#builds)
- from js-walk-objects: [a_param](js-walk-objects.rofl.md#a_param), [above](js-walk-objects.rofl.md#above), [class_of](js-walk-objects.rofl.md#class_of), [look](js-walk-objects.rofl.md#look), [meets](js-walk-objects.rofl.md#meets), [member_or_fn](js-walk-objects.rofl.md#member_or_fn), [obj_new](js-walk-objects.rofl.md#obj_new), [own_mem](js-walk-objects.rofl.md#own_mem), [ran](js-walk-objects.rofl.md#ran), [ran_on](js-walk-objects.rofl.md#ran_on), [self_given](js-walk-objects.rofl.md#self_given)
- from js-walk-questions: [does_few](js-walk-questions.rofl.md#does_few), [does_tok](js-walk-questions.rofl.md#does_tok), [j_at](js-walk-questions.rofl.md#j_at), [j_full](js-walk-questions.rofl.md#j_full), [jobs_few](js-walk-questions.rofl.md#jobs_few), [jobs_in](js-walk-questions.rofl.md#jobs_in), [leads](js-walk-questions.rofl.md#leads), [open](js-walk-questions.rofl.md#open), [plain_door](js-walk-questions.rofl.md#plain_door), [reader](js-walk-questions.rofl.md#reader), [tok](js-walk-questions.rofl.md#tok)
- from js-walk-sources: [a_mem](js-walk-sources.rofl.md#a_mem), [inner](js-walk-sources.rofl.md#inner), [of_own](js-walk-sources.rofl.md#of_own)
- from js-walk-tables: [in_tests](js-walk-tables.rofl.md#in_tests)
- from js-walk-throws: [born_of](js-walk-throws.rofl.md#born_of), [k_catch](js-walk-throws.rofl.md#k_catch), [w_in](js-walk-throws.rofl.md#w_in), [waited](js-walk-throws.rofl.md#waited), [waits](js-walk-throws.rofl.md#waits)
- from outside these files, in the ast_oxc:
  - <a id="oxc_c"></a>`oxc_c`
  - <a id="oxc_k"></a>`oxc_k`
- from outside these files, in the flow:
  - <a id="nearest_v"></a>A function F is nearest to a node R (`nearest_v(F, R)`)
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
- from outside these files, in the value:
  - <a id="array"></a>`array`
  - <a id="assign"></a>`assign`
  - <a id="executes_if"></a>`executes_if`
  - <a id="generator"></a>`generator`
  - <a id="literal"></a>`literal`
  - <a id="logical"></a>`logical`
  - <a id="mark"></a>`mark`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- Dq(C, a node D) hands on run(dc(C, D)) if D [is asked](js-bundles.rofl.md#does) at(something, dq(C, D)).
- Rd(T, K) waits on a key if [`made_ask`](#made_ask)(something, K, rd(T, K)).

A key K is asked for either:

1. if [`e_eff`](js-text.rofl.md#e_eff)(something, K, something);
2. if [`cat`](js-text.rofl.md#cat)(something, K, something).

`is_host`(X, T) if [`e_root`/`e_made`](js-text.rofl.md#e_root)(X, T).

`is_host`(C, T2) if [`o_site`](#o_site)(C, T, K) and [`cat`](js-text.rofl.md#cat)(T, K, T2).

<a id="o_site"></a>`o_site`(C, T, K) either:

1. if all of:
   - [`is_host`](js-declared-host.rofl.md#is_host)(X, T);
   - a node X [is asked](js-bundles.rofl.md#does) at(K, to(a node N));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
2. if all of:
   - [`is_host`](js-declared-host.rofl.md#is_host)(X, T);
   - an invocation X [is asked of its result](js-jsx.rofl.md#result) at(K, to(a node N));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
3. if all of:
   - [`is_host`](js-declared-host.rofl.md#is_host)(X, T);
   - a node X [is asked within](js-walk-sources.rofl.md#inner) some frame and U;
   - U [asks the key](js-walk-questions.rofl.md#j_at) K and to(a node N);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N.

> (the name itself is run; what it made, the object of `new Date(t)`, is not `Date`)

`o_site`(C, T, E) either:

1. if all of:
   - [`e_name`](js-text.rofl.md#e_name)(X, T);
   - a node X [is asked](js-bundles.rofl.md#does) run(C);
   - E is "";
2. if all of:
   - [`is_host`](js-declared-host.rofl.md#is_host)(X, T);
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node X E;
   - N [is asked](js-bundles.rofl.md#does) run(C).

> (the member itself is run, `const ask = http.request; ask(..)`; what it made, `const debug = util.debuglog('x')`, is no such member)

`o_site`(C, R, K) if all of:
  - [`e_name`](js-text.rofl.md#e_name)(X, T);
  - a node X [is asked](js-bundles.rofl.md#does) run(C);
  - [`cat`](js-text.rofl.md#cat)(R, K, T).

> `promisify(read)` is read

`hands_q`(P, X) if [`promised`](js-api-effects.rofl.md#promised)(P, X) in the walk.

`promised`(P, X), in the walk if all of:
  - an invocation P [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`e_root`](js-text.rofl.md#e_root)(N, "util.promisify");
  - P [gets](js-jsx.rofl.md#arg) at 0 a node X.

> who does it: the function the call stands in, or the file, for code at its top

`does_it` of C and F is read through its rules and never stored.

<a id="does_it"></a>`does_it`(C, F) either:

1. if [`x_fn`](js-text.rofl.md#x_fn)(C, F);
2. if C [runs at the top of](js-callgraph.rofl.md#top_call) F.

<a id="de"></a>`de`(F, E) if an invocation C [has the effect of its api](js-api-effects.rofl.md#call_effect) E and [`does_it`](#does_it)(C, F).

<a id="fe"></a>`fe`(F, E) either:

1. if [`de`](#de)(F, E);
2. if [`te`](#te)(F, E).

<a id="te"></a>`te`(F, E) if all of:
  - [`fe`](#fe)(G, E);
  - [`enters`](js-walk.rofl.md#enters)(C, G);
  - [`does_it`](#does_it)(C, F);
  - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk;
  - unless [`open_call`](js-answers.rofl.md#open_call)(C) in the walk.

> `does_too(X, F, G)`: at X, which does not itself enter G, F does what G does: it hands G over to be run, waits for it, or
> made the object G is run on. What G does goes this way, and so does what the model does not know of G (js-api-effects.rofl)

`te`(F, E) if [`fe`](#fe)(G, E) and [`does_too`](#does_too)(something, F, G).

> `class A { id = newId(); constructor() {} }`: the constructor works out the first values of the fields

<a id="does_too"></a>`does_too`(CD, M, CD) if a class CD [is built by](js-prototypes.rofl.md#ctor) M.

> `d.dispose()`, d a parameter or a field of its own: WHICH d is not said here but by who hands it, so where the answers are
> several the call is open. What each of them does is not what the function does (`open_call[effect]` names them).
> (a class that says one name twice, a method and `this.flush = async () => {}` in it, is one answer: its objects choose among their own)

`open_call`(C), in the walk if all of:
  - [`loaned_call`](#loaned_call)(C);
  - N is the number of H such that ([`whose_answer`](#whose_answer)(C, H));
  - N > 1;
  - unless [`own_choice`](#own_choice)(C).

<a id="whose_answer"></a>`whose_answer`(C, H) either:

1. if all of:
   - [`answer_else`](#answer_else)(C, G);
   - [`on_a_member`](#on_a_member)(C);
   - [`class_says`](#class_says)(H, G);
2. if all of:
   - [`answer_else`](#answer_else)(C, G);
   - [`on_a_member`](#on_a_member)(C);
   - [`wraps_it`](#wraps_it)(G, M);
   - [`class_says`](#class_says)(H, M);
3. if all of:
   - [`answer_else`](#answer_else)(C, H);
   - unless [`class_says`](#class_says)(something, H);
   - unless [`wraps_it`](#wraps_it)(H, something);
4. if [`answer_else`](#answer_else)(C, H), unless [`on_a_member`](#on_a_member)(C).

> `app.use = function (f) { boot.use(f); return this; }`: a call a function makes whatever happens does not run that function, or it
> would never end; on a chain of such the last of them runs another

<a id="answer_else"></a>`answer_else`(C, G) if [`answer`](#answer)(C, G), unless [`always_calls`](#always_calls)(G, C).

<a id="always_calls"></a>`always_calls`(G, C) if [`calls_self`](#calls_self)(G, C), unless [`maybe_calls`](#maybe_calls)(G, C).

<a id="calls_self"></a>`calls_self`(G, C) if [`answer`](#answer)(C, G) and [`x_fn`](js-text.rofl.md#x_fn)(C, G).

<a id="maybe_calls"></a>`maybe_calls`(G, C) either:

1. if [`calls_self`](#calls_self)(G, C) and [`turns_at`](#turns_at)(C);
2. if all of:
   - [`calls_self`](#calls_self)(G, C);
   - [`inside`](#inside)(X, C);
   - [`turns_at`](#turns_at)(X);
   - [`inside`](#inside)(G, X);
3. if [`calls_self`](#calls_self)(G, C) and [`generator`](#generator)(G).

`under_test`(X), in the walk either:

1. if a node X [is conditional on](js-controlflow.rofl.md#guard_arm) some node;
2. if [`executes_if`](#executes_if)(X, something, `defined`);
3. if [`after_exit`](js-controlflow.rofl.md#after_exit)(X).

<a id="turns_at"></a>`turns_at`(X) either:

1. if [`under_test`](js-guards.rofl.md#under_test)(X) in the walk;
2. if X [follows an abrupt completion](js-controlflow.rofl.md#after_abrupt).

<a id="on_a_member"></a>`on_a_member`(C) if all of:
  - [`loaned_call`](#loaned_call)(C);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`a_mem`](js-walk-sources.rofl.md#a_mem)(N).

<a id="class_says"></a>`class_says`(CD, G) either:

1. if a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and G, and G [is a function](js-text.rofl.md#is_fn);
2. if a class CD [keeps](js-walk-language.rofl.md#kept) some key and G, and [`of_class`](#of_class)(CD, G).

> (nor is `this.was = this.send; this.send = wrap.call(this)` another answer: what wrap gives back lies over the method it was put aside for)

<a id="wraps_it"></a>`wraps_it`(G, M) if all of:
  - [`puts_aside`](#puts_aside)(CD, K, X);
  - [`runs`](js-callgraph.rofl.md#runs)(X, B) in the walk;
  - B [gives back](js-text.rofl.md#ret) a node Y;
  - Y [holds the node](js-dataflow.rofl.md#node_of) G;
  - [`look`](js-walk-objects.rofl.md#look)(CD, K, M);
  - M differs from G.

<a id="puts_aside"></a>`puts_aside`(CD, K, X) if all of:
  - [`sets_this`](js-text.rofl.md#sets_this)(CD, W, V);
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) V and K;
  - W differs from K;
  - [`sets_this`](js-text.rofl.md#sets_this)(CD, K, X);
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) some node.

> `this.timing?.start()`: nothing at all is one of the answers, and whether it is, the one who filled the field knows

`open_call`(C), in the walk if all of:
  - [`answer`](#answer)(C, something);
  - [`executes_if`](#executes_if)(C, O, `defined`);
  - [`loaned`](#loaned)(O, something).

<a id="answer"></a>`answer`(C, G) either:

1. if all of:
   - [`loaned_call`](#loaned_call)(C);
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - unless [`box_builds`](js-walk-container.rofl.md#box_builds)(C, G);
2. if [`cb_loaned`](#cb_loaned)(C, I) and [`hruns`](js-walk.rofl.md#hruns)(C, I, G).

<a id="loaned_call"></a>`loaned_call`(C) either:

1. if all of:
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`loaned`](#loaned)(X, something);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
2. if all of:
   - a node C [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`loaned`](#loaned)(X, something);
   - [`a_mem`](js-walk-sources.rofl.md#a_mem)(C);
   - unless some invocation [calls what is at](js-jsx.rofl.md#callee) C;
3. if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N and [`loaned`](#loaned)(N, `handed`).

> `const job = this.jobs.shift(); job(done)`, `const builder = this.command.builder; builder(yargs)`: what others left with its
> object, called under a name or a cast, `(this.found as Found)(word)` (`this.ask.bind(this)` is its own, and no such)

`loaned_call`(C) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - [`left_with`](#left_with)(N);
  - unless [`a_mem`](js-walk-sources.rofl.md#a_mem)(N).

<a id="left_with"></a>`left_with`(X) either:

1. if a node X [reads the key](js-bundles.rofl.md#mem) of a node Y some key and [`loaned`](#loaned)(Y, `own`);
2. if all of:
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, Y, something) in the walk;
   - [`of_own`](js-walk-sources.rofl.md#of_own)(X);
3. if all of:
   - a node X [is the value of](js-bundles.rofl.md#takes) a node Y;
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, Y, something) in the walk;
   - Y [reads the key](js-bundles.rofl.md#mem) of some node some key;
   - unless X [calls what is at](js-jsx.rofl.md#callee) some node;
4. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`left_with`](#left_with)(Y);
5. if [`same`](js-libraries.rofl.md#same)(X, Y) and [`left_with`](#left_with)(Y).

> (`for (const c of this.checks.list) c(this)`, `this.checks.list.shift()?.(this)`: the list lies in a helper the object keeps)

`left_with`(X) if [`far_el`](js-walk-forms.rofl.md#far_el)(X, Y) and [`left_with`](#left_with)(Y).

`loaned_call`(C) either:

1. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - [`own_key`](js-dataflow.rofl.md#own_key)(something, N, something) in the walk;
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - unless [`member_or_fn`](js-walk-objects.rofl.md#member_or_fn)(G);
2. if [`cb_loaned`](#cb_loaned)(C, something).

> `this.save()` that heirs say each in its own way: which of them this is, who made the object knows

`loaned_call`(C) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node T some key;
  - T [is the this of](js-text.rofl.md#this_of) some function.

> WHAT IT DOES WHERE NOBODY SAYS OTHERWISE: `this.lookup = opts.lookup ?? this.#ask`, `load(url, { agent = shared() })`, then
> `agent.send(url)`. Which one a caller brings is open, and the one written as the default is the code's own choice: a call of nothing said
> runs it. The default D is asked apart, by `dc(C, D)`, the call C where D is what there is; where D may be several, what every one of them does
> (what a test puts there, `setShared(new Mock())`, is no choice of the code)

<a id="by_default"></a>`by_default`(F, D, E) if [`default_does`](#default_does)(C, D, E) and [`does_it`](#does_it)(C, F).

<a id="default_does"></a>`default_does`(C, D, E) if all of:
  - [`one_does`](#one_does)(C, D, something, E);
  - [`of_default`](#of_default)(C, D, N);
  - at least N of G such that ([`one_does`](#one_does)(C, D, G, E)).

`by_default`(F, D, E) either:

1. if all of:
   - [`by_default`](#by_default)(G, D, E);
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - [`does_it`](#does_it)(C, F);
   - unless [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk;
   - unless [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
   - unless [`brings_own`](#brings_own)(F, D);
2. if all of:
   - [`by_default`](#by_default)(G, D, E);
   - [`does_too`](#does_too)(something, F, G);
   - unless [`brings_own`](#brings_own)(F, D).

<a id="does_out"></a>`does_out`(F, E) either:

1. if [`fe`](#fe)(F, E);
2. if [`by_default`](#by_default)(F, something, E).

> `load(url, { agent: new Mock() })`: he who brings his own does not do what the default does

<a id="brings_own"></a>`brings_own`(F, D) either:

1. if all of:
   - [`default_slot`](#default_slot)(D, M, I, "");
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(X, M);
   - an invocation X [gets](js-jsx.rofl.md#arg) at an index I a node V;
   - [`own_thing`](#own_thing)(V);
   - [`does_it`](#does_it)(X, F);
2. if all of:
   - [`default_slot`](#default_slot)(D, M, I, K);
   - [`could_enter`](js-named-calls.rofl.md#could_enter)(X, M);
   - [`handed_at`](js-fields.rofl.md#handed_at)(X, I, O) in the walk;
   - [`has`](js-jsx.rofl.md#has)(O, K, V);
   - [`own_thing`](#own_thing)(V);
   - [`does_it`](#does_it)(X, F).

<a id="default_slot"></a>`default_slot`(D, M, I, N) either:

1. if [`x_pdef`](js-text.rofl.md#x_pdef)(M, I, D), [`default_val`](#default_val)(D), and N is "";
2. if all of:
   - [`default_at`](#default_at)(D);
   - [`logical`](#logical)(something, something, L, D);
   - [`brought_as`](#brought_as)(L, M, I, N);
3. if all of:
   - [`default_at`](#default_at)(D);
   - some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and T;
   - [`assign`](#assign)(something, T, D);
   - [`brought_as`](#brought_as)(T, M, I, N).

> `brought_as(L, M, I, K)`: L is what M was handed as I, or what stands in that under K

<a id="brought_as"></a>`brought_as`(L, M, I, N) either:

1. if [`is_param`](js-dataflow.rofl.md#is_param)(L, M, I) in the walk and N is "";
2. if L [reads the key](js-bundles.rofl.md#mem) of a node X N and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

<a id="own_thing"></a>`own_thing`(V) either:

1. if a node V [makes an object of](js-jsx.rofl.md#new) some class;
2. if V [is a function](js-text.rofl.md#is_fn);
3. if [`has`](js-jsx.rofl.md#has)(V, something, something);
4. if a node V [is the value of](js-bundles.rofl.md#takes) a node Y and [`own_thing`](#own_thing)(Y).

<a id="one_does"></a>`one_does`(C, D, G, E) if [`default_way`](#default_way)(C, D, G) and [`does_out`](#does_out)(G, E).

`one_does`(C, D, on(G, CD), E) if [`default_class`](#default_class)(C, D, G, CD) and [`does_out`](#does_out)(G, E).

`one_does`(C, D, on(G, CD), E) if [`default_class`](#default_class)(C, D, G, CD) and [`as_heir`](#as_heir)(G, CD, E).

> (a method its heirs finish is one way for each class of object it may be run on there)

<a id="default_way"></a>`default_way`(C, D, N) either:

1. if [`default_class`](#default_class)(C, D, G, CD) and N is on(G, CD);
2. if [`default_run`](#default_run)(C, D, N), unless [`default_classed`](#default_classed)(C, D, N).

<a id="default_classed"></a>`default_classed`(C, D, G) if [`default_class`](#default_class)(C, D, G, something).

<a id="default_class"></a>`default_class`(C, D, G, CD) either:

1. if all of:
   - [`default_run`](#default_run)(C, D, G);
   - [`by_heir`](#by_heir)(G);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, G, dq(C, D));
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class CD;
   - O differs from any(CD);
2. if all of:
   - [`default_run`](#default_run)(C, D, G);
   - [`by_heir`](#by_heir)(G);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, G, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(dc(C, D)));
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class CD;
   - O differs from any(CD).

<a id="of_default"></a>`of_default`(C, D, N) if [`default_way`](#default_way)(C, D, something) and N is the number of G such that ([`default_way`](#default_way)(C, D, G)).

<a id="many_ways"></a>`many_ways`(C) either:

1. if [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
2. if [`open_class`](#open_class)(C).

<a id="runs_default"></a>`runs_default`(C, G, D) if [`runs`](js-callgraph.rofl.md#runs)(dc(C, D), G) in the walk.

<a id="way_code"></a>`way_code`(C, G) if all of:
  - [`many_ways`](#many_ways)(C);
  - [`enters`](js-walk.rofl.md#enters)(C, G);
  - unless [`in_tests`](js-walk-tables.rofl.md#in_tests)(G).

<a id="default_run"></a>`default_run`(C, D, G) if all of:
  - [`way_code`](#way_code)(C, G);
  - [`runs_default`](#runs_default)(C, G, D);
  - [`at`](#at)(C, File, something);
  - [`at`](#at)(D, File, something).

> (`this.lookup = opts.lookup ?? this.#ask`, a method of its own)

`default_run`(C, D, G) if all of:
  - [`many_ways`](#many_ways)(C);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) N and K;
  - CD [keeps](js-walk-language.rofl.md#kept) K and L;
  - [`logical`](#logical)(L, something, something, D);
  - [`default_at`](#default_at)(D);
  - a node D [holds the node](js-dataflow.rofl.md#node_of) G;
  - [`answer`](#answer)(C, G).

A node D is asked a job E either:

1. if all of:
   - [`default_val`](#default_val)(D);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(D, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
   - E is run(dc(C, D));
2. if all of:
   - [`default_tok`](#default_tok)(D, T);
   - [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, run(C));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) some node;
   - E is run(dc(C, D));
3. if all of:
   - [`default_tok`](#default_tok)(D, R);
   - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) run(an invocation C);
   - C [calls what is at](js-jsx.rofl.md#callee) some node;
   - E is run(dc(C, D));
4. if all of:
   - [`default_tok`](#default_tok)(D, R);
   - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) to(a node N);
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
   - E is run(dc(C, D));
5. if all of:
   - [`default_val`](#default_val)(D);
   - [`does_few`](js-walk-questions.rofl.md#does_few)(D, at(K, to(N)));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - E is at(K, dq(C, D));
6. if all of:
   - [`default_tok`](#default_tok)(D, T);
   - [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, at(K, to(N)));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - E is at(K, dq(C, D));
7. if all of:
   - [`default_tok`](#default_tok)(D, R);
   - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) at(K, to(a node N));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) N;
   - E is at(K, dq(C, D)).

`plain_t`(dq(C, D)) if dq(C, D) [hands on](js-libraries.rofl.md#jobs) some job.

> (the tokens D is asked by, and those they go on to)

<a id="default_tok"></a>`default_tok`(D, T) if [`default_val`](#default_val)(D) and [`does_tok`](js-walk-questions.rofl.md#does_tok)(D, T).

`default_tok`(D, U) if all of:
  - [`default_tok`](#default_tok)(D, T);
  - [`jobs_few`](js-walk-questions.rofl.md#jobs_few)(T, U);
  - a job U [is a job of its own](js-walk-questions.rofl.md#tok).

`default_tok`(D, U) if all of:
  - [`default_tok`](#default_tok)(D, R);
  - a job R [hands on under its key](js-named-calls.rofl.md#rd_in) U;
  - U [is a job of its own](js-walk-questions.rofl.md#tok).

`default_tok`(D, U) if [`default_tok`](#default_tok)(D, R) and [`goes_to_rd`](js-named-calls.rofl.md#goes_to_rd)(R, U).

> (`rows[i] ||= make()` keeps what it made: nobody is asked there whether he has one of his own)
> (`this._request ?? this.response`, `this._request ?? this`: what is read off an object is what it holds by then, no choice of the code)
> (and `null`, `''`, `[]`, `{}` do nothing, and `ast || source`, a parameter, was handed in as well; of `a ? b : c` neither is the one)

<a id="default_val"></a>`default_val`(D) if all of:
  - [`default_at`](#default_at)(D);
  - unless D [selects](js-dataflow.rofl.md#selects) some key;
  - unless [`mark`](#mark)(D, `this`);
  - unless [`default_idle`](#default_idle)(D).

<a id="default_idle"></a>`default_idle`(D) either:

1. if [`default_at`](#default_at)(D) and [`literal`](#literal)(D, something);
2. if [`default_at`](#default_at)(D) and [`array`](#array)(D);
3. if [`default_at`](#default_at)(D) and some function [uses](js-dataflow.rofl.md#param_use) some name at D;
4. if all of:
   - [`default_at`](#default_at)(D);
   - D [is an object literal](js-dataflow.rofl.md#obj_lit);
   - unless [`literal_part`](js-callgraph.rofl.md#literal_part)(D, something);
5. if [`default_at`](#default_at)(D) and [`assign`](#assign)(D, something, something);
6. if [`default_at`](#default_at)(D) and [`gives`](#gives)(D, something) in the value.

<a id="default_at"></a>`default_at`(D) either:

1. if all of:
   - [`logical`](#logical)(E, "??" or "||", L, D);
   - [`brought_as`](#brought_as)(L, something, something, something);
   - unless [`assign`](#assign)(E, something, something);
2. if [`x_pdef`](js-text.rofl.md#x_pdef)(something, something, D);
3. if some node [holds in its pattern](js-dataflow.rofl.md#pat_in) some pattern and T, and [`assign`](#assign)(something, T, D).

> `client.link = v2 ? connectV2() : connectV1()`, `client.link.write()`: nobody handed these in, whoever filled the field chose
> among its own, so all of them are what the call does. One loaned thing put under the name anywhere, and it is open again

<a id="own_choice"></a>`own_choice`(C) if all of:
  - [`of_field`](#of_field)(C, Q);
  - [`put_under`](#put_under)(Q, something);
  - unless [`lent_under`](#lent_under)(Q).

<a id="of_field"></a>`of_field`(C, Q) if all of:
  - [`loaned_call`](#loaned_call)(C);
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
  - X [reads the key](js-bundles.rofl.md#mem) of some node a key Q.

<a id="field_name"></a>`field_name`(Q) if [`of_field`](#of_field)(something, Q).

<a id="put_under"></a>`put_under`(Q, V) either:

1. if [`field_name`](#field_name)(Q) and [`puts`](js-bundles.rofl.md#puts)(something, Q, V);
2. if [`field_name`](#field_name)(Q), and some class [keeps](js-walk-language.rofl.md#kept) Q and V.

<a id="lent_under"></a>`lent_under`(Q) if [`put_under`](#put_under)(Q, V) and [`loaned`](#loaned)(V, something).

> WHAT A METHOD DOES FOR ITS HEIR: `dispatch() { this.send() }`, `send` said by each heir. `as_heir(M, D, E)`: run on an object of
> the class D the method M does E. The method is said to do it, as one of its heirs does; who runs it on an object
> of a class he knows gets what that class does, and no other caller gets anything of it

<a id="as_heir"></a>`as_heir`(F, D, E) either:

1. if all of:
   - [`does_out`](#does_out)(G, E);
   - [`heir_says`](#heir_says)(C, D, G);
   - [`does_it`](#does_it)(C, F);
2. if all of:
   - [`as_heir`](#as_heir)(G, D, E);
   - [`heir_says`](#heir_says)(C, D, G);
   - [`does_it`](#does_it)(C, F).

<a id="heir_says"></a>`heir_says`(C, D, G) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node T a key K;
  - T [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - a class D [stands on](js-walk-objects.rofl.md#above) CD;
  - [`look`](js-walk-objects.rofl.md#look)(D, K, G);
  - [`enters`](js-walk.rofl.md#enters)(C, G).

`te`(F, E) if all of:
  - [`as_heir`](#as_heir)(M, D, E);
  - [`on_class`](#on_class)(C, M, D);
  - [`does_it`](#does_it)(C, F);
  - unless [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
  - unless [`open_class`](#open_class)(C).

> (of a thing it was handed, or keeps in a field others fill, and objects of several classes come there, who handed it says which)

<a id="open_class"></a>`open_class`(C) if all of:
  - [`brought_in`](js-taint.rofl.md#brought_in)(C) in the walk;
  - N is the number of D such that ([`on_class`](#on_class)(C, something, D));
  - N > 1.

`brought_in`(C), in the walk either:

1. if [`on_class`](#on_class)(C, something, something) and [`param_run`](#param_run)(C, something, something);
2. if all of:
   - [`on_class`](#on_class)(C, something, something);
   - [`of_field`](#of_field)(C, Q);
   - [`lent_under`](#lent_under)(Q).

> `items.map((x) => this.order(x))`, `new Promise((ok) => this.run(ok))`: the function written here and run here is the method's own body

`as_heir`(F, D, E) if [`as_heir`](#as_heir)(G, D, E) and [`its_body`](#its_body)(F, G).

<a id="by_heir"></a>`by_heir`(F) if [`by_heir`](#by_heir)(G) and [`its_body`](#its_body)(F, G).

<a id="its_body"></a>`its_body`(F, G) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, G);
  - [`own_cb`](#own_cb)(C, I);
  - [`does_it`](#does_it)(C, F);
  - F [is nearest to](#nearest_v) a node G.

> `new Env()`, whose class only says `init` and leaves the constructor above to call it: the class made is said right here

<a id="on_class"></a>`on_class`(C, M, D) if all of:
  - [`new_of`](js-callgraph.rofl.md#new_of)(C, D) in the flow;
  - [`by_heir`](#by_heir)(M);
  - [`enters`](js-walk.rofl.md#enters)(C, M).

> `super()` runs the constructor above on an object of the class that calls it, or of an heir of that class

`heir_says`(S, D, M) if all of:
  - [`super_call`](js-walk-language.rofl.md#super_call)(S, M);
  - [`x_fn`](js-text.rofl.md#x_fn)(S, F);
  - a class CD [is built by](js-prototypes.rofl.md#ctor) F;
  - a class D [stands on](js-walk-objects.rofl.md#above) CD.

`by_heir`(F) either:

1. if all of:
   - [`heir_says`](#heir_says)(C, something, something);
   - [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
   - [`does_it`](#does_it)(C, F);
2. if all of:
   - [`by_heir`](#by_heir)(G);
   - [`heir_says`](#heir_says)(C, something, G);
   - [`does_it`](#does_it)(C, F).

`on_class`(C, M, D) either:

1. if all of:
   - [`by_heir`](#by_heir)(M);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, M, to(N));
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class D;
   - O differs from any(D);
2. if all of:
   - [`by_heir`](#by_heir)(M);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, M, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - an object O [is made of](js-walk-objects.rofl.md#class_of) a class D;
   - O differs from any(D).

> WHO HANDS A THING KNOWS WHAT IT IS: `send(this, opts)`, `send(d) { d.dispatch() }`. `runs_under(F, I, K, S)`: F runs at S the method
> K of its parameter I. Which `dispatch` that is, S does not say (it is open), and the one who hands `this` or a new thing does

<a id="runs_under"></a>`runs_under`(B, I, K, C) if all of:
  - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node X a key K;
  - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk;
  - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
  - [`at_once_in`](#at_once_in)(F, B);
  - [`run_by`](#run_by)(B, M).

`runs_under`(B, I, K, S) if all of:
  - [`param_given`](#param_given)(C, J, M, I);
  - [`asks_under`](#asks_under)(C, J, K, S);
  - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
  - [`at_once_in`](#at_once_in)(F, B);
  - [`run_by`](#run_by)(B, M).

<a id="asks_under"></a>`asks_under`(C, J, K, S) if all of:
  - [`enters`](js-walk.rofl.md#enters)(C, G);
  - [`runs_under`](#runs_under)(G, J, K, S);
  - unless [`open_call`](js-answers.rofl.md#open_call)(C) in the walk.

`hands_key`(X, Y, K, S), in the walk if [`asks_under`](#asks_under)(X, I, K, S) and an invocation X [gets](js-jsx.rofl.md#arg) at an index I a node Y.

`heir_says`(X, D, H) if all of:
  - [`hands_key`](js-guards.rofl.md#hands_key)(X, Y, K, S) in the walk;
  - a node Y [is the this of the class](js-prototypes.rofl.md#in_class) CD;
  - a class D [stands on](js-walk-objects.rofl.md#above) CD;
  - [`look`](js-walk-objects.rofl.md#look)(D, K, H);
  - [`enters`](js-walk.rofl.md#enters)(S, H).

`given_run`(X, D, H), in the walk if all of:
  - [`hands_key`](js-guards.rofl.md#hands_key)(X, Y, K, S) in the walk;
  - [`given_new`](#given_new)(Y, D);
  - [`look`](js-walk-objects.rofl.md#look)(D, K, H);
  - [`enters`](js-walk.rofl.md#enters)(S, H).

<a id="given_new"></a>`given_new`(X, D) either:

1. if [`hands_key`](js-guards.rofl.md#hands_key)(something, X, something, something) in the walk and [`new_of`](js-callgraph.rofl.md#new_of)(X, D) in the flow;
2. if all of:
   - [`hands_key`](js-guards.rofl.md#hands_key)(something, X, something, something) in the walk;
   - X [is the value of](js-bundles.rofl.md#takes) a node Y;
   - [`new_of`](js-callgraph.rofl.md#new_of)(Y, D) in the flow;
3. if all of:
   - [`hands_key`](js-guards.rofl.md#hands_key)(something, X, something, something) in the walk;
   - a class CD [reads its own key](js-walk-objects.rofl.md#own_mem) X and Q;
   - CD [keeps](js-walk-language.rofl.md#kept) Q and V;
   - [`new_of`](js-callgraph.rofl.md#new_of)(V, D) in the flow.

`does_too`(X, F, H) if [`given_run`](js-answers.rofl.md#given_run)(X, something, H) in the walk and [`does_it`](#does_it)(X, F).

`te`(F, E) if all of:
  - [`as_heir`](#as_heir)(H, D, E);
  - [`given_run`](js-answers.rofl.md#given_run)(X, D, H) in the walk;
  - [`does_it`](#does_it)(X, F).

<a id="cb_loaned"></a>`cb_loaned`(C, I) if all of:
  - [`own_cb`](#own_cb)(C, I);
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X;
  - [`loaned`](#loaned)(X, something);
  - unless [`x_then`](js-text.rofl.md#x_then)(C, something, something).

<a id="loaned"></a>`loaned`(X, N) either:

1. if [`a_param`](js-walk-objects.rofl.md#a_param)(X) and N is `handed`;
2. if [`rest`](js-text.rofl.md#rest)(X, something, something) and N is `handed`;
3. if [`each_of`](js-effect-under.rofl.md#each_of)(X, something, something) in the walk and N is `handed`.

> an element of a list that is not written in sight: `const [f] = queue.shift(); f()`

`loaned`(X, N) either:

1. if all of:
   - a node X [is an element of](js-text.rofl.md#elof) a node Y;
   - N is `handed`;
   - unless [`in_sight`](js-prototypes.rofl.md#in_sight)(Y);
2. if [`of_own`](js-walk-sources.rofl.md#of_own)(X) and N is `own`;
3. if a node X [is the value of](js-bundles.rofl.md#takes) a node Y and [`loaned`](#loaned)(Y, N);
4. if [`element_of`](js-named-calls.rofl.md#element_of)(X, Y) and [`loaned`](#loaned)(Y, N);
5. if [`far_el`](js-walk-forms.rofl.md#far_el)(X, Y), [`loaned`](#loaned)(Y, `own`), and N is `own`;
6. if [`same`](js-libraries.rofl.md#same)(X, Y) and [`loaned`](#loaned)(Y, N).

> what stands in it came with it: `const { observer } = queue[i]; observer.end()`

`loaned`(X, H) if a node X [reads the key](js-bundles.rofl.md#mem) of a node Y some key and [`loaned`](#loaned)(Y, H).

> a function that gives back what is not its own (`this.provider(uri)`, `getLogger()`) lends it on; what it was handed by
> this very call and gives back is as loaned as it was here

`loaned`(C, H) either:

1. if [`lends`](#lends)(F, H) and [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
2. if [`gets_back`](#gets_back)(C, X) and [`loaned`](#loaned)(X, H).

<a id="lends"></a>`lends`(F, H) either:

1. if all of:
   - [`x_ret`](js-text.rofl.md#x_ret)(F, Y);
   - [`loaned`](#loaned)(Y, H);
   - unless [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, something) in the walk;
2. if all of:
   - [`x_ret`](js-text.rofl.md#x_ret)(F, Y);
   - [`is_param`](js-dataflow.rofl.md#is_param)(Y, M, something) in the walk;
   - M differs from F;
   - H is `handed`.

<a id="gets_back"></a>`gets_back`(C, X) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(C, F) in the walk;
  - [`gives_handed`](js-taint.rofl.md#gives_handed)(F, I) in the walk;
  - an invocation C [gets](js-jsx.rofl.md#arg) at an index I a node X.

`gives_handed`(F, I), in the walk if [`x_ret`](js-text.rofl.md#x_ret)(F, Y) and [`is_param`](js-dataflow.rofl.md#is_param)(Y, F, I) in the walk.

> `retry(save)` does what save does, and retry, which only runs what it is handed, does not, nor its other callers.
> `run_arg(M, I)`: M itself runs its parameter I, or a function under a key of it, before the call of M is over; so does
> one that hands it on to such a function. A function M only keeps (`emitter.event(f)`) is not run by who hands it over.

`does_too`(X, F, G) if [`hands_run`](#hands_run)(X, G) and [`does_it`](#does_it)(X, F).

<a id="param_run"></a>`param_run`(C, M, I) either:

1. if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N and [`is_param`](js-dataflow.rofl.md#is_param)(N, M, I) in the walk;
2. if all of:
   - an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N;
   - N [reads the key](js-bundles.rofl.md#mem) of a node X some key;
   - [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

> `const it = wrap(iteratee)`, wrap giving back what it was handed: to run `it`, or to hand it on, is to do so with the parameter

<a id="back_param"></a>`back_param`(W, M, I) if [`gets_back`](#gets_back)(W, X) and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

`back_param`(N, M, I) if a node N [is the value of](js-bundles.rofl.md#takes) a node W and [`back_param`](#back_param)(W, M, I).

`param_run`(C, M, I) if an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N and [`back_param`](#back_param)(N, M, I).

<a id="param_given"></a>`param_given`(C, J, M, I) either:

1. if an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node X and [`back_param`](#back_param)(X, M, I);
2. if an invocation C [gets](js-jsx.rofl.md#arg) at an index J a node X and [`is_param`](js-dataflow.rofl.md#is_param)(X, M, I) in the walk.

<a id="run_arg"></a>`run_arg`(B, I) either:

1. if all of:
   - [`param_run`](#param_run)(C, M, I);
   - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
   - [`at_once_in`](#at_once_in)(F, B);
   - [`run_by`](#run_by)(B, M);
2. if all of:
   - [`param_given`](#param_given)(C, J, M, I);
   - [`arg_runs`](#arg_runs)(C, J);
   - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
   - [`at_once_in`](#at_once_in)(F, B);
   - [`run_by`](#run_by)(B, M);
3. if all of:
   - [`param_given`](#param_given)(C, J, M, I);
   - [`own_cb`](#own_cb)(C, J);
   - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
   - [`at_once_in`](#at_once_in)(F, B);
   - [`run_by`](#run_by)(B, M).

<a id="arg_runs"></a>`arg_runs`(C, J) if [`could_enter`](js-named-calls.rofl.md#could_enter)(C, M) and [`run_arg`](#run_arg)(M, J).

> a callback M hands to the host to be run at once, or to `then`, is M's own body

<a id="run_by"></a>`run_by`(M, M) if [`is_param`](js-dataflow.rofl.md#is_param)(something, M, something) in the walk.

<a id="at_once_in"></a>`at_once_in`(M, N) either:

1. if [`is_param`](js-dataflow.rofl.md#is_param)(something, M, something) in the walk and N is M;
2. if all of:
   - [`at_once_in`](#at_once_in)(F, N);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, F);
   - [`hruns`](js-walk.rofl.md#hruns)(X, I, M);
   - [`own_cb`](#own_cb)(X, I).

> `(async () => { await cb(x); })()`, a function written to be run on the spot

`at_once_in`(H, M) if all of:
  - [`at_once_in`](#at_once_in)(F, M);
  - [`x_fn`](js-text.rofl.md#x_fn)(X, F);
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node H;
  - H [is a function](js-text.rofl.md#is_fn).

<a id="own_cb"></a>`own_cb`(X, I) either:

1. if [`x_cb`](js-libraries.rofl.md#x_cb)(X, I, `at_once` or `at_once_caught`);
2. if [`x_then`](js-text.rofl.md#x_then)(X, something, something) and X [gets](js-jsx.rofl.md#arg) at I some node.

`handed_at`(X, I, G), in the walk either:

1. if an invocation X [gets](js-jsx.rofl.md#arg) at an index I a node G;
2. if [`handed_at`](js-fields.rofl.md#handed_at)(X, I, E) in the walk and a node E [is the value of](js-bundles.rofl.md#takes) a node G;
3. if [`handed_at`](js-fields.rofl.md#handed_at)(X, I, E) in the walk and [`imp`](js-text.rofl.md#imp)(E, G).

`handed_fn`(X, I, G), in the walk either:

1. if [`handed_at`](js-fields.rofl.md#handed_at)(X, I, G) in the walk and G [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - [`handed_at`](js-fields.rofl.md#handed_at)(X, I, O) in the walk;
   - [`has`](js-jsx.rofl.md#has)(O, something, G);
   - G [is a function](js-text.rofl.md#is_fn).

<a id="hands_run"></a>`hands_run`(X, G) if [`handed_fn`](js-callgraph.rofl.md#handed_fn)(X, I, G) in the walk and [`arg_runs`](#arg_runs)(X, I).

`handed_run`(C, G), in the walk either:

1. if all of:
   - [`param_run`](#param_run)(C, something, something);
   - [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk;
   - [`hands_run`](#hands_run)(something, G);
2. if [`held_run`](#held_run)(something, C, G);
3. if all of:
   - [`handed_to_new`](#handed_to_new)(X, G);
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
   - [`of_class`](#of_class)(X, F).

<a id="handed_to_new"></a>`handed_to_new`(X, G) if all of:
  - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(E, something, G) in the walk;
  - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
  - CD [stands on](js-walk-objects.rofl.md#above) a class X.

> A FUNCTION MADE AROUND THE ONE IT WAS HANDED (`const save = once(f)`, `const { again } = useStore(load)`): what M gives back
> runs M's parameter I, `run_arg(made(M, K), I)`, K the key it stands under in what M returns, `""` the function itself. So
> who runs what THIS call of M gave does what f does, and no user of another one.

<a id="gives"></a>`gives`(M, G) either:

1. if [`is_param`](js-dataflow.rofl.md#is_param)(something, M, something) in the walk and [`x_ret`](js-text.rofl.md#x_ret)(M, G);
2. if [`gives`](#gives)(M, E) and a node E [is the value of](js-bundles.rofl.md#takes) G.

<a id="gives_out"></a>`gives_out`(M, N, G) either:

1. if [`gives`](#gives)(M, G), G [is a function](js-text.rofl.md#is_fn), and N is "";
2. if all of:
   - [`gives`](#gives)(M, O);
   - [`has`](js-jsx.rofl.md#has)(O, N, E);
   - E [is a function](js-text.rofl.md#is_fn);
   - G is E;
3. if all of:
   - [`gives`](#gives)(M, O);
   - [`has`](js-jsx.rofl.md#has)(O, N, E);
   - a node E [is the value of](js-bundles.rofl.md#takes) G;
   - G [is a function](js-text.rofl.md#is_fn).

`run_by`(made(M, K), M) if [`gives_out`](#gives_out)(M, K, something).

`at_once_in`(G, N) either:

1. if [`gives_out`](#gives_out)(M, K, G) and N is made(M, K);
2. if all of:
   - [`at_once_in`](#at_once_in)(F, N);
   - [`run_by`](#run_by)(N, something);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, F);
   - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(X, I, G) in the walk;
   - [`arg_runs`](#arg_runs)(X, I).

<a id="run_made"></a>`run_made`(M, K, I) if [`run_arg`](#run_arg)(B, I) and B is made(M, K).

<a id="made_around"></a>`made_around`(W, K, I) if [`run_made`](#run_made)(M, K, I) and [`could_enter`](js-named-calls.rofl.md#could_enter)(W, M).

<a id="made_key"></a>`made_key`(W, K) if [`made_around`](#made_around)(W, K, something).

> what is asked of the function under K: the walk's own answers about the call W

<a id="made_ask"></a>`made_ask`(W, N, J) either:

1. if [`made_key`](#made_key)(W, ""), [`asked_of`](#asked_of)(W, J), and N is "";
2. if [`made_key`](#made_key)(W, N) and [`asked_of`](#asked_of)(W, at(N, J));
3. if all of:
   - [`asked_of`](#asked_of)(W, T);
   - a job T [leads to the key](js-walk-questions.rofl.md#leads) N;
   - [`made_key`](#made_key)(W, N);
   - J is rd(T, K).

`obj_key`(K) if [`made_key`](#made_key)(something, K).

<a id="made_job"></a>`made_job`(W, K, to(N)) if [`made_ask`](#made_ask)(W, K, R) and [`reader`](js-walk-questions.rofl.md#reader)(R, N).

`looked`(T) if [`made_ask`](#made_ask)(something, something, T).

`made_job`(W, K, J) either:

1. if [`made_ask`](#made_ask)(W, K, J);
2. if [`made_ask`](#made_ask)(W, K, T) and [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, J).

<a id="runs_made"></a>`runs_made`(X, W, K) either:

1. if [`made_job`](#made_job)(W, K, run(X));
2. if [`made_job`](#made_job)(W, K, to(N)) and X [calls what is at](js-jsx.rofl.md#callee) a node N;
3. if [`made_job`](#made_job)(W, K, hrun(X, I)) and [`own_cb`](#own_cb)(X, I).

<a id="runs_kept"></a>`runs_kept`(X, G) if all of:
  - [`runs_made`](#runs_made)(X, W, K);
  - [`made_around`](#made_around)(W, K, I);
  - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(W, I, G) in the walk.

`does_too`(X, F, G) if all of:
  - [`runs_kept`](#runs_kept)(X, G);
  - [`does_it`](#does_it)(X, F);
  - unless [`open_call`](js-answers.rofl.md#open_call)(X) in the walk.

`handed_run`(C, G), in the walk if all of:
  - [`param_run`](#param_run)(C, something, something);
  - [`runs`](js-callgraph.rofl.md#runs)(C, G) in the walk;
  - [`kept_by`](#kept_by)(something, G).

<a id="kept_by"></a>`kept_by`(H, G) if all of:
  - [`made_around`](#made_around)(W, K, I);
  - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(W, I, G) in the walk;
  - [`enters`](js-walk.rofl.md#enters)(W, M);
  - [`gives_out`](#gives_out)(M, K, H).

> a call that enters H and whose maker nobody knows may run any of them

`does_too`(X, F, G) if all of:
  - [`kept_by`](#kept_by)(H, G);
  - [`enters`](js-walk.rofl.md#enters)(X, H);
  - [`does_it`](#does_it)(X, F);
  - unless [`made_known`](#made_known)(X, H);
  - unless [`open_call`](js-answers.rofl.md#open_call)(X) in the walk.

<a id="made_known"></a>`made_known`(X, H) if all of:
  - [`runs_made`](#runs_made)(X, W, K);
  - [`enters`](js-walk.rofl.md#enters)(W, M);
  - [`gives_out`](#gives_out)(M, K, H).

> A FUNCTION AN OBJECT WAS HANDED is run for that object alone: `held_run(O, C, G)`, the call C in the body of O's class runs
> G, a listener put into the emitter O or an option O was made with. So neither C nor the method it stands in does what G
> does, but whoever runs that method on O has: `onSaved.fire()` runs the listeners of onSaved, and no other `fire` does.

<a id="held_run"></a>`held_run`(O, C, G) either:

1. if [`ran_on`](js-walk-objects.rofl.md#ran_on)(O, C, G);
2. if [`made_with`](js-taint.rofl.md#made_with)(O, CD, G) in the walk and [`calls_from`](#calls_from)(CD, G, C).

<a id="calls_from"></a>`calls_from`(CD, G, C) if all of:
  - [`of_class`](#of_class)(CD, F);
  - [`x_fn`](js-text.rofl.md#x_fn)(C, F);
  - [`could_enter`](js-named-calls.rofl.md#could_enter)(C, G).

`made_with`(O, X, G), in the walk if all of:
  - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(E, something, G) in the walk;
  - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
  - [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, O);
  - CD [stands on](js-walk-objects.rofl.md#above) a class X.

> made by a function that hands its own argument on: `derived(f)` is `new Derived(f)`

`made_with`(O, X, G), in the walk if all of:
  - [`made_by`](#made_by)(O, C, E);
  - [`param_given`](#param_given)(E, something, something, I);
  - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(C, I, G) in the walk;
  - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
  - CD [stands on](js-walk-objects.rofl.md#above) a class X.

<a id="made_by"></a>`made_by`(o(C, W, E), C, E) if [`obj_new`](js-walk-objects.rofl.md#obj_new)(E, o(C, W, E)).

<a id="of_class"></a>`of_class`(CD, F) if a class CD [holds for its objects](js-prototypes.rofl.md#field) some key and F, and F [is a function](js-text.rofl.md#is_fn).

`of_class`(CD, F) if a class CD [is built by](js-prototypes.rofl.md#ctor) F.

`of_class`(CD, H) if all of:
  - [`of_class`](#of_class)(CD, F);
  - F [is nearest to](#nearest_v) a node H;
  - H [is a function](js-text.rofl.md#is_fn).

<a id="leads_to_run"></a>`leads_to_run`(F, C) if [`held_run`](#held_run)(something, C, something) and [`x_fn`](js-text.rofl.md#x_fn)(C, F).

`leads_to_run`(M, C) if all of:
  - [`leads_to_run`](#leads_to_run)(F, C);
  - [`could_enter`](js-named-calls.rofl.md#could_enter)(X, F);
  - [`x_fn`](js-text.rofl.md#x_fn)(X, M);
  - [`of_class`](#of_class)(CD, M);
  - [`of_class`](#of_class)(CD, F).

`leads_to_run`(M, C) if all of:
  - [`leads_to_run`](#leads_to_run)(H, C);
  - [`hruns`](js-walk.rofl.md#hruns)(X, I, H);
  - [`own_cb`](#own_cb)(X, I);
  - [`x_fn`](js-text.rofl.md#x_fn)(X, M).

> the call X, on this very object, runs its listener G: who fires does not know who listens, so what G does is said apart

`heard`(X, G), in the walk if all of:
  - [`acts_on`](#acts_on)(O, X, M);
  - [`leads_to_run`](#leads_to_run)(M, C);
  - [`held_run`](#held_run)(O, C, G).

> unless it made that object itself: `autorun(f)`, `const e = new Effect(f); e.run()`

`does_too`(X, F, G) if [`heard_own`](#heard_own)(X, G) and [`does_it`](#does_it)(X, F).

<a id="heard_own"></a>`heard_own`(X, G) if all of:
  - [`made_in`](#made_in)(O, F);
  - [`acts_on`](#acts_on)(O, X, M);
  - [`does_it`](#does_it)(X, F);
  - [`leads_to_run`](#leads_to_run)(M, C);
  - [`held_run`](#held_run)(O, C, G).

<a id="made_in"></a>`made_in`(O, F) either:

1. if all of:
   - [`held_run`](#held_run)(O, something, something);
   - [`made_by`](#made_by)(O, C, something);
   - [`does_it`](#does_it)(C, F);
2. if all of:
   - [`held_run`](#held_run)(o(`top`, W, E), something, something);
   - [`does_it`](#does_it)(E, F);
   - O is o(`top`, W, E).

> WHO MADE THE OBJECT AND PUT INTO IT KNOWS WHAT IT RUNS: `const app = new App(); app.get(g)`, then `app.fire()`, in the maker or in
> a function written in it. (One made at the top of a file is everybody's, a registry of commands: putting into it runs nothing.)
> Who `fire` runs is open for `fire`; where one of the open does E and what was put into this very app
> does E, the call does E. `may[walk](M, E)`: below M is a call that runs one of several, or what it was handed, and that one does E

`may`(M, E), in the walk either:

1. if all of:
   - [`open_call`](js-answers.rofl.md#open_call)(C) in the walk;
   - [`answer`](#answer)(C, G);
   - [`fe`](#fe)(G, E);
   - [`does_it`](#does_it)(C, M);
2. if all of:
   - [`handed_run`](js-answers.rofl.md#handed_run)(C, G) in the walk;
   - [`fe`](#fe)(G, E);
   - [`does_it`](#does_it)(C, M);
3. if all of:
   - [`may`](js-guards.rofl.md#may)(G, E) in the walk;
   - [`enters`](js-walk.rofl.md#enters)(C, G);
   - [`does_it`](#does_it)(C, M);
4. if [`may`](js-guards.rofl.md#may)(G, E) in the walk and [`does_too`](#does_too)(something, M, G).

<a id="on_local"></a>`on_local`(X, O) if all of:
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
  - N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
  - [`local_new`](#local_new)(Y, O).

<a id="local_new"></a>`local_new`(Y, O) if all of:
  - some node [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
  - Y [is the value of](js-bundles.rofl.md#takes) a node O;
  - O [makes an object of](js-jsx.rofl.md#new) some class;
  - [`does_it`](#does_it)(O, F);
  - F [is a function](js-text.rofl.md#is_fn).

> `yargs().command('run', h).parse()`: an object a call makes anew, and each call on it that gives back `this`

`on_local`(X, O) if all of:
  - [`of_made`](#of_made)(R, O);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) N.

<a id="of_made"></a>`of_made`(O, E) either:

1. if [`made_call`](#made_call)(O) and E is O;
2. if all of:
   - [`of_made`](#of_made)(X, E);
   - O [is the value of](js-bundles.rofl.md#takes) a node X;
   - some node [reads the key](js-bundles.rofl.md#mem) of O some key;
3. if all of:
   - [`of_made`](#of_made)(R, E);
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
   - O [calls what is at](js-jsx.rofl.md#callee) N;
   - [`runs`](js-callgraph.rofl.md#runs)(O, M) in the walk;
   - [`self_given`](js-walk-objects.rofl.md#self_given)(M, something).

> (or hands it on to a helper that gives back the one it was made for: `this.#middleware = new Middleware(this)`)

`of_made`(X, O) if all of:
  - [`of_made`](#of_made)(R, O);
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node R some key;
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) N;
  - [`runs`](js-callgraph.rofl.md#runs)(X, M) in the walk;
  - [`gives_maker`](#gives_maker)(M).

<a id="gives_maker"></a>`gives_maker`(M) if all of:
  - [`x_ret`](js-text.rofl.md#x_ret)(M, Y);
  - [`runs`](js-callgraph.rofl.md#runs)(Y, H) in the walk;
  - [`x_ret`](js-text.rofl.md#x_ret)(H, Z);
  - a class X [reads its own key](js-walk-objects.rofl.md#own_mem) Z and K;
  - [`made_for`](#made_for)(X, K, CD);
  - [`of_class`](#of_class)(CD, M).

<a id="made_for"></a>`made_for`(X, K, CD) if all of:
  - a class X [keeps](js-walk-language.rofl.md#kept) K and V;
  - [`is_param`](js-dataflow.rofl.md#is_param)(V, M, I) in the walk;
  - X [is built by](js-prototypes.rofl.md#ctor) M;
  - a node E [makes an object of](js-jsx.rofl.md#new) X;
  - E [gets](js-jsx.rofl.md#arg) at an index I a node T;
  - T [is the this of the class](js-prototypes.rofl.md#in_class) CD.

<a id="made_call"></a>`made_call`(O) if all of:
  - [`runs`](js-callgraph.rofl.md#runs)(O, M) in the walk;
  - [`gives_new`](#gives_new)(M);
  - [`does_it`](#does_it)(O, F);
  - F [is a function](js-text.rofl.md#is_fn).

<a id="gives_new"></a>`gives_new`(M) either:

1. if [`x_ret`](js-text.rofl.md#x_ret)(M, Y) and a node Y [makes an object of](js-jsx.rofl.md#new) some class;
2. if all of:
   - [`x_ret`](js-text.rofl.md#x_ret)(M, Y);
   - a node Y [is the value of](js-bundles.rofl.md#takes) a node O;
   - O [makes an object of](js-jsx.rofl.md#new) some class;
   - [`x_fn`](js-text.rofl.md#x_fn)(O, M).

<a id="might"></a>`might`(Y, O, E) if all of:
  - [`on_local`](#on_local)(Y, O);
  - [`enters`](js-walk.rofl.md#enters)(Y, M);
  - [`may`](js-guards.rofl.md#may)(M, E) in the walk.

<a id="might_at"></a>`might_at`(O) if [`might`](#might)(something, O, something).

> the maker who hands it to a helper: `head(app, '/stream')`

`might`(X, O, E) if all of:
  - an invocation X [gets](js-jsx.rofl.md#arg) at some index a node Y;
  - [`local_lent`](#local_lent)(Y, O);
  - [`enters`](js-walk.rofl.md#enters)(X, M);
  - [`may`](js-guards.rofl.md#may)(M, E) in the walk.

<a id="local_lent"></a>`local_lent`(Y, O) if all of:
  - some invocation [gets](js-jsx.rofl.md#arg) at some index a node Y;
  - Y [is the value of](js-bundles.rofl.md#takes) a node O;
  - O [makes an object of](js-jsx.rofl.md#new) some class;
  - [`does_it`](#does_it)(O, F);
  - F [is a function](js-text.rofl.md#is_fn).

<a id="put_into"></a>`put_into`(O, G) if all of:
  - [`might_at`](#might_at)(O);
  - [`on_local`](#on_local)(X, O);
  - [`hands_in`](#hands_in)(X, G);
  - unless [`hands_run`](#hands_run)(X, G).

> (and what that one puts into it in turn: `app.command('run', (a) => a.coerce('x', g))`)

`put_into`(O, G) if all of:
  - [`put_into`](#put_into)(O, H);
  - [`is_param`](js-dataflow.rofl.md#is_param)(Y, H, something) in the walk;
  - a node N [reads the key](js-bundles.rofl.md#mem) of a node Y some key;
  - an invocation X [calls what is at](js-jsx.rofl.md#callee) N;
  - [`hands_in`](#hands_in)(X, G).

<a id="hands_in"></a>`hands_in`(X, G) either:

1. if [`handed_fn`](js-callgraph.rofl.md#handed_fn)(X, something, G) in the walk;
2. if all of:
   - X [gets](js-jsx.rofl.md#arg) at some index a node Y;
   - [`runs`](js-callgraph.rofl.md#runs)(Y, H) in the walk;
   - [`x_ret`](js-text.rofl.md#x_ret)(H, G);
   - G [is a function](js-text.rofl.md#is_fn).

> (or a list of such: `app.command('run', h, [check, log('a')])`)

`hands_in`(X, G) either:

1. if all of:
   - an invocation X [gets](js-jsx.rofl.md#arg) at some index a node Y;
   - [`elem`](js-jsx.rofl.md#elem)(Y, G);
   - G [is a function](js-text.rofl.md#is_fn);
2. if all of:
   - an invocation X [gets](js-jsx.rofl.md#arg) at some index a node Y;
   - [`elem`](js-jsx.rofl.md#elem)(Y, V);
   - [`runs`](js-callgraph.rofl.md#runs)(V, H) in the walk;
   - [`x_ret`](js-text.rofl.md#x_ret)(H, G);
   - G [is a function](js-text.rofl.md#is_fn).

> and with it what that one was made with: `app.use(csrf({ origin: check }))`

`hands_in`(X, G) if all of:
  - an invocation X [gets](js-jsx.rofl.md#arg) at some index a node Y;
  - [`runs`](js-callgraph.rofl.md#runs)(Y, H) in the walk;
  - [`x_ret`](js-text.rofl.md#x_ret)(H, R);
  - R [is a function](js-text.rofl.md#is_fn);
  - [`made_of`](js-dataflow.rofl.md#made_of)(Y, G) in the walk.

`made_of`(X, G), in the walk either:

1. if some invocation [gets](js-jsx.rofl.md#arg) at some index a node X and [`handed_fn`](js-callgraph.rofl.md#handed_fn)(X, something, G) in the walk;
2. if all of:
   - some invocation [gets](js-jsx.rofl.md#arg) at some index a node X;
   - X [calls what is at](js-jsx.rofl.md#callee) a node B;
   - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(B, something, G) in the walk.

> AN ELEMENT IS MADE OF WHAT IT IS OF: `const page = <Page><Clock/></Page>; page.toString()`, under a runtime of the program's own. Whose
> function the runtime runs is open there; who wrote the element and has it shown knows them all

`on_local`(X, E) if [`shows_el`](#shows_el)(X, E).

<a id="shows_el"></a>`shows_el`(X, E) either:

1. if all of:
   - [`own_el`](#own_el)(E);
   - a node Y [is the value of](js-bundles.rofl.md#takes) a node E;
   - a node N [reads the key](js-bundles.rofl.md#mem) of Y some key;
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) N;
   - [`does_it`](#does_it)(X, F);
   - F [is nearest to](#nearest_v) E;
2. if all of:
   - [`own_el`](#own_el)(E);
   - a node N [reads the key](js-bundles.rofl.md#mem) of a node E some key;
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) N;
3. if all of:
   - [`own_el`](#own_el)(E);
   - an invocation X [gets](js-jsx.rofl.md#arg) at some index a node E;
   - unless [`own_call`](js-jsx.rofl.md#own_call)(X, something);
4. if all of:
   - [`own_el`](#own_el)(E);
   - a node Y [is the value of](js-bundles.rofl.md#takes) a node E;
   - an invocation X [gets](js-jsx.rofl.md#arg) at some index Y;
   - [`does_it`](#does_it)(X, F);
   - F [is nearest to](#nearest_v) E;
   - unless [`own_call`](js-jsx.rofl.md#own_call)(X, something).

<a id="own_el"></a>`own_el`(E) either:

1. if [`own_call`](js-jsx.rofl.md#own_call)(E, something);
2. if [`in_frag`](#in_frag)(E, V) and [`own_el`](#own_el)(V).

> `<><Clock/></>`

<a id="in_frag"></a>`in_frag`(E, V) if all of:
  - [`oxc_k`](#oxc_k)(E, `jsxfragment`);
  - [`oxc_c`](#oxc_c)(E, `children`, something, X);
  - [`jsx_value`](js-jsx.rofl.md#jsx_value)(X, V).

<a id="drawn_at"></a>`drawn_at`(E, N) either:

1. if [`might_at`](#might_at)(E), [`own_el`](#own_el)(E), and N is E;
2. if all of:
   - [`drawn_at`](#drawn_at)(E, X);
   - [`props_of`](js-jsx.rofl.md#props_of)(X, P);
   - [`has`](js-jsx.rofl.md#has)(P, something, N);
3. if [`drawn_at`](#drawn_at)(E, X) and [`in_frag`](#in_frag)(X, N);
4. if [`drawn_at`](#drawn_at)(E, L) and [`elem`](js-jsx.rofl.md#elem)(L, N);
5. if [`drawn_at`](#drawn_at)(E, X) and a node X [is the value of](js-bundles.rofl.md#takes) N;
6. if [`drawn_fn`](#drawn_fn)(E, G) and [`x_ret`](js-text.rofl.md#x_ret)(G, N).

<a id="drawn_fn"></a>`drawn_fn`(E, G) if all of:
  - [`drawn_at`](#drawn_at)(E, X);
  - [`own_call`](js-jsx.rofl.md#own_call)(X, something);
  - [`handed_fn`](js-callgraph.rofl.md#handed_fn)(X, 0, G) in the walk.

`put_into`(E, G) if [`drawn_fn`](#drawn_fn)(E, G).

<a id="put_does"></a>`put_does`(O, E) if [`put_into`](#put_into)(O, G) and [`fe`](#fe)(G, E).

`te`(F, E) if [`might`](#might)(Y, O, E), [`put_does`](#put_does)(O, E), and [`does_it`](#does_it)(Y, F).

> a method taken off its object and called later (`queue.push(effect.run.bind(effect))`, then `job()`) is run on that object

<a id="acts_on"></a>`acts_on`(O, X, M) either:

1. if [`taken_off`](#taken_off)(O, M, run(X));
2. if [`taken_off`](#taken_off)(O, M, T) and [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(X));
3. if [`taken_off`](#taken_off)(O, M, hrun(X, I)) and [`own_cb`](#own_cb)(X, I);
4. if all of:
   - [`taken_off`](#taken_off)(O, M, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, hrun(X, I));
   - [`own_cb`](#own_cb)(X, I).

<a id="taken_off"></a>`taken_off`(O, M, J) if [`leads_to_run`](#leads_to_run)(M, something) and [`meets`](js-walk-objects.rofl.md#meets)(O, M, J).

`looked`(T) if [`taken_off`](#taken_off)(something, something, T).

`acts_on`(O, X, M) either:

1. if all of:
   - [`taken_off`](#taken_off)(O, M, R);
   - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
2. if all of:
   - [`leads_to_run`](#leads_to_run)(M, something);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, M, to(N));
   - an invocation X [calls what is at](js-jsx.rofl.md#callee) a node N;
3. if all of:
   - [`leads_to_run`](#leads_to_run)(M, something);
   - M [is a getter](js-named-calls.rofl.md#getter);
   - [`meets`](js-walk-objects.rofl.md#meets)(O, M, to(X)).

<a id="busy"></a>A node is asked something if all of:
  - [`leads_to_run`](#leads_to_run)(M, something);
  - M [is a getter](js-named-calls.rofl.md#getter);
  - [`settled`](js-jsx.rofl.md#settled)(it, M).

`acts_on`(O, N, M) either:

1. if all of:
   - [`taken_off`](#taken_off)(O, M, R);
   - M [is a getter](js-named-calls.rofl.md#getter);
   - [`reader`](js-walk-questions.rofl.md#reader)(R, N);
2. if [`leads_to_run`](#leads_to_run)(M, something) and [`ran`](js-walk-objects.rofl.md#ran)(O, N, M).

> and what its constructor runs is done where it is made: `autorun(f)`

`acts_on`(O, C, M) either:

1. if all of:
   - [`made_by`](#made_by)(O, C, E);
   - a node E [makes an object of](js-jsx.rofl.md#new) a class CD;
   - [`builds`](js-walk-literals.rofl.md#builds)(CD, M);
2. if all of:
   - [`obj_new`](js-walk-objects.rofl.md#obj_new)(C, o(`top`, W, C));
   - C [makes an object of](js-jsx.rofl.md#new) a class CD;
   - [`builds`](js-walk-literals.rofl.md#builds)(CD, M);
   - O is o(`top`, W, C).

`does_too`(C, F, G) if all of:
  - [`hruns`](js-walk.rofl.md#hruns)(C, I, G);
  - [`x_cb`](js-libraries.rofl.md#x_cb)(C, I, `at_once` or `at_once_caught`);
  - [`does_it`](#does_it)(C, F);
  - unless [`open_call`](js-answers.rofl.md#open_call)(C) in the walk.

> what is waited for is done by the one who waits (`await p`; `p.catch(h)` alone only hears how it ended, `await p.catch(h)` waits)
> the promise of G itself (`const p = save(); .. await p`), not every promise that came through the same place; and where the
> promises of several come to one await (`await Promise.all(this._pending)`), it is open as a call is

`does_too`(X, F, G) if all of:
  - [`awaited`](#awaited)(X, G);
  - [`sits_out`](#sits_out)(X, F);
  - unless [`open_wait`](#open_wait)(X);
  - unless [`lent_wait`](#lent_wait)(X, G).

> nor is it known where the promise was made by one of the several a call on the way may run: `await app.request(url)`, any app's handler

<a id="lent_wait"></a>`lent_wait`(X, G) if all of:
  - [`awaited`](#awaited)(X, G);
  - [`made_open`](#made_open)(G, H);
  - unless [`waits_on`](#waits_on)(X, H).

<a id="made_open"></a>`made_open`(G, H) if all of:
  - [`born_of`](js-walk-throws.rofl.md#born_of)(G, something);
  - [`x_exec`](js-text.rofl.md#x_exec)(something, G);
  - H [is nearest to](#nearest_v) a node G;
  - [`answer`](#answer)(C, H);
  - [`open_call`](js-answers.rofl.md#open_call)(C) in the walk.

<a id="waits_on"></a>`waits_on`(Y, H) if all of:
  - [`x_await`](js-text.rofl.md#x_await)(Y, X);
  - [`enters`](js-walk.rofl.md#enters)(X, H);
  - [`opens_wait`](#opens_wait)(H).

<a id="opens_wait"></a>`opens_wait`(H) if [`made_open`](#made_open)(something, H).

<a id="awaited"></a>`awaited`(X, G) either:

1. if [`born_of`](js-walk-throws.rofl.md#born_of)(G, X) and [`sits_out`](#sits_out)(X, something);
2. if all of:
   - [`promise_in`](#promise_in)(T, G);
   - [`w_in`](js-walk-throws.rofl.md#w_in)(T, wait(A));
   - [`does_it`](#does_it)(A, something).

<a id="promise_in"></a>`promise_in`(T, G) if [`born_of`](js-walk-throws.rofl.md#born_of)(G, w(T)).

`promise_in`(U, G) if all of:
 - [`promise_in`](#promise_in)(T, G);
 - [`w_goes`](#w_goes)(T, U);
 - unless [`from_pool`](#from_pool)(U);
 - unless [`from_next`/`into_next`](#from_next)(U).

`promise_in`(U, G) if all of:
 - [`promise_in`](#promise_in)(T, G);
 - [`w_goes`](#w_goes)(T, U);
 - unless [`into_pool`](#into_pool)(G);
 - unless [`from_next`/`into_next`](#from_next)(U).

<a id="w_goes"></a>`w_goes`(T, U) either:

1. if [`w_in`](js-walk-throws.rofl.md#w_in)(T, U) and [`waits`](js-walk-throws.rofl.md#waits)(U);
2. if [`w_in`](js-walk-throws.rofl.md#w_in)(T, wait(w(U))).

> WHERE PROMISES OF MANY GO ROUND TOGETHER (a queue, a disposable that waits) they are kept once and not at every place they
> come to: the ring is known by its `pool`, the place most ways go through, `pooled(G, first)`: G's promise comes into it,
> `from_pool(T)`: what is in it comes to T. An await fed from it is open, so at least two must be in it.
> The widest place beside that ring is the `next` pool: vscode with its tests has two such rings, and 4425 awaits by 1350 promises in the second.

<a id="w_way"></a>`w_way`(T, W) if all of:
  - [`w_goes`](#w_goes)(something, T);
  - Y is the number of X such that ([`w_goes`](#w_goes)(X, T));
  - [`w_goes`](#w_goes)(T, something);
  - B is the number of U such that ([`w_goes`](#w_goes)(T, U));
  - W is Y * B.

<a id="one_way"></a>`one_way`(W) if [`w_way`](#w_way)(something, W) and exactly 1 of T such that ([`w_way`](#w_way)(T, W)).

<a id="widest"></a>`widest`(W) if W is the greatest V such that ([`one_way`](#one_way)(V)).

<a id="pool"></a>`pool`(T) if [`widest`](#widest)(W) and [`w_way`](#w_way)(T, W).

<a id="to_pool"></a>`to_pool`(T) either:

1. if [`pool`](#pool)(T);
2. if [`to_pool`](#to_pool)(U) and [`w_goes`](#w_goes)(T, U).

<a id="into_pool"></a>`into_pool`(G) if [`born_of`](js-walk-throws.rofl.md#born_of)(G, w(T)) and [`to_pool`](#to_pool)(T).

<a id="pooled"></a>`pooled`(G, `first`) if [`into_pool`](#into_pool)(G).

<a id="many_pooled"></a>`many_pooled`(T) if [`pool`](#pool)(T), N is the number of G such that ([`into_pool`](#into_pool)(G)), and N > 1.

<a id="from_pool"></a>`from_pool`(T) if [`many_pooled`](#many_pooled)(T).

`from_pool`(U) if [`from_pool`](#from_pool)(T) and [`w_goes`](#w_goes)(T, U).

<a id="next_way"></a>`next_way`(T, W) if [`one_way`](#one_way)(W) and [`w_way`](#w_way)(T, W), unless [`on_ring`](#on_ring)(T).

<a id="on_ring"></a>`on_ring`(T) if [`to_pool`](#to_pool)(T) and [`from_pool`](#from_pool)(T).

<a id="next_pool"></a>`next_pool`(T) if [`widest_next`](#widest_next)(W) and [`next_way`](#next_way)(T, W).

<a id="widest_next"></a>`widest_next`(W) if W is the greatest V such that ([`next_way`](#next_way)(something, V)).

<a id="to_next"></a>`to_next`(T) either:

1. if [`next_pool`](#next_pool)(T);
2. if [`to_next`](#to_next)(U) and [`w_goes`](#w_goes)(T, U).

<a id="into_next"></a>`into_next`(G) if [`born_of`](js-walk-throws.rofl.md#born_of)(G, w(T)) and [`to_next`](#to_next)(T).

`pooled`(G, `next`) if [`into_next`](#into_next)(G).

<a id="from_next"></a>`from_next`(T) if all of:
  - [`next_pool`](#next_pool)(T);
  - N is the number of G such that ([`into_next`](#into_next)(G));
  - N > 1.

`from_next`(U) if [`from_next`](#from_next)(T) and [`w_goes`](#w_goes)(T, U).

<a id="waits_pool"></a>`waits_pool`(X, N) either:

1. if all of:
   - [`from_pool`](#from_pool)(T);
   - [`w_in`](js-walk-throws.rofl.md#w_in)(T, wait(A));
   - [`does_it`](#does_it)(A, something);
   - N is `first`;
2. if all of:
   - [`from_next`](#from_next)(T);
   - [`w_in`](js-walk-throws.rofl.md#w_in)(T, wait(A));
   - [`does_it`](#does_it)(A, something);
   - N is `next`.

<a id="open_wait"></a>`open_wait`(X) either:

1. if [`waits_pool`](#waits_pool)(X, something);
2. if all of:
   - [`awaited`](#awaited)(X, something);
   - N is the number of G such that ([`awaited`](#awaited)(X, G));
   - N > 1;
3. if [`x_await`](js-text.rofl.md#x_await)(X, C) and [`open_call`](js-answers.rofl.md#open_call)(C) in the walk.

<a id="sits_out"></a>`sits_out`(X, F) if [`x_await`](js-text.rofl.md#x_await)(X, something) and [`does_it`](#does_it)(X, F).

`sits_out`(L, F) if [`x_iter`](js-text.rofl.md#x_iter)(L, something) and [`does_it`](#does_it)(L, F).

`sits_out`(M, F) if all of:
  - [`k_catch`](js-walk-throws.rofl.md#k_catch)(M);
  - [`waited`](js-walk-throws.rofl.md#waited)(M, X);
  - [`sits_out`](#sits_out)(X, F).

`born`(X) if [`is_host`](js-declared-host.rofl.md#is_host)(X, something).

`host_at` of T, K and J is read through its rules and never stored.

<a id="host_at"></a>`host_at`(T, K, J) if a job T [asks the key](js-walk-questions.rofl.md#j_at) K and J, and [`host_k`](#host_k)(K).

A node is asked at(K, J) if all of:
  - it [opens](js-walk-questions.rofl.md#open) a job T;
  - [`is_host`](js-declared-host.rofl.md#is_host)(it, something);
  - [`host_at`](#host_at)(T, K, J).

<a id="host_k"></a>`host_k`(K) either:

1. if [`e_eff`](js-text.rofl.md#e_eff)(something, K, something);
2. if [`cat`](js-text.rofl.md#cat)(something, K, something).

> WHAT A PACKAGE MADE (`this.win.focus()`, the window kept in a field, made by `electron`): the thing under the call walks
> back to where it is born, and there the text knows the package. `pkg(E, S)`: E is a thing of the package S; so are its
> members, what they give back, and what they hand a function given to them

A key K is asked for if some node [reads the key](js-bundles.rofl.md#mem) of some node K.

<a id="pkg_here"></a>`pkg_here`(X, S) if a node X [comes out of](js-dataflow.rofl.md#external_value) a module S and [`at`](#at)(X, something, something).

`pkg_here`(E, S) if a node X [comes out of](js-dataflow.rofl.md#external_value) a module S and a node E [may be](js-api-effects.rofl.md#may_be) as `node` X.

> `nodeRequire()('sqlite')`: the require made in another function, called with a name

`pkg_here`(C, S) if [`made_require`](#made_require)(C, S).

`looked`(T) if [`makes_require`](js-modules.rofl.md#makes_require)(G) and [`asked_of`](#asked_of)(G, T).

<a id="made_require"></a>`made_require`(C, S) either:

1. if all of:
   - [`makes_require`](js-modules.rofl.md#makes_require)(G);
   - [`asked_of`](#asked_of)(G, run(C));
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 a node X;
   - X [holds the literal](js-dataflow.rofl.md#lit_of) S;
2. if all of:
   - [`makes_require`](js-modules.rofl.md#makes_require)(G);
   - [`asked_of`](#asked_of)(G, T);
   - [`jobs_in`](js-walk-questions.rofl.md#jobs_in)(T, run(C));
   - an invocation C [gets](js-jsx.rofl.md#arg) at 0 a node X;
   - X [holds the literal](js-dataflow.rofl.md#lit_of) S.

> whose jobs are looked at: a thing of a package, a require another function makes, a call that gives back what it ran around

<a id="of_pkg"></a>`of_pkg`(G) either:

1. if [`makes_require`](js-modules.rofl.md#makes_require)(G);
2. if [`made_key`](#made_key)(G, something);
3. if [`gives_member`](js-libraries.rofl.md#gives_member)(G, something, something);
4. if [`pkg_here`](#pkg_here)(G, something);
5. if [`pkg_of`](#pkg_of)(G, something).

<a id="asked_of"></a>`asked_of`(E, J) either:

1. if [`of_pkg`](#of_pkg)(E) and [`does_few`](js-walk-questions.rofl.md#does_few)(E, J);
2. if [`of_pkg`](#of_pkg)(E) and E [is asked of its result](js-jsx.rofl.md#result) J;
3. if [`of_pkg`](#of_pkg)(E), and E [is asked within](js-walk-sources.rofl.md#inner) some frame and J.

<a id="pkg"></a>`pkg`(E, S) if [`pkg_here`](#pkg_here)(E, S) and [`asked_of`](#asked_of)(E, something).

> its jobs are said of the package and not of each thing of it: the things of one package share nearly all of them

<a id="pkg_job"></a>`pkg_job`(S, T) if all of:
  - [`pkg`](#pkg)(E, S);
  - [`asked_of`](#asked_of)(E, T);
  - a job T [holds work](js-named-calls.rofl.md#full).

`pkg_job`(S, U) if [`pkg_job`](#pkg_job)(S, T) and a job T [holds the job](js-walk-questions.rofl.md#j_full) U.

`pkg_job`(S, gu(U)) if [`pkg_job`](#pkg_job)(S, gd(U)) and [`plain_door`/`host_door`](js-walk-questions.rofl.md#plain_door)(U).

<a id="pkg_of"></a>`pkg_of`(N, S) if [`pkg`](#pkg)(E, S) and [`asked_of`](#asked_of)(E, at(something, to(N))).

`pkg_of`(N, S) if [`pkg_job`](#pkg_job)(S, U), and a job U [asks the key](js-walk-questions.rofl.md#j_at) some key and to(N).

`pkg_of`(C, S) if [`pkg_of`](#pkg_of)(N, S) and an invocation C [calls what is at](js-jsx.rofl.md#callee) a node N.

`pkg_of`(C, S) if [`pkg`](#pkg)(E, S) and [`asked_of`](#asked_of)(E, run(C)).

`pkg_of`(U, S) if all of:
  - [`pkg_of`](#pkg_of)(C, S);
  - [`handed_at`](js-fields.rofl.md#handed_at)(C, something, F) in the walk;
  - [`param`](js-named-calls.rofl.md#param)(U, F, something).

`pkg`(E, S) if [`pkg_of`](#pkg_of)(E, S) and [`asked_of`](#asked_of)(E, something).

