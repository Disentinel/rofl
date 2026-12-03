---
reads:
  - "@graph"
  - "@style"
---

# A shop of a dozen services

> Online Boutique, the microservices demo of Google Cloud: eleven services
> and a cache, the calls as its architecture diagram draws them. The layers
> are ours: the edge, the services that compose others, the services that
> only answer, the stores.

```datalog
layer(user, 0). layer(loadgenerator, 0).
layer(frontend, 1).
layer(checkout, 2). layer(recommendation, 2).
layer(cart, 3). layer(productcatalog, 3). layer(currency, 3). layer(shipping, 3). layer(payment, 3). layer(email, 3). layer(ad, 3).
layer(redis, 4).
is_a(user, person). is_a(redis, database).
calls(user, frontend). calls(loadgenerator, frontend).
calls(frontend, ad). calls(frontend, cart). calls(frontend, checkout). calls(frontend, currency). calls(frontend, productcatalog). calls(frontend, recommendation). calls(frontend, shipping).
calls(checkout, cart). calls(checkout, currency). calls(checkout, email). calls(checkout, payment). calls(checkout, productcatalog). calls(checkout, shipping).
calls(recommendation, productcatalog).
calls(cart, redis).
```

```datalog
node(A) :- layer(A, _).
link(A, B) :- calls(A, B).
level(A, N) :- layer(A, N).
tagged(A, K) :- is_a(A, K).
labelled(A, S) :- named(A, S).
up(A, B) :- calls(A, B), layer(A, N), layer(B, M), M < N.
link_tagged(A, B, upward) :- up(A, B).
called(B) :- calls(_, B).
caller(A) :- calls(A, _).
alone(A) :- layer(A, _), not called(A), not caller(A).
looks_like(all, grafema).
```

```rofl
never up(A, B)
never alone(A)
draw architecture
```
