---
name: lesson
description: Make an interactive step-by-step lesson picture of how a system works (a request's path, a load balancer, a cache, a queue, a failover) as a ROFL notebook drawn by `draw lesson`. Use when someone asks to explain or teach how a system or mechanism behaves, wants a picture like an interactive system-design course, or wants a walkthrough where numbers change step by step.
---

# Make a lesson

A lesson is a small system on an isometric floor, walked in steps. Each step changes a few facts: a part appears, a
link starts carrying requests, a cost goes up. Everything the reader sees is derived from those facts by the rules of
domains/cs/hci/visual/lesson/lesson.rofl.md, as of the step shown:
- which parts and links are drawn;
- what each meter reads;
- the meters that sum others;
- what changed since the step before.

So you never type a total or a "what changed" line, and every number answers `why`. The picture is
vscode/visual/pic-lesson.ts. The worked example is examples/visual/lesson-request.rofl.md: copy its shape.

## 1. Find the one question

A lesson answers one question a reader has, for example "where does the time of a page load go?" or "why does one
server fall over and three don't?". Write it as the lesson's title and its first paragraph. A lesson that answers two
questions is two lessons.

## 2. The story: 5 to 10 steps

A lesson moves in this order:
1. a problem (something is slow, down or wrong);
2. the techniques that explain it, one per step, each adding one part or one cost;
3. the solution;
4. a case that breaks it: a slow query, a far user, a dead server;
5. a recap.

One step changes one thing. If a step needs two sentences to say what changed, split it.

## 3. The system as facts

Keep the domain in its own words in the first datalog cell. Then map it onto the lesson's words in the second cell.
The example uses `part`, `call` and `cost`.

| lesson word | what it says | how to choose it |
|---|---|---|
| `thing(M, B)` | M is drawn as body B | B is one of `laptop`, `phone`, `server`, `dns`, `balancer`, `database`, `cache`, `queue`, `crowd`, `file`, `rules`, `fact`, `derived`. Anything else is a plain box |
| `placed(M, X, Y)` | where M stands on the floor | Put the flow left to right, 4 or 5 cells apart, sideways helpers (DNS, cache) 5 or 6 cells off the main line. Bodies are about 2 by 2 cells |
| `appears_at(M, S)` | M is drawn from step S | Leave it out for a part that is there from the start |
| `link(M, N)`, `link_appears_at(M, N, S)` | a line with an arrow | |
| `flows(M, N, K)` | dots run along it | K is `request`, `response` or `handshake` (handshake is drawn dashed); any other word gets the default colour. Make it depend on `now(T)` so the dots start at their step |
| `meter_from(K, S, V)` | meter K reads V from step S until it is set again | Set a meter only at the steps where it changes. A meter reads nothing before its first step, so set it to 0 at step 1 if it should show from the start |
| `sums(T, K)` | meter T is the sum of the meters K | Never set a total by hand |
| `meter_unit(K, U)`, `meter_order(K, I)`, `labelled(K, S)` | how a meter is shown | Name meters apart from parts (`server_time`, not `server`), or a label meant for one names the other |
| `badge(M, S)` | a pill over a part | Tag the part (`tagged(M, slow)`, `tag_colour(slow, "#e5484d")`) and the pill turns red |
| `link_says(M, N, S)` | a pill on a link | the request it carries, or what it costs |

`now(S)` is the step shown, and it is 1 when no tour runs. A badge or label that holds only from some step is a rule
on `now`, as in the example's `badge(database, ...) :- now(S), scanning_from(F), S >= F.`

## 4. The steps as a tour

The steps are a tour (domains/cs/hci/visual/tour/tour.rofl.md):
- `tour(T, Title)`;
- `tour_step(T, N, Short, Text)`;
- `step_lights(T, N, M)` for each part the step is about;
- `step_note(T, N, Title, Text)` with `step_points(T, N, Title, M)` for the key idea of the step, aimed at its part.

The page gives the shown step back as `at_step(T, N)`, the rules run again, and the picture is redrawn.

## 5. Check it before showing it

```
npm run nb -- path/to/lesson.rofl.md
```

- Add `never M is not placed` to the last cell. It must hold.
- `? meter(K, V)` must read step 1's values.
- To check a later step, run a copy with `at_step(T, N).` added as a fact. Read the text picture: meters with
  `(was ...)`, the parts, the links. The totals must be what the story says. If one is not, fix the costs and leave
  the sum alone.
- If you edit the notebook in this tree, edit it with `npm run nb -- edit` (CLAUDE.md).

## 6. Show it

`npm run workbench` builds workbench/dist with `lib/embed.js`. A page that does
`mount(el, text)` and then `go([tour, 1])` shows the lesson with its tour bar. To publish it as an artifact, take
the page of the blocks, scene or lesson demos in this thread's history: the embed lib plus the vocabularies, with
`.rofl` and `.md` files sent as `text/plain`.

Before showing it, check it in a browser (Playwright), at step 1 and at the step with the case that breaks it.

## What a lesson must not do

- It must not type a derived number (a total, a share, a "was") or a "what changed" line by hand. The point of
  the form is that those are rules.
- It must not place anything the renderer could compute. If a lesson needs a new body, a new meter shape or a
  layout by rule, add it to domains/cs/hci/visual/lesson/lesson.rofl.md and pic-lesson.ts for every lesson, not to one lesson.
