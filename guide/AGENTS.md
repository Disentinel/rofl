# For an agent

## Paste this into the project's CLAUDE.md or AGENTS.md

An agent told only that rofl is installed greps and never asks it (measured: 1 of 6 tasks, 2026-12-19): the
project's own CLAUDE.md is the one thing it reads before its first search. `rofl scan` prints these lines with its
output file filled in; paste them there.

    ## Code questions: ask rofl before grep
    Where an error is caught, where a value goes, who calls: grep can't follow a promise, an alias or a value through
    calls. `rofl ask` can, from a model of this code (name no file; ~1 s after the first), each row at File:Line with
    its line. A call over several lines is said `whole`, with what it stands
    `under` in its function (`if`, `case`, a callback, `try` and what its `catch` does): do not open the file for that.
    `callers` and `uses` close with `text:`, git grep of the whole repository for that name less the rows: every
    other line that writes it (imports, strings, docs, files not scanned). So send no grep of the name, with it or after it. An edited file is taken in by itself.
    - a throw in f, each `try` that catches it with what its `catch` does / what it gets out of: rofl ask 'throw_caught[error]("f", Throw, Try)' / 'throw_out[error]("f", Throw, Out)'; the catch itself and whether it throws on: 'caught_by[error]("f", Throw, Catch, Then)'
    - if f began to throw, who would catch it, call by call: rofl ask 'would_catch[error]("f", Call, Catch, Then)'
    - what each call hands f: rofl ask 'passes[field]("f", Param, Call, Value)'; a request sends: 'sends[field]("fetch", Call, Path, Value)'
    - where a field is set: rofl ask 'writes_field[field]("x", Value, Site)'; where a setting goes: 'config_use[taint]("STORAGE_PATH", Read, Use)'
    - what f does outside: rofl ask 'effect_why[effect]("f", Site, Says, What)'; who reaches the network: 'effect_of[effect](F, net_request)'; always, only under a condition, or only in a `catch`: 'effect_under_at[effect]("f", Site, When, E)'
    - who calls f (or "setTimeout", "IFoo.f"): rofl ask 'callers[code]("f", Site, Caller)'; `uses` also `retry(f)`, `{ f }`;
      `callers_unsure` the calls no object came to, by the type alone
    - everybody above f, all the way up, one question and not a level at a time: rofl ask 'callers_all[code]("f", Fn, How, Site, Caller)',
      a tree by place; where it says CUT, go on from a function by its place: 'callers_all[code](at("src/a.ts", 12), Fn, How, Site, Caller)'
    - what f calls 'callees[code]("f", Site, Callee)'; where it is 'defined[code]("f", D)'; a misspelt name gets the nearest
    - dead code: rofl ask 'unused_export[code](Name, File, At, How)', each with the lines that still write the name
    - anything else: a rule of your own, `rofl ask 'mine(X)' mine.rofl` (`rofl --help`, the glossary of @js).

## Paste this into a Rust project's CLAUDE.md or AGENTS.md

`rofl scan DIR --out .rofl/code.rofl @rust` prints them too.

    ## Code questions: ask rofl before grep
    `rofl ask` answers from a model of this code (name no file; ~1 s after the first), each row at File:Line with its
    line. A call over several lines is said `whole`, with what it stands
    `under` in its function (`if`, `case`, a callback, `try` and what its `catch` does): do not open the file for that.
    Same-named functions are told apart by the receiver's type and the path: a row says which one it runs.
    `callers` and `uses` close with `text:`, git grep of the whole repository for that name less the rows: every other
    line that writes it (imports, strings, docs, tests not scanned). So send no grep of the name, with it or after it. An edited file is taken in by itself.
    - who calls f: rofl ask 'callers[rust]("f", Site, Caller)'; one of several: "Type::f" or "module::f";
      `uses` also `map(f)`; `callers_unsure` the calls whose receiver's type is not known
    - what f calls: rofl ask 'callees[rust]("f", Site, Callee)'; where f or a type is, with its text: 'defined[rust]("f", D)'
    - anything else: a rule of your own, `rofl ask 'mine(X)' mine.rofl` (`rofl --help`)

## The engine: which model, what it costs

`rofl --help` says this in short, and `rofl VERB --help` each verb's flags. Three models read code:

| model | scan | ask | knows | scan, first ask, every ask after (2 GB, 2 cores) |
|---|---|---|---|---|
| `@cs/software/code/graph` | `rofl scan DIR --out code.rofl @cs/software/code/graph --lang typescript` | `call_named[graph](From, To, How, Line)` | 22 languages by tree-sitter: symbols, calls, imports, inheritance | 23 files: 0.1 s, 1.2 s and 0.4 GB, 0.2 s; 160 files: 0.6 s, 11 s and 1.9 GB, 0.1 s |
| `@js` | `rofl scan DIR --out code.rofl` | `defined[code]("f", D)`, `callers[code]("f", Site, Caller)`, `callees[code]("f", Site, Callee)`, `effect_of[effect](F, disk_write)` | JS/TS: values, flows, effects, what throws | 23 files: 0.3 s, 4.3 s and 1.6 GB, 0.2 s; 99 files: 1 s, 8.6 s and 2.0 GB, 0.1 s |
| `@rust` | `rofl scan DIR --out code.rofl @rust` | `callers[rust]("f", Site, Caller)`, `callees[rust]`, `uses[rust]`, `defined[rust]("f", D)` | Rust: types, generics by instance, macros, errors | not measured in 2 GB; 878 files on 4 cores: 17 s and 4.4 GB the first ask |

(Measured 2026-12-23 on vscode src/vs/base in a 2 GB cgroup; neither model holds all 522 files of base there.)
A call graph is the first; what a call does outside (a process, a file written, a socket) is the second. Without
`--lang` the graph's scan reads every language under DIR (shell, CSS, ...). By name
both place their answers at File:Line with the text: `callers[graph]("f", Call, Caller)`, `callees[graph]`,
`defined[graph]("Type.f", D)` as `callers[code]`; `call_named` gives names that carry the file (`node/ps.ts:listProcesses`)
and the call's `Line`. A graph edge placed `by_name` is a guess: `guess[graph](Name, Call, F, N)` says of how many.

**An answer of `@js` is already at its place: do not grep for it.** Each node of a row is said as
`File:Line` and the text of that line; its id is in `--json`, with the same in `places` (`{"file", "line", "text"}` by node):

    $ rofl ask 'callers[code]("mutateElement", Site, Caller)' @js code.rofl
    Site: packages/excalidraw/actions/actionBoundText.tsx:228  app.scene.mutateElement(textElement, {
      Caller: packages/excalidraw/actions/actionBoundText.tsx:220  export const bindTextToContainer = (

`callers` and `callees` take a function by its name (every function so named: a free function and a method alike);
the site is the call, the caller the function the call stands in (a file's program for a call at its top level).
A global or a library's member is asked the same way: `callers[code]("fetch", Site, Caller)`, `"setTimeout"`,
`"requestAnimationFrame"`, `"setItem"` or `"localStorage.setItem"`; `callees` names such a call by that name
(`Callee = "fetch"`).

**A definition comes with its text: do not open the file for it.** `defined[code]("f", D)` is each function, method,
class, interface or type named f, said by its lines: whole up to 30 lines, else its signature and how many lines
follow (`--json`: `places` has `"line"`, `"end"` and the lines in `"text"`):

    $ rofl ask 'defined[code]("getCommonBounds", D)' @js code.rofl
    D = n9e1…_nni5ep8dpnvsf
      D: packages/element/src/bounds.ts:1324-1348
        export const getCommonBounds = (
          elements: ElementsMapOrArray,
        ...
**A function found by what it does: ask before you grep.** Put the question in words into
`does[search]`: each function's bag is its name, its parameters and locals, the names it calls and the members it
reaches, its types, strings and operators, cut into words (`hashFontFamily` is hash, font, family), and the best ten
come with their text, in about half a second.

    $ rofl ask 'does[search]("hash string", Rank, F)' @js code.rofl
    Rank = 1, F = n4d81…_78rk0de5an9ma
      F: packages/element/src/sceneElements.ts:38-45
        export const hashString = (s: string): number => {
        ...

Words match regardless of case and with an ending (`hashed` meets `hash`); an operator is a word (`"<< charCodeAt"`).
`word_in[search](Q, Word, F, From)` says which words each answer holds and as what (name, local, use, type, text, op).
Comments are not words yet. A tie too wide at the tenth place is left out: ask with more words.

`effect_of[effect](F, E)` names each function that does E itself (`direct_effect[effect]`) or through its calls
(`transitive_effect[effect]`), at its declaration (E a word
of domains/cs/software/code/graph/effects/vocabulary.rofl: `disk_write` for a file and `localStorage` alike, `net_request`,
`proc_spawn`, ...). A function that runs what it is handed (`promiseTry(fn)`, `executeAction(action)` running
`action.perform()`) does not take on the effects of all it is ever handed: the call that hands it a function does
that function's effects;
`call_effect[effect](C, E)` the call that does it. Read the code at the place given only when the line is not enough.

**After a change, or in a review, ask the checks**: `rofl ask 'check[check](What, At, With)' @js_checks code.rofl` (`@rust_checks`
for Rust) names the places where data is lost or work stands still and no compiler says so. Open each place before you
report it: about a third are real; `aside[check](What, At, With, Why)` holds what is most often harmless. No row proves nothing
(docs/cli.md, *Checks of code*).

**When no relation answers the task, write the rule.** The words of `@js` are in short chunks by task, so read the
index and the one chunk the task needs: domains/cs/software/code/js/glossary/README.md (names, calls, outside calls
such as `fetch` and timers, values and request fields, field writes, imports and exports, throws and catches,
effects). Each chunk has rules checked on a real repository to copy and change. Put yours in a file beside the scan
and ask it with the world: `rofl ask 'mine(X)' @js mine.rofl code.rofl`; the first ask of a new rule file costs
about as much as a fresh question on that world (25 s on 549 files), every next one is read from the kept world.

Which functions reach an effect through their calls, in the graph (G is `domains/cs/software/code/graph` of the
package, `$(npm root -g)/@grafema/rofl/domains/cs/software/code/graph`):

    rofl ask 'effect_named[effect](Fn, proc_spawn)' @cs/software/code/graph G/effects.rofl G/effects/typescript.rofl code.rofl

Dead exports and where a throw ends are words of `@js` too, each row at its File:Line:

    rofl ask 'unused_export[code](Name, "src/utils.ts", At, How)' @js code.rofl
    rofl ask 'throw_caught[error]("parseFile", Throw, Try)' @js code.rofl
    rofl ask 'throw_out[error]("parseFile", Throw, Out)' @js code.rofl

`unused_export` is an export no file of the corpus imports, by name, as the default, or through a barrel
(`export *`, `export { a as b } from`); `How` is `unused` (nobody can) or `public` (a package's entry, its
`exports`/`main`, offers it to the outside, and nothing inside uses it) or `read_whole` (nobody names it, but some code
reads the whole module, `ns[k]` or `require`, and may take it: `read_whole[code]("src/utils.ts", Site)` is that code) or `by_path` (a framework
reads the file by where it stands: a route, a page, a tool's config) or `at_home` (only its own file uses it). `throw_caught` names the try that catches each `throw` written in the
function, in its own body or around a call of it at any depth (an awaited async one too); `throw_out` the function it
gets out of with no try above: an exported one, a callback the event loop runs, or one nothing calls. A `reject(e)`
in the executor of a `new Promise` that f makes (or a throw there) is one of f's throws: it is followed through what
returns the promise, `await`, `.then`, and caught by a try around the `await`, by `.catch(h)` or `.then(f, h)`; a
promise dropped on the floor lets it out. A function handed to a call the model does not see into is claimed
neither way.

- **Forecast by facts.** 2 GB holds about 900 000 scanned facts for the graph and about 450 000 for `@js` (the scan
  prints its count). First leave out what no question is about: `--skip '*.test.ts'` (tests were 74 % of hono's
  facts), `--skip '**/gen'`; a world file says `skip(NAME, GLOB)`. Over that, scan a part: one directory, or `--lang`. Scan each part with a PREFIX naming it
  (`rofl scan src/a a/ --out a.rofl @cs/software/code/graph`) so that the names of two parts never meet.
- **A slice does not see the calls into another.** Asked alone, each part of vscode's base missed the calls that cross
  into the rest (2344 of 12 375 in all). Scan the other parts with `--outline` (declarations without the bodies of functions, a
  third of the facts) and ask the slice with them: `rofl ask L @cs/software/code/graph a.rofl b.outline.rofl`; then 56 were missed, all
  `by_name` guesses.
- **Limits are kept.** The engine takes the lowest of the machine's memory, the container's and the shell's
  (`ulimit -d`; under `-v` the files it spills to count too), and as many workers as the cores it may use (`taskset`, a
  cgroup; `ROFL_JOBS=N` for fewer), and says on stderr which it took.

- **Memory follows the facts, not the files.** The scan says how many facts it wrote; files differ tenfold.
  Ask first over one directory, then grow. A world that does not fit stops with exit 5, says why on stderr,
  and prints `narrow:` with the directories that hold most of its facts where it can.
- **The second question is cheap.** The first question over a set of files evaluates the rules it reaches and
  keeps the world under `~/.cache/rofl/worlds`; any other question over the same files is answered from it in
  about a second (`answered from the kept world` on stderr). Opening it costs about three times its size on disk.
  An edited file is taken by delta. The world stays live in memory for 10 minutes after the last question; on a
  small machine `rofl down` gives the memory back at once.
- **Keep conclusions, not the world.** `rofl ask L FILES --out V.rofl` writes the rows as a volume of facts instead
  of printing them; a world file with `loads("vols/")` loads a folder of such volumes, whatever their names, so the next session asks
  over the conclusions alone, without the code facts they came from.
- **A request and a state change, by field.** `rofl ask 'sends[field]("fetch", C, Path, V)' @js code.rofl` gives,
  for every call written `fetch` (or any name: `post`, `mutateElement`), each field of the objects it is handed and
  the expression that fills it: `method`, `headers.Content-Type`, `body.title` where the body is a FormData filled by
  `append` or `JSON.stringify({...})`; beside the expression, each literal it may be and where its value is made
  (`body: payload.buffer` also names the line `const payload = await compressData(...)`).
  `rofl ask 'passes[field]("at", "index", C, V)' @js code.rofl` gives what each call of `at` hands its parameter
  `index`: each literal it may be, else the argument and where its value is made, each at File:Line. `rofl ask 'writes_field[field]("isDeleted", true, S)' @js code.rofl` gives each
  place the field is written with that value, `o.k = v` or `{ k: v }`, the value followed through variables; leave
  the value open (`V`) to see every value it is written with. Both read the objects through the value flow, so an
  options object built elsewhere and passed by name is read the same.
- **A join is a rule.** `rofl ask` takes one literal. Write `edge(F, C, G) :- nearest_fn[code](F, C),
  runs[code](C, G).` in a file of the world and ask `edge(F, C, G)`: caller, call site, callee. A rule's nodes are
  placed as the model's are.
- **Name your own relations apart from the model's.** A rule of yours named like a relation the library declares a
  `function` (`callee_of` in `@js`) is refused, and only after the world is evaluated.
- **Ask several questions in one run** with `rofl load --ask L --ask L2 ...`: one evaluation, the answers in order.
- **A result for a script** is `--json` (`rows` with node ids, `places` with File:Line and text) or `--sarif`.
- **Exit codes** are the whole verdict: 0 whole, 2 a file refused, 3 the world, 4 the question, 5 partial (the
  rows open with `[partial answer: ...]` and close with why), 70 a defect.

## The notebook

Claude Code does not know `rofl-nb` exists. Paste this into the project's
`CLAUDE.md`:

    This project keeps checked invariants as ROFL notebooks (*.rofl.md). Run `rofl-nb --help` once.
    After editing a notebook or the code it names, run `rofl-nb <file.rofl.md>` (`--json` to parse).
    Exit 1: a `never` fails, fix the code or the rule. Exit 2: something was not read, see the errors.
    Exit 3: it holds only as far as the model sees; read the rows listed as out of sight.

## Commands

    rofl-nb <file.rofl.md> [--json] [--cell N]   what every cell says
    rofl-nb <file.rofl.md> --all                 nothing abridged: every answer, not the first 12 (JSON: 50),
                                                 every proof whole, every failure a whynot met
    rofl-nb <file.rofl.md> --timing              the time of each phase, on stderr
    rofl-nb <file.rofl.md> --format F            a `draw` in the form F: mermaid, dot, argdown, vega-lite, ... (DRAWING.md)
    rofl-nb edit <file.rofl.md> --cell N         the new text of cell N from stdin (`--lang L` for a new cell); the only
                                                 safe way for a program to change a notebook: it writes the file only
                                                 if it reads back as written
    rofl-nb translate <file.rofl.md>             a model writes a rofl cell under each natural cell (rofl-nb models)
    rofl-nb vocab [<file.rofl.md>] [word]        the sentences a cell can use; with a file, its own too
    rofl-nb --help env                           the environment variables:

<!-- BEGIN run examples/start: rofl-nb --help env -->
```
$ rofl-nb --help env
ROFL_NB_LIMIT=120        seconds a run evaluates before it stops and answers what it found (exit 3)
ROFL_NB_MEMORY=<GB>      gigabytes of heap likewise; by default most of what Node allows
ROFL_NB_DAEMON=0         run in this process; by default runs go to a kept kernel, started on first use
                         (the model loads once, 10 to 20 s; later runs take seconds)
ROFL_NB_TIMEOUT=<s>      how long to wait for the kept kernel; by default ROFL_NB_LIMIT + 180
ROFL_NB_IDLE=900         seconds the kept kernel waits for a run before it exits
                         (the evaluated world stays on disk, ~/.cache/rofl/worlds, ROFL_CACHE_GB)
ROFL_NB_MODEL_CMD=<sh>   a command that reads the prompt on stdin and prints the answer (the harness named command)
ROFL_NB_<NAME>=<path>    the binary of that harness, e.g. ROFL_NB_CLAUDE=/opt/claude
ROFL_NB_ALLOW_TOOLS=1    run a harness that cannot be run without tools (codex, copilot, hermes)
ROFL_NB_MODEL_TIMEOUT=180  seconds translate waits for the model
ROFL_NB_READ_ROUNDS=6    rounds the model may read the workspace's files before it writes; ROFL_NB_READ_BUDGET=200000 bytes in all
ROFL_NB_UNTRACKED_COMMAND=<sh>  prints the files your version control tracks, for untracked_by(command) in .rofl/read.rofl
```
<!-- END run -->

## Where the world lives

`rofl-nb`, `rofl ask` and `rofl why` keep the world they evaluated in one place, `~/.cache/rofl/worlds`
(`$XDG_CACHE_HOME/rofl/worlds`), at most `ROFL_CACHE_GB` gigabytes (50) together. A notebook's world is kept
under the notebook's path: a new process, a kernel that went idle or was stopped by its clock, or
`ROFL_NB_DAEMON=0` takes it on from there, the rules running only for what the edit changed (`--json`:
`ms.model` is `edited`). `rofl ask` over the same files answers from its kept world without evaluating.

## Exit codes

0 every `never` holds · 1 a `never` fails · 2 something was not read ·
3 holds, some only as far as the model sees, or the run hit its time or
memory limit.

## `--json`

One object. `status` is `ok`, `fails`, `unread` or `blind` (exit 0, 1, 2,
3). `errors` lists what was not read; `unresolved`, when present, the
imports the model could not follow. `cells[]` has `index`, `kind` (`rofl`,
`datalog`, `natural`, `prose`), `line`, `errors` and `lines[]`. Each line
has `kind` (`answers`, `never`, `why`, `whynot`, `unsure`, `extends`,
`excise`), `text`, `verdict` (`answers`, `holds`, `fails`, `blind`,
`explained`, `unasked`), `total`, and `answers[]` of
`{ sentence, literal, at }`, where `at` is where in the code.

## Drawing

Asked for a picture, read `@viewpoints`: sixty
viewpoints, each with the question it answers, what its boxes, lines and
frames mean, and its layout. Pick one by the question (`? V answers Q`,
`? V is recognised by the words W`), then write the rules that map the
notebook's own sentences onto `@graph` and end the cell
with `draw graph`. The words, the layouts and the steps are in
[docs/schemas.md](../docs/schemas.md); every kind of picture is in
[DRAWING.md](DRAWING.md).

## Beyond a notebook

A question about code from the command line, with no notebook, is
`rofl ask`, `rofl why` and `rofl whynot` ([ASKING.md](ASKING.md)). Every verb,
the worlds it keeps, its exit codes and the `rofl serve` protocol are in
[docs/cli.md](../docs/cli.md). A world is evaluated on one heap: before
pointing it at thousands of files, read *A corpus larger than one heap* there.
