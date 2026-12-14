---
reads:
  - "@graph"
  - "@style"
---

# A payment's life

> One thing and the states it moves through: a mark is a state, a link a
> transition, the event that fires it the link's tag. The checks are about
> the shape of the life itself: no state without a way out unless a
> payment ends there, and none that cannot be reached from the start.

Declared as facts:

- <a id="moves"></a>A state S moves to a state T on an event E
- <a id="starts"></a>A state S is where a payment starts
- <a id="ends"></a>A state S is where a payment ends

<a id="state"></a>A state S is a state either:

1. if S moves to some state on some event;
2. if some state moves to S on some event.

<a id="stuck"></a>A state S is stuck if S is a state, unless S moves to some state on some event, unless S is where a payment ends.

The transitions:

- `created` moves to `authorized` on `authorize`.
- `created` moves to `declined` on `decline`.
- `created` moves to `expired` on `timeout`.
- `authorized` moves to `captured` on `capture`.
- `authorized` moves to `voided` on `void`.
- `authorized` moves to `expired` on `timeout`.
- `captured` moves to `settled` on `settle`.
- `captured` moves to `refunding` on `refund`.
- `settled` moves to `refunding` on `refund`.
- `settled` moves to `disputed` on `chargeback`.
- `refunding` moves to `refunded` on `bank_confirms`.
- `refunding` moves to `captured` on `bank_rejects`.
- `disputed` moves to `settled` on `won`.
- `disputed` moves to `refunded` on `lost`.

Where a payment starts and ends:

- `created` is where a payment starts.
- `declined` is where a payment ends.
- `expired` is where a payment ends.
- `voided` is where a payment ends.
- `settled` is where a payment ends.
- `refunded` is where a payment ends.

## The picture

A mark S is a node if S is a state.

A mark S links to a mark T if S moves to T on some event.

The link from a mark S to a mark T is tagged E if S moves to T on E.

A mark S is tagged `initial` if S is where a payment starts.

A mark S is tagged `final` if S is where a payment ends.

```datalog
reached(S) :- starts(S).
reached(S) :- reached(R), moves(R, S, _).
orphan(S) :- state(S), not reached(S).
looks_like(all, grafema).
```

```rofl
never S is stuck
never orphan(S)
never N dangles
draw state
```
