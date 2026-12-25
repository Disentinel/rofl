# ROFL

**ROFL is a database for your mental model.** A toolchain to externalize it, query it, explain it and keep it up to
date with reality.

You write what you know as facts and rules. ROFL derives what follows, and every answer comes with its proof: `why`
it holds, `whynot` when it does not, what breaks if a fact goes (`excise`), and an honest "unknown, and why" where
the data stops. The first libraries are models of JavaScript, TypeScript and Rust code; the same engine runs models of a
CI, a business process or a game.

**The engine is for agents** (`rofl ask` and its verbs, `--json`, worlds kept between questions). **The notebook is
for people**: rules written almost as sentences, answers with their explanation, and pictures drawn from what the
model concludes.

**Nothing to install:** [disentinel.github.io/rofl](https://disentinel.github.io/rofl/) has the demos, the
[interactive course](https://disentinel.github.io/rofl/course/) and the
[workbench](https://disentinel.github.io/rofl/workbench/), which runs a notebook in the browser (drop a `.rofl.md`
on it, or link one: `?gh=owner/repo/path@ref`).

## In one minute

```
imports(app, auth). imports(auth, db). imports(app, ui).
reaches(A, B) :- imports(A, B).
reaches(A, C) :- reaches(A, B), imports(B, C).
```

```
$ rofl ask 'reaches(app, X)' deps.rofl
X = auth
X = db
X = ui

$ rofl why 'reaches(app, db)' deps.rofl
reaches[main](app,db)  <= r1da90db0 @tick 0
  reaches[main](app,auth)  <= r21ad717d @tick 0
    imports[main](app,auth) [axiom]
  imports[main](auth,db) [axiom]

$ rofl whynot 'reaches(ui, db)' deps.rofl
whynot reaches[main](ui,db):
  rule r21ad717d: reaches[main](?A,?B)@now :- imports[main](?A,?B)@now
    failed premise: imports[main](ui,db)
      no rule concludes 'imports' and no matching base fact exists
  (every failure: --all)
```

The same over real code, with the JS model the package carries:

```
rofl scan src --out code.rofl
rofl why 'flows[code]("api/server.js", "api/users.js")' @js code.rofl
rofl ask 'callers[code]("load", Site, Caller)' @js code.rofl          # every call of load, at File:Line
```

And the places where the program loses data or stands still while the compiler is silent (what each check means and how
often it is right: [docs/cli.md](docs/cli.md#checks-of-code-js_checks-rust_checks); bugs it found in other people's
projects: [models/process/reports/cases](models/process/reports/cases)):

```
rofl ask 'check[check](What, At, With)' @js_checks code.rofl          # @rust_checks after `rofl scan src --out code.rofl @rust`
```

## Install

```
npm install -g @grafema/rofl      # Node 22 or later
```

It brings `rofl` (the engine, native, one package per platform), `rofl-nb` (the notebook), `rofl-lsp` (a language
server) and `import { Rofl } from '@grafema/rofl'` (the reference engine as a library). The VS Code extension opens
any `.rofl.md` as a notebook. The npm package `rofl` is someone else's; this one is `@grafema/rofl`.

## Read next

- [guide/WHAT.md](guide/WHAT.md): what ROFL answers, on one small example; [guide/QUICKSTART.md](guide/QUICKSTART.md):
  the tutorial, a notebook of your own, one over your code. The whole guide:
  [disentinel.github.io/rofl/guide](https://disentinel.github.io/rofl/guide/) (also in Russian).
- [guide/AGENTS.md](guide/AGENTS.md): ROFL for an agent in another project, and the lines for its `CLAUDE.md`.
- [docs/cli.md](docs/cli.md): the engine's manual, every verb, flag and exit code, kept worlds, `rofl serve`, a
  corpus larger than memory, several machines on one world.
- [docs/language.md](docs/language.md): the grammar, the kernel's vocabulary and its own programs.
- [docs/README.md](docs/README.md): the design decisions, by what they bind.
- [docs/releases/2.1.md](docs/releases/2.1.md): what the current version changed; [docs/releases/](docs/releases/) the ones before.

## Status

The engine is **mesh**, written in Rust on Timely: a world runs on several threads, on several machines that find
each other, and spills to disk when it does not fit in memory. It replaced the evaluator of 1.x in 2.0;
[docs/releases/2.0.md](docs/releases/2.0.md) says how. The
TypeScript engine in `src/` is the reference every answer is checked against, up to a bounded scale.

The goal and its numbers are in [CLAUDE.md](CLAUDE.md), *The goal*: a model of an 11 100-file codebase answered with
proof, a repeated question in about a second, an edit of one file costing in proportion to the edit. Every finding
on the way is in the ledger, `facts/findings.rofl` (`npm run findings`); the open work in `facts/worklist.rofl`.

## What is in the tree

| where | what it is |
|---|---|
| `rust/` | the engine: one binary, `rofl` (`ask`, `why`, `whynot`, `excise`, `load`, `serve`, `explain`, `render`, `nb`; the npm wrapper adds `rofl scan`), its sources in `rust/rofl/src/` (`mesh/` the evaluator, `md/` the notebook reader) |
| `src/` | the reference engine in TypeScript: parser, store, evaluator, REPL, the library's API; no runtime dependencies |
| `boot.rofl` `policy.rofl` `safety.rofl` `shrug.rofl` | the semantics as data: what a rule is, the audits, the kernel's own two programs, the closed vocabulary of an unknown answer |
| `domains/` | the libraries a world reads as `@NAME`, laid out by field: `cs/software/code/js/` the JS model (`@js`, with its scanner), `cs/software/code/rust/`, `cs/software/code/graph/`, `cs/net/`, `cs/hci/visual/` the picture vocabularies, `cs/hci/ux/` the UX model (`@ux`), `eng/control/` the controller (`@control`), `econ/mgmt/` |
| `rules/` | the inquiry kernel and decision packs, and the models of this repository itself (ledger, layering, costs) |
| `models/` | models of the engine (`engine/`), the product (`product/`) and the process around it (`process/`: CI, the merge train, the project's intents) |
| `notebook/` `vscode/` `lsp/` | the notebook (`rofl-nb`), the VS Code extension, the language server |
| `workbench/` `playground/` `atlas/` `site/` | the browser: a notebook in any page, the JS playground, this tree as a map, the site |
| `examples/` | every world `npm test` checks (`examples/checks/` the engine's proof worlds), the course, the tutorial, the pictures |
| `facts/` | the ledger (`findings.rofl`), the worklist, the goldens every world is checked against, the commands |
| `scanners/` `scripts/` | what turns code, CI and the tree into facts, and the harnesses (`goldens.ts` is `npm test`) |
| `guide/` `docs/` | the book for people, the design decisions and the engine's manual |
| `runtime/` | the report renderer and the agent loop of the inquiry kernel |

## Develop

```
npm ci
(cd rust && cargo build --profile fast)
ROFL_PROFILE=fast npm test        # every world against facts/goldens.rofl
```

[CONTRIBUTING.md](CONTRIBUTING.md) says what a pull request needs; [CLAUDE.md](CLAUDE.md) is the full working
agreement, every command and gate, written for the agents that do most of the work here.

## Licence

[MIT](LICENSE). Security reports: [SECURITY.md](SECURITY.md). Conduct: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
