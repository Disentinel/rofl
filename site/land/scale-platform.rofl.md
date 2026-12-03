---
reads:
  - "@graph"
  - "@style"
---

# A social network of thirty parts

> A social network in the shape of the DeathStarBench benchmark: a gateway,
> a service that composes a post out of five others, a cache and a store
> behind most of them. The calls are written
> from memory of that benchmark, not scanned from it. `social_graph` calls
> `user` in its own layer, which the check allows; a call up a layer it
> would not.

```datalog
layer(client, 0). layer(media_client, 0). is_a(client, person). is_a(media_client, person).
layer(gateway, 1). layer(media_frontend, 1).
layer(compose_post, 2).
layer(text, 3). layer(unique_id, 3). layer(home_timeline, 3). layer(user_timeline, 3).
layer(user, 4). layer(social_graph, 4). layer(post_storage, 4). layer(url_shorten, 4). layer(user_mention, 4). layer(media, 4).
layer(user_cache, 5). is_a(user_cache, database). calls(user, user_cache).
layer(social_graph_cache, 5). is_a(social_graph_cache, database). calls(social_graph, social_graph_cache).
layer(post_storage_cache, 5). is_a(post_storage_cache, database). calls(post_storage, post_storage_cache).
layer(user_timeline_cache, 5). is_a(user_timeline_cache, database). calls(user_timeline, user_timeline_cache).
layer(home_timeline_cache, 5). is_a(home_timeline_cache, database). calls(home_timeline, home_timeline_cache).
layer(url_shorten_cache, 5). is_a(url_shorten_cache, database). calls(url_shorten, url_shorten_cache).
layer(media_cache, 5). is_a(media_cache, database). calls(media, media_cache).
layer(user_db, 6). is_a(user_db, database). calls(user, user_db).
layer(social_graph_db, 6). is_a(social_graph_db, database). calls(social_graph, social_graph_db).
layer(post_storage_db, 6). is_a(post_storage_db, database). calls(post_storage, post_storage_db).
layer(user_timeline_db, 6). is_a(user_timeline_db, database). calls(user_timeline, user_timeline_db).
layer(url_shorten_db, 6). is_a(url_shorten_db, database). calls(url_shorten, url_shorten_db).
layer(media_db, 6). is_a(media_db, database). calls(media, media_db).
calls(client, gateway). calls(media_client, media_frontend).
calls(gateway, compose_post). calls(gateway, home_timeline). calls(gateway, user_timeline). calls(gateway, user). calls(gateway, social_graph).
calls(media_frontend, media).
calls(compose_post, text). calls(compose_post, unique_id). calls(compose_post, user). calls(compose_post, media). calls(compose_post, post_storage). calls(compose_post, user_timeline). calls(compose_post, home_timeline).
calls(text, url_shorten). calls(text, user_mention).
calls(home_timeline, post_storage). calls(home_timeline, social_graph).
calls(user_timeline, post_storage).
calls(social_graph, user).
calls(user_mention, user_cache). calls(user_mention, user_db).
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
