# Every knob, and what becomes of it

Audit of 2026-10-05, at the owner's request: fewer flags, so agents are not confused.
A knob is a CLI flag of a Rust binary, a request option of `rofl serve`, a `ROFL_*`
environment variable, or a flag of an npm script documented in `facts/commands.rofl`.
The short table an agent reads is the `knobs` block of CLAUDE.md, generated from
`facts/commands.rofl`; it lists only KEEP knobs a working session needs.

Verdicts:

- **KEEP**: a real consumer, no duplicate.
- **MERGE**: duplicates another spelling of the same thing; the survivor is named.
- **REMOVE**: no consumer, or only a measurement or debug knob an old binary can replace.
- **INTERNAL**: needed only by a check harness as an oracle or as plumbing between two
  of its own files; kept, and kept out of the agent-facing docs.

Status: `done` was removed in the commit that wrote this page. The rest were proposals
to the owner (finding `f_the_knob_audit_proposes_removals`, numbered there), and the
owner has decided them (2026-10-05): `decided` is a removal or merge the owner chose
(work item `w_knobs_trim_decided`, proposals 1-4 and 7, done after release 1.1 except
where a row says why not), `one binary` went with the merge of the binaries into one
`rofl` (work item `w_one_binary`, proposals 5 and 6, done).

A consumer is who passes or sets it: a script, a test, a world, a document that tells a
reader to use it, a demo, the notebook kernel. A document that only describes the knob
is not a consumer.

## rofl load (`rust/rofl/src/bin/rofl/load.rs`)

Builds a world from `boot.rofl` and files and prints the state, or answers questions.
Every flag has a consumer.

| knob | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `--ticks N` | run N ticks, then print | `scripts/goldens.ts`, `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `--budget N` | the step wall | `scripts/goldens.ts`, `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `--space N` | the row wall | `scripts/goldens.ts`, `scripts/whycheck.ts`, `rust/rofl/tests/agg_worlds.rs` | KEEP | |
| `--strata` | the stock evaluator that reads `stratum/2` | `scripts/goldens.ts`, `scripts/whycheck.ts` (worlds with `strata`) | KEEP | |
| `--explain` | answer the world's `explain_request` rows | `scripts/goldens.ts`, `scripts/whycheck.ts` (worlds with `explain`) | KEEP | |
| `--save F` | write the snapshot | `scripts/goldens.ts` (the snapshot a TypeScript check reads) | KEEP | |
| `--below F` | feed a lower world's conclusions in | `scripts/goldens.ts`, `scripts/whycheck.ts`, `rust/rofl/tests/agg_worlds.rs` | KEEP | |
| `--retain N` | keep provenance of the last N ticks | `scripts/goldens.ts`, `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `--retract L` | retract a base fact by delta | `scripts/goldens.ts`, `scripts/whycheck.ts`, `rust/rofl/tests/agg_worlds.rs` | KEEP | |
| `--ask L`, `--why L`, `--why-all L`, `--whynot L`, `--excise F` | several questions in one run; `rofl ask`/`why`/`whynot`/`excise` is one of them (docs/cli.md) | `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs`, example READMEs | KEEP | |
| `--json` | each answer as `rofl serve` answers it | docs/cli.md, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `--sarif` | the rows of the asks as one SARIF 2.1.0 log, for code-scanning readers | docs/cli.md, `rust/rofl/tests/why_bins.rs` | KEEP | an output form, as `--json` is |
| `--out V` | the rows of the asks written whole at V as a volume of facts in the column form, for another world to name (docs/cli.md, *A world as a database*) | docs/cli.md, `rust/rofl/tests/database.rs` | KEEP | an output form, as `--sarif` is |
| `--depth N`, `--nodes N` | bounds of every `--whynot` | `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `--in NODE` | a `--whynot` asked in the file of that node: the row of the table of files opened (docs/cli.md) | `rust/rofl/tests/kept.rs` | KEEP | an argument of the question, as the bounds are |
| `--state` | print the dump before the answers | `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `--propose-structures`, `--structures-min-rows N` | the detection report in place of the state | `scripts/structures.ts`, `scripts/agg_breaks.ts` | KEEP | |
| `--kept F`, `--anew` | the world kept on disk at F, evaluated once and answered from F by every verb in later runs, refused when stale; `--anew` evaluates it again over F (docs/cli.md, "A world kept on disk") | the owner's request of 2026-10-21, `rust/rofl/tests/kept.rs`, docs/cli.md | KEEP: one name for a kept world for every verb and one reset, nothing else. Without them a question verb keeps its world by itself in the cache directory (docs/cli.md), with no knob to turn that on or off; `rofl load` and `rofl serve` never do | |
| `ROFL_CACHE_GB` | the hard cap, in GB, on the worlds the question verbs keep by themselves (default 50, two worlds of the reference scale, or a tenth of the disk where that is less); a world over it is answered and not kept (docs/cli.md) | the owner's decision of 2026-10-21, `rust/rofl/tests/kept.rs` | KEEP: a user knob, the one way to size the cache | |
| `ROFL_STORE` | a directory or an S3 bucket (`s3://host[:port]/bucket[/prefix]`) the question verbs share their kept worlds through, as pages by their hash and a root by the world's name (docs/cli.md, *A world kept in a shared store*); `tcp://HOST:PORT,...` for the engines of `ROFL_NODE` alone, meeting over Timely's channels (2026-12-01), or `lan`, where they find each other on UDP broadcast in the local network (2026-12-06, tests/mesh_lan.rs) | the owner's choice of 2026-11-29 (a store of pages beside the engines), `rust/rofl/src/bin/rofl/remote.rs` tests, examples/store/bench.sh | KEEP: a user knob, where the shared store is; the S3 keys are the standard `AWS_*` | |
| `ROFL_NODE` | `i/n/run`: this run is engine `i` of `n` evaluating one world together, meeting at the `tcp://` addresses or by the `lan` of `ROFL_STORE` (`*/n/run` under `lan`: numbered by their keys) (docs/cli.md, *One world on several engines*) | the owner's choice of 2026-11-29 (one world on three pods), `rust/rofl/tests/mesh_cluster.rs` | KEEP: a user knob, which engine of how many; nothing else of the split is configured | |
| `ROFL_MESH_ANEW` | set by the engine on itself, never by hand: a verb whose kept world was taken on by delta and declined while the change was evaluated (unknowns made) runs again with it, anew | 2026-12-08, `mesh::declined` | INTERNAL: a marker of the run made again, no knob | |
| `ROFL_MESH_ROWS` | set by the engine on itself, never by hand: a `why` over a kept world of rows alone whose files were edited has a run of its own take the edit and keep the rows again, no world left live | 2026-12-27, `rows_first` of `rust/rofl/src/bin/rofl/load.rs` | INTERNAL: as `ROFL_MESH_ANEW`, no knob | |
| `ROFL_MESH_SINCE` | set by the engine on itself, never by hand: the milliseconds the run that makes itself again had taken, so that a `--budget 90s` is given once | 2026-12-25, `mesh::this_binary` | INTERNAL: as `ROFL_MESH_ANEW`, no knob | |
| `ROFL_DELTA_FACTS` | the file a delta of volumes writes what it did to, as facts of the book `delta` (`engine/meter.rs`, docs/cli.md, *A delta as facts*) | `models/engine/delta-model.rofl` reads the file; no script yet | INTERNAL: the oracle of the delta model; to become the world's own book, as the profile is | |
| `ROFL_VSTATS` | print the virtual closure's counters on stderr | none: the definition only | REMOVE | done |

## rofl load --seed (`rust/rofl/src/bin/rofl/seed.rs`)

Reads a seed (JSON snapshot) and prints the state; the measurement instrument. It was the
binary `rofl-eval` until the owner's decision (proposal 6, `w_one_binary`) made it
`rofl load --seed SEED.json`, with the per-phase timing under `--bytes`. Its only scripted
consumers are `rust/run_corpus.sh` and `rust/bytes_table.sh`; both read seeds under
facts/port-corpus, which is not in the tree.

| knob | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `--budget N`, `--space N`, `--ticks N` | the walls and ticks | `rust/run_corpus.sh`, `rust/bytes_table.sh`, `docs/optimising-a-world.md` | KEEP | |
| `--bytes` | live bytes per table and the per-rule time and probe tables on stderr | `rust/bytes_table.sh`, `rust/run_corpus.sh`, `docs/optimising-a-world.md`, `docs/data-structures.md` | KEEP | |
| `--derivations` | print `derivations` instead of the state | `rust/run_corpus.sh`, `docs/demand-cones.md` | KEEP | |
| `--no-provenance` | `Eval::seal_provenance` | none: the definition and documents. It is the same as declaring `sealed(provenance)` since 2026-10-04 (`f_no_provenance_flag_is_not_the_seal`) | MERGE into `sealed(provenance)` | done (`seal_provenance` went with it) |
| `--eager-provenance` | write every `derived_by` row as its firing happens | none: documents only; the baseline of a finished measurement. The engine field stays | REMOVE | done (flag) |
| `--unsettled` | print the state before pending `derived_by` rows are written | none: documents only; a measurement, says on stderr it is not the canonical state | REMOVE | done |
| `--propose-structures`, `--structures-min-rows N` | the detection report | none: `rofl load` has the same flags and every script uses it | MERGE into `rofl load` | done |
| `ROFL_PROF_ALL` | one `prof` line per rule on stderr | none: a document | REMOVE | done |
| `--help` | usage | | KEEP | |

## rofl serve (`rust/rofl/src/bin/rofl/serve.rs`)

No flags: one JSON object per line in, one out. It is the npm package's `./port` export,
so a request option with no caller in this tree may still have one outside it; that is
why none is removed here. Clients in the tree: `runtime/port.ts` (used by
`scripts/whycheck.ts`), `scripts/goldens.ts` (raw `open`, `state`),
`rust/rofl/tests/why_bins.rs`, `rust/rofl/tests/agg_worlds.rs`.

| request option | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `id` | echoed on every answer | `runtime/port.ts` | KEEP | |
| `op: open` with `seedPath` | a snapshot by path | `scripts/goldens.ts`, `runtime/port.ts` | KEEP | |
| `open` with `seed` (inline) | the same snapshot as a string | `rust/rofl/tests/agg_worlds.rs` only | MERGE into `seedPath` | done |
| `budget` (`open`, `fresh`) | the step wall | `runtime/port.ts` | KEEP | |
| `space`, `retainTicks`, `mode` (`open`, `fresh`) | the walls a snapshot does not carry | `scripts/whycheck.ts`, `rust/rofl/tests/agg_worlds.rs` | KEEP | |
| `op: fresh`, `load` (`path`, `rofl`), `evaluate`, `retract`, `why`, `whynot`, `excise`, `close` | the core verbs; `load` into an evaluated session is an addition by delta (facts and rules) and answers `full`, as `retract` does | `scripts/whycheck.ts`, `addcheck`, `scripts/vscode_curve.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `load` with `who` | the author of the loaded text | `runtime/port.ts` passes it; no caller sets it | KEEP (the permission model of `docs/books-and-permission.md`) | |
| `why` with `all`, `whynot` with `depth`, `nodes`, `all` | the verbs' options | `scripts/whycheck.ts`, `rust/rofl/tests/why_bins.rs` | KEEP | |
| `op: ask` | rows of a query | `runtime/port.ts`, `scripts/whycheck.ts` | KEEP | |
| `ask` with `keys` | the matched facts in `canonicalState`'s key form | `scripts/vscode_curve.ts` (since the audit) | KEEP: the decision to remove it predates its callers | |
| `op: assert`, `tick` | assert text; advance a tick. On an evaluated session `assert` is an addition by delta and answers `full` (null, or why it evaluated again) | `scripts/whycheck.ts` (`tick`) | KEEP (the core of the protocol; `docs/port-surface.md`) | |
| `op: fork` | the cheap copy of a session | (none since the split gate was retired) | KEEP (the protocol's headline verb, `docs/port-surface.md`) | |
| `op: state` | the state to a path, or as text | `scripts/goldens.ts` | KEEP | |
| `op: cool`, `cool_many`, `reheat` | cool a volume by key prefix and back | none after the ingest loop | REMOVE | done 2026-11-28 with runtime/ingest.ts; the world cools whole at the memory wall |
| `open` with `keptPath`, `volumePath`; `op: keep` (`path`, `volume`) | a world kept as an image or a mapped volume, opened evaluated where it was (docs/staged-evaluation.md) | `scripts/stage_by_asks.ts`, `stage_plan`, `vscode_pieces`, `addcheck`, `runtime/port.ts` | KEEP; two kept formats, the image and the volume, both live; whether the image retires is the owner's call | |
| `op: resume` with `steps` | go on from where a step budget stopped (`Session::resume`) | none since `vscode_pieces` went; serve's own protocol | KEEP | |
| `limit` with `ms`, `bytes` (any op) | the clock and heap walls of a notebook run; the answer says `stopped` | `notebook/cli.ts` through `playground/rust.ts` | KEEP (`ROFL_NB_LIMIT`, `ROFL_NB_MEMORY`) | |
| `whynot` with `files` | a whynot row a file (docs/md-world.md) | `runtime/port.ts`, `scripts/whycheck.ts` | KEEP | |
| `op: rows`, `fact`, `firings`, `cell`, `books`, `holding` | the store read piece by piece by a host that keeps the world in the engine | `playground/rust.ts` | KEEP | |
| `op: facts` | fact count and tick | `runtime/port.ts` `factCount`, called by `scripts/vscode_curve.ts` (the audit missed them) | REMOVE once its callers have another way to count | open: no other verb counts without evaluating again |

## rofl render (`rust/rofl/src/bin/rofl/render.rs`)

| knob | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `--out DIR` | write the sentence form of the files | `package.json` (`render:js`, `render:rings`) | KEEP | |
| `--facts` | print the facts of the files | `scripts/untyped.ts`, `scripts/read.ts`, `scripts/read_md.ts`, `scripts/ask.ts`, `scripts/agg_breaks.ts` | KEEP | |
| `--tables PACK...` | fact packs that hold rows of relations the files name | `package.json` (`render:js`) | KEEP | |

## The other binaries

None had a consumer: no script, test, world or document ran them, and the comments that
said a test compares them named tests that are gone (test/rofl-lex.test.ts,
test/rofl-parse.test.ts). They were deleted with the merge into one `rofl` (`w_one_binary`):
their sources, their `[[bin]]` entries in `rust/rofl/Cargo.toml` and their rows in
`facts/depends.rofl`.

| binary | what it did | verdict | status |
|---|---|---|---|
| `ring1-lex` (`ring1_lex.rs`) | token positions as ring1 lexes a file | REMOVE | done |
| `ring1-preds` (`ring1_preds_dump.rs`) | one ring1 predicate over a file | REMOVE | done |
| `ring1-tokens` (`ring1_tokens_dump.rs`) | ring1 tokens of a file | REMOVE | done |
| `rofl-lex` (`rofl_lex_dump.rs`) | the Rust lexer's tokens | REMOVE | done |
| `rofl-parse` (`rofl_parse_dump.rs`) | the Rust parser's tree | REMOVE | done |
| `rofl-parse-bench` (`rofl_parse_bench.rs`, `--seconds N`) | parse timing | REMOVE | done |
| `rofl-session-bench` (`rofl_session_bench.rs`) | session open timing | REMOVE | done |
| `rofl-load-bench` (`rofl_load_bench.rs`) | load timing | REMOVE | done |

## Environment variables

| variable | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `ROFL_JOBS` | width of the process pool; the engine's workers and a scanner's threads, where lower than the cores the process may use (2026-12-23) | `scripts/pool.ts`, `scripts/whycheck.ts`, `rofl::engine::cores`, ts_tree, oxc_scan, CLAUDE.md | KEEP | |
| `ROFL_PROFILE` | cargo profile whose binaries scripts run (`release`, `fast`, `breaks`) | `scripts/goldens.ts`, `scripts/sentences.ts`, `scripts/read.ts`, `scripts/structures.ts`, `scripts/whycheck.ts`, `scripts/agg_breaks.ts`, `addcheck`, `scripts/vscode_curve.ts`, `runtime/port.ts`, `package.json` (`test:fast`), `rust/run_corpus.sh`, `rust/bytes_table.sh` | KEEP (`breaks` is INTERNAL) | |
| `ROFL_NO_BROWSER` | go without Chrome in `test:workbench`; unset, a missing Chrome is a red | `scripts/workbench_check.ts` | KEEP | |
| `ROFL_VSCODE` | the VS Code binary of the editor tests | `vscode/test/run.ts`, `vscode/test/dist.ts` | KEEP | |
| `ROFL_BLESS_STRUCTURES` | rewrite the committed report of the structures proof fixture | `rust/rofl/tests/structures.rs` | KEEP | |
| `ROFL_NO_VCLOSURE` | the declared closure stored as rows | `scripts/goldens.ts` (the oracle: the same world answered both ways, byte for byte), `scripts/whycheck.ts`; read in `rust/rofl/src/engine/vclosure.rs` | INTERNAL | |
| `ROFL_BREAK` | switch on one planted fault (only in a `--features breaks` build) | `scripts/agg_breaks.ts`, `scripts/goldens.ts` (refuses a bless under it), `scripts/sentences.ts` | INTERNAL | |
| `ROFL_KERNEL_OVERRIDE` | a copy of the kernel text, to plant a fault in it (breaks build only) | `scripts/agg_breaks.ts`, `scripts/goldens.ts` | INTERNAL | |
| `ROFL_BOOT` | a copy of `boot.rofl` a planted fault names | `scripts/agg_breaks.ts`, `scripts/goldens.ts` | INTERNAL | |
| `ROFL_READER` | a copy of the sentence reader a planted fault names | `scripts/agg_breaks.ts`, `scripts/sentences.ts`, `scripts/goldens.ts` | INTERNAL | |
| `ROFL_TREE` | the tree the reader reads | `scripts/agg_breaks.ts`, `scripts/read.ts` | INTERNAL | |
| `ROFL_KERNEL_HASH` | set by `rust/rofl/build.rs` at compile time; not settable | `rust/rofl/src/kernel.rs` | INTERNAL | |
| `ROFL_KEEP_TALLY` | the file a pool worker says each answer was read back or computed in | set and read back by `scripts/goldens.ts` for its own workers (`scripts/keep.ts`); nobody sets it by hand | INTERNAL | |
| `ROFL_SCAN_PREVIOUS` | a file of the stale parts of a scan's kept answer and the names of the others, handed to the scanner that runs it again for a kept world, whose node ids it may keep (docs/cli.md) | set by `rust/rofl/src/session.rs` `run_told` for its child alone; read by `domains/cs/software/code/js/scanner/cli.ts`; nobody sets it by hand | INTERNAL: a protocol between the engine and a scanner | |
| `ROFL_SCAN_STALE` | of the paths a scan read, those that have changed since, a line each, handed to the scanner that runs it again: it parses those files alone | set by `rust/rofl/src/session.rs` `run_told` for its child alone; read by `domains/cs/software/code/js/scanner/cli.ts`; nobody sets it by hand | INTERNAL: a protocol between the engine and a scanner | |
| `ROFL_TIMES` | append a line per world (times, facts) to a file, to pick the scale cap | `scripts/goldens.ts`; the recipe is in `facts/checks.rofl` | INTERNAL | |
| `ROFL_NO_DELTA_FIRST` | plan joins in written order | `rust/rofl/src/engine.rs` reads it; documents (`docs/optimising-a-world.md` names it as the baseline of one measurement); no script or test sets it | REMOVE | done |
| `ROFL_COOL_PHASES` | print the phases of a cool on stderr | `rust/rofl/src/session.rs` prints; `runtime/port.ts` forwards the stderr; nobody sets it | REMOVE | done |
| `ROFL_PROF_ALL`, `ROFL_VSTATS`, `ROFL_PORT_TRACE`, `ROFL_LSP_DEBOUNCE`, `ROFL_READ_SCRIPT`, `ROFL_TESTS` | per-rule profile; closure counters; request trace; LSP debounce; the reader a test runs; an env prefix of `npm run loop` that nothing reads | none (definition only) | REMOVE | done |
| `ROFL_DELTA_FIRST`, `ROFL_NB_CLAUDE_TIMEOUT` | named in ledger prose only; no code reads them | | REMOVE | nothing to do |
| `ROFL_GUIDE_CLI` | the command line `scripts/guide.ts` prints | `scripts/guide.ts`, `vscode/test/dist.ts` | INTERNAL | |
| `ROFL_DIST_BREAK`, `ROFL_DIST_CASES`, `ROFL_DIST_EXTENSIONS`, `ROFL_DIST_ID`, `ROFL_DIST_LSP`, `ROFL_DIST_REPORT`, `ROFL_DIST_SHOT` | plumbing from `vscode/test/dist.ts` to its editor-side suite | `vscode/test/dist.ts`, `vscode/test/installed.cjs`, `scripts/dist.ts` (`BREAK`) | INTERNAL | |
| `ROFL_LSP_FILES`, `ROFL_NB_BARE`, `ROFL_NB_CASES`, `ROFL_NB_CASES_ONLY`, `ROFL_NB_EXTRAS`, `ROFL_NB_FAKE_LM`, `ROFL_NB_MIXED`, `ROFL_NB_PID`, `ROFL_NB_PLANTED`, `ROFL_NB_PROBE_PORT`, `ROFL_NB_READING`, `ROFL_NB_REPORT`, `ROFL_NB_RUNAWAY`, `ROFL_NB_SHOT`, `ROFL_NB_STARTUP`, `ROFL_NB_TRANSLATE` | plumbing from `vscode/test/run.ts` to `vscode/test/suite.ts` | those two files only | INTERNAL | |
| `ROFL_MEMORY` | the memory budget forced against the process's own footprint, in place of the machine's or the cgroup's (`2G`) | `rust/rofl/tests/mesh_spill.rs` (a budget far under the world, on any OS) | INTERNAL: the spill's oracle | |
| `MESH_CHECKPOINT_AT`, `MESH_CHECKPOINT_STOP` | the layer the state is written at, and the run ended once it is | 2026-12-12, `scripts/checkpoint_check.ts` (a run stopped at layer k and taken up answers as one whole) | INTERNAL: the checkpoint's oracles | |
| `ROFL_SPILL` | `0` turns the spill off: the wall stops the world as before it | `rust/rofl/tests/mesh_spill.rs` (the gate must reject that run) | INTERNAL | |
| `ROFL_SPILL_FILES` | how many spill files may be made, to plant a full disk | `rust/rofl/tests/mesh_spill.rs` | INTERNAL | |
| `ROFL_SPILL_MIN`, `ROFL_SPILL_RESERVE` | the smallest column spilled (64 KiB) and the free disk kept (5 GiB, the kept worlds' floor) | `rust/rofl/tests/mesh_spill.rs`, `scripts/doors.ts` (a page, none: a tiny world spills) | INTERNAL | |
| `ROFL_WATCH_MS` | the memory watcher's interval | `rust/rofl/tests/mesh_spill.rs` (1 ms) | INTERNAL | |
| `ROFL_FAKE_MANY`, `ROFL_FAKE_WORDS` | steer the fake model of the notebook product check | `scripts/nb_product.ts` | INTERNAL | |

### Notebook (`notebook/`, `npm run nb`)

| variable | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `ROFL_NB_LIMIT` | seconds a run evaluates before it is cut short (exit 3) | `notebook/cli.ts` help, `scripts/nb_check.ts`, `scripts/cut_check.ts`, `scripts/guide.ts` | KEEP | |
| `ROFL_NB_MEMORY` | gigabytes of heap likewise | `notebook/cli.ts` help, `scripts/nb_check.ts`, `scripts/cut_check.ts` | KEEP | |
| `ROFL_NB_DAEMON` | `0` runs in the calling process | CLAUDE.md, `guide/README-npm.md`, `scripts/nb_lib.ts`, `scripts/guide.ts` | KEEP | |
| `ROFL_NB_TIMEOUT` | seconds to wait for the kept kernel | `notebook/serve.ts`, `scripts/nb_product.ts`, help | KEEP | |
| `ROFL_NB_IDLE` | seconds the kept kernel waits before it exits | `scripts/cut_check.ts`, `scripts/nb_product.ts` set it to short values; help | INTERNAL | |
| `ROFL_NB_SOCKET` | the kernel's socket path | `scripts/cut_check.ts`, `scripts/nb_product.ts` | INTERNAL | |
| `ROFL_NB_HARNESS` | the model `translate` asks | `guide/MODELS.md`, `scripts/nb_product.ts`; the same choice as `--model NAME` | MERGE into `--model` | done |
| `ROFL_NB_ROOT` | the folder `translate` lets the model read | `guide/MODELS.md`, `scripts/nb_product.ts`; the same as `--root DIR` | MERGE into `--root` | done |
| `ROFL_NB_MODEL_CMD` | a command that reads the prompt and prints the answer | `guide/MODELS.md`, `notebook/model.ts`, `vscode/extension.ts` | KEEP | |
| `ROFL_NB_<NAME>` (`CLAUDE`, `CODEX`, `COPILOT`, `OPENCODE`, ...) | the binary of that harness | `scripts/nb_check.ts`, `scripts/nb_product.ts` plant spy binaries through it; `notebook/model.ts` | KEEP | |
| `ROFL_NB_ALLOW_TOOLS` | run a harness that cannot be run without tools | `guide/MODELS.md`, `notebook/model.ts`, `scripts/nb_product.ts` | KEEP | |
| `ROFL_NB_MODEL_TIMEOUT` | seconds `translate` waits for the model | `notebook/model.ts`, `vscode/extension.ts`, `scripts/nb_check.ts` | KEEP | |
| `ROFL_NB_READ_ROUNDS`, `ROFL_NB_READ_BUDGET` | rounds and bytes the model may read | `guide/MODELS.md`, `notebook/reader.ts`, `scripts/nb_product.ts` | KEEP | |
| `ROFL_NB_UNTRACKED_COMMAND` | prints the files version control tracks | `guide/MODELS.md`, `notebook/reader.ts` | KEEP | |
| `ROFL_NB_READ_FILES`, `ROFL_NB_READ_FILE_BYTES`, `ROFL_NB_GREP_MS` | limits of the reader | `scripts/nb_product.ts` only, set to tiny values to reach the limit | INTERNAL | |

## npm script flags (`facts/commands.rofl`)

| knob | what it does | consumers | verdict | status |
|---|---|---|---|---|
| `test -- --item I`, `--world W`, `--cell K:L`, `--file F` | check only those worlds; the same four on `test:agg` | `scripts/agg_select.ts`, CLAUDE.md | KEEP | |
| `test -- --engine rust\|ts` | one engine only | `scripts/goldens.ts`, CLAUDE.md | KEEP | |
| `test -- --changed[=REF]` | pick the engine from the tree's changes; also on `test:agg:breaks` | `scripts/goldens.ts`, `scripts/agg_breaks.ts` | KEEP | |
| `test:fast` | build the `fast` profile and run `npm test` on it | CLAUDE.md. `ROFL_PROFILE=fast npm test` reads an already built `fast`; `test:fast` is the build plus that | KEEP | |
| `bless`, `test:hosts` | rewrite the golden; the demos by stdout | `scripts/goldens.ts` | KEEP | |
| `test:agg:breaks -- <id>...` | run only those planted faults | `scripts/agg_breaks.ts` | KEEP | |
| `test:agg:breaks -- --legacy` | plant in the source and rebuild per fault | none run it: `docs/aggregates.md` describes it and the `test:agg:breaks` line of CLAUDE.md (from `facts/commands.rofl`) names it; the second planting mechanism, slower | REMOVE | done |
| `test:agg:breaks -- --write` | rewrite the fault census | `scripts/agg_breaks.ts` | INTERNAL | |
| `docs -- --check` | fail if a generated block is stale | `scripts/render_docs.ts`, `scripts/goldens.ts` | KEEP | |
| `speccheck -- --write`, `--check` | rewrite or check the `[checks]` book | `scanners/spec.ts` | KEEP | |
| `structures -- --min-rows N`, `--check` | the report's threshold; the proof fixture | `scripts/structures.ts` | KEEP | |
| `playground -- --standalone` | static files for any web server | `scripts/playground.ts` | KEEP | |
| `conform -- --break sign\|escape\|rank\|book\|refusal` | spoil one duty so the check is seen to fail | `examples/ring1/conform.ts` | INTERNAL | |
| `nb -- --json`, `--cell N`, `--all`, `--format dot\|vega-lite` | output of a notebook run | `notebook/cli.ts`, `scripts/guide.ts`, `scripts/nb_check.ts`, `guide/DRAWING.md` | KEEP | |
| `nb -- vocab`, `models`, `translate`, `--model NAME`, `--root DIR` | the sentences a cell can use; the models; translate | `notebook/cli.ts`, `guide/MODELS.md` | KEEP (`--model`, `--root` survive the MERGEs above) | |
| `--shard I/N`, `--shards N`, `--only` | pool plumbing of `whycheck`, `test:nb`, `test:nb:product` | the same scripts | INTERNAL | |
| `scan`, `report`, `view`, `whycheck`, `findings`, `features`, `repl`, `depends`, `untyped`, `textcheck` | no flags beyond a list of files | | KEEP | |
