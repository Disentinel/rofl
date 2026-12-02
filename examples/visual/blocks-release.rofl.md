---
reads:
  - rofl:visual/blocks.rofl.md
  - rofl:visual/tour.rofl.md
---

# A release, as a stack of blocks

> Each service of a release is a block, its height the days of work left;
> what a service is built on is the block under it. The stack shows at a
> glance what waits on what: `api` stands on `db`, the `web` on the `api`,
> and `auth` and `docs` stand alone. The blocks a failing check names are tagged `late` and drawn
> red; `never M rests on itself` keeps the stack standing. A tour walks
> the stack as it walks a graph or the atlas.

```datalog
service(db). service(auth). service(api). service(web). service(docs).
days(db, 3). days(auth, 2). days(api, 4). days(web, 2). days(docs, 1).
built_on(api, db). built_on(web, api).
floor(db, 0, 0). floor(auth, 2, 0). floor(docs, 0, 2).

block(M) :- service(M).
block_at(M, X, Y) :- floor(M, X, Y).
block_size(M, 1, 1, H) :- days(M, H).
stands_on(M, N) :- built_on(M, N).
tagged(M, late) :- days(M, D), D > 3.
tag_colour(late, "#e5484d").

tour(path, "What waits on what").
tour_step(path, 1, "The base", "db is built first: three days, and everything above it waits.").
step_lights(path, 1, db).
tour_step(path, 2, "The late one", "api stands on db and takes four days: the only block past three.").
step_lights(path, 2, api). step_lights(path, 2, db).
step_note(path, 2, "why it is late", "A block is late when more than three days of work are left in it.").
step_points(path, 2, "why it is late", api).
tour_step(path, 3, "The top", "web waits on both: it starts on day seven.").
step_lights(path, 3, web).
```

```rofl
? block_xyz(M, X, Y, Z)
never M rests on itself
draw blocks
```
