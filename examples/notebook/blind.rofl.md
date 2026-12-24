---
title: Answers that say less than they seem to
---

> A rule that met an expression it could not evaluate concluded nothing there, and a never over a misspelt name holds whatever
> the data says. The notebook says both on the line, so that a green check is not taken for one that looked.

```datalog
owns(platform, billing).
owns(platform, auth).
owns(payments, ledger).
size(billing, 3).
size(auth, unknown).
next_size(X, N) :- size(X, S), N is S + 1.
bad(X) :- owns(platfrom, X), X != auth.
small(X) :- size(X, S), S < 2.
```

```rofl
never next_size(X, 9)
? next_size(X, N)
never bad(X)
? small(X)
```

## A question that finds nothing

> It says what each rule stops at.

Declared as facts:

- <a id="held_by"></a>A product X is owned by a team T
- <a id="late"></a>A product X is late

Today:

- `ledger` is owned by `payments`.
- `billing` is late.

A product X is held up if X is owned by `payments` and X is late.

```rofl
Which product is held up?
```
