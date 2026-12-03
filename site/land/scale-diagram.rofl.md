---
reads:
  - "@graph"
  - "@style"
---

# A single architecture diagram

> The smallest model worth writing down: four boxes and the calls between
> them, each in its layer. The check that no call goes up a layer already
> holds or fails here.

```datalog
layer(browser, 0). layer(web, 1). layer(api, 2). layer(db, 3).
is_a(browser, person). is_a(db, database).
named(browser, "Browser"). named(web, "Web"). named(api, "API"). named(db, "Database").
calls(browser, web). calls(web, api). calls(api, db).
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
