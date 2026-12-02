---
reads:
  - "@atlas"
  - "@tour"
  - "@ask"
---

# The atlas of this tree

> ROFL's own repository as a map, in the words of domains/visual/atlas/atlas.rofl.md.
> The facts come from scanners/repo_map.ts: every tracked file
> (`file(P, R, D, L, N)`: its path, first and second directory, language,
> lines), what it uses (`uses(F, G, How)`: an import, a Rust module, a
> notebook's `reads:`) and the files a document links to (`mentions`).
> `npm run atlas` scans the tree and builds the page; the page runs this
> notebook in the browser each time a place is picked or a tour moves.
>
> Everything on the page is a fact of the rules below: the hexagons, what
> is lit, each number on a panel, the narrative and the tours. A pick
> lights the file, what it uses and what uses it, and counts what a change
> of it reaches through uses.

## The map

```datalog
place(P, R) :- file(P, R, _, _, _).
district(P, D) :- file(P, R, D, _, _), D != ".".
needs(F, G) :- uses(F, G, H), H != type.
reaches(F, G) :- needs(F, G).
reaches(F, H) :- needs(F, G), reaches(G, H).
```

## A pick

```datalog
lit(F) :- picked(F).
lit(G) :- picked(F), uses(F, G, _).
lit(G) :- picked(F), uses(G, F, _).
lit(G) :- picked(F), mentions(G, F).
focus(F) :- lit(F).
route(F, G, uses) :- picked(F), uses(F, G, _).
route(G, F, impact) :- picked(F), uses(G, F, _).
route(G, F, mentions) :- picked(F), mentions(G, F).
how_verb(value, "imports"). how_verb(type, "imports types from"). how_verb(reads, "reads"). how_verb(rust, "declares or calls into").
how_verb(thread, "starts a worker of"). how_verb(child, "spawns").
route_verb(A, B, V) :- route(A, B, _), uses(A, B, H), how_verb(H, V).
route_verb(A, B, "links to") :- route(A, B, mentions).
route_kind(uses, "what the picked file uses").
route_kind(impact, "what uses it: a change of it reaches them").
route_kind(mentions, "documents that link to it").
route_kind(tour, "the step before leads here").

uses_n(F, N) :- picked(F), N is count(G : uses(F, G, _)).
used_n(F, N) :- picked(F), N is count(G : uses(G, F, _)).
reach_n(F, N) :- picked(F), N is count(G : reaches(G, F)).
mention_n(F, N) :- picked(F), N is count(G : mentions(G, F)).

panel(file, right, P) :- picked(P).
panel_row(file, 1, "region", R) :- picked(P), file(P, R, _, _, _).
panel_row(file, 2, "language", L) :- picked(P), file(P, _, _, L, _).
panel_row(file, 3, "lines", N) :- picked(P), file(P, _, _, _, N).
panel_row(file, 4, "uses", N) :- uses_n(_, N).
panel_row(file, 5, "used by", N) :- used_n(_, N).
panel_row(file, 6, "a change of it reaches", N) :- reach_n(_, N).
panel_row(file, 7, "documents naming it", N) :- mention_n(_, N).
panel(users, right, "used by") :- picked(P), uses(_, P, _).
panel_item(users, G, G, G) :- picked(P), uses(G, P, _).
panel(needs, right, "uses") :- picked(P), uses(P, _, _).
panel_item(needs, G, G, G) :- picked(P), uses(P, G, _).
panel(docs, right, "documents naming it") :- picked(P), mentions(_, P).
panel_item(docs, G, G, G) :- picked(P), mentions(G, P).

narrative(P, "Lit: the file, what it uses and what uses it. Arrows point from a file to what it uses: blue from it, red into it from what a change of it would touch; a pointer over one says how. Each number on the panel has its proof: click it.") :- picked(P), not at_step(_, _).
```

## The whole

```datalog
narrative("ROFL, the whole tree", "Each hexagon is a tracked file, grouped by its top directory. Pick one to see what it uses and what uses it, or take a tour.") :- not picked(_), not at_step(_, _).
files_n(N) :- N is count(P : file(P, _, _, _, _)).
lines_n(N) :- N is sum(K ; P : file(P, _, _, _, K)).
links_n(N) :- N is count(F, G : uses(F, G, _)).
panel(whole, left, "the tree") :- not picked(_).
panel_row(whole, 1, "files", N) :- files_n(N), not picked(_).
panel_row(whole, 2, "lines", N) :- lines_n(N), not picked(_).
panel_row(whole, 3, "uses between files", N) :- links_n(N), not picked(_).
```

## Tours

```datalog
tour(start, "Where to start").
tour_step(start, 1, "The map of the tree", "README.md says what ROFL is and maps the tree; every other entry point is linked from it.").
step_lights(start, 1, "README.md").
tour_step(start, 2, "The working agreements", "CLAUDE.md holds the goal the owner set, the commands and the rules an agent works by.").
step_lights(start, 2, "CLAUDE.md").
tour_step(start, 3, "The engine's manual", "docs/cli.md is the agent's manual: every verb, kept worlds, exit codes, rofl serve.").
step_lights(start, 3, "docs/cli.md").
tour_step(start, 4, "The book for people", "guide/ is the book for a person writing notebooks, in English and Russian.").
step_lights(start, 4, "guide/README.md").
step_lights(start, 4, "guide/QUICKSTART.md").
step_lights(start, 4, "guide/WRITING.md").
tour_step(start, 5, "Everything ever learned", "facts/findings.rofl is the ledger: each finding a fact, rendered by npm run findings.").
step_lights(start, 5, "facts/findings.rofl").

tour(engine, "How a question gets its answer").
tour_step(engine, 1, "The text is read", "rofl_parse.rs reads rules and facts into clauses; the TypeScript reference reads them in src/parser.ts.").
step_lights(engine, 1, "rust/rofl/src/rofl_parse.rs").
step_lights(engine, 1, "src/parser.ts").
tour_step(engine, 2, "The fixpoint", "engine.rs and the modules under engine/ evaluate the rules until nothing new follows.").
step_lights(engine, 2, "rust/rofl/src/engine.rs").
step_lights(engine, 2, "rust/rofl/src/engine/joinplan.rs").
step_lights(engine, 2, "rust/rofl/src/engine/delta.rs").
step_lights(engine, 2, "rust/rofl/src/engine/view.rs").
step_lights(engine, 2, "rust/rofl/src/engine/volumes.rs").
step_lights(engine, 2, "rust/rofl/src/engine/stages.rs").
step_lights(engine, 2, "rust/rofl/src/engine/prov.rs").
tour_step(engine, 3, "The verbs", "main.rs is the rofl command: ask, why, whynot, excise, load, serve.").
step_lights(engine, 3, "rust/rofl/src/bin/rofl/main.rs").
step_lights(engine, 3, "rust/rofl/src/bin/rofl/serve.rs").
step_lights(engine, 3, "rust/rofl/src/bin/rofl/kept.rs").
tour_step(engine, 4, "The reference engine", "src/api.ts is the TypeScript engine every answer of the Rust one is checked against, world by world.").
step_lights(engine, 4, "src/api.ts").
step_lights(engine, 4, "src/store.ts").

tour(pictures, "How a picture is drawn").
tour_step(pictures, 1, "The words", "visual/ holds the vocabularies a notebook draws with: graph, time, table, space, notation, and this atlas.").
step_lights(pictures, 1, "domains/visual/graph/graph.rofl.md").
step_lights(pictures, 1, "domains/visual/atlas/atlas.rofl.md").
tour_step(pictures, 2, "From facts to a view", "notebook/draw.ts collects the view facts a run concluded, and writes them as mermaid, DOT and the rest.").
step_lights(pictures, 2, "notebook/draw.ts").
tour_step(pictures, 3, "Drawn in a page", "vscode/visual/ draws a view in VS Code, the workbench and the guide's site, the same modules everywhere.").
step_lights(pictures, 3, "vscode/visual/pictures.ts").
step_lights(pictures, 3, "vscode/visual/schema.ts").
tour_step(pictures, 4, "In any page", "workbench/embed.ts runs a notebook in any page; atlas/page.ts is this page, its map, panels and tours all facts.").
step_lights(pictures, 4, "workbench/embed.ts").
step_lights(pictures, 4, "atlas/page.ts").

tour(jsmodel, "How JavaScript becomes facts").
tour_step(jsmodel, 1, "The scanner", "oxc_scan parses each file with oxc and writes its tree as facts.").
step_lights(jsmodel, 1, "domains/cs/software/code/lang/js/scanner/oxc_scan/src/lib.rs").
tour_step(jsmodel, 2, "The roles", "oxc-roles.rofl reads the tree into roles, the words of roles.rofl.").
step_lights(jsmodel, 2, "domains/cs/software/code/lang/js/oxc-roles.rofl").
step_lights(jsmodel, 2, "domains/cs/software/code/roles/roles.rofl").
tour_step(jsmodel, 3, "The model", "the rules under domains/cs/software/code/lang/js/rules/ say what the code does: calls, values, effects.").
step_lights(jsmodel, 3, "domains/cs/software/code/lang/js/rules/js-modules.rofl").

step_code(engine, 1, "rust/rofl/src/rofl_parse.rs", "pub fn parse(h: &mut Heap", 12).
step_code(engine, 2, "rust/rofl/src/engine.rs", "pub fn run(&mut self) -> Result<Outcome, Halt>", 28).
step_code(engine, 3, "rust/rofl/src/bin/rofl/main.rs", "\"ask\" | \"why\" | \"whynot\" | \"excise\" =>", 10).
step_code(engine, 4, "src/api.ts", "  why(text: Ask", 12).
step_code(pictures, 2, "notebook/draw.ts", "export function collect(", 14).
step_code(pictures, 4, "atlas/atlas.rofl.md", "lit(M) :- at_step(T, N), step_lights(T, N, M).", 5).
step_code(pictures, 4, "workbench/embed.ts", "export async function mount(", 10).
step_code(jsmodel, 2, "domains/cs/software/code/lang/js/oxc-roles.rofl", "at[tree](N, File, Line)", 6).

lit(M) :- at_step(T, N), step_lights(T, N, M).
lit(M) :- at_step(T, N), step_lights(T, N, R), place(M, R).
lit(F) :- at_step(T, N), step_code(T, N, F, _, _).
narrative(S, X) :- at_step(T, N), tour_step(T, N, S, X).
route(A, B, tour) :- at_step(T, N), M is N - 1, step_lights(T, M, A), step_lights(T, N, B), uses(B, A, _).
route(A, B, uses) :- at_step(T, N), step_lights(T, N, A), step_lights(T, N, B), uses(A, B, _).
```

## Questions

> A question asked about a file is answered here when its facts answer it:
> what a change of it touches, what uses it, what it uses. Each answer is a
> tour named after the question, made of the facts, so every step has its
> proof. Any other question, or one asked about a region or the whole tree,
> goes to the agent, whose tour these same checks hold.

```datalog
answered_here(Q) :- asked(Q, M), place(M, _), ask_intent(Q, breaks).
answered_here(Q) :- asked(Q, M), place(M, _), ask_intent(Q, users).
answered_here(Q) :- asked(Q, M), place(M, _), ask_intent(Q, needs).
tour(Q, S) :- answered_here(Q), asked_text(Q, S).
tour_captions(Q) :- asked(Q, _).
tour_step(Q, 1, M, "The file the question is about.") :- answered_here(Q), asked(Q, M).
step_lights(Q, 1, M) :- answered_here(Q), asked(Q, M).
tour_step(Q, 2, "What uses it", X) :- answered_here(Q), asked(Q, M), ask_intent(Q, breaks), X = "The files that use it directly: a change of its exports reaches them first.".
step_lights(Q, 2, G) :- answered_here(Q), asked(Q, M), ask_intent(Q, breaks), uses(G, M, _).
tour_step(Q, 3, "How far a change goes", X) :- answered_here(Q), asked(Q, M), ask_intent(Q, breaks), X = "Every file that reaches it through uses: a change of it can touch each of them.".
step_lights(Q, 3, G) :- answered_here(Q), asked(Q, M), ask_intent(Q, breaks), reaches(G, M).
tour_step(Q, 2, "What uses it", X) :- answered_here(Q), asked(Q, M), ask_intent(Q, users), not ask_intent(Q, breaks), X = "The files that use it.".
step_lights(Q, 2, G) :- answered_here(Q), asked(Q, M), ask_intent(Q, users), not ask_intent(Q, breaks), uses(G, M, _).
tour_step(Q, 2, "What it uses", X) :- answered_here(Q), asked(Q, M), ask_intent(Q, needs), not ask_intent(Q, breaks), not ask_intent(Q, users), X = "The files it uses.".
step_lights(Q, 2, G) :- answered_here(Q), asked(Q, M), ask_intent(Q, needs), not ask_intent(Q, breaks), not ask_intent(Q, users), uses(M, G, _).
```

```rofl
never the tour T at its step N lights M off the map
never the panel P lists nowhere
```
