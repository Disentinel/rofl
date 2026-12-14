---
reads:
  - "@scene"
  - "@tour"
---

# A data centre, by what it is made of

> Three floors of one site: the edge where requests come in, the services
> on it, the stores at the bottom, and the watch at the side. Each part is
> drawn as what it is: a store a cylinder, a cache a sphere, a queue a
> ring, a balancer a cone, a CDN a pyramid. A service is as tall as it has
> replicas, a store as tall as its terabytes, so the heights are numbers.
> A service with one replica is fragile, and so is every service that
> calls one: the rules colour the whole reach of a single point of failure.

Declared as facts:

- <a id="part"></a>A part P of the kind K stands on the floor F
- <a id="calls"></a>A part A calls a part B
- <a id="replicas"></a>A part P runs N replicas
- <a id="holds_tb"></a>A part P holds T terabytes
- <a id="backed_up"></a>A part P is backed up
- <a id="kind_shape"></a>A kind K is drawn as S
- <a id="fragile"></a>A part P is fragile
- <a id="hangs_on"></a>A part P hangs on a fragile part
- <a id="unsaved"></a>A store P is not backed up

```datalog
part(users, people, edge). part(cdn, cdn, edge). part(lb, balancer, edge).
part(web, service, apps). part(api, service, apps). part(search, service, apps). part(billing, service, apps). part(mailer, service, apps).
part(orders_db, store, data). part(index, store, data). part(sessions, cache, data). part(jobs, queue, data). part(blobs, store, data).
part(prometheus, service, watch). part(grafana, service, watch). part(pager, service, watch).
calls(users, cdn). calls(cdn, lb). calls(lb, web). calls(lb, api).
calls(web, api). calls(api, search). calls(api, billing). calls(billing, mailer).
calls(api, orders_db). calls(api, sessions). calls(search, index). calls(billing, jobs). calls(mailer, jobs). calls(web, blobs).
calls(prometheus, grafana). calls(prometheus, pager).
replicas(web, 3). replicas(api, 4). replicas(search, 2). replicas(billing, 1). replicas(mailer, 2).
replicas(prometheus, 1). replicas(grafana, 1). replicas(pager, 1).
holds_tb(orders_db, 3). holds_tb(index, 2). holds_tb(blobs, 4).
backed_up(orders_db). backed_up(blobs). backed_up(index).
kind_shape(people, sphere). kind_shape(cdn, pyramid). kind_shape(balancer, cone).
kind_shape(store, cylinder). kind_shape(cache, sphere). kind_shape(queue, torus).
floor_above(apps, data). floor_above(edge, apps).
named(edge, "edge"). named(apps, "services"). named(data, "stores"). named(watch, "watch").
```

```datalog
node(P) :- part(P, _, _).
on_layer(P, F) :- part(P, _, F).
layer_above(F, G) :- floor_above(F, G).
layer_side(watch).
labelled(F, S) :- named(F, S).
link(A, B) :- calls(A, B).
shape(P, S) :- part(P, K, _), kind_shape(K, S).
node_height(P, N) :- replicas(P, N).
node_height(P, T) :- holds_tb(P, T).
fragile(P) :- replicas(P, 1), part(P, _, apps).
hangs_on(P) :- calls(P, Q), fragile(Q).
hangs_on(P) :- calls(P, Q), hangs_on(Q).
unsaved(P) :- part(P, store, _), not backed_up(P).
tagged(P, fragile) :- fragile(P).
tagged(P, exposed) :- hangs_on(P), not fragile(P).
tag_colour(fragile, "#e5484d").
tag_colour(exposed, "#f5a524").

tour(request, "One checkout, floor by floor").
tour_step(request, 1, "In at the edge", "A person's request passes the CDN and the balancer, which picks web or api.").
step_lights(request, 1, users). step_lights(request, 1, cdn). step_lights(request, 1, lb).
tour_step(request, 2, "The tall one", "api runs four replicas, the tallest service: it takes every checkout.").
step_lights(request, 2, api). step_lights(request, 2, web).
tour_step(request, 3, "One replica", "billing runs one replica: when it falls, api and the balancer above it wait on it.").
step_lights(request, 3, billing). step_lights(request, 3, api). step_lights(request, 3, lb).
step_note(request, 3, "why amber", "A part is amber when anything it calls, however far down, is fragile.").
step_points(request, 3, "why amber", api).
tour_step(request, 4, "Down to the stores", "orders_db and blobs are the tall cylinders; jobs is the ring billing and mailer write to.").
step_lights(request, 4, orders_db). step_lights(request, 4, blobs). step_lights(request, 4, jobs). step_lights(request, 4, sessions).
```

```rofl
? fragile(P)
? hangs_on(P)
never P is not backed up
never M has a shape the scene cannot draw
never M is on no layer
draw scene
```
