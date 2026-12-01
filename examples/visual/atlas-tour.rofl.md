---
reads:
  - rofl:visual/atlas.rofl.md
  - rofl:visual/tour.rofl.md
---

# An atlas of a small tree, a tour and a pick

> The words of visual/atlas.rofl.md over five files of a made-up tree, as
> atlas/atlas.rofl.md says them over ROFL's own. The page (atlas/page.ts)
> brings `picked(M)` and `at_step(T, N)`; here both are given as facts, so
> what the page would draw is answered without it: what is lit, the
> panel's rows and list, the narrative of the step shown and the routes.

```datalog
file("src/api.ts", "src", ".", ts, 120).
file("src/parser.ts", "src", ".", ts, 300).
file("src/store.ts", "src", ".", ts, 80).
file("cli/main.ts", "cli", ".", ts, 60).
file("README.md", ".", ".", md, 40).
uses("src/api.ts", "src/parser.ts", value).
uses("src/api.ts", "src/store.ts", value).
uses("cli/main.ts", "src/api.ts", value).

place(P, R) :- file(P, R, _, _, _).
lit(F) :- picked(F).
lit(G) :- picked(F), uses(G, F, _).
route(G, F, impact) :- picked(F), uses(G, F, _).
used_n(F, N) :- picked(F), N is count(G : uses(G, F, _)).
panel(file, right, P) :- picked(P).
panel_row(file, 1, "used by", N) :- used_n(_, N).
panel_item(file, G, G, G) :- picked(P), uses(G, P, _).

tour(start, "Where to start").
tour_step(start, 1, "The door", "README.md says what the tree is.").
step_lights(start, 1, "README.md").
tour_step(start, 2, "The library", "api.ts is what every caller goes through.").
step_lights(start, 2, "src/api.ts").
lit(M) :- at_step(T, N), step_lights(T, N, M).
narrative(S, X) :- at_step(T, N), tour_step(T, N, S, X).

picked("src/api.ts").
at_step(start, 2).
```

```rofl
? lit(M)
? panel_row(P, I, S, V)
? narrative(T, S)
never the tour T at its step N lights nowhere
never the panel P lists nowhere
```
