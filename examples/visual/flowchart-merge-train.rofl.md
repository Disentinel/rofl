---
reads:
  - "@flowchart"
  - "@tour"
---

# How a pull request lands, as a flowchart

> The merge train of CLAUDE.md in the words of `@flowchart`: who does a
> step is its lane, what kind of step it is its colour, a condition is said
> on its way. Nothing here says a column: the flowchart's rules give each
> step the fewest steps from the push, so the way back from a red check
> does not push anything right. A tour walks the main path.

```datalog
lane(agent, "Agent"). lane(ci, "CI"). lane(train, "Merge train").
lane_order(agent, 1). lane_order(ci, 2). lane_order(train, 3).

-- who does what, in the train's own words: job(Step, Who, What, Note), and what kind of job it is
job(push, agent, "Push, label queue", "and keep working").
job(checks, ci, "Fast checks", "of the head itself").
job(stack, train, "Stack on main", "ledgers merged by line").
job(judge, train, "train.rofl judges", "a world moved by no change?").
job(faults, ci, "Planted faults", "once for the whole train").
job(land, train, "Land by squash", "a comment by feature").
job(back, agent, "Back unlabelled", "a comment says why").
job(fix, agent, "Push a fix", "taken without a label").
is_a(push, start). is_a(land, end). is_a(judge, decision).
is_a(checks, wait). is_a(faults, wait). is_a(back, error).

-- the flowchart's words, said by rules over the jobs
step(M) :- job(M, _, _, _).
in_lane(M, L) :- job(M, L, _, _).
labelled(M, S) :- job(M, _, S, _).
subtitled(M, S) :- job(M, _, _, S).
step_kind(M, K) :- is_a(M, K).
starts(push).

goes(push, checks).
goes_when(checks, stack, "green").
goes_when(checks, fix, "red").
goes(fix, checks).
goes(stack, judge).
goes_when(judge, faults, "holds").
goes_when(judge, back, "cannot stack").
goes_when(faults, land, "green").
on_main(push). on_main(checks). on_main(stack). on_main(judge). on_main(faults). on_main(land).

tour(lands, "How a request lands").
tour_step(lands, 1, "Push and label", "The agent pushes and labels the request `queue`, and goes on working: nobody waits for CI.").
step_lights(lands, 1, push).
tour_step(lands, 2, "The train", "The train waits for the head's fast checks, stacks every labelled request on main and makes the goldens once.").
step_lights(lands, 2, checks). step_lights(lands, 2, stack).
tour_step(lands, 3, "Judged, then landed", "train.rofl says whether a world moved that no change meant; the planted faults run once; each request lands by its own squash.").
step_lights(lands, 3, judge). step_lights(lands, 3, faults). step_lights(lands, 3, land).
```

```rofl
? flowchart_step(M, L, C, K)
never unreached(M)
never lane_unnamed(L)
draw flowchart
```
