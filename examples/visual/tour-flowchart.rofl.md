---
reads:
  - rofl:visual/graph.rofl.md
  - rofl:visual/tour.rofl.md
---

# How `rofl ask` answers, as a flowchart with a tour

> A tour outside the atlas: the same words (visual/tour.rofl.md) over a
> graph. Each step lights the boxes it is about, opens the code it names in
> a pane with its lines marked, and draws a dashed line from the pane to
> its box; a note is a pane of text. In a page (`workbench/embed.ts`) the
> list of tours and its bar stand above the picture and Previous and Next
> give the notebook `at_step(T, N)`; here the second step is given as a
> fact, so the notebook answers without a page.

```datalog
flows(question, kept). flows(kept, answer). flows(kept, parse).
flows(parse, fixpoint). flows(fixpoint, answer). flows(answer, proof).
label(question, "rofl ask L files"). label(kept, "a kept world?").
label(parse, "read the text"). label(fixpoint, "evaluate to the fixpoint").
label(answer, "the answer"). label(proof, "why: its proof").

node(M) :- label(M, _).
link(A, B) :- flows(A, B).
labelled(M, S) :- label(M, S).

tour(ask, "How a question gets its answer").
tour_step(ask, 1, "The verb", "main.rs takes the verb and the files; a world kept from an earlier run over the same files answers at once.").
step_lights(ask, 1, question). step_lights(ask, 1, kept).
step_code(ask, 1, "rust/rofl/src/bin/rofl/main.rs", "\"ask\" | \"why\" | \"whynot\" | \"excise\" =>", 10).
step_points(ask, 1, "rust/rofl/src/bin/rofl/main.rs", question).
step_note(ask, 1, "kept worlds", "A world is kept under ~/.cache/rofl/worlds by the hash of its files; an edited file is said on stderr and computed anew.").
step_points(ask, 1, "kept worlds", kept).
pane_at("kept worlds", "bottom-right").

tour_step(ask, 2, "The text, then the fixpoint", "The rules and facts are read into clauses, then evaluated until nothing new follows.").
step_lights(ask, 2, parse). step_lights(ask, 2, fixpoint).
step_code(ask, 2, "rust/rofl/src/rofl_parse.rs", "pub fn parse(h: &mut Heap", 12).
step_points(ask, 2, "rust/rofl/src/rofl_parse.rs", parse).
step_code(ask, 2, "rust/rofl/src/engine.rs", "pub fn run(&mut self) -> Result<Outcome, Halt>", 28).
step_points(ask, 2, "rust/rofl/src/engine.rs", fixpoint).

tour_step(ask, 3, "The answer and its proof", "Each answer keeps the facts it stands on; why prints them as a tree, and the TypeScript engine is checked against it byte for byte.").
step_lights(ask, 3, answer). step_lights(ask, 3, proof).
step_code(ask, 3, "src/api.ts", "  why(text: Ask", 12).
step_points(ask, 3, "src/api.ts", proof).

tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
tag_colour(lit, orange).
lights_nothing(T, N, M) :- step_lights(T, N, M), not node(M).

at_step(ask, 2).
```

```rofl
? tour_step(ask, N, S, X)
never lights_nothing(T, N, M)
draw graph
```
