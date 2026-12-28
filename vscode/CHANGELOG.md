# Changelog

## 2.2.0 (preview, ROFL 2.2.0)

- The kernel is ROFL 2.2.0: an edit of a cell costs what it moves, an answer that is short says why, and a name of an
  underscore and a capital (`_Foo`) is a variable. See docs/releases/2.2.md.

## 2.1.0 (preview, ROFL 2.1.0)

- The kernel is ROFL 2.1.0, with the JavaScript model 2.0.0: a call goes to the function that really came there, and is
  said unknown where none did. A notebook that counted on the declared type may answer less.
- The groups of a graph are drawn again, and a line of a scheme goes round a box in its way. A `whynot` that does not parse is an error of its cell, not a green answer.

## 2.0.2 (preview, ROFL 2.0.2)

- The kernel is ROFL 2.0.2: `rofl --help` says which code model fits a machine and what it costs, a kept world is asked in place.

## 2.0.1 (preview, ROFL 2.0.1)

- The kernel is ROFL 2.0.1: the engine's manual in the npm package (CLI.md), `--help` on every verb.

## 2.0.0 (preview, ROFL 2.0.0)

- The kernel is ROFL 2.0.0, on mesh, the new engine: several threads, a world
  larger than memory spills to disk. See docs/releases/2.0.md.

## 1.9.0 (preview, ROFL 1.9.0)

- `draw` takes a kind of the notebook's own, declared with `"@kind"`; the
  editor draws each of its marks as a card with its facts, or like the
  shipped kind it names.
- New picture kinds: 3D scenes with shapes, terrain, lessons and stages.
- The kernel is ROFL 1.9.0. See docs/releases/1.9.md.

## 1.8.1 (preview, ROFL 1.8.1)

- The kernel is ROFL 1.8.1. See docs/releases/1.8.md.

## 1.8.0 (preview, ROFL 1.8.0)

- Cells run in a process of their own that asks the engine; the extension
  loads no engine, and a notebook's first run takes about 1.7 s.
- An answer names the file and line of each node it gives.
- The kernel is ROFL 1.8.0: the JS model gives a value to almost every read.
  See docs/releases/1.8.md.

## 1.7.0 (preview, ROFL 1.7.0)

- A notebook's proof stops at a lemma of the JS model and names its line,
  instead of walking the scanner's tree under it.
- The kernel is ROFL 1.7.0: a large project is settled a few files at a time
  and an edit costs about the edit. See docs/releases/1.7.md.

## 1.6.0 (preview, ROFL 1.6.0)

- **ROFL: Open notebook from GitHub…** opens a notebook of any repository the
  editor's GitHub account can read, private ones too, without a clone; a link
  it cannot read says why (docs/workbench.md).
- Cells evaluate in a fork of the Rust engine's world, and a notebook runs
  only the rules its lines ask about.
- A notebook with `model: js` scans its code with oxc, Babel is gone; the
  browser workbench runs the same scanner compiled to wasm.
- The kernel is ROFL 1.6.0. See docs/releases/1.6.md.

## 1.5.1 (preview, ROFL 1.5.1)

- The rounds of one evaluation share its budget: a world whose adapter answer
  always asks one more question now stops at the budget (#127).
- The kernel is ROFL 1.5.1. See docs/releases/1.5.md.

## 1.5.0 (preview, ROFL 1.5.0)

- A notebook can hold a want: the rows of an adapter's book (`adapter`,
  `capability`, `arg`, `answers`, `component`, `query`) and the heads of wants
  are no longer given the notebook's `nb__` prefix, which refused a want before
  (#123).
- The `rofl` binary it carries keeps a world again after an edit as an overlay
  over its base and opens it reading only what it needs: on a 250-file
  vscode subset an edit costs about a second where it cost five or more
  (#92–#104).
- The command line is now the npm package `@grafema/rofl`
  (`npm i -g @grafema/rofl`); the release no longer carries `rofl-nb-<version>.tgz`.
  Uninstall the old one first: `npm uninstall -g rofl-nb`.
- The kernel is ROFL 1.5.0. See docs/releases/1.5.md.

## 1.4.0 (preview, ROFL 1.4.0)

- A sentence with `a/b` in it that the reader cannot read is reported once,
  as written, instead of twice cut at the slash (`scanners/gh_actions.py` no
  longer comes out as "scanners.py" and "gh_actions.py").
- A notebook over JS code reads the 1.4 model: a node's id is its place in
  the tree, and its line is its own fact, `ast_line(Id, Line)`, beside
  `ast_node(Id, Kind, File)`. A rule of your own that reads `ast_node` with
  four arguments must be rewritten.
- The `rofl` binary it carries keeps the world of `rofl ask`, `why`, `whynot`
  and `excise` on disk and takes an edited file by delta (`ROFL_CACHE_GB`
  caps it, default 50).
- The kernel is ROFL 1.4.0. See docs/releases/1.4.md.

## 1.3.2 (preview, ROFL 1.3.2)

- Full screen zooms and pans every picture: a graph no longer vanishes on the
  first wheel (its svg has no viewBox, and a 0×0 one was written onto it), a
  picture without a viewBox gets the one it was drawn with, zoom stays within
  1/50–50×, Fit puts back the drawn view, and the picture fills the panel's
  height. The same in the web workbench.

## 1.3.1 (preview, ROFL 1.3.1: the extension carries ROFL's version, published to the Marketplace by the release tag)

- A graph picture is drawn as a schema: a group is a frame that opens and
  shuts on a double click, a dragged box pushes the others aside, lines meet
  the nearest box in sight and merge as xN; notes, a line's contract, matrix,
  timeline and quadrant pictures. Sixty viewpoints ship as
  `rofl:visual/viewpoints.rofl.md`.
- A notebook with a clock or memory limit, or with `excise`, stays on the Rust
  engine; nothing falls back to TypeScript.
- `whynot` over more than one code file answers a table, a row per file and
  where each rule stopped in it; every `whynot` walks from what the question
  names.
- The kernel is ROFL 1.3.1. See docs/releases/1.3.md.

## 0.3.0 (preview, with ROFL 1.2.0)

- Every notebook evaluates on the Rust engine by default, not only the layered
  ones; a run cut short says which limit cut it and the setting that raises it.
- A cell's fence follows its kind and language, so an agent's notebook edit no
  longer leaves a cell read as prose; `rofl-nb edit F --cell N` writes one cell
  only if the file reads back as written.
- The kernel is ROFL 1.2.0. See docs/releases/1.2.md.

## 0.2.0 (preview, with ROFL 1.1.0)

- A `why` of a value reads first: the steps the value took, origin first,
  one line each, then the proof with its side conditions counted. The whole
  proof is `rofl-nb <file> --all`.
- The kernel is ROFL 1.1.0: aggregates, declared structures, demand cones,
  provenance written when asked, and path values (a string built from parts
  is a value with its parts). See docs/releases/1.1.md.
- Node ids are 64 bits; two files no longer share an id.
- Strings holding control characters read back as they were written.

## 0.1.0 (preview)

The first release.

- A `.rofl.md` file opens as a notebook. **Run All** answers every `?`,
  checks every `never`, and explains with `why` and `whynot`; `excise` asks
  what changes without one fact.
- A failing `never` is marked in the notebook and on the line of your code
  it names. Long answer lists fold; the status bar names each failing
  `never` and jumps to its cell.
- Notebooks over JavaScript and TypeScript: `model: js` and `code:` in the
  front matter. Unsaved code is read as it stands.
- **Translate**, **Refine** and **Revert** on a natural-language cell: the
  `claude` CLI writes the rules, and asks when it is unsure.
- **Stop** ends a run. A run stops at 120 seconds and answers what it found.
- A `.rofl` file, and a `.rofl.md` opened as text, get the language server:
  errors on their lines, hover, go to definition, references, the outline
  and completion.
- The tutorial: six levels, one new word each.
- Desktop only; trusted workspaces only; no telemetry.
