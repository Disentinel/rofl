---
reads:
  - rofl:visual/graph.rofl.md
---

# A layout said in words

> Hard words of a picture's layout: `stands above` and `stands left of`.
> The shop is drawn top down, so `above` makes the rows: the client over
> the gateway, the gateway over its services, the services over the
> stores; `left of` orders a row: the cache left of the database. The
> `never` lines are the check: a chain of `above` that comes back to its
> start could not be drawn, and the notebook says where.

```datalog
calls(client, gateway). calls(gateway, orders). calls(gateway, auth).
calls(orders, cache). calls(orders, db). calls(auth, db).

node(M) :- calls(M, _).
node(M) :- calls(_, M).
link(A, B) :- calls(A, B).
laid_out(picture, "layered-down").

above(client, gateway). above(gateway, orders). above(gateway, auth). above(orders, db).
left_of(cache, db). left_of(auth, orders).
```

```rofl
never M is above itself
never M is left of itself
draw graph
```
