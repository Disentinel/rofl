# The ROFL guide

ROFL keeps a model of your code and answers questions about it with proof.
These pages are the documentation for people: what it answers, how to ask,
how to write your own rules. Every command output in them is printed by the
tool itself when the guide is built, never typed in, so what you read is
what runs. They are published at
[disentinel.github.io/rofl/guide](https://disentinel.github.io/rofl/guide/) on every merge.

## Start here

| | | |
|---|---|---|
| 1 | [WHAT.md](WHAT.md) | What ROFL is and what it answers, on one small example: an answer with its proof, where a "no" stops, and what the model could not see |
| 2 | [INSTALL.md](INSTALL.md), [QUICKSTART.md](QUICKSTART.md) | Install it, play the tutorial, write a notebook of your own, point one at your code |
| 3 | [ASKING.md](ASKING.md) | The same questions from the command line, for a person or an agent: `rofl ask`, `why`, `whynot`, `--json`, the kept world, the exit codes |

## Writing your own

| | |
|---|---|
| [CONCEPTS.md](CONCEPTS.md) | Cells, sentences, facts, rules, asking lines, exit codes; a glossary |
| [WRITING.md](WRITING.md) | The sentence form, every rule of it on one page |
| [CHEATSHEET.md](CHEATSHEET.md) | All of it on one screen |
| [DRAWING.md](DRAWING.md) | `draw`: a picture of what a notebook concludes |
| [CUSTOMIZING.md](CUSTOMIZING.md) | Your own look and your own kinds of picture in a web page, with no new release |
| [MODELS.md](MODELS.md) | `translate`: a language model writes a `rofl` cell from a request in words, and what it may read |

## For agents and tool authors

| | |
|---|---|
| [AGENTS.md](AGENTS.md) | The snippet for a project's `CLAUDE.md`, `rofl-nb --json`, the exit codes |
| [ADAPTERS.md](ADAPTERS.md) | Writing an adapter: how a world asks the outside, a database, a program, an MCP server or an HTTP API, and gets facts back |
| [BUGREPORT.md](BUGREPORT.md) | Reporting a bug: `rofl bugreport`, the run's trace and profile with your own names and paths left out |

## What is new

### 2.2 (28 December 2026)

- **The first answer comes sooner.** It no longer waits for the world to be
  written to disk, and the world kept is about a third of what it was. A
  `why` finds its proof when you ask for it; a world you ask for many proofs
  says `kept(provenance).` once and records them.
- **An edit costs what it changes.** A program that keeps a world in
  `rofl serve` adds a fact to 200 000 in 5 ms, where 2.1 took 6 seconds, and
  `rofl ask` after an edit reads only the edited file.
- **"Nothing" and "not known" are told apart.** Under an answer about code,
  `NOT KNOWN` lists the calls the model could not follow, and a partial
  answer says what cut it.
- **The JavaScript model follows more**: proxies, JSX, bundles of webpack and
  esbuild, wrapped functions, tables of functions. Of the calls joi's own
  tests make it names 11 662 of 12 794, where it named 7 435.

### 2.1 (25 December 2026)

- **Ask about code by a name.** `rofl scan src --out .rofl/code.rofl` once,
  then `rofl ask 'callers[code]("f", Site, Caller)'` from any folder of the
  project: every call of `f` with its file, line and text, and under it what
  a grep of the name would have added. `rofl --help` lists the questions:
  what a request sends, where a field is set, who catches an error, which
  exports nobody uses ([AGENTS.md](AGENTS.md)).
- **Checks of code.** `@js_checks` and `@rust_checks` name the places where a
  program loses data or stands still and the compiler is silent
  ([ASKING.md](ASKING.md#checks)).
- **The JavaScript model follows values**, not declared types: a call goes to
  the function that really came there, and where none came the answer says
  "unknown" and why. All 6 352 files of VS Code's `src/vs` answer in one run.
- **Rust.** `rofl scan src --out .rofl/code.rofl @rust` and the same
  questions with `[rust]`; of the calls the tests of 28 crates make, the model
  names 99.8%.
- **A misspelt name is not an empty answer.** The question is refused and the
  nearest names are listed.

### 2.0 (14 December 2026)

- **A new engine.** It runs a world on all the cores, and on several machines
  that find each other: VS Code's `platform` code took 40 s and 8 GB
  where 1.9 took 79 s and 16 GB. The old engine is gone; the commands and
  their answers are the same.
- **A world larger than memory goes to disk** and is finished, slower,
  where 1.9 stopped with a partial answer
  ([ASKING.md](ASKING.md#a-partial-answer)).
- **A small machine is told what it can hold** (2.0.2). `rofl --help` says what
  each model costs in time and memory, and `--skip GLOB` leaves tests and
  generated code out of a scan.
- **A world as a database** (2.0.2). `rofl ask L --out V` saves the rows as
  facts, `loads("vols/")` in another world reads a folder of them.

### 1.9 (3 December 2026)

- **Pictures.** `draw` has 3D scenes, terrain, lessons and stages besides
  graphs, time, tables, charts and maps; a tour walks the marks, `@style`
  sets the look, `@motion` moves it ([DRAWING.md](DRAWING.md)). Every kind
  with its example: https://disentinel.github.io/rofl/showcase/.
- **A kind of your own.** A vocabulary that reads `"@kind"` says which
  relations the kind reads and which are its marks; a web page draws it
  with a function of its own, passed to `mount` as `pictures`
  ([CUSTOMIZING.md](CUSTOMIZING.md)).
- **A web page loads the pictures from `@grafema/rofl-visual`**, one line:
  `import { mount } from 'https://cdn.jsdelivr.net/npm/@grafema/rofl-visual@1.9.0/lib/embed.js'`.
- **A code graph of twenty languages** (domains/cs/software/code/graph),
  with what a library call does (net, disk, time...).
- **`rofl explain`** names the rules of a world that cost the most and how
  to rewrite them.

### 1.8 (23 November 2026)

- **The JS model is called `@js`.** It is now a library with a folder and a
  version of its own, `domains/cs/software/code/js/`; write `@js` where 1.7 had
  `@rules/js.files`. An engine older than the model needs refuses it and
  names both versions ([ASKING.md](ASKING.md#ask)).
- **A why not over a large project is a table of files.** When the
  question has a variable and holds, `whynot` says how many answers there
  are and in how many files, then names the files with the most and the
  first with none; `--in NODE` walks the question in one file
  ([ASKING.md](ASKING.md#why-not)). On 1 000 files of VS Code the table
  takes about 3 s and one file's walk about 5.
- **A second, wider question to a large kept world answers whole.** In 1.7
  a question that reached rules the first question had not used could come
  back short with no warning; now what it needs is computed for it.
- **`rofl scan` writes smaller files.** The facts go in columns of numbers
  instead of text: 155 files of VS Code take 16.7 MB where they took
  65.9 MB, and read back the same.
- **An answer says where each piece of code is.** A row whose value is a
  node of the code is followed by its file, line and the text of that line,
  `F: server.js:6  function dump(state) {`; `--json` carries the same as
  `places` beside the rows ([ASKING.md](ASKING.md#ask)).
- **You can say how the program runs.** A fact such as
  `assumed_env[assume]("NODE_ENV", "production")` decides every test of
  that value, and the code in the branch it does not take counts as never
  run; `rofl excise` of the fact brings it back
  ([ASKING.md](ASKING.md#how-the-program-runs)).
- **The JS model follows more of a program.** The share of reads that the
  model gives a value rose from between 72 and 95% in 1.7 to between 98.5
  and 99.7% now, over express, axios, vue core and three.js; for calls, from
  between 57 and 90% to between 93 and 99.5%. It costs time: the side-effect question over 250 files of VS Code
  takes 57 s where it took 23.
- **The memory is the limit, and a short answer says so.** 1.7 stopped a
  world at 500 000 rows; now a world grows as far as the memory the process
  may use, so 41 files of VS Code that were cut short answer whole in 10 s.
  A partial answer opens with `[partial answer: ...]`, ends with why and
  which flag moves it, and stderr names the largest directories to leave
  out. A question that runs longer than 15 s says every 15 s how far it has
  got ([ASKING.md](ASKING.md#a-partial-answer)).
- **A large kept world answers and takes edits faster.** A question asked
  again reads only the part of the kept world it walks: on 1 000 files of
  VS Code a question about one value takes 0.10 s and 0.13 GB where it took
  3.6 s and 3.9 GB. An edit writes only what it moved: 4.2 MB an edit on
  300 files, where it wrote 137.9 MB.
- **A notebook in VS Code answers sooner.** Its cells run in a process of
  their own that asks the engine: the first run of a notebook takes about
  1.7 s where it took 7 to 9, a run after an edit about 0.35 s where it took
  0.8.

### 1.7 (15 November 2026)

- **A proof stops where the code is read.** The JS model first turns oxc's
  tree of each file into plainer facts, its lemmas. A notebook's proof now
  stops at a lemma and names its line, `(a lemma, checkout.js:4)`, instead
  of walking on through the scanner's tree under it
  ([WHAT.md](WHAT.md#the-answer-and-its-proof)).
- **Larger projects answer whole.** A large project is cut by file and
  settled a few files at a time, then group by group up to the whole; what
  is done is written to disk when memory runs short and read from there.
  1 000 files of VS Code, which 1.6 answered only in part on a 15 GB
  machine, now answer whole.
- **An edit to a large kept world costs about the edit.** 1.6 evaluated
  every file again after an edit; now only the parts that asked about what
  changed are. On 250 files of VS Code, one fact edited in one file is
  answered in about 5 s where the first answer took about 20.

### 1.6 (7 November 2026)

- An adapter book can be signed on a Roflenox node and checked by the engine;
  a `rofl` adapter can ask a world another process serves; a person signs in
  to an adapter at a browser (`rofl adapter login`); an event time is one
  instant whatever zone it was written in ([ADAPTERS.md](ADAPTERS.md)).
- The JS model says when a call names a member its receiver has not got, and
  reads a `Map` in the order its `set` calls were written.
- An edit to a kept world costs less: on 250 files of VS Code, the tenth file
  added one after another takes 4.3 s instead of 13. Each edit is kept over
  the one before it, so it writes about what it changed: 1.1 MB for a file
  of 400 facts, where the eighth edit in a row used to write 46 MB. A world
  that has to be evaluated whole again keeps the parts nothing touched since.
- A question evaluates only what it needs: the first `rofl ask` over 700
  files of VS Code takes 49 s and 2.1 GB instead of 104 s and 3.4 GB, and a
  notebook runs only the rules its lines ask about.
- A world larger than memory stops, answers what it has as partial (exit 5)
  and says so; the process is no longer killed halfway
  ([ASKING.md](ASKING.md#the-second-question-costs-nothing)).
- `whynot` shows the nearest place a "no" stops, the way with the fewest
  conditions unmet; `rofl whynot --all` and `rofl-nb --all` print every way
  it tried.
- The JS model names more of what it could not trace: calls it could not
  resolve, calls through an untraced key and what they may run, a parameter
  handed several functions; and code under `require.main === module` is read
  as a script when the world says so ([ASKING.md](ASKING.md#what-it-could-not-see)).
- VS Code opens a notebook straight from GitHub, private repositories too:
  **ROFL: Open notebook from GitHub…** ([QUICKSTART.md](QUICKSTART.md)).
- **A new JS scanner.** `rofl scan` reads JavaScript and TypeScript with oxc,
  in Rust, and the JS model reads a layer of roles over its tree; Babel is
  gone. A scan made by 1.5 does not load: scan again.
- **A large project is split by file.** `rofl ask` and `rofl why` deal the
  files to a worker a core and join their answers: 500 files of VS Code in
  32 s instead of 71 s on four cores, the same answers.
- **Leaks and use after death.** The JS model can say where a timer, a
  stream, a server or a child process is used after it was closed, is never
  closed, or keeps the process alive with no stop handler (docs/cli.md, *The
  lifecycle of a resource*).

### 1.5 (1.5.0 on 24 October 2026, 1.5.1 on 25 October)

- **Install it from npm**: `npm install -g @grafema/rofl` ([INSTALL.md](INSTALL.md)).
  npm downloads the engine for your machine alone. If you had 1.4 from the
  tarball, run `npm uninstall -g rofl-nb` first. 1.5.1 is the same tool, a 1 MB
  download instead of 1.6 MB.
- **Ask about code from any directory.** `rofl scan DIR --out code.rofl`
  turns JavaScript into facts, and `@js` finds the JS model the
  package carries; `rofl --version` says which version runs
  ([ASKING.md](ASKING.md)).
- **Asking again after an edit is cheap.** The kept world takes the changed
  file in and keeps only what changed beside the world it was kept from. On
  250 files of VS Code, an edit and the question after it take about one
  second, and the same question asked again about a third of a second.
- **A short answer says so.** When a scan fails, or a world grows past the
  cache's cap (`ROFL_CACHE_GB`), the answer is marked partial and the exit
  code is 5 ([ASKING.md](ASKING.md#exit-codes)).
- **A world can ask the outside.** A `want` rule asks a program, a SQLite
  database, an MCP server, an HTTP API or another ROFL world, and the answers
  come back as facts the rules read like any other ([ADAPTERS.md](ADAPTERS.md)).
- A world kept by 1.4 is computed again once: the kept format changed.

## Further in

The design decisions behind all of this are in [docs/](../docs/), one file a
decision, written for the people and agents who work on the engine. The
command line's every flag is in [docs/cli.md](../docs/cli.md); what changed
in each release, and what an agent must do differently, in
[docs/releases/](../docs/releases/). The notebook also runs in the browser,
nothing to install: [disentinel.github.io/rofl/workbench](https://disentinel.github.io/rofl/workbench/).
