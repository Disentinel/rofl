---
world: js-would-catch
books: code, error, fixpointplan, main, walk
default: error
---

# js-would-catch

> js-would-catch.rofl — WHO WOULD CATCH AN ERROR A FUNCTION BEGAN TO THROW. A part of the errors (js-errors.rofl), in a file of its
> own: it reads only what is concluded of the code already, so `rofl ask` answers it over those rows alone
> (`asked_over[fixpointplan]`, below) and the kept world stays as it is, for this question and for the next.

Reads:

- from js-callgraph, in the code: [fn_name](js-callgraph.rofl.md#fn_name)
- from js-dataflow, in the flow: [tried](js-dataflow.rofl.md#tried)
- from js-errors: [goes_on](js-errors.rofl.md#goes_on), [handler_at](js-errors.rofl.md#handler_at), [lets_out](js-errors.rofl.md#lets_out)
- from js-libraries, in the walk: [jobs](js-libraries.rofl.md#jobs)
- from js-taint, in the taint: [comes](js-taint.rofl.md#comes)
- from js-text, in the walk: [x_fn](js-text.rofl.md#x_fn), [x_try](js-text.rofl.md#x_try)
- from js-types, in the typed: [up](js-types.rofl.md#up)
- from js-walk-throws, in the walk: [by_hander](js-walk-throws.rofl.md#by_hander), [givers_own](js-walk-throws.rofl.md#givers_own), [lands_at](js-walk-throws.rofl.md#lands_at), [late](js-walk-throws.rofl.md#late), [rejects](js-walk-throws.rofl.md#rejects), [rejects_to](js-walk-throws.rofl.md#rejects_to), [stopped](js-walk-throws.rofl.md#stopped), [taken_here](js-walk-throws.rofl.md#taken_here)

`imports` lists:

| book | book |
|---|---|
| `error` | `code` |
| `error` | `walk` |
| `error` | `main` |

> IF A FUNCTION BEGAN TO THROW: the question is a fact the asker writes, `began_to_throw[error]("f").`; each call of f (or
> the `await` its rejection comes out of), the handler the throw would come to from there, and what that does; `gets out`
> at the entry nothing above catches it in

<a id="would_go"></a>`would_go`(Fn, C, N) either:

1. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`comes`](js-taint.rofl.md#comes)(C, F) in the walk;
   - [`x_try`](js-text.rofl.md#x_try)(C, N);
2. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`comes`](js-taint.rofl.md#comes)(C, F) in the walk;
   - [`x_fn`](js-text.rofl.md#x_fn)(C, N);
   - unless [`tried`](js-dataflow.rofl.md#tried)(C) in the walk;
   - unless [`givers_own`](js-walk-throws.rofl.md#givers_own)(C, F).

Declared as facts:

- <a id="began_to_throw"></a>`began_to_throw` — no rows: declared so a rule may read it

> f was handed over, `w(f)`: its error comes out of w at the call that handed it, or a try on the way in w takes it

`would_go`(Fn, X, N) either:

1. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`by_hander`](js-walk-throws.rofl.md#by_hander)(X, F, `throw`);
   - [`x_try`](js-text.rofl.md#x_try)(X, N);
2. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`by_hander`](js-walk-throws.rofl.md#by_hander)(X, F, `throw`);
   - [`x_fn`](js-text.rofl.md#x_fn)(X, N);
   - unless [`tried`](js-dataflow.rofl.md#tried)(X) in the walk;
3. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`stopped`](js-walk-throws.rofl.md#stopped)(X, F, something, N).

> f is async: the promise of its call, to where the text takes it, or to who waits for it

`would_go`(Fn, C, N) either:

1. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`late`](js-walk-throws.rofl.md#late)(C, F);
   - [`rejects_to`](js-walk-throws.rofl.md#rejects_to)(C, N);
2. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`late`](js-walk-throws.rofl.md#late)(C, F);
   - [`up`](js-types.rofl.md#up)(N, later(C)) in the walk;
   - unless [`taken_here`](js-walk-throws.rofl.md#taken_here)(C);
3. if all of:
   - [`began_to_throw`](#began_to_throw)(Fn);
   - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
   - [`rejects`](js-walk-throws.rofl.md#rejects)(C, F);
   - [`lands_at`](js-walk-throws.rofl.md#lands_at)(C, N);
4. if all of:
   - [`would_wait`](#would_wait)(Fn, T);
   - a job T [hands on](js-libraries.rofl.md#jobs) wait(C);
   - [`lands_at`](js-walk-throws.rofl.md#lands_at)(C, N).

<a id="would_wait"></a>`would_wait`(Fn, T) if all of:
  - [`began_to_throw`](#began_to_throw)(Fn);
  - F [answers to](js-callgraph.rofl.md#fn_name) Fn;
  - [`rejects`](js-walk-throws.rofl.md#rejects)(w(T), F).

`would_wait`(Fn, U) if [`would_wait`](#would_wait)(Fn, T) and [`up`](js-types.rofl.md#up)(w(U), w(T)) in the walk.

`would_go`(Fn, C, N) if [`would_go`](#would_go)(Fn, C, M) and [`up`](js-types.rofl.md#up)(N, M) in the walk.

<a id="would_catch"></a>`would_catch`(Fn, C, H, Then) either:

1. if all of:
   - [`would_go`](#would_go)(Fn, C, T);
   - [`handler_at`](js-errors.rofl.md#handler_at)(T, H);
   - [`goes_on`](js-errors.rofl.md#goes_on)(T, Then);
2. if all of:
   - [`would_go`](#would_go)(Fn, C, H);
   - [`lets_out`](js-errors.rofl.md#lets_out)(H);
   - Then is "gets out".

> WHAT IT IS ANSWERED OVER (bin/rofl/unsaid.rs, `over`): the rows of the code the rules above read

`asked_over` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `would_catch` | `error` | "fn_name[code](F, Name)" |
| `would_catch` | `error` | "comes[walk](C, F)" |
| `would_catch` | `error` | "x_try[walk](C, N)" |
| `would_catch` | `error` | "x_fn[walk](C, N)" |
| `would_catch` | `error` | "tried[walk](C)" |
| `would_catch` | `error` | "givers_own[walk](C, F)" |
| `would_catch` | `error` | "by_hander[walk](X, F, How)" |
| `would_catch` | `error` | "stopped[walk](C, F, When, T)" |
| `would_catch` | `error` | "late[walk](C, F)" |
| `would_catch` | `error` | "rejects_to[walk](C, N)" |
| `would_catch` | `error` | "taken_here[walk](C)" |
| `would_catch` | `error` | "rejects[walk](A, F)" |
| `would_catch` | `error` | "lands_at[walk](A, N)" |
| `would_catch` | `error` | "jobs[walk](T, wait(A))" |
| `would_catch` | `error` | "up[walk](N, M)" |
| `would_catch` | `error` | "handler_at[error](T, H)" |
| `would_catch` | `error` | "goes_on[error](T, Then)" |
| `would_catch` | `error` | "lets_out[error](G)" |

