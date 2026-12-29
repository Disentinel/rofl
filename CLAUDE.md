# ROFL — working agreements

The map of the tree is README.md, *What is in the tree*. Design decisions are
in `docs/`. Everything ever learned here is in `facts/findings.rofl`.

## Code questions about this tree: ask rofl before grep

`rofl ask` answers from a model of the engine's own code, the world models/engine/code.world.rofl: it scans the sources itself and takes each
edit of yours, so there is nothing to scan (build its scanner once: `cargo build --release` in domains/cs/software/code/rust/scanner/rs_tree).
The first question takes about 25 s, the next ones 0.2 s, one after an edit about 3 s. Each row is at File:Line with its line, a call over
several lines `whole`, with the `if`, `match` or closure it stands `under`. Same-named functions are told apart by the receiver's type and the path, where grep lists every `fill(`.
`callers` and `uses` close with `text:`, git grep of the whole repository for that name less the rows: every other line that writes it
(docs, ledgers, strings, files not scanned). So send no grep of the name, with it or after it.

- who calls f: `rofl ask 'callers[rust]("cut_why", Site, Caller)' models/engine/code.world.rofl`; one of several: `"whynot::fill"` (its module), `"Held::fill"` (its type or trait), `at("rust/rofl/src/store.rs", 2340)` (the place of its `fn`); `uses` also `map(f)`; `callers_unsure` the calls whose receiver's type is not known
- every function above f, any number of calls deep: `rofl ask 'needed_by[rust]("cut_why", F)' models/engine/code.world.rofl`; what f leads to: `needs[rust]("cut_why", G)`; the calls from a to b: `rofl why 'reaches[rust]("main", "cut_why")' models/engine/code.world.rofl`; from one file or folder into another: `crosses[rust]("rust/rofl/src/session.rs", "rust/rofl/src/mesh/", F, G)`
- what f calls: `rofl ask 'callees[rust]("cut_why", Site, Callee)' models/engine/code.world.rofl`; where f or a type is, with its text: `rofl ask 'defined[rust]("cut_why", D)' models/engine/code.world.rofl`

`rofl` is on PATH from the npm package, or it is rust/target/release/rofl. TypeScript (src/, scripts/): `npm run scan -- src --out /tmp/ts/code.rofl`,
then the same with `[code]` for `[rust]` and `@js /tmp/ts/code.rofl` after the question (guide/AGENTS.md); every function above f is
`callers_all[code]("f", Fn, How, Site, Caller)`, a tree by place.

Where a change of yours may lose data or stand still, ask the checks (docs/cli.md, *Checks of code*):
`rofl ask 'check[check](What, At, With)' @rust_checks models/engine/code.world.rofl` (`@js_checks` for TypeScript).

## The goal

Decided by the owner, 2026-10-21. Every brief and every acceptance is checked
against it.

ROFL keeps a model of a large codebase and answers questions about it with
proof: `why`, `whynot`, `excise`, and an honest "unknown, and why" where the
data stops. **The engine is for agents** (`rofl ask` and its verbs, `--json`,
kept worlds); **the notebook is for people** (rules written almost as
sentences, answers with their explanation), over the same model.

**Scale is part of the goal, not an optimisation.** The reference is the
owner's work codebase: 11 100 JS/TS files under NDA (never in this repository;
the owner shares numbers), on a Mac M4 Pro. Measured 2026-10-21: 20 minutes on
6 workers to parse it and apply the JS model, of which parsing about 16
seconds; about 23 GB at peak. The targets:

- the first whole evaluation within 5 minutes on that machine, so that it runs
  in CI (the owner expects it to scale with cores; not yet measured);
- a repeated question answered from the kept world in about a second;
- an edit of one file costs in proportion to the edit, not to the world;
- where memory or time runs out, the engine says so; it does not die.

A feature that works on 250 files and was never asked what it does at 11 100
is not done.

## Briefs

Before a brief goes to a worker, the coordinator answers these in it:

1. Which part of the goal does it move, and by what number?
2. The use and how its inputs change between runs: what changes, how much,
   how often (an agent edits one file of 11 100 and asks again).
3. What does it do at the reference scale: time, memory, disk? A limit or cap
   it sets must hold a world of that size.
4. Which of its constraints blocks something the system already can do, and
   at what cost? The worker is asked to name any such constraint it meets.
5. Does its acceptance measure the goal, or only that the code does what the
   brief says?
6. What is it meant to do, in three lines of what the worlds measure (owner,
   2026-11-15): whose answers move (the worlds that say which feature), what
   gets cheaper (steps, rows at the peak), and that the rest holds. As facts
   they are `meant_answers` and `meant_cheaper` of
   models/engine/feature-behaviour.rofl, and `npm run engine:features` sets
   them against what the change did.

## Commands

<!-- BEGIN commands: generated from package.json + facts/commands.rofl -->

    npm test                 every world, both engines, one committed golden, over a pool of ROFL_JOBS workers; it prints how many, which engine(s) ran and how long. THIS IS THE LOOP. `-- --item I`, `--world W`, `--cell K:L`, `--file F` check only those worlds; ROFL_PROFILE=fast reads the fast build. `-- --engine rust` (or `ts`) checks one engine only against the shared golden, and `-- --changed[=REF]` picks it from the tree's changes since REF (HEAD): only rust/ runs Rust alone, only src/ TypeScript alone, anything else both. The full gate before a push is plain `npm test`, both engines. Each answer is kept in .cache/rofl under the hash of everything it is a function of (scripts/keep.ts) and read back while that holds: an unchanged tree is checked in seconds, and the run says how many answers were kept and how many computed
    npm run bless            rewrite the golden, printing every world and demo it moves, and each world whose cost alone moved (`COST`): golden_cost(World, Steps, PeakRows), what its evaluation took on the Rust engine as `rofl load` says it (`cost:` on stderr); a world evaluated for other steps or rows than its golden_cost is red in `npm test`, so a change of speed is blessed and read in the diff as a change of answers is (owner, 2026-11-15)
    npm run test:fast        rebuild the `rofl` binary with the `fast` cargo profile (release semantics, no LTO: a code edit in engine.rs rebuilds in a quarter of the release time) and run npm test on it; release stays the default for goldens and gates
    npm run test:agg         the ledger's mutants and controls, pooled; `-- --item I` (or --world, --cell, --file) runs instead that item's proof worlds and the planted faults that must turn them red
    npm run test:agg:breaks  every planted fault of scripts/agg_breaks.ts, switched on in one `--features breaks` build and run in parallel beside a no-break control; `-- <id>...`, `--item I`, `--world W`, `--changed[=REF]` for fewer
    npm run test:hosts       every demo by its stdout, one engine; the slowest of the gates
    npm run docs             regenerate every generated block; `-- --check` fails if one is stale
    npm run textcheck        no unreadable byte reached a source file
    npm run findings         the ledger, rendered
    npm run features         what the system can do, which demo shows it, what promises it
    npm run repl             `? L`, `why L`, `whynot L`, `excise F`, `budget N { CMD }`; answers in sentences where a phrase exists, asks in them, loads a `.rofl.md` world
    npm run scan             -- <dir> [--out F] [--skip GLOB]...   a directory of JS/TS in, oxc's tree (domains/cs/software/code/js/scanner/oxc_scan, [ast_oxc]) and the host's path and string facts out; then `rofl why L @js F`, whose domains/cs/software/code/js/oxc-roles.rofl reads the tree into the roles (docs/cli.md). The notebook host still scans with Babel
    npm run report           -- <files>   the epistemic report over a set of packs
    npm run depends          · cleanliness · layering · nullary — the models over the tree itself
    npm run speccheck        every duty in facts/spec.rofl, and which check stands for it; `-- --write` rewrites the [checks] book
    npm run untyped          -- domains/cs/software/code/js/rules/js-*.rofl   the one-letter variables nothing in their rule types, and what each letter means across the model
    npm run view             -- <dir | file.rofl.md ...>   one HTML page over the files, tabs, colors and links; opens in a browser, nothing to install
    npm run playground       the JS playground as static files in playground/dist: code on one side, a ROFL notebook of invariants over it on the other; `-- --standalone` for any web server
    npm run conform          `-- [--break sign|escape|rank|book|refusal] [files]`   the host of ring 1 checked against examples/ring1/host.rofl, clause by clause; `--break` spoils one duty so the check is seen to fail
    npm run nb               -- <file.rofl.md> [--json] [--cell N] [--all]   run a notebook (`--all`: every answer, and every why's proof whole instead of the value's steps and the proof with its side conditions counted, docs/md-world.md); runs go to a kept kernel started on first use, and the world is kept on disk by the notebook's path, so a new process takes it on by delta; `ROFL_NB_DAEMON=0` runs in-process; `-- vocab [word]` lists the sentences a cell can use; `-- edit F --cell N [--lang L]` writes the new text of cell N from stdin and refuses, file untouched, unless it reads back as written. **Edit a `.rofl.md` only so**: VS Code opens it as a notebook, and `create_file` / `replace_string_in_file` / `edit_notebook_file` shred it or drop a cell's fence
    npm run whycheck         `-- [world ...] [--shard I/N]`   `why`, `why all`, `whynot`, `excise`, `ask` from `rofl serve` and `rofl load` against src/api.ts, byte for byte and refusals included, over every world `npm test` loads, pooled over ROFL_JOBS processes, about 18 minutes on 4 cores (three jobs of CI); a difference known and not mended is `whycheck_owes(World, Count, Why)` of facts/checks.rofl, and a world with more of them, or fewer, is red; WHYCHECK_TRACE=1 names each question; needs `cargo build --release` in rust/
    npm run structures       `-- [--min-rows N] <files>`   the detection report: over boot.rofl and the files, read-only, which `function`, `tree ... closure`, `alias`, `ordered`, `sequence`, `span`, `equivalence` and `dag` declarations of docs/data-structures.md the data of a world would take, with the rows each saves and the near misses with their facts; `-- --check` runs the proof fixture against its committed report; needs `cargo build --release` in rust/
    npm run bench            `[-- --write]`   the reference benchmark: vscode at a pinned commit, the side-effect question, the median of three runs of each measure (the cone and the witnessed world at 250 files, adding a file and opening a kept world at 20) on the Rust release build, against the last version in facts/bench.rofl; `--write` appends this version's medians there. Run it on a quiet machine before a release
    npm run test:npm         the npm packages `npm run dist` packed (@grafema/rofl and this machine's @grafema/rofl-<os>-<cpu>), installed from the tarballs alone into an empty prefix with an empty HOME and no registry, and run from outside the tree: `rofl ask`, `rofl scan` and the JS model by `@js`, a kept world, `rofl-nb`, the library; and the faults that must be loud (no engine, an engine of another version, a tag of another version, a signal). Run it after touching scripts/dist.ts, npm/ or how the engine finds its tree
    npm run engine           `[-- REF]`   the Rust engine's own code as facts (rust/tools/rs_scan), for the model of the engine in models/engine/: its parts, glossary and call paths (`npm run nb -- models/engine/parts.rofl.md`); with REF (a commit or A..B) the tree as REF left it and the lines it changed, and `npm run nb -- models/engine/blast.rofl.md` says what the change touches: functions, callers, verbs, parts, words
    npm run test:roles       `-- [DIR...] [--cost] [--fixture]`   the roles layer of the JS model (domains/cs/software/code/js: roles.rofl the vocabulary, oxc-roles.rofl the converter from oxc's tree, scanned by domains/cs/software/code/js/scanner/oxc_scan): each file's roles alone must equal its roles in the whole world, the audits (a kind with no role and no reason, an identifier in no role, a role the vocabulary does not declare) must be empty, and the same world with a rule planted across files (`--break cross`) must be red; `--cost` adds raw facts in, roles out and peak memory; `--fixture` rewrites examples/checks/roles-oxc-facts.rofl for the world roles_oxc
    npm run js:record        -- DIR --src GLOB... --run CMD... [--in SUB] [--out OUT] [--again] [--model DIR]   the JS model against what a repository's own tests do: a copy of DIR is instrumented, CMD runs its tests there, and every real call, throw and effect is set against what @js names over the same files, and what @js names that no test saw; the counts, then OUT/pairs.txt with every pair and its code (docs/cli.md, *The JS model against a run*). `--again` asks the kept record with the model as it is now, `--model DIR` the model of another tree; needs `cargo build --release` in rust/ and in oxc_scan
    npm run js:v8            `-- [DIR] [--write | --check]`   the JS model against V8 over small programs (examples/checks/v8/src, or DIR): a value read at `use('tag', x)` and a function run at `hit('tag')`, what V8 showed beside what @js names, and where the model neither names it nor says it does not know (`v8_missed`, exit 1); `--write` keeps V8's rows for the world js_v8, `--check` (job `notebook` of CI) says whether this Node still shows them; `-- DIR --src GLOB... --run CMD...` does it over code nobody marked: every expression of a copy of DIR says its value while CMD runs its tests, and each place is named whole, open or missed in OUT/values.txt (`--again` asks the kept run anew); `-- --random N [--seed S]` over N programs nobody wrote, the same for the same S (docs/cli.md)
    npm run rs:record        -- DIR [--src SUBDIR]... [--run CMD]... [--out OUT] [--again] [--model DIR]   the Rust model against what a crate's own tests do: CMD (`cargo test`) runs in a copy of DIR and of what its repository holds beside it, the tests under callgrind (valgrind), several at once, one that does not end stopped and named, and every real call between two functions of SUBDIR (`src`), and every `drop` at the end of a scope, is set against what @rust names, and what @rust names that no test saw; the counts, then OUT/pairs.txt with every pair and its code (docs/cli.md, *The Rust model against a run*). The engine itself: `npm run rs:record -- rust/rofl`. `--again` asks the kept record with the model as it is now, `--model DIR` the model of another tree; needs `cargo build --release` in rust/ and in domains/cs/software/code/rust/scanner/rs_tree
    npm run scan:oxc         -- <dir> [FILE...] [--out F]   oxc's tree alone, without the host facts (domains/cs/software/code/js/scanner/oxc_scan, which `npm run scan` runs): raw, in [ast_oxc] (node, line, start, child, attr, file, parse_error); domains/cs/software/code/js/oxc-roles.rofl reads it into the roles (docs/cli.md)
    npm run ci:cost          `[-- --check]`   what CI costs and what this tree does to it, as facts and models over them: the workflows (scanners/gh_actions.py) and the form of the gates (scanners/ci_cost.ts) from the tree, priced by the ci-cost-worlds and ci-cost-breaks artifacts of the last run on main (gh), the last runs of ci.yml (scanners/gh_runs.py); models/process/ci/cost.rofl says where the time goes (commits run twice, runs held open, the gates forecast beside what they took) and gate.rofl the invariants of CI: a gate grown past what it may, a world past the TypeScript cap, a fault that runs away, a commit run twice. `--check`, the first job of ci.yml, exits 1 on one broken and not accepted in models/process/ci/accepted.rofl; on the TypeScript engine, no build
    npm run engine:features  `-- [N] [REF]`   what the last N changes (20) of REF's first-parent line did, said by feature: each tree of the engine scanned into the roles (domains/cs/software/code/rust/scanner/rs_tree, domains/cs/software/code/rust: names, calls, value flow), its entries (a verb, a flag, an op of `rofl serve`, a declaration) and the code and effects each reaches (models/engine/features.rofl), kept under .cache/engine/features/; the world it writes, .cache/engine/features/world.rofl, is asked through models/engine/feature-diff.rofl (what came, went and moved at each entry, the effects it gained), intent.rofl (what a change meant, said as facts, against what it did: a side effect, said late, unmet), debt.rofl and feature-behaviour.rofl (what the worlds of npm test saw: a world is the evidence of the entries it names, scripts/worlds_scan.ts; whether the engine or the world's own files moved its golden; a feature changed, held, unwatched or carried; the worlds that moved and nothing meant; what each feature's evidence cost before and after in steps and rows at the peak, from golden_cost, and the worlds the engine made dearer); `ROFL_PROFILE=fast` reads the fast build; about a minute and 7 GB a tree on mesh
    npm run engine:layers    `-- FACTS.rofl... [--lib F.files]... [--check]`   the model (@js by itself) over these facts, evaluated layer by layer and watched: a relation that holds over four times the rows of the largest one given is stopped, its rules are named by file and line and left out, and the world goes on from the layers it has; `--check` sets some two dozen relations against the same model evaluated from the files (docs/cli.md, *Which rule runs away*); `ROFL_PROFILE=fast` reads the fast build
    npm run model:map        `-- [MODEL] [EXPLAINED.json ...] [--ask L]`   what a model written in ROFL is made of (js by itself; rust, python), read from its rules as facts, no data: relations and rules by book, the entities its columns hold, the relations most rules read, other names for the same rows, rules another rule covers, rules one table would say, rules nothing outside the model leads to; with what `rofl explain --json @js FACTS` said over real code, the rules that concluded nothing there. `--ask 'covered(S, G)'` asks one relation of models/engine/model-map.rofl or model-twice.rofl. A list to read, no gate: a rule that is silent may wait for code nobody showed it; needs `cargo build --release` in rust/
    npm run product          ROFL itself in the words of the product model (models/product/vocab.rofl), and the holes: models/product/rofl.rofl holds what only the owner says (the features, whom each form is for, the contracts, the metrics and their targets, from CLAUDE.md, The goal) and reads the rest from the tree: the entries (the engine's code by models/engine/features.rofl, facts/commands.rofl, the library, the editor extension), which view names which entry (scanners/product.py), the measurements (facts/bench.rofl). It prints the holes: an entry the goal is silent about, an entry its user cannot find in what they read, a feature that does not reach a user, a target missed or measured only at a smaller world scale, a contract nothing backs, and where the engine explodes and the rules do not (world scale: the order of a world's facts; work scale: of the rows its rules read; explode factor: the orders a measure rises when the world rises one); and the owner's invariants red (every effect of a codepath covered by a world or a scenario that goes it; no gate by a number whose source is not said, models/engine/gates.rofl and facts/gates.rofl), each owing an item of facts/worklist.rofl that closes it (`closes_invariant`) until it has one. `-- --fixture` rewrites examples/checks/product-facts.rofl for the world product_rofl; the engine's entries are asked once per tree of rust/rofl and kept under .cache/product; needs `cargo build --release` in rust/
    npm run test:nb          `-- --only PATTERN` one check, `-- --shard I/3` a third   the notebook's behavioural gate (scripts/nb_check.ts): the example notebooks by exit code and answers, planted defects that must turn them red, and what V8 observes against what the JS model says; a value the model is known to miss is named in GAPS beside its worklist item, and a gap that opens or closes is a red (job `notebook` of CI)
    npm run test:cargo       `-- --only PATTERN`, `-- --shard I/N`   every cargo test of rust/rofl, each in a process of its own over ROFL_JOBS of them, on the `fast` build (scripts/cargo_check.ts): the tests are asked of cargo, so a new file is run by being there; one known red is named in KNOWN beside its worklist item, and one that passes again is a red (job `cargo` of CI, two parts). An npm script that checks and that no workflow runs is red in the job `model` unless models/process/ci/checks.rofl says why
    npm run test:lsp         what the language server says of every `.rofl` and `.rofl.md` of the tree (an error only where one is expected, with why), and over stdio with a defect planted in each feature; about a minute and a half, on Node alone (job `editor` of CI); `-- --all` sweeps docs/ too
    npm run test:vscode      the extension in VS Code (`cd vscode && npm ci` once; ROFL_VSCODE=<code binary>, under `xvfb-run -a` on Linux); its first step, vscode/test/thin.ts, holds the extension a thin client: `rofl ask 'breach(P, G)' models/process/loads.rofl F` over the facts scanners/loads.ts writes of the tree's imports is empty, and `why loaded(extension_host, G)` is the chain by which a file gets in
    npm run atlas            `[-- --standalone] [--out DIR] [--pin]`   this tree as an atlas page in atlas/dist: scanners/repo_map.ts scans every tracked file (`file`, `uses`, `mentions`), atlas/layout.rofl lays the regions out once as plates of a hexagon grid (each pulled toward the axes of its languages, two axes said opposite across the map, the hard words `above` and `left_of` held: the regions a broken one names are unpinned and laid out again, refused only if it still breaks, a weighted Voronoi by a min lattice; atlas/layout.ts the geometry), each region kept where atlas/pinned.rofl pins it so that the next commit's map is this one with the new regions added (`--pin` lays it out anew and writes the pins), atlas/atlas.rofl.md says in the words of domains/cs/hci/visual/atlas/atlas.rofl.md what a pick lights, what the panels count, the narratives and the tours, and atlas/page.ts runs it in the browser, a pick or a tour step a fact, and draws it; serve the directory with any web server. A notebook in any other page is workbench/embed.ts, `mount(el, text)`, built into workbench/dist/lib/embed.js by `npm run workbench` and shipped in the npm package @grafema/rofl as embed/ (`npm run dist`), so a page loads it in one line, `import { mount } from 'https://cdn.jsdelivr.net/npm/@grafema/rofl@<version>/embed/lib/embed.js'`, the vocabularies fetched from beside it; a notebook that says tours in the words of domains/cs/hci/visual/tour/tour.rofl.md gets their bar there too, a step `at_step(T, N)` lighting its marks (any `data-mark`, a graph's nodes and edges) and opening its code and notes in panes (workbench/kit.ts), shown over a flowchart in workbench/dist/tour.html; a picture in three dimensions is `draw scene` (domains/cs/hci/visual/scene/scene.rofl.md: nodes on layers stacked by `layer_above`, a layer at the side, each node a box or the `shape` a fact names (cylinder, sphere, cone, pyramid, torus) as tall as `node_height`, three.js, turned by the mouse; examples/visual/scene-layers.rofl.md, scene-datacenter.rofl.md); a land in three dimensions is `draw terrain` (domains/cs/hci/visual/terrain/terrain.rofl.md: each peak raises a dome and a cell is as high as the highest dome over it, a `max` lattice; rivers run to the lowest neighbour, a `min` lattice, to the sea or a lake; places and routes on the ground, three.js; examples/visual/terrain-island.rofl.md); a lesson in the manner of an interactive system-design course is `draw lesson` (domains/cs/hci/visual/lesson/lesson.rofl.md: parts as bodies on an isometric floor, requests running along the links, meters and what changed since the step before derived by rules as of the tour step shown; examples/visual/lesson-request.rofl.md); the same pieces walked through several views with each piece moving between them is `draw stage` (domains/cs/hci/visual/stage/stage.rofl.md: code, its pieces boxed or pulled apart, facts, blocks in three dimensions with arrows, the view a tour step's `view_from`; examples/visual/stage-code-to-scheme.rofl.md); steps in swimlanes are `draw flowchart` (domains/cs/hci/visual/flowchart/flowchart.rofl.md: a step's column the fewest steps from a start, a `min` lattice, so a way back never pushes a step right and runs under the lanes; each step a card coloured by its kind, a condition said on its way, the main path thick with a run along it; examples/visual/flowchart-merge-train.rofl.md); each vocabulary is a library of domains/cs/hci/visual read as `"@NAME"`, and any picture is styled by `@style` (a theme or properties on all, a tag or a mark, as CSS) and moved by `@motion`; a notebook that reads `"@ask"` takes a click on the ground of a picture or a region of the atlas as a question, a fact, answered by the notebook's own tour or by an agent (`mount(el, text, { ask })`, `atlas.agent`) in words, a diagram beside them and a tour of the marks, held by the `never` checks; the atlas shows it as a talk on the right and a board, and tells the agent what the project is (about.md, cut at the build from README.md, CLAUDE.md and guide/WHAT.md) and lets it read every tracked file (tree/, packed at the build) and ask the notebook (`query`, `why`) (docs/renderers.md, *A question is a fact*)
    npm run migrate          `-- PLAN.rofl MODEL.files [--write]`   a move of rules said as an intent, `migrate(R, To)` (models/engine/migrate.rofl; the plan is a file of its own, models/engine/migrate-flow.rofl): the model's rules are read as facts (scanners/rules_at.ts says where each is written) and the answer is what is left to move, a relation torn between two files, and for each world the plan says (`loads(W, File)`) the relations read there and concluded no more; `--write` moves the text, each rule with its comment; "nothing left to move" once the plan is carried out; needs `cargo build --release` in rust/
    npm run course           `[-- --standalone] [--out DIR]`   the interactive course of ROFL in course/dist: each lesson is a notebook examples/course/P-NN-*.rofl.md (P its part: 0 why, 1 what it stands on, 2 the language, 3 the engine, 4 uses, 5 what comes), its prose on the left and the whole notebook drawn live on the right with its tour started (workbench/course.ts over workbench/embed.ts); the code cell after `<!-- try -->` is the exercise, edited and run in the page, and the lesson is done when its `never` checks hold; serve the directory with any web server; `-- --serve [PORT]` serves it itself (8080) and builds it again on every save in examples/course/ or workbench/, the open page reloading; every picture of the course is drawn in the theme `grafema` of `@style`
    npm run showcase         `[-- --standalone] [--out DIR]`   every picture kind, each drawn live by its own example of examples/visual/, in the course's shell (showcase/dist); first examples/visual/genui.rofl.md, what the kinds can do: before the page is built each example is opened in Chromium (Playwright) and what it did is written into that notebook as facts (drawn or broken, the marks a tour can light, the share of its cell it fills, whether it spills at phone width, the texts it writes), its rules say it by kind as a heatmap and its `never` checks name the holes; without Playwright the facts already there stay
    npm run test:doors       one world asked by every way there is to ask it gives one answer (scripts/doors.ts): worlds made at random (scripts/doors_worlds.ts), each by every door (workers, order, sealed, typescript, spilled, walls, again, asked, taken, volume, stopped, edited, served, ticks, processes); `-- --door D`, `--worlds N`, `--from N`, `--show SEED` the world of a red and what differs; `-- --tree` the worlds of `npm test` on one worker and on four, walls and ticks too. Run it after any change of the evaluation, kept worlds, unknowns or workers

<!-- END commands -->
    npm run site             `[-- --out DIR]`   the whole site of disentinel.github.io/rofl in _site, what the Pages workflow publishes from main (the merge train asks for it): every page site/site.rofl.md names built by the script it names (showcase, course, atlas, workbench, playground, guide), the notebook told which were built and which have a card snapshot (site/shots/, taken by Playwright when missing), its `never` checks must hold, and the main page written from its answers (the six doors `door`, `door_says`, `door_into`, a door that `shows a text` drawn as the terminal of site/land/door-VERB.txt) with the notebooks of site/land/ drawn live in it by the workbench's embed, and the same page in Russian at ru/ (the page's words in scripts/site.ts, a door's `says ... in russian`, a `.ru.` twin of a file of site/land/, and the notebooks' own texts said by language and picked by the fact `shown_in`); a query on the main page (`?gh=`, a sign-in's return) goes on to /workbench/

The Rust code's form has a gate of its own, no npm script: from rust/, `cargo clippy -p rofl --all-targets -- -D warnings`
exits 0, and CI runs it on every push and pull request (job `clippy`, the toolchain pinned to 1.95.0, beside a
`cargo check --features breaks`). The lints the style overrules are in rust/rofl/Cargo.toml, `[lints.clippy]`.

**A pull request lands by the merge train, not by hand** (owner, 2026-11-15). Label it `queue` right after the push
that makes it whole, with its checks still running, and stop: do not wait for them. The train waits for the fast
checks of the head itself (it starts when the label is set, when CI finishes, when a train ends with requests still
waiting, and on a schedule GitHub keeps only every few hours), says once on the request when one is red
on that head and keeps it labelled, so a fix pushed to the branch is taken without labelling again. To hold a request
back take the label off: a train that already took it then does not land it, nor a head other than the one it stacked.
.github/workflows/merge-train.yml (scripts/merge_train.ts) takes every request so labelled,
stacks them on main, merges the ledgers by line, makes the generated files and the goldens again once, and lets
models/process/ci/train.rofl say whether a world answers otherwise than the one change that moved it, or, where more
moved it, than their rows put together: that comes back with the world's name. A conflict in generated files alone (the
goldens, `MADE` of the script) is the train's own to settle: do not merge main for it. Then the
planted faults run once for the whole train and each request lands by its own squash. A request the train cannot
stack, or that is red alone, comes back unlabelled with a comment saying why. A pull request runs the fast gates
only; `breaks` runs in the train and on main. A run cancelled while its commit is still its branch's head is run
again by the same workflow, once. A merge by hand moves main under a running train, which then lands nothing.
A request that lands gets a comment of what it did by feature (owner, 2026-11-17): scripts/features.sh over the
stack's commits, asked through models/engine/feature-behaviour.rofl (changed, held, unwatched, carried; the worlds
the engine alone moved, made dearer or cheaper); it informs and never stops a train.

Knobs: **fewer is the rule** (owner, 2026-10-05). The interface has as few tools
as possible, and what is configuration goes in as a config, a preset or a view,
not as another flag or variable. These are the only ones to use; every other
flag and `ROFL_*` variable is an oracle of a check harness, inventoried with its
verdict in docs/knobs.md.

<!-- BEGIN knobs: generated from facts/commands.rofl, inventory in docs/knobs.md -->

| knob | tool | use |
|---|---|---|
| `ROFL_JOBS` | env | worker processes of the pooled runs (`npm test`, `whycheck`); by default the cores less two. Set 3 on a shared machine. The engine (every verb) and the scanners take no more workers than it either; by themselves they take the cores the process may use (affinity, cgroup) and say it on stderr where that is fewer than the machine's |
| `ROFL_PROFILE` | env | the cargo profile whose binaries the scripts run: `release` (default) or `fast`. `breaks` belongs to the fault harness, never set it by hand |
| `--ticks` | rofl load | `--ticks N --budget N --space N [--strata] [--retain N]`: the ticks to run and the walls; then the state is printed |
| `ask` | rofl | `rofl ask L`, `rofl why [--all] L`, `rofl whynot L [--depth N --nodes N] [--in NODE]` (over a corpus an open whynot that holds is a table of files, and `--in` asks it in the file of that node), `rofl excise F`, then the world's flags and files, `@js` for the JS model: one question answered in the reference's text, `--json` as `rofl serve` answers it. The world is kept by itself (under ~/.cache/rofl/worlds) and the next question over the same files is answered from it without evaluating; an edited file is said on stderr and computed anew. Exit 0 whole, 2 a file refused, 3 the world, 4 the question, 5 partial, 70 a defect (docs/cli.md). `rofl load --ask L --why L --whynot L --excise F` asks several in one run |
| `--retract` | rofl load | `--retract L`, repeated: take a base fact out after the first evaluation and print the state it leaves |
| `--propose-structures` | rofl load | the read-only detection report instead of the state; `--structures-min-rows N`; `npm run structures` wraps it |
| `--seed` | rofl load | `--seed SEED.json [--bytes] [--budget N] [--space N] [--ticks N]`: a snapshot evaluated, then the state; `--bytes` adds on stderr facts, time per phase, peak rows, bytes per table and the costliest rules (release build only); `--derivations` prints the derivations instead of the state |
| `--out` | rofl render | `--out DIR FILE... [--tables PACK...]` writes the sentence form of the files; `--facts` prints their facts for a script to read |
| `ROFL_NB_LIMIT` | env | seconds a notebook run evaluates before it stops and answers what it found (exit 3); `ROFL_NB_MEMORY=<GB>` bounds the heap likewise |
| `ROFL_NB_DAEMON` | env | `0` runs a notebook in the calling process instead of the kept kernel |
| `ROFL_NO_BROWSER` | env | `1` lets `test:workbench` go without Chrome; without it a missing Chrome is a red |
| `--kept` | rofl load | `--kept F [--anew]`, with any verb: the world evaluated once and kept at F; later runs answer from F without evaluating, with or without the files, and refuse it (exit 2) naming what changed since; `--anew` evaluates it again (docs/cli.md) |
| `ROFL_CACHE_GB` | env | the hard cap in GB (default 50, or a tenth of the disk where less) on the worlds `rofl ask\|why\|whynot\|excise` keep by themselves under ~/.cache/rofl/worlds, and `rofl-nb` keeps each notebook's world beside them by its path (`rofl serve`'s `name`); a world over it is answered and not kept, said on stderr |
| `ROFL_STORE` | env | a directory or `s3://host[:port]/bucket[/prefix]` the question verbs share their kept worlds through, as pages by their hash and a root by the world's name (docs/cli.md, *A world kept in a shared store*); the S3 keys in the standard `AWS_*`; `tcp://HOST:PORT,...` or `lan` only for the engines of `ROFL_NODE`, which meet over Timely's channels and never through a directory or a bucket |
| `ROFL_NODE` | env | `i/n/run`: this run is engine `i` of `n` evaluating one world together, meeting at the `tcp://` addresses or by the `lan` of `ROFL_STORE` (docs/cli.md, *One world on several engines*) |

<!-- END knobs -->

`npm test` loads every `.rofl` world in the tree with both engines and compares
a hash and a per-relation census against `facts/goldens.rofl`. A red names the
relation that moved and by how much. Blessing is a decision and shows up as a
diff.

## Rust is the engine

**Every performance measurement is taken on the Rust engine, release build**
(`rust/target/release/rofl`: `rofl load`, `rofl load --seed`, `rofl serve`). The TypeScript
engine is not a performance engine and its timings decide nothing. New engine
work (speed, scale, incremental maintenance, compression) is built in Rust
first; the TS engine stays the parity reference that `npm test` and whycheck
compare against, **up to a bounded scale** — some Rust capabilities (keeping no
witness under `sealed(provenance)`, the closure kernel, incremental deltas) are not
mirrored in TS and are not to be attempted there: a world that exercises one is
checked on Rust only, and TS is not asked to run worlds large enough to be slow
(f_rust_is_the_engine_ts_is_the_reference).

**Iterate on `fast`, measure the result on release.** A one-line edit of the
engine costs about 7 minutes of `cargo build --release` on 4 cores (thin LTO and
one codegen unit rebuild the whole crate) and about 1 minute of `cargo build
--profile fast` (`ROFL_PROFILE=fast` for the scripts), and the two engines ran
equally fast with byte-identical answers (the JS model over axios/lib, 2.9 s,
2026-11-11). So every build between edits is `fast`; release is built once, for
the number a report or a ledger fact states. What a `fast` edit costs is the
optimizer on the edited module's codegen unit (frontend and link are about 4 s
together), so a large module is a slow edit; `lto = "off"` halves it again but
the engine then runs 14% slower.

## The owner's principles that bind an agent

Decided by the owner; each is a finding, read it before arguing with it.

- **Walls may move.** An engine that does more for the same budget is the
  expected effect of a better planner. Never build machinery to keep a wall's
  old cut; where a world's meaning is the stop by budget, lower its budget, and
  where the engines then stop in different places, mark it Rust-only
  (`check_opt(W, one_engine, rust)`)
  (f_the_owner_settles_walls_promises_and_incremental, point 1).
- **A promise refuses when broken.** A declared structure (`function`,
  `tree ... closure`, `alias`, docs/data-structures.md) holds until the
  evaluation meets a place that breaks it; then the world is refused, loudly.
  A refused world means the declaration is false: fix the declaration or the
  data, never add machinery to judge values the engine cannot know (point 2).
- **General over subsets.** Build the general mechanism (incremental addition
  of facts AND rules, not a rules-only subset for one consumer); a special case
  is a debt the next consumer pays (point 3).
- **Fewer knobs.** Above. A measurement switch is an oracle of a harness, not
  an agent's knob.
- **A question names its cone.** Bulk analysis declares `sealed(provenance)`
  (the set of facts is the contract); explanation keeps witnesses and writes
  `derived_by` when something asks. A world that asks `asks(R)` runs only the
  rules R needs, and a question outside the cone is refused, not answered
  wrong (docs/demand-cones.md).
- **A corpus lives as volumes** (owner, 2026-10-25). A file is scanned into a
  volume of its own and cooled to disk. What crosses files is no book of the
  model: the engine finds it from the rules' keys (the relation, the argument
  a rule joins at, its value), and a fact of another file comes as a lemma
  only where a rule reads it (owner, 2026-11-07: never add a book of what
  crosses files; f_surface_is_replaced_by_lemmas_by_keys).
  It is to be the engine's default behaviour, not a command
  of its own (owner, 2026-10-25). Today mesh evaluates a corpus whole and
  spills to disk past its memory, a kept world takes an edited file by delta,
  and a volume a file cooled to disk is still to be built; before a
  run over more files than one heap holds, read docs/cli.md, *A corpus larger
  than one heap*, for the parts that exist and how to run them, and say which
  one the run uses.

What changed for an agent, and the known gaps, are in docs/releases/2.0.md (mesh, the only engine) and 1.9.md
(and 1.8.md, 1.7.md, 1.6.md, 1.5.md, 1.4.md, 1.3.md, 1.2.md, 1.1.md before it).

## Where an agent finds a feature

docs/cli.md is the agent's manual of the engine: every verb, the kept worlds,
the exit codes, the `rofl serve` protocol, the paths for a corpus larger than
one heap and what `hot:` on stderr means. guide/ is the book for a person using
`rofl-nb` (guide/AGENTS.md for an agent in another project). docs/ holds the
design decisions; README.md, *What is in the tree*, maps the rest.

**A feature is done when an agent reading only this file and docs/cli.md finds
it**: its command, or one line saying it has none yet and which harness drives
it. A capability that lives only in a script's header, a design note or a
finding is not findable, and the next agent builds around it.

A video explainer speaks: `python3 .claude/skills/video-explainer/voice.py LINES VIDEO OUT.mp4` lays a Russian voice over
it, offline and without a key: a light one by default, a live one like a recording by `--voice FILE`; how to write the
lines is in the SKILL.md beside it.

## A rule changed is explained at once

Decided by the owner, 2026-12-02. After changing the rules of a model, and before a world is first evaluated, run
`rofl explain` over it (`--ask L` for a question's cone; docs/cli.md, *Why a world is slow*) and fix at once what it
names: a rule that spends far more steps on a new fact than the world does, a premise asked often and met seldom, a
premise read wide with little bound. Take its rewrite or say why not; never leave a costly rule for later.

**A rule speaks of the instance, not the class** (owner, 2026-12-22): where it joins two facts through shared code, both
are of one call or one object. `npm test` lints every language model for it, the other costly shapes, a premise nobody
concludes (with the living name spelled nearest) and a name taken twice, with no list to add to (worlds `lint_NAME`; `-- --world lint_python`); an alarm is a rule to rewrite, to measure (`npm run lint:met`), or an open item of the worklist (`shape_owed` in the
model's `lint.rofl`), never an excuse in words (docs/optimising-a-world.md, *The lint*).

**A count of missing answers says its alarm.** A relation of a check that counts what is lost or too much (a word of its
name `missing`, `missed`, `lost`, `wrong`, `extra`) has `alarm(R).` beside its rule, or feeds one that has; else a bless
takes a lost answer for a moved number. `npm test` refuses one no alarm hears (models/engine/alarms.rofl, asked by
scripts/alarms.ts). A miss known today is named by its row (`oracle_known`), never by leaving the alarm out.

## Testing has a hard limit

**No single run longer than two minutes. No more than three turns in a row on
testing.** Put a timeout on every invocation; when it trips, kill it and narrow
the scope rather than wait.

When the third testing turn ends without an answer, stop: say plainly what is
unverified and go on. Waiting for a run is not work and never counts as
progress in a report.

## Code

Simple, clear, minimal. Prefer deleting to adding. Minimum comments — a comment
earns its place only when the code cannot say the thing itself.

Anything you want to write down that is not code goes in the ledger.

## The ledger

`facts/findings.rofl`, rendered by `npm run findings` and printed at session
start. Ids are `f_<slug>`.

- **React to every open finding whose area you touch**: address it
  (`addressed_by(F, "path")`), dismiss it (`dismissed(F, reason)`), or defer it
  out loud in your summary. Never silently ignore.
- **Record what you learn**, as a fact block with a `finding_note`.
- **Before ending a session**: run `npm run findings`; anything you opened is
  settled or deliberately left open and said so.
