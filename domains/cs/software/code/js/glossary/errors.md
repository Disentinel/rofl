# Errors

Ask first the ready words: `throw_caught[error]("f", Throw, Try)` where each `throw` in f is caught up the calls,
`throw_out[error]("f", Throw, Out)` the functions it gets out of with no try above. A `reject(e)` in the
`new Promise` that f makes is one of f's throws, followed through `await`, `.then`, `.catch(h)` and `.then(f, h)`.

- `rejected_by[flow](X, V)`: the promise X rejects with V (`new Promise`, an async call, a chain of `.then`).

- `fail_at[error](N, How)`: N may fail: `throw`, a `builtin` that throws, synchronous `io`, a `call` of a function
  that may fail, an `await` of a promise that may reject.
- `caught_at[error](N, Try)`: the failure at N is caught by the `try` Try around it.
- `uncaught[error](N)`: it is not caught in its own function; `escapes[error](F, How)`: entry F `throws` or `rejects`.

Is the throw of a function caught anywhere above it? Walk the callers up and ask each call:

    up(C) :- callers[code]("insertElementsAtIndex", C, _).
    up(C2) :- up(C), nearest_fn[code](F, C), runs_now[code](C2, F).
    caught(C, T) :- up(C), caught_at[error](C, T).

3 rows on excalidraw: the paste paths (App.clipboard.ts:232 in the try at :218, App.tsx:10995 and :11084); every other
path escapes to its event handler.
