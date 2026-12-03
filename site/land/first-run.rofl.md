---
reads:
  - "@lesson"
  - "@tour"
  - "@style"
---

# A first run

> You say how you think the system works. The model is written down in
> sentences the engine reads as they stand. The scan says what the code
> does. Where the two disagree, the check is red.

<!-- said -->

> Orders go through billing, and only billing may write to the payments
> table. Reports read the orders. Nothing else touches payments.

<!-- /said -->

<!-- model -->

Declared as facts:

- <a id="calls"></a>A service A calls a service B
- <a id="may_write"></a>A service A may write to a table T
- <a id="writes"></a>The code of a service A writes to a table T

What you said:

- `orders` calls `billing`.
- `reports` calls `orders`.
- `billing` may write to `payments`.

What the scan of the code found:

- The code of `billing` writes to `payments`.
- The code of `reports` writes to `payments`.

The rule, one sentence:

<a id="oversteps"></a>A service A oversteps on a table T if the code of A writes to T, unless A may write to T.

<!-- /model -->

```datalog
part(orders, server, 2, 6). part(billing, server, 8, 6). part(reports, server, 2, 1). part(payments, database, 14, 4).
thing(M, B) :- part(M, B, _, _).
placed(M, X, Y) :- part(M, _, X, Y).
appears_at(M, 1) :- part(M, _, _, _).
link(A, B) :- calls(A, B).
link_appears_at(A, B, 1) :- calls(A, B).
link(A, T) :- writes(A, T).
link_appears_at(A, T, 1) :- writes(A, T), may_write(A, T).
link_appears_at(A, T, 2) :- oversteps(A, T).
flows(A, B, request) :- calls(A, B).
flows(A, T, request) :- writes(A, T), may_write(A, T).
flows(A, T, request) :- oversteps(A, T), now(S), S >= 2.
link_says(A, T, "may write") :- may_write(A, T), writes(A, T).
link_says(A, T, "writes too") :- oversteps(A, T), now(S), S >= 2.
badge(A, "never: oversteps") :- oversteps(A, _), now(S), S >= 3.
tagged(A, red) :- oversteps(A, _), now(S), S >= 3.
tag_colour(red, "#ff2a6d").
meter_from(said, 1, 1). meter_from(found, 1, 0). meter_from(found, 2, 1). meter_from(broken, 1, 0). meter_from(broken, 3, 1).
name(said, "writers you named"). name(found, "more the scan found"). name(broken, "rules broken").
labelled(K, S) :- name(K, S).
meter_order(said, 1). meter_order(found, 2). meter_order(broken, 3).
looks_like(all, grafema).
tour(run, "A first run").
tour_step(run, 1, "What you said", "Orders go through billing, and only billing writes to payments. This is the model: your picture of the system.").
step_lights(run, 1, billing). step_lights(run, 1, payments).
tour_step(run, 2, "What the code does", "The scan reads the code into facts of the same words. One of them you did not say: reports writes to payments too.").
step_lights(run, 2, reports). step_lights(run, 2, payments).
tour_step(run, 3, "Hmm", "Your rule and the code disagree, and the check says where. Either the model is wrong or the system is.").
step_lights(run, 3, reports).
```

```rofl
never A oversteps on T
never M is not placed
draw lesson
```
