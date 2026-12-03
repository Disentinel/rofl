---
reads:
  - "@scene"
  - "@tour"
---

# A shop, in three layers

> The shop as three floors: the infrastructure at the bottom, the
> application on it, what a person touches on top, and the things that
> watch all of it standing at the side. A request comes in at the top and
> goes down to the database; the side layer watches every floor. A tour follows one purchase down the floors.

```datalog
part(db, infra). part(queue, infra). part(cache, infra). part(storage, infra).
part(gateway, app). part(orders, app). part(payments, app). part(auth, app). part(worker, app).
part(browser, user). part(mobile, user). part(checkout_page, user).
part(logs, watch). part(metrics, watch). part(alerts, watch).
calls(browser, checkout_page). calls(mobile, gateway). calls(checkout_page, gateway).
calls(gateway, auth). calls(gateway, orders). calls(orders, payments). calls(orders, queue).
calls(queue, worker). calls(worker, storage). calls(orders, db). calls(payments, db). calls(auth, cache).
calls(metrics, alerts). calls(logs, alerts).
watches(logs, gateway). watches(metrics, orders). watches(metrics, db).
floor(app, infra). floor(user, app).
slow(payments).
named(infra, "infrastructure"). named(app, "application"). named(user, "the user"). named(watch, "observability").
at_the_side(watch).
looks(db, cylinder). looks(storage, cylinder). looks(queue, torus). looks(cache, sphere).
looks(browser, sphere). looks(mobile, sphere). looks(gateway, cone). looks(alerts, pyramid).
```

```datalog
node(M) :- part(M, _).
on_layer(M, L) :- part(M, L).
labelled(L, S) :- named(L, S).
layer_above(L, K) :- floor(L, K).
layer_side(L) :- at_the_side(L).
shape(M, S) :- looks(M, S).
link(M, N) :- calls(M, N).
link(M, N) :- watches(M, N).
link_tagged(M, N, watch) :- watches(M, N).
tagged(M, slow) :- slow(M).
tag_colour(slow, "#e5484d").
tag_colour(watch, "#8a8f98").
tour(buy, "One purchase").
tour_step(buy, 1, "The user", "A person presses Buy on the checkout page.").
step_lights(buy, 1, browser). step_lights(buy, 1, checkout_page).
tour_step(buy, 2, "The application", "The gateway hands the order to orders, which charges through payments.").
step_lights(buy, 2, gateway). step_lights(buy, 2, orders). step_lights(buy, 2, payments).
step_note(buy, 2, "the slow one", "payments answers in two seconds at the 95th percentile.").
step_points(buy, 2, "the slow one", payments).
tour_step(buy, 3, "The ground", "Both write to the database; the queue takes the rest for the worker.").
step_lights(buy, 3, db). step_lights(buy, 3, queue). step_lights(buy, 3, orders). step_lights(buy, 3, payments).
```

```rofl
? scene_node(M, L, R)
never L lies above itself
never M is on no layer
draw scene
```
