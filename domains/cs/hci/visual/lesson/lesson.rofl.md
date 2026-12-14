---
world: view-lesson
reads:
  - "@tour"
---

# The lesson view

> The words a notebook draws a lesson with: a small system on an isometric
> floor, each part drawn as its body (a laptop, a server, a database, a
> crowd), the links between them with requests running along them, a row
> of meters over the picture and what changed since the step before under
> it. A lesson is a tour (domains/cs/hci/visual/tour/tour.rofl.md): the step shown is
> `at_step(T, N)`, and everything here is said as of that step. A part, a
> link or a meter's value can begin at a step; until then it is not drawn.
> What is drawn, what each meter reads and what changed follow from the
> rules below; the renderer only draws.

Declared as facts:

- <a id="thing"></a>A mark M is drawn as the body B
- <a id="placed"></a>A mark M is placed at X Y
- <a id="appears_at"></a>A mark M appears at the step S
- <a id="link"></a>A mark M links to a mark N
- <a id="link_appears_at"></a>The link from a mark M to a mark N appears at the step S
- <a id="flows"></a>Requests of the kind K flow from a mark M to a mark N
- <a id="link_says"></a>The link from a mark M to a mark N says S
- <a id="badge"></a>A mark M wears the badge S
- <a id="does"></a>A mark M does A
- <a id="does_at"></a>A mark M does A at the step S
- <a id="tagged"></a>A mark M is tagged a tag K
- <a id="labelled"></a>A mark M is labelled S
- <a id="tag_colour"></a>A tag K is coloured C
- <a id="meter_from"></a>The meter K reads V from the step S
- <a id="sums"></a>The meter T sums the meter K
- <a id="meter_unit"></a>The meter K counts in U
- <a id="meter_order"></a>The meter K stands at the place I
- <a id="now"></a>The step now is S
- <a id="lesson_node"></a>A mark M is drawn as B at X Y now
- <a id="lesson_link"></a>A link from a mark M to a mark N carries K now
- <a id="meter"></a>The meter K reads V now
- <a id="changed"></a>The meter K changed from A to B
- <a id="appeared"></a>A mark M appeared at this step
- <a id="doing"></a>A mark M is doing A now
- <a id="unplaced"></a>A mark M is not placed

> Bodies the renderer draws: `laptop`, `phone`, `server`, `dns`,
> `balancer`, `database`, `cache`, `queue`, `crowd`, `file`, `rules`,
> `fact`, `derived`, `person`, `agent`, `board`, `doc`, `branch`, `test`;
> any other is a plain box. A kind of flow is `request`, `response`,
> `handshake`, a word carried as its sign (`edit` ✎, `question` ?,
> `finding` !, `commit` ●, `answer` ✓) or any word (a dot of the default
> colour). What a part does moves it by its sense: `writes` (a pen at work
> over it), `reads` (a beam sweeping it), `checks` (a lens circling it),
> `thinks` (dots rising), `alarms` (it shakes and glows), `waits` (it
> breathes); a part does a thing at every step (`does`) or at one step
> (`does_at`). `never M is not placed` names a part the
> picture could not put down.

```datalog
stepping(T) :- at_step(T, _).
now(S) :- at_step(_, S).
now(1) :- not some_step(yes).
some_step(yes) :- stepping(_).
later(M) :- appears_at(M, S0), now(S), S0 > S.
shown(M) :- thing(M, _), not later(M).
link_later(M, N) :- link_appears_at(M, N, S0), now(S), S0 > S.
link_shown(M, N) :- link(M, N), shown(M), shown(N), not link_later(M, N).
placed_thing(M) :- placed(M, _, _).
unplaced(M) :- thing(M, _), not placed_thing(M).
lesson_node(M, B, X, Y) :- shown(M), thing(M, B), placed(M, X, Y).
flowing(M, N) :- flows(M, N, _).
lesson_link(M, N, K) :- link_shown(M, N), flows(M, N, K).
lesson_link(M, N, still) :- link_shown(M, N), not flowing(M, N).
appeared(M) :- shown(M), appears_at(M, S), now(S), S > 1.
doing(M, A) :- shown(M), does(M, A).
doing(M, A) :- shown(M), does_at(M, A, S), now(S).
overset(K, S0) :- now(S), meter_from(K, S0, _), meter_from(K, S1, _), S0 < S1, S1 <= S.
set_at(K, S0) :- now(S), meter_from(K, S0, _), S0 <= S, not overset(K, S0).
given_meter(K, V) :- set_at(K, S0), meter_from(K, S0, V).
was_overset(K, S0) :- now(S), meter_from(K, S0, _), meter_from(K, S1, _), S0 < S1, S1 < S.
was_at(K, S0) :- now(S), meter_from(K, S0, _), S0 < S, not was_overset(K, S0).
given_was(K, V) :- was_at(K, S0), meter_from(K, S0, V).
summed(T) :- sums(T, _).
meter(K, V) :- given_meter(K, V), not summed(K).
meter(T, V) :- summed(T), V is sum(X ; K : sums(T, K), given_meter(K, X)).
meter_was(K, V) :- given_was(K, V), not summed(K).
was_summed(T) :- summed(T), sums(T, K), given_was(K, _).
meter_was(T, V) :- was_summed(T), V is sum(X ; K : sums(T, K), given_was(K, X)).
changed(K, A, B) :- meter_was(K, A), meter(K, B), A != B.
```
