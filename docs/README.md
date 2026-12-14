# The documents

This folder fixes decisions so they do not have to be re-argued. They are grouped
by what they bind.

**The model** — `time-and-continuity.md` (what `not p` means, where a veto
belongs), `choosing-perspectives.md` (perspective = ledger, never status or
modality), `books-and-permission.md` (every relation with who may write it,
derived from `boot.rofl`),
`inquiry-kinds.md` (typed inquiry roots), `three-valued-answers.md` (the
alternating fixpoint and what `unknown` means), `intents.md` (a world that
wants: `want` heads, capabilities declared in an adapter's book, adapters as
federated books; designed, not built).

**A run** — `scaling-a-corpus.md` (the incremental ingest loop over the whole
of eslint, and the four defects the run found that reading did not),
`normalisation-and-profiling.md`, `volumes-and-residency.md` (how a corpus
stays cold), `working-with-ledgers.md`, `test-maintenance-cost.md`,
`failure-modes.md` (the process failures, catalogued and priced), `schemas.md` (how a graph is drawn, which viewpoint to pick for a question),
`optimising-a-world.md` (a cookbook: how to measure a world on Rust release, the
seal, the costly rule shapes and their rewrites, aggregates, declared structures,
demand; each recipe with its measured gain and its finding).

**The process as its own subject** — three documents that turn the question
*where does a claim about this work live* into something checkable.
`ledger-as-an-instrument.md` reads the ledger as a thing with functions, side
effects and contradictions rather than as a log. `claims-outside-the-store.md`
measures the gap: `measured` holds **3 rows** while the word MEASURED appears
in **436 comment lines**, and 2 210 comment blocks over 78 files carry no
verdict at all. Failure mode 17 in `failure-modes.md` is the entry they answer.

**The engine and the port** — `cli.md` (the engine's manual: every verb, kept worlds, exit codes, `rofl serve`),
`language.md` (the grammar, the kernel's vocabulary and programs, the deviations from START.md),
`the-target.md` (what the engine was first built for), `medium-and-large.md` (two engines, and the line between
them, which negation decides), `port-surface.md` (what the Rust engine has to
expose), `performance-invariants.md` (what this kernel costs and what the field
costs), `data-structures.md` (declared structures: a promise the system checks
and a licence for the engine to store a relation as a tree, an alias, a key,
a span), `demand-cones.md` (answering a question in the part of the world it
reaches: the `asks` cone, when it is the whole world, what it saves, what growing it needs),
`staged-evaluation.md` (a world evaluated in stages that fit memory: kept volumes, resume after a budget, the stage planner), `modelling-a-language.md` (the JS model as a research programme), `aggregates.md`
(every aggregate class as one cell engine with two syntaxes, and the matrix
that holds the work to it), `knobs.md` (every flag and `ROFL_*` variable of the tree with
its verdict: the few an agent uses are CLAUDE.md's table, the rest are oracles of
a check harness or leftovers).

**The plan** — `roadmap.md` (what the next version commits to, each item naming
the finding that holds its evidence). `sentence-form.md` closes one question of the plan: the
Markdown sentence form as a source after 1.1, what the round trip established,
what the form is now, and what is open. `releases/2.0.md` is what mesh, the one engine of 2.0, changes (in progress until tagged); `releases/1.9.md` is what changed since
1.8.1, what an agent must do differently and the known gaps; `releases/1.8.md`, `1.7.md`, `1.6.md`, `1.5.md`, `1.4.md`,
`1.3.md`, `1.2.md` and `1.1.md` (since 1.0.5) before it.

**The programme** — `formal-reasoning-landscape.md` (ROFL among the formal
reasoning systems, and why the projection is ROFL-centric by construction).
The plan itself is the ledger.

**The other entry points** — what a user meets besides the language:

- **Writing a world as Markdown** — `md-world.md` (ROFL 1.05): the sentence form as a source, `X.rofl.md` (executable Markdown; a plain `.md` is a document), how to write one, what the reader reports; `examples/review.rofl.md` is one, and `npm run repl -- examples/review.rofl.md` asks it in its own sentences.
- **The JS playground** — `playground/`, built by `npm run playground` into `playground/dist`: JavaScript on one side, a notebook over it on the other, the engine, the scanner, the reader and part of the JS model running in the browser. The code may be several files importing each other. A formal cell is written in sentences, as a `.rofl.md` is, and a rofl cell in plain Datalog; `? S` lists, `never S` is an invariant, `unsure S` under it says what it could not see, `why S` explains; a natural cell is translated by Claude when the page runs as an artifact.
- **The notebook** — `notebook/`: a notebook is a `.rofl.md` world whose fenced ```` ```rofl ```` (sentences), ```` ```datalog ```` (plain ROFL) and ```` ```natural ```` (plain language) blocks are its cells; `model: js`, `code:` and `reads:` in the front matter name the model, the code and the worlds it stands on. `npm run nb -- F.rofl.md [--json] [--cell N] [--all]` runs it and prints the answers with the file:line of each code node (twelve a line in the text, fifty in the JSON, every one with `--all`), exit 0 / 1 (a never fails) / 2 (something not read) / 3 (every never holds, some only as far as the model sees); `npm run nb -- edit F.rofl.md --cell N [--lang L]` writes the new text of cell N from stdin (N one past the last adds a cell), only if the file then reads back as written, the way for an agent or a script to change a notebook; `npm run nb -- translate F.rofl.md` writes a rofl cell under each natural one with the model `npm run nb -- models` names (VS Code's own language model in the editor; `notebook/model.ts` runs each command-line harness with no tools), only after it read, and saves each as it lands; `npm run nb -- vocab [F.rofl.md] [word]` lists the sentences a cell can use (the JS model's, or that notebook's), those with the word, and a sentence that is not read names the three nearest. The kernel (`notebook/kernel.ts`) does no I/O; the command line is a printer over it. The goldens load every notebook under `examples/<dir>/` as a world, read in its model's words but without the model. `examples/notebook/self.rofl.md` is the notebook's own acceptance, `npm run test:nb` and `npm run test:nb:product` (the kept kernel, the harnesses, what a user meets first) the behavioural half.
- **The notebook kept alive for the command line** — `notebook/serve.ts`: `npm run nb` keeps its kernel between runs. The first run starts a background process that holds the evaluated code model; later runs send it the notebook over a unix socket and print exactly what an in-process run prints, with the same exit codes. Every run re-reads the notebook, the code files and the read worlds, so an edit is always seen. The daemon exits after 60 idle minutes (`ROFL_NB_IDLE` seconds), a new one starts when the engine's source changes, and a dead or refusing daemon leaves the run to the process itself. Nothing to set up; `ROFL_NB_DAEMON=0` turns it off. Over the Grafema MCP package (40 files) a cell edit is about 9 s through it against about 64 s in a fresh process; `npm run test:nb` pins its answers against a fresh process.
- **The notebook in VS Code** — `vscode/`: `npm run vscode -- <dir>` opens a window with the extension loaded (VS Code 1.132 or later: it runs the TypeScript unbuilt; the packaged VSIX built by `npm run dist` ships plain JS and needs only 1.101, per `dist/INSTALL.md`); any `.rofl.md` opens as a notebook, prose as Markdown cells, the front matter and the fenced blocks as code cells, and the file is written back byte for byte. Run All goes through the same `runFile` as the command line, in a kernel process of its own that keeps the model loaded (the extension is a thin client: the process VS Code runs it in loads no file of the TypeScript engine, which `models/process/loads.rofl` checks over the tree's imports); each code node in an answer links to its line, a failing never is an error in the Problems panel on its line and on the code lines it names, and *Translate natural cells* inserts the translation as an unsaved edit. *ROFL: Open notebook from GitHub…* opens a notebook of any repository the editor's GitHub account can read, private ones too, without a clone (docs/workbench.md). `npm run test:vscode` (the thin client, the round trip, the smoke run in the installed VS Code and one planted defect; `ROFL_VSCODE=<path of code>` runs another VS Code, a Linux one under `xvfb-run -a`) and `npm run test:vscode:mutants` (three more; `-- --break NAME` runs one by name) are its tests; `cd vscode && npm ci` once for them.
- **The NPC yard, live** — `playground/npc.html`, built with the playground: `examples/npc` run one tick at a time in the browser, each agent's knowledge, intents, options and chosen act on the page, `why` and `whynot` on any of them at any kept tick, the rule the agents propose from their holes, taken and applied to the past, and the loop the declared tie order walks the yard into, noticed, explained from `tie[audit]` and broken by three rules taken at run time; the night ends at the model's own horizon. The yard's core is `examples/npc/sim.ts`, which `demo.ts` also runs; its sentences are `examples/npc/phrases.rofl`.
- **The JS model, rendered** — `domains/cs/software/code/js/docs/`, the JS model's rule files (twenty-one since 1.3: `js-surface` and `js-concat` joined in 1.1, `js-fetch`, `js-express` and `js-service` in 1.3) as Markdown with a link on every use, by `npm run render:js` (needs `cargo build --release` in `rust/`); phrases in `domains/cs/software/code/js/facts/js-phrases.rofl`. `npm run view -- docs/js` makes one HTML page of them to open in a browser, with the reader's own Markdown parser (`scripts/md_blocks.ts`). `npm run read` reads a rendered file back into rules (the reading itself is `readMd` in `scripts/read_md.ts`, a function with no file access, which the playground runs in a browser); `npm run untyped` (rules/untyped.rofl.md, a world authored as Markdown with no `.rofl` twin, read into rules by `npm run read`) lists the one-letter variables nothing in their rule types.
- **The rings, in their own words** — `docs/rings/`: the kernel's four programs of rules (`boot.rofl`, `safety.rofl`, `policy.rofl`, `rules/strata.rofl`) and the front end written in ROFL (`examples/ring1/ring1.rofl`, `charclass.rofl`) and its host's contract (`examples/ring1/host.rofl`, checked by `npm run conform`) rendered as sentences by `npm run render:rings`, phrases in `facts/kernel-phrases.rofl` and `facts/ring1-phrases.rofl`; each reads back into its source clause for clause. `docs/rings/README.md` says what is there and what is not.
