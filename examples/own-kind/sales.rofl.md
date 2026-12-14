---
reads:
  - "./funnel.rofl.md"
  - "./corp.rofl.md"
---

# Where the quarter's leads went

> Each stage of the sales funnel, as many as reached it. The stage that
> loses more than half of what came to it is marked `leak`.

```rofl
`visit` lets 12000 through.
`visit` comes 1 in the funnel.
`signup` lets 3100 through.
`signup` comes 2 in the funnel.
`trial` lets 1900 through.
`trial` comes 3 in the funnel.
`paid` lets 310 through.
`paid` comes 4 in the funnel.
```

```datalog
loses_half(S) :- stage(S, N), stage_order(S, I), stage_order(P, J), J is I - 1, stage(P, M), N * 2 < M.
tagged(S, leak) :- loses_half(S).
tag_colour(leak, "#e4002b").
```

```rofl
never loses_half(trial)
draw funnel
```
