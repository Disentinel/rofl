---
world: view-flowchart
reads:
  - "@tour"
---

# The flowchart view

> The words a notebook draws a flowchart with: steps in swimlanes, what
> comes after each, a condition on a way out, the main path drawn first.
> The rules below decide where a step stands: its column is the fewest
> steps from a start, so a way back (a retry, a loop) never pushes a step
> to the right and is drawn as a return under its lane. The renderer only
> draws: each lane a band with its name, each step a card coloured by its
> kind, the ways between them square, a condition said on its way, the main
> path thick with a run along it. A step is a mark, so a tour
> (domains/cs/hci/visual/tour/tour.rofl.md) lights it and points panes at it.

Declared as facts:

- <a id="step"></a>A mark M is a step
- <a id="goes"></a>After a mark M comes a mark N
- <a id="goes_when"></a>After a mark M comes a mark N when S
- <a id="starts"></a>A mark M starts the flow
- <a id="lane"></a>The lane L is called S
- <a id="lane_order"></a>The lane L stands at the place I
- <a id="in_lane"></a>A mark M runs in the lane L
- <a id="step_kind"></a>A mark M is a step of the kind K
- <a id="on_main"></a>A mark M is on the main path
- <a id="subtitled"></a>A mark M is subtitled S
- <a id="tagged"></a>A mark M is tagged a tag K
- <a id="labelled"></a>A mark M is labelled S
- <a id="tag_colour"></a>A tag K is coloured C
- <a id="flowchart_step"></a>A mark M is drawn in the lane L at the column C as K
- <a id="flowchart_link"></a>The flowchart goes from a mark M to a mark N saying S
- <a id="flowchart_main"></a>The main path goes from a mark M to a mark N
- <a id="flowchart_back"></a>The way from a mark M to a mark N goes back
- <a id="flowchart_lane"></a>The lane L is drawn as S at the place I
- <a id="unreached"></a>No start reaches a mark M
- <a id="lane_unnamed"></a>No lane is called L

> Kinds the renderer draws: `start` and `end` (a pill), `action` (the
> default), `decision` (a diamond), `data` (a slanted card), `wait`,
> `external`, `error`; each has its colour and a small sign, and the legend
> names the kinds drawn. A step nothing comes to starts the flow unless some
> step is said to (`starts`). A step with no lane runs in the lane `main`.
> `never M is unreached` names a step no start leads to, which has no
> column; `never L is a lane unnamed` a lane a step runs in that no `lane`
> fact calls anything.

```datalog
flow_link(M, N) :- goes(M, N).
flow_link(M, N) :- goes_when(M, N, _).
entered(N) :- flow_link(_, N).
start_said(yes) :- starts(_).
flow_start(M) :- starts(M).
flow_start(M) :- step(M), not entered(M), not start_said(yes).
lattice flow_col(M, min D).
flow_col(M, 0) :- flow_start(M).
flow_col(N, E) :- flow_col(M, D), flow_link(M, N), E is D + 1.
laned(M) :- in_lane(M, _).
flow_lane(M, L) :- in_lane(M, L).
flow_lane(M, main) :- step(M), not laned(M).
kinded(M) :- step_kind(M, _).
flow_kind(M, K) :- step_kind(M, K).
flow_kind(M, action) :- step(M), not kinded(M).
flowchart_step(M, L, C, K) :- step(M), flow_lane(M, L), flow_col(M, C), flow_kind(M, K).
flowchart_link(M, N, "") :- goes(M, N).
flowchart_link(M, N, S) :- goes_when(M, N, S).
flowchart_main(M, N) :- flow_link(M, N), on_main(M), on_main(N).
flowchart_back(M, N) :- flow_link(M, N), flow_col(M, C), flow_col(N, D), D <= C.
used_lane(L) :- flow_lane(_, L).
ordered(L) :- lane_order(L, _).
lane_name(L, S) :- lane(L, S).
named(L) :- lane(L, _).
lane_name(main, "") :- used_lane(main), not named(main).
flowchart_lane(L, S, I) :- used_lane(L), lane_name(L, S), lane_order(L, I).
flowchart_lane(L, S, 99) :- used_lane(L), lane_name(L, S), not ordered(L).
placed_step(M) :- flow_col(M, _).
unreached(M) :- step(M), not placed_step(M).
lane_unnamed(L) :- used_lane(L), not lane_name(L, _).
```
