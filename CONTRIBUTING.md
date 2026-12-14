# Contributing to ROFL

Thank you for looking. ROFL is a small project with one maintainer, so the fastest way to help is a clear issue, or a
pull request small enough to read in one sitting.

## Before you start

- A bug, a question or an idea: open an issue (the templates ask only what we need).
- A change larger than a fix: open an issue first and say what it is for, so we can agree on the shape before you
  write it.
- What already exists and why is in [README.md](README.md) (*What is in the tree*), [docs/cli.md](docs/cli.md) (the
  engine, verb by verb), [guide/](guide/README.md) (the notebook) and `docs/` (design decisions).

## Build and test

You need Node 22 or newer and a Rust toolchain (stable).

```bash
npm ci
(cd rust && cargo build --profile fast)   # the engine; `--release` for any number you report
ROFL_PROFILE=fast npm test                # every world against its golden in facts/goldens.rofl
(cd rust && cargo clippy -p rofl --all-targets -- -D warnings)
```

`npm test -- --world W` (or `--file F`) checks only some worlds. A red names the relation that moved and by how
much. If your change is meant to move answers, `npm run bless` rewrites the golden and the diff shows what moved;
say in the pull request why it should.

## What a pull request needs

- **The answers hold.** `npm test` green, or the moved goldens explained.
- **Rust is the engine.** New engine work goes in `rust/`; `src/` (TypeScript) is the reference it is checked
  against. Timings are taken on the release build only.
- **Simple and small.** Prefer deleting to adding; a comment only where the code cannot say it.
- **What you learned goes in the ledger**, `facts/findings.rofl`, as a fact block (`npm run findings` renders it).
- **A rule changed is explained**: run `rofl explain` over the model before its first run (docs/cli.md, *Why a
  world is slow*).

Pull requests land by a merge train: once a maintainer labels one `queue`, CI stacks it on `main` with the others,
makes the generated files and goldens again, and squashes it in. You do not need to rebase onto every new `main`.

## Licence

By contributing you agree that your work is released under the [MIT licence](LICENSE) of this repository.
