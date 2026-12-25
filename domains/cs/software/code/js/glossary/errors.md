# Errors

Ask first the ready words: `throw_caught[error]("f", Throw, Try)` where each `throw` in f is caught up the calls,
`throw_out[error]("f", Throw, Out)` the functions it gets out of with no try above. A `reject(e)` in the
`new Promise` that f makes is one of f's throws, followed through `await`, `.then`, `.catch(h)` and `.then(f, h)`.

- `caught_by[error]("f", Throw, Catch, Then)`: the `catch` clause or `.catch(h)` that takes it, and whether it `stops`
  the throw or throws on, the `same` error or a new one (`wrapped`).

- `fail_at[error](N, How)`: N may fail: `throw`, a `builtin` that throws, synchronous `io`, a `call` of a function
  that may fail, an `await` of a promise that may reject.
- `caught_at[error](N, Try)`: the failure at N is caught by the `try` Try around it.
- `uncaught[error](N)`: it is not caught in its own function; `escapes[error](F, How)`: entry F `throws` or `rejects`.

If f began to throw, who would catch it?

    rofl ask 'would_catch[error]("insertElementsAtIndex", Call, Catch, Then)'

A row for each call of f and each handler the throw comes to from there, `Then` as above, or `gets out` with the entry
nothing above catches it in.
