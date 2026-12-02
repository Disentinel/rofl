# The `rofl` binary

One native binary, `rust/target/release/rofl` (built by `cargo build --release` in
`rust/`, shipped with every release). A world is the files named after the
flags, `boot.rofl` first.

**Install** with no checkout and no Rust: `npm i -g @grafema/rofl` (or
`npx @grafema/rofl ask ...`). Its `rofl` runs the binary of the package
`@grafema/rofl-<os>-<cpu>` npm installed for this machine (`npm/rofl.ts`):
the same arguments, streams, directory, environment and exit, so a world
it keeps is the one the bare binary keeps (`docs/npm.md`). Exit 127:
no engine of this package's version is installed for this platform, said on
stderr with the package to install.

```sh
rofl ask    'reaches(a, X)'      boot.rofl world.rofl    # the rows, one per line
rofl why    'reaches(a, c)'      boot.rofl world.rofl    # what proves it
rofl why --all 'total(a, 7)'     boot.rofl world.rofl    # every member of every cell
rofl whynot 'reaches(c, a)'      boot.rofl world.rofl    # what stops it: the nearest failure; --depth N --nodes N bound the walk
rofl whynot --all 'reaches(c, a)' boot.rofl world.rofl   # every failure the walk met
rofl excise 'calls(a, b)'        boot.rofl world.rofl    # what taking the base fact out changes: - gone, + new
rofl load                        boot.rofl world.rofl    # the whole state
rofl serve [FILE...]                                     # one JSON request a line, one answer a line; the files are session 1
rofl render --out DIR            world.rofl ...          # the sentence form
rofl render --out DIR            world.rofl.md           # back into rules: DIR/world.rofl, DIR/world.phrases.rofl, the report on stdout
rofl nb [--cell N] [--all]       notebook.rofl.md        # run a notebook, printed as `npm run nb` prints it
rofl adapter mcp COMMAND... | URL [KEY...]               # the adapter book of an MCP server, over stdio or HTTP (docs/intents.md, phase 5)
rofl adapter openapi SPEC [KEY...]                       # the adapter book of an OpenAPI document, JSON or YAML, a file or URL (scenario 6)
                                                         # a KEY is HOW[:NAME]=ENV: bearer, basic, header:NAME, query:NAME, client_credentials:TOKEN_URL; or login:ISSUER
rofl adapter login ISSUER [CLIENT_ID]                    # a person signs in at a browser (OAuth 2.1, PKCE); a book's login key sends that token
```

A question verb is `rofl load` with that one question, so every flag of
`rofl load` applies to it (`--ticks`, `--budget`, `--space`, `--strata`,
`--retract`, `--below`, `--kept`). `rofl load --ask L --why L --whynot L --excise F`
asks several in one run, the answers in that order with an empty line after
each.

**A whynot prints the nearest failure.** The walk goes down every rule that could
conclude the literal and every candidate it follows, as far as `--depth` and
`--nodes` let it; it prints one chain of it: at each literal the rule, and at
each rule the failed premise, that leave the fewest premises unmet (those after
the one it failed at, and one at the chain's end: a premise nothing supports, a
negation blocked, a builtin false; a chain the bounds cut is farther than any
that ends), the first of equal ones, with the `followed 16 of N` lines of the
rules it keeps. `  (every failure: --all)` closes it when it left something
out. `rofl whynot --all`, `rofl load --whynot-all L` and the protocol's
`"all": true` print the whole walk; `explain_request(whynot, L)` stores the
whole walk, and a notebook prints it under `--all`.

**Below a cut, a whynot walks the file, thawed.** A world that cut a book
(`cut[fixpointplan](Book)`, *Lemma stages*) holds the lemmas of its lower stage
and not what they were proved from, so a walk of that stage's rules over it
would name as failed a premise that held. Where the walk reaches a literal the
lower stage concludes, the literal names its file by a node: the file's text is
read again, its lower stage evaluated in a fork over the core alone, and the
walk goes on there, the same text as in a world with nothing cut
(`Eval::explain_thawed`, `cargo test -p rofl --test kept an_absence`). The
sources are read when the first walk goes below the cut, and not before. A
literal there that names no one file is said, not walked: `... is proved in a
file from [Book], which this world cut; it names no one file: ask it of a node
of a file`; so is one whose world was not given the files' text and whose
rules read a cut book; one whose rules read only what the world kept is
walked where it stands. `rofl serve` thaws from what its `load` ops gave; a
notebook's kernel is given no text. TypeScript evaluates the world whole and cuts nothing.

**An open whynot over a corpus is a table of files.** Asked of a world read
from units (*A corpus larger than one heap*) with a variable in the question,
a literal that holds answers `L holds: N answers in F of G files`, then the
files that hold most with their counts and the first that hold none
(twelve of each), read off the units, nothing walked. A file is named by its
node prefix (`n` and 16 hex digits), an answer is of the file its first node
names. **A row opens with `--in NODE`** (a node of the file, or its prefix):
`rofl whynot 'dead(F, E)' --in n0123456789abcdef ...` walks the question in
that file alone, the candidates of the other files not followed, thawing it
where the walk goes below the cut, and closes with `K answers in this file`;
`--json` gives `{"ok", "file", "found", "stops", "text"}`. `--in` works over a
world evaluated whole as well.

What it costs: a question asked again opens of the kept world only what its
walk reads (*What a question reads of a kept world*, below); the table takes
what the ask it counts takes. A bare name is read in `[main]` by `whynot`
and in any book by `ask`: write the book, `calls[code](A, B)`.

**The text is the reference's.** `why`, `whynot` and `excise` print what
`src/api.ts` prints; `ask` prints what the REPL's `?` prints with the
sentences off: `V = x, W = y` a row, sorted, `(empty)` for none, `? row  line`
a shrug, and when the rows may be short of an answer a first line
`[partial answer: ...]` and a last `[partial: why]` (*A partial answer reads as one*, below).

**An answer names the place of each node.** A value of a row that the world's
plan places (`site[fixpointplan](at, tree)`: `at[tree](N, File, Line)` in the JS
and Rust models, the one a lemma is placed by) is said under its row, the id
kept for the next question:

```
S = n2bf233effbb62ea7_do3ljrh2m5umf, F = fs_mutation
  S: vs/base/node/pfs.ts:412  return promisify(fs.utimes)(path, atime, mtime);
```

The line's text is read from the file as named, else from the path a file of
facts says its scan read (`-- reads: PATH`, which `rofl scan` writes at its head);
where neither is found the place is `File:Line` alone. `--json` and `rofl serve`
carry the same as `"places": {"n…": {"file", "line", "text"}}` beside the rows,
which keep the ids. It costs one index probe for each distinct value and the read
of each source named; where the world cut the book its site reads (the JS model cuts
`[ast_oxc]`, and keeps no `at[tree]` that nothing above reads), the files of the
answer's nodes are thawed together with only the rules the site stands on, each
reading of its file's kept text only the lines that name a node asked
(`Eval::sites_of`): at 1000 vscode files, an ask from the kept world of 24 rows in 24
files takes 0.28 s with its places against 0.17 s without, one of 4 737 rows in 445
files 1.3 s (release build, the median of three). **`ask` takes one literal**: a join (`a(X), b(X)`) is refused
with what to do instead, a rule in a file of the world (`q(X) :- a(X), b(X).`)
asked as `q(X)`.

**`undefined`** in an answer of the JS model is the JS value, the atom
`undefined` (the string `"undefined"` is another): the global of that name,
`void`, a `let` or `var` with no initialiser where it is read, a parameter a call
leaves out, a call of a function that may end without a value, a get that may
find no entry (domains/cs/software/code/lang/js/rules/js-dataflow.rofl, section 1). A value of
`side_effect_value` that is `undefined` is that: the argument may be undefined at the site.
`npm run whycheck` holds every one of them to the TypeScript engine byte for
byte over every world `npm test` loads, refusals included.

**`--json`** prints each answer as one line in the shape `rofl serve` answers:
`{"ok":true,"vars","rows","keys","shrugs","places","partial"}` for an ask,
`{"ok":true,"text"}` for a why, `{"ok":true,"holds","text"}` for a whynot,
`{"ok":true,"removed","added"}` for an excise, `{"ok":false,"error"}` for a
refused question. With no question it prints `{"ok":true,"state","partial"}`.
A run that ends before answering prints `{"ok":false,"error","exit"}`.

**A `.rofl.md` file** is a world written as executable Markdown: wherever a file is named, the
binary reads it into rules natively, after the worlds its `reads:` names, as `scripts/read.ts` does
(`npm run mdcheck` holds the two to the byte). Its vocabulary comes from the tree: the nearest directory
above the file holding `boot.rofl` and `facts/phrases.rofl`, else the tree the command came with (below). A plain `.md`
is a document and is refused (exit 2).

**`rofl nb`** runs a notebook the way `npm run nb -- FILE` does and prints the same text and exit code
(0 ok, 1 a never fails, 2 not everything was read, 3 blind or cut), with `--cell N` and `--all`. `draw`, a
notebook over code (`code:`, `model: js`) and `--json` are not native yet: it says so on stderr and exits 2.
`npm run nbcheck` holds it to the TypeScript kernel byte for byte over every notebook in its slice.
`npm run nb` evaluates only the cone of what a notebook's lines ask (docs/demand-cones.md); it has no setting.
`rofl ask`, `rofl why` and `rofl whynot` do the same: the world asks the relations
their question names (`asks(R)`), so only the rules those reach run; asked later
about a relation outside what its kept world asked, that world grows its cone by
delta; a world that dropped what is below a plan's cut (`cut[fixpointplan]`) proves
the lemmas the grown cone needs again from its files, by their lower stage alone,
and takes them in with the asks, said on stderr. `rofl excise`, `--state`, `--ticks`, `--retract` and `--explain` keep every
rule, and so does `rofl load`, whose answers whycheck holds to the reference. At
700 vscode files with the JS model: 49 s and 2.1 GB against 104 s and 3.4 GB.
A world is kept only when the memory the process may still use holds about three
times its volume (indexing it for a delta and writing it); otherwise it is
answered and not kept, said on stderr.

**`@NAME`** is the model library NAME (*Model libraries*, below): `@js` is
the JS model, `@js@^1.0` a version of it, `@cs/net` the library of a domain. **`@LIST`**, a path, stands for the files LIST names, one a
line, each read from LIST's directory; a file two lists or libraries name is
read once, where it first stood. A library or a LIST that is not found
from the current directory is read from the tree the command came with: the
tree above the path the binary was called by (the npm package calls it by a
path inside itself), else the one above the binary. So `@js` works from any
directory, and a `.rofl.md`'s vocabulary is found the same way.

**`roflenox://HOST/IDENTITY/BOOK`** stands for the book BOOK as IDENTITY signed
it on that Roflenox node, every batch of the chain checked (guide/ADAPTERS.md,
*A book on Roflenox*). A book that fails a check is refused, exit 2.

## A world kept on disk

**A question verb keeps its world by itself.** `rofl ask`, `why`, `whynot`
and `excise` with no `--kept` keep the world they evaluated under
`$XDG_CACHE_HOME/rofl/worlds` (else `~/.cache/rofl/worlds`, beside the kept
scans), named by its walls and files, the environment the engine reads and the
engine. The same question, or another, over the same files is answered from it
without evaluating; when something it was computed from has changed, the run
says so in one line on stderr (`the kept world ... is stale: rules/x.rofl
changed since it was kept; computed anew`), evaluates, answers, and keeps the
new world over the old. A world that cannot be kept (a cache that cannot be
written, a scanner that named nothing it read) is answered all the same, with a
line on stderr. The kept worlds together never hold more than `ROFL_CACHE_GB`
gigabytes (50 by default, two worlds of the reference scale: a volume measured
at 0.36 and 0.80 of the evaluation's peak memory, 89 and 76 bytes a fact on
cost_shapes_model and agg_minmax_strata, so up to ~23 GB for a world evaluated
in ~23 GB): a world kept pushes out the older ones, least recently used first;
the volume is written no further than the cap and than the disk can give above
a 5 GB floor.

**A world larger than its cache stops there** (w_disk_wall). While a question
verb's world evaluates, the bytes its volume would take are counted (from the
lengths of what the store and the heap hold, never less than the volume: 0.76
to 0.99 of it over the 96 worlds of the tree, tests/disk.rs) and checked at
every step beside the step budget. Where they would pass eight ninths of what
the cache gives it (the ninth is room for what the cut keeps of the evaluation
in flight), the evaluation stops as at a step wall, with
`hole($adhoc, disk_exhausted)`: its answers are partial (exit 5), the world is
kept as it stood, and asked again it answers from there, saying on stderr that
it stopped at the disk cap (`the world reached the disk cap of its cache, 4.0 GB
(ROFL_CACHE_GB), and stopped there: its answers are partial; a larger cap goes
on from where it stopped`). Asked under a larger cap, it goes on from where it
stopped, not from the start, and reaches byte for byte the world a run under
that cap from the start reaches; where the wall fell in a place no step wall can
be gone on from (a lattice, a threshold, a closure kernel, an unfolding on
demand: docs/staged-evaluation.md) it is evaluated again, said so. A world
whose given facts already take more than the cache gives is evaluated whole and
not kept, as is a cut world whose cut does not fit after all: then it goes on
to its end and is answered whole (`... it was evaluated to its end, and is not
kept`). A world that ticks, retracts or explains is evaluated whole as before.
A kept world that stopped at the cap is never taken by delta: an edit computes
it anew. Each process writes under a name of its own and renames it
into place, so cold runs of one question at once keep one world; what a process
killed while it wrote leaves is removed by the next run that keeps a world,
before it starts to write, and the cap counts every file of the directory. Writing the volume costs about 5% of the evaluation it
saves (agg_minmax_strata: 0.83 s on 16.9 s). `rofl load`, `rofl serve` and every harness never read nor
write them: a gate computes. Nothing to turn on or off; the cap is the one knob.

**A world larger than memory stops there.** Every `rofl` process watches the
memory it may use: the least memory limit of its cgroup less a quarter, against
the cgroup's anonymous and shared memory (so the Node of a notebook in the same
container counts, and a segment cooled to a `/tmp` of tmpfs); without a limit,
what the machine has available down to a quarter of it; on macOS, four fifths of
the machine against the process's physical footprint, what the system counts
against it, about twice the engine's live heap (src/bin/rofl/memory.rs). Past
it, an evaluation stops at its next step or premise, as at a step wall, with
`hole($adhoc, memory_exhausted)`: a question verb answers partial (exit 5), says
on stderr `the world reached the memory this process may use and stopped there:
its answers are partial, and it is not kept`, and keeps nothing; `rofl serve`
answers the request with `"stopped":"heap"`, as under a caller's `limit.bytes`,
and refuses every later request but `close` while the memory stays spent, so a
host is told instead of finding the engine killed. A corpus settled by levels
whose units reach it is not evaluated whole after them (the whole world takes
more): stderr says `volumes: the units reached the memory this process may use`,
the answer is partial and empty, exit 5. **The edge**: a phase that takes no
step (reading the files, one firing that takes more than the quarter left) can
still pass the wall; the watcher keeps the largest rise it saw between two looks,
and when the next would reach the limit itself it says so on stderr and ends the
process, exit 5, before the kernel kills it without a word. Measured on the JS
model over 493 vscode files in a cgroup of 6 GB (2026-11-18): before, killed by
the kernel at 6.1 GB with no line; now stopped at 5.2 to 5.4 GB with the line,
whole and by levels. Nothing to turn on or off.

**No row wall by default; the memory is the wall.** A world holds as many rows
as the memory this process may use holds (above): `--space N` sets a wall of N
rows only where a caller asks for one, a check harness whose world's meaning is
the stop (`check_opt(W, space, N)`). The step budget is 200 000 000 by default
(`--budget N`). Measured on the JS model and examples/vscode/side-effects.rofl,
no flags, 4 cores and 15 GB (2026-11-21): 41 vscode files, which the old wall
of 500 000 rows cut, answered whole in 10 s; 1000 files stop at the memory
wall (10.0 GB) after 823 s, exit 5, naming where to narrow (below); the JS model
now takes that much, not a flag (f_the_js_model_since_1117_takes_three_times_the_time).

**A partial answer reads as one.** Its first line is `[partial answer: the rows
below may be short of the whole answer]` and its last says why and which flag
moves it: `[partial: the memory this process may use, 10.0 GB, ran out, and the
world stopped there; ask over fewer files]`, `[partial: the step budget of N
steps was spent; --budget sets it, a larger one goes further]`, `[partial: the
row wall of N rows that --space set was met; ...]`, the disk cap, or a scan that
failed; `--json` says `"partial":true`; the exit is 5. Beside it, on stderr, a
line says where to narrow: `narrow: the largest directories of the world by
facts, of 272812: src/vs/base/browser/ui 32% (88592 facts), ...`, the files'
facts summed by directory (a directory most of whose facts are one child's is
said by that child), or the largest files where they share one directory; the
edge of the memory watcher and units that ran out of memory say it too.

**A long question says it is moving.** Every 15 s a question verb (`ask`, `why`,
`whynot`, `excise`) prints on stderr `progress: 30 s, 22.9 M steps, 14.7 M in
the last 15 s, memory 3.3 GB of the 10.0 GB it may use`: steps that still rise
are a slow run, not a stuck one. `rofl load` and `rofl serve`, the harnesses'
entries, print none.

`--kept F` with any verb names the kept world yourself, under the owner's
stricter rule: computed once, asked many times, each question a new process that
does not evaluate again, and refused, never recomputed, once stale.

```sh
rofl ask 'reaches(a, X)' --kept world.vol boot.rofl world.rofl   # no world.vol: evaluated, kept there, answered
rofl why 'reaches(a, c)' --kept world.vol                        # answered from world.vol, files and walls as kept
rofl whynot 'reaches(c, a)' --kept world.vol boot.rofl world.rofl  # the same, the files named must be the ones kept
rofl ask 'reaches(a, X)' --kept world.vol --anew                 # evaluated again from its files and kept over it
```

F is a volume (docs/staged-evaluation.md, decision 2): opening it maps the
file, the facts, names and witnesses are read where they lie, and nothing is
evaluated. Every verb answers from it exactly as from the files: `why`,
`whynot` and `excise` keep their witnesses, a `sealed(provenance)` world
answers a `why` as it does fresh (by solving the firing again, or by the same
refusal where it cannot), and a world that declares `asks(R)` refuses outside
its cone as it does fresh.

**A kept world is refused when it is stale** (the owner, 2026-10-21): when
anything it was computed from has changed since it was kept, the run exits 2,
answers nothing, and names what changed:

```
world.vol is stale: rules/x.rofl changed since it was kept; run again with --anew to compute it anew
```

What it was computed from: the files named and every file read on the way to
the rules (a `.rofl.md`, what its `reads:` names, the vocabulary of its tree),
each by its bytes; every path a scanner named as read (`-- reads:`), a file by
its bytes and a directory by its names, and the directory the scanners ran in;
the walls (`--budget`, `--space`, `--strata`, `--ticks`, `--explain`,
`--retain`, `--retract`, `--below` and its files); the engine, by the bytes of
the binary; and `ROFL_KERNEL_OVERRIDE`, `ROFL_NO_VCLOSURE`. A file touched but
not changed, or a file the world never read, leaves it fresh. A run that names
files or walls must name the ones it was kept from; a run that names none takes
them from F. Nothing stale is ever loaded, and nothing is evaluated again
unless `--anew` says so.

A world one of whose scanners named nothing it read is not kept (exit 2):
whether it went stale could not be told. A world refused when evaluated is not
kept either. A file at F that is cut short, changed after it was written or not
a kept world is refused with a sentence (exit 2): the volume ends in the sum of
its bytes, read whole before it is opened. Once a volume settled (a second after
it was last changed) has been found whole, its sum, length and change time are
noted under `$XDG_CACHE_HOME/rofl/seen`, and while all three are as noted it is
opened without being read whole again; the files a world was kept from are
stamped by the sum of their bytes, noted there the same way. The writer of a
kept file notes it so as it moves it into place (its sum, length, change time
and inode), so the first question after a keep or an edit sums none of it
again; a kept file or a source changed by anyone after that changes its length,
time or inode and is summed again. The second a reader waits before it notes a
file it summed itself is the clock's tick: a file changed in place within the
tick of its last change keeps its time, so a note taken then could vouch for
bytes written after the sum. A run whose files
are more than eight away from every kept world's, and more than one in eight of
the world, is evaluated whole rather than taken by delta from the nearest.

Measured on `cost_shapes_model` (the JS model over `examples/shapes`, 310 368
facts, release build, three runs each, a loaded machine): a `why` takes 2.9-3.1 s
from the files and 0.12-0.14 s from the kept world (a 27.7 MB volume), the same
448 bytes of answer; the run that keeps it, 3.0 s.

**An edit goes by delta.** When the files a question verb's kept world was
computed from have changed (no `--kept`), the run opens that world and takes the
change by delta instead of evaluating again: the base facts of each file
changed or gone are taken out in one pass (DRed: what rests on them is
overdeleted and what another firing still makes is derived again), the facts of
the new texts are added, and the world is kept again. A file the world was kept
from with other files beside it (one added or removed) is found by the same
rules and walls. A scanned source changed is scanned again alone; a scan the
rules newly ask for is run; one no longer asked for has its facts taken out.
The run says so in one line on stderr:

```
the kept world took 1 file by delta: db.rofl (35 facts out, 409 overdeleted or derived again; opened and taken in 201 ms, kept again in 12 ms, 9367080 bytes written)
```

**The world kept again is an overlay over the one before it**
(f_a_kept_world_is_written_whole_by_each_edit,
f_an_overlay_held_every_edit_since_its_base). The volume the world was opened
from stays on disk beside the slot under its sum (`<slot>.<sum>.vol`), and the
slot gets an overlay: a file that names the volumes it is kept over, the whole
one first and the overlays after it in order, and writes only what changed
since the last of them. An arena the edit did not change is named where it was
made: a span of one of those volumes and the changes the overlays after it
wrote over it. One it changed is that and one change more: the values put over
it and what came after, or, where values went out of the middle, the spans it
keeps and the values between (a copy of a mapped arena is compared with what it
was made of to find them). The cells of the aggregates, the citations and the
firings since the whole volume, and the top of an argument index over the
whole volume's are written the same way. Opening an overlay maps those volumes
and makes each changed arena once, its unchanged pages mapped privately from
the file. So an edit writes about what it changed, not what changed since the
whole volume: at vscode 250 a 402-fact file is 1.1 MB where the one overlay
over the base held 46 MB after eight edits; kept again in 0.09-0.27 s where
it rose to 0.63 s. After 64 overlays, or once they
together would pass a quarter of the whole volume, the world is written whole
again and that is the new base (the line ends `bytes written over the world it
was kept from` while it is an overlay). A volume pushed out of the cache takes
the overlays kept over it; an overlay one of whose volumes is gone or changed
is refused and computed anew.

It evaluates whole instead, the reason after `not by delta:` in the stale line,
when the rules changed (a file that changed holds a rule, or a file gone held
one), the world was not
read from its files alone (a `.rofl.md`, a world `--below`), a scanner ran in
another directory, a file changed that is neither named nor read by a scanner,
or the engine refuses the delta (a fact read on demand, a world kept with no
witnesses, a well-founded world, an edit that makes a rule fault anew).
`rofl load --retract F`, `rofl serve`'s `retract` and an `edit` of one fact take
it by this same pass, one path, which decides before it takes the fact out whether
it holds the delta: a refusal touches nothing, and the world is then evaluated
whole. stderr's `Delta { .. set: Some(..) }` and serve's `"pass":"set"` say it went
by delta; `node --experimental-strip-types scripts/retract_passes.ts` prints the pass
of every retraction of the golden worlds. A world holding a hole is taken by delta: what
the holes and the shrugs may move that the edit reaches is evaluated again
after it, the rest kept with what the holes left unknown in it. The
answer is the fresh evaluation's either way (rust/rofl/tests/retract_set.rs:
200 random edit, add and remove steps over a JS corpus, each equal to a fresh
evaluation byte for byte, and one in ten to the same step taken a fact at a
time; tests/kept.rs for the command line).

Measured (release build, the JS model; worlds of the delta fixture with
scanned files beside it, and the bench's vscode subset, 250 files of
vscode's base directory, each its own facts file):

| world | whole | an edit by delta | facts touched |
|---|---|---|---|
| 6 files, 603 base facts | 1.4 s | 0.24 s | 434 |
| 14 files, 15 807 | 2.0 s | 0.33 s | 438 |
| 30 files, 109 194 | 5.9 s | 1.08 s | 449 |
| vscode 250 files, 1 588 642: a function added to one file | 49.1 s (60.1 s keeping it) | 9.7 s | 0 (no fact out) |
| the same, the file gone | | 15.8 s | 6 983 |
| the same, the file back | | 11.9 s | 0 |

A node's id is its place in the tree, so a function added at the end of a file
takes no fact out. What an edit touches stays flat with the world; its time
does not yet. At vscode 250 (1 595 714 base facts, each file scanned alone) a
function added and taken out again is opened and taken in 0.63-0.98 s (whole
run 0.93-1.7 s), and the same question asked again of the kept world takes
0.27-0.35 s: a volume and the files found whole are not read whole again, and
a declared tree's forest is kept in the volume and built again only in the
trees an edit reaches (f_an_edit_by_delta_paid_for_the_world_in_six_places,
f_opening_a_kept_world_read_every_byte_it_was_kept_from).
Writing it again took 5.4 s for the
whole 1.25 GB volume; as an overlay (release, 2026-10-23, the same subset, four
edits in a row over a 1.17 GB base) it takes 0.17 s and 49 MB for a function
added (nothing out), 0.33-0.39 s and 193-201 MB once an edit had taken facts out.
Now a relation a fact went out of is written as the base's runs spliced with
what changed, and the record names each file's facts as runs of ids: 0.16-0.5 s
and 35-56 MB for the same four edits, the answer the same. The rows of trees
and their citers are spliced likewise, and a large argument index the base
does not hold (built for the edit since) is not written: it is built again
where a later edit asks for it; likewise a forest of a declared tree built
again whole. 5-8 MB for the same edits.

Records of facts gone stay in the world (a reader skips them) until it is
evaluated whole: once they are more than a quarter of its records, the next
edit says `of facts gone: it is evaluated whole to drop them` and is not taken
by delta. The records a plan's cut dropped (`cut[fixpointplan]`) are not
counted: an evaluation anew leaves them too.

A world cut so takes by delta a file whose facts no rule of the lower stage
reads or concludes, put in, edited or taken out: a book of assumptions laid
over a kept world (`assumed_env[assume]`, `assumed_export[assume]` of the JS
model, examples/vscode/assume-linux.rofl) costs what it moves. vscode at the
bench commit, 250 files, kept whole (fast build, 2026-11-19): evaluated 82 s;
the 13 assumptions put in 3.4 s, taken out 2.6 s, each the answer of the files
evaluated anew. A file whose facts the lower stage reads is evaluated anew,
said on stderr. By volumes (from 32 MB of corpus on) such a file is laid over the
units (*A book laid over the units*, below).

## Exit codes

| code | meaning |
|---|---|
| 0 | answered, whole |
| 1 | the call is wrong: a flag, a value, a file that cannot be read |
| 2 | a file is refused: it does not parse or does not load; or the kept world (`--kept F`) is stale, damaged, or cannot be kept |
| 3 | the world is refused when evaluated: a broken promise, a negation through a cycle |
| 4 | a question is refused: not ground for a why, not a base fact for an excise, outside the cone |
| 5 | answered from a world the budget, the space or the memory cut short, or a scan failed, or an ask whose rows may be short |
| 70 | a defect: the engine failed (a panic, or an evaluation that says `defect:`) |

A refusal wins over a partial answer: a run with a refused question exits 4.

A rule that reads a relation at an arity no rule concludes and no fact has, where rules conclude it at another, is
said on stderr and run: `diag: arity: RULE reads has_lit/2, which no rule concludes and no fact has; its rules
conclude it at 1`. The literal matches no row, so a negated one is always true; the other arity may be a form the
data brings, so the world is not refused.
A state dump of a cut world exits 0; its holes are in the dump.

## Model libraries

A model is a library of the engine, kept in a folder of its own under
`domains/`, laid out by domain as Enox lays out knowledge, each with a version
of its own and a manifest, `library.rofl`:

| library | folder | needs |
|---|---|---|
| `roles` | `domains/cs/software/code/roles/` | the vocabulary of code roles every language converter writes |
| `js` | `domains/cs/software/code/lang/js/` | `roles` |
| `rust` | `domains/cs/software/code/lang/rust/` | `roles` |
| `graph` | `domains/cs/software/code/graph/` | `roles`: the code graph of Python, Go, Java, C#, Ruby and PHP (*A code graph of any language*, below) |
| `net` | `domains/cs/net/` | addresses, URLs, hops |
| `web` | `domains/cs/software/web/` | `net`: a service, its routes and its clients |
| `web_js` | `domains/cs/software/web/js/` | `js`, `web`: fetch and express |
| `web_rust` | `domains/cs/software/web/rust/` | `rust`, `web`: axum and reqwest |

The JS model's folder holds its rules (`rules/`), their tables (`facts/`), its
converter (`oxc-roles.rofl`), its scanner (`scanner/`: oxc_scan and the host
facts) and its rendered docs (`docs/`). The manifest is facts:

| fact | says |
|---|---|
| `library(js, "1.0.0")` | the library and its version |
| `needs_engine(js, "1.8.1")` | the oldest engine it runs on; an older one refuses it, naming both versions (exit 1) |
| `needs(js, roles, "^1.0")` | another library it reads, and which versions of it (a requirement as Cargo writes it; none is `*`) |
| `files(js, "js.files")` | the list of its files in load order, from its folder; `npm test` holds `roles.files` and `js.files` to `notebook/front.ts` `MODEL_FILES` |
| `scanner(js, "rofl scan", columns)` | the command that turns a directory of source into the facts the model reads, and the form it writes them in (`text` or `columns`, below) |

**Asking for libraries.** `@NAME` asks for a library by its name, `@DOMAIN`
(a path under `domains/`, `@cs/net`) by its folder, and either takes a
requirement after a second `@`: `@js@^1.0`, `@rust@=1.0.0`, `@cs/net@~1.2`. All
the `@` asks of one command are resolved together, as Cargo and Go resolve a
build, and their files stand where the first one stood:

- the libraries are found under `domains/` of the tree above the current
  directory and of the tree the command came with; the engine knows none by
  name;
- a world holds ONE version of a library (Go's rule, not npm's): of the
  versions that meet every requirement on it, the highest is taken, the tree's
  own before the installed one at the same version;
- dependencies come before the libraries that need them, and a file two of
  them list is read once.

What is unclear is refused, exit 1, never guessed: a name two domains answer
(`net is ambiguous: @bio/net, @cs/net`; ask by the domain); no version meeting
every requirement (each requirement, who made it, and the versions found and
where); two libraries of one name chosen at once; a cycle of `needs`
(`a -> b -> a`); a library needing a newer engine; and a name or a domain no
library answers, with who needed it. `rust/rofl/tests/libraries.rs` holds
each.

A world over two languages asks for both in one line, e.g. the JS client of a
Rust server (examples/parity/polyglot):
`rofl ask 'pg_edge(A, B)' @web_js @web_rust rs-facts.rofl js-facts.rofl net.rofl check.rofl`.

The scanner is a program of its own, never built into the engine:
`oxc_scan` ships beside `rofl` in each platform package, and a world names it
as its scanner (*A world that asks for its own input*). A library's rule worlds
are checked by `npm test` as `rules_<lib>_<file>` (`rules_net_net-http`), the
JS model's under the names they always had (`rules_js-dataflow`).

**The scanner's contract: text or columns.** A scanner writes base facts on
its standard output, in either of two forms, and both engines read both; the
form is told by the text itself. *Text* is ROFL source, a fact a line. The
*column form* opens with the line `-- rofl columns 1` among its first comments
and holds, per source file, a table of the terms it names and a block a
relation of the numbers of those terms, a column an argument:

```
-- rofl columns 1
-- reads: src/a.js
T 3
a n3f2c9e0a1b2c3d4_1
a Identifier
s src/a.js
R node ast_oxc 3 1
0
1
2
```

`T N` opens a table of N terms, one a line: `a NAME` an atom, `s TEXT` a
string (`\\`, `\n`, `\r` escaped), `i N` an integer. `R REL BOOK ARITY ROWS`
is ROWS facts of `REL[BOOK]` (`-` the bare book), then ARITY lines, each the
column of one argument as table numbers in base 36. A table holds until the
next, so the scanner keeps no state across files; node ids stay the hashes
they are in text. Any other line is text, read as text is (a `-- ` line a
comment). `rofl scan` writes columns (vscode's `vs/base/common`, 155 files:
16.7 MB against 65.9 MB of text, the same facts) unless it is asked to keep the
ids of a previous scan (`ROFL_SCAN_PREVIOUS`), when it writes text.

## A code graph of any language

What code-graph tools build from tree-sitter (symbols, what holds them, calls,
imports, inheritance, the files one file uses), each edge with its proof. The
scanner reads a directory of Python, Go, Java, C#, Ruby, PHP (and the other
grammars it was built with, `ts_tree --langs`) into tree-sitter's tree, book
`[ast_ts]`; `ts-roles.rofl` turns it into the roles as each language's
description in `lang/` says (a table of which kinds of its grammar declare,
call, read a member, inherit, import, and a rule or two where a language does
more), and `graph.rofl` reads the roles:

```sh
cargo build --release --manifest-path domains/cs/software/code/graph/scanner/ts_tree/Cargo.toml
domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree path/to/src --out code.rofl   # --lang python,go
rofl ask 'call_named[graph](From, To, How, Line)' @graph code.rofl
rofl why 'calls[code](F, G)' @graph code.rofl
```

`call_named[graph](From, To, How, Line)` is each call by the qualified names
of caller and callee (`pkg/models.py:Response.ok`) and how it was placed:
`scope`, `import`, `member` (of a typed value, a module, a class, through
inheritance), `this` (a method's bare name for a member of its type),
`construct`, or `by_name` (the one symbol of that name in the corpus);
`unresolved[graph](C, outside|ambiguous)` is a call it cannot place, and why;
`contains[graph]`, `depends[graph]` (file to file), `qname[graph]` and
`coverage[graph](Used, All)`, of the files that declare a symbol how many
another file uses. A new language is a file in `lang/` and a line in
`graph.files`. Checked by `npm test` as `graph_<lang>` over
`examples/graph/<lang>/`.

## JS code, through the Rust engine

Two commands, a directory of JS or TS in, an answer out:

```sh
npm run scan -- path/to/src --out code.rofl          # installed from npm: rofl scan path/to/src --out code.rofl
rofl why 'flows[code]("api/server.js", "api/users.js")' @js code.rofl
```

From the npm package `rofl scan` is `npm run scan --`, and a world that asks for
its own input names it as its scanner: `scanner(js, "rofl scan path/to/src")`.

| stage | runs on | reads | writes |
|---|---|---|---|
| `npm run scan` | node: `domains/cs/software/code/lang/js/scanner/cli.ts` | every `.js .ts .tsx .mjs .cjs .jsx .mts .cts` under the directory, `node_modules`, dot directories, `.d.ts` and `.min.js` left out | `code.rofl` |
| the scanner | `domains/cs/software/code/lang/js/scanner/oxc_scan` (oxc, parallel; built by cargo on first use, else the one beside the installed engine) | one file's text, named by its path from the directory | `node[ast_oxc](Id, Kind, File)`, `line[ast_oxc](Id, Line)`, `start[ast_oxc](Id, Offset)`, `child[ast_oxc](Parent, Field, Index, Child)`, `attr[ast_oxc](Id, Key, Value)`, `file[ast_oxc](Root, File)`, `parse_error[ast_oxc](File, Message)`; the contract is the header of `domains/cs/software/code/lang/js/scanner/oxc_scan/src/main.rs` |
| the host facts | `domains/cs/software/code/lang/js/scanner/host_facts.ts` `hostFacts` | the paths | `has_file[fs](Dir, Name)` and `has_dir[fs](Parent, Name)` (the files and directories in their own ledger, a directory named by its path, `"."` the root; the model joins a path with `concat`); a specifier is cut by the model itself (`str_segs[code]`, `str_seg[code]`, `str_char0[code]`, `str_scheme[code]` in domains/cs/software/code/lang/js/rules/js-modules.rofl), so editing a string is an edit of its file alone and is taken by delta |
| the model | `rofl`, Rust | `@js` and `code.rofl` | the model's relations: `calls`, `flows`, `effect_of`, ... (`domains/cs/software/code/lang/js/docs/` renders each file of it in sentences). `domains/cs/software/code/lang/js/oxc-roles.rofl` reads the raw tree into the roles of `roles.rofl`; the rules read the roles |

`npm run scan` prints the facts to stdout without `--out`, names every file no
parser read on stderr and then exits 2. The facts are the ones the notebook
host gives a `.rofl.md` with `model: js` (`npm run nb`, the VS Code worker): both scan with oxc, the notebook host and the
browser page (playground, workbench) through `domains/cs/software/code/lang/js/scanner/oxc_scan` compiled to wasm (`domains/cs/software/code/lang/js/scanner/oxc_wasm.ts`, the facts of
`--no-start` byte for byte; `oxc_scan.wasm` is built by `cargo build --release --lib --target wasm32-unknown-unknown` in
`domains/cs/software/code/lang/js/scanner/oxc_scan`, and `rustup target add wasm32-unknown-unknown` is its one prerequisite), `domains/cs/software/code/lang/js/scanner/cli.ts` for a
directory through the native binary. A notebook also reads `ast_node`, `ast_child`, `ast_attr` over oxc's tree
(`domains/cs/software/code/lang/js/oxc-to-code.rofl`).

Where the JS model cannot be exact it says so in a relation, not by an empty
answer: `unresolved_call[code](C, Shape)` and `frontier_at` name every call it
did not resolve; `may_call[code](A, F)` holds what `o[k]()` with an untraced key
may reach (the functions its receiver holds, never folded into `calls`);
`merged_param[audit](F, I, N)` names a parameter handed N functions, whose
answers are their union, not per call. Code under `require.main === module` is
read as the library's: `runs_as_script("path.js")` reads one file as the script
node runs, `reads_the_file_as(script)` every file. **A runtime assumption** is a
base fact of the book `[assume]`: `assumed_env[assume]("NODE_ENV", "production")`
or `assumed_export[assume]("src/platform.ts", "isWindows", false)`; a test that
reads it (alone, `!`, `&&`, `||`, `===` / `!==` a literal) is decided, and the
calls of the arm it does not take hand their callees nothing, as under an entry
guard; `rofl excise` of the fact brings them back by delta
(examples/notebook/assume.rofl.md, examples/vscode/assume-linux.rofl). A notebook cell whose rule
reads a relation at an arity or in a book nothing writes says so on the cell.

Measured on `examples/services/src` (3 files, 1051 facts), five questions, two
whys, a whynot and two asks: every answer the same text as the TypeScript
engine's. The TypeScript engine took 12.4 s for the world and the five; the
Rust release build 1.5 s for the world and the five in one `rofl load` run,
and as much for each `rofl why` run alone, since each builds the world.

### The roles layer (w_l2_roles), which the model reads

`domains/cs/software/code/lang/js/` is the next layer under the JS model: `roles.rofl` is one
vocabulary of roles (`ref`, `binds`, `callee`, `nth`, `executes_if`, ...) in
two worlds, `[value]` and `[type]`, over one tree, `[tree]`; `oxc-roles.rofl`
writes them from oxc's tree in `[ast_oxc]` (the raw relations are `node`, `child`, `attr`,
`line` and `file`: a ledger is named by its book, not by a prefix). `domains/cs/software/code/lang/js/rules/js-*.rofl` read
the roles of the oxc converter (`domains/cs/software/code/lang/js/js.files`); `npm run test:roles` drives the layer, and
`rofl load @domains/cs/software/code/lang/js/oxc.files code.rofl` writes the roles of a corpus scanned by `npm run scan`. The whole state of hundreds of files can pass the
default step budget: a cut state holds `hole($kernel)(..., budget_exhausted)`; pass a larger `--budget`.

### The second parser: oxc, in Rust

```sh
npm run scan:oxc -- path/to/src --out oxc.rofl
```

`domains/cs/software/code/lang/js/scanner/oxc_scan` (its own cargo workspace, so the engine's build never
compiles oxc) reads the same files as `npm run scan` through oxc and writes
oxc's own tree, the Rust structs of `oxc_ast` and not its ESTree output, raw
and without judgement into the `[ast_oxc]` perspective: `node(Id, Kind,
File)`, `line(Id, Line)`, `start(Id, Offset)` (in UTF-16 units, as a JS
parser counts), `child(Parent, Field, Index, Child)`, `attr(Id, Key, Value)`,
`file(Root, File)`, or `parse_error(File, Message)` alone for a file oxc
reports an error in. A program's id is its file prefix and `root`, so a second
parser that does the same names a file's program alike. A
kind is the struct's name (`static_member_expression`, `class`), a field the
Rust field's; an enum wrapper that names it otherwise is the attribute
`variant` (`class` under `"ClassDeclaration"`). Every other id is a hash of its parent's id and its step, under the file's
prefix: code added above a node leaves its id. Files
are parsed in parallel and printed in path order, the same bytes for the same
tree. The JS model reads `[ast_oxc]` through its converter into the roles
of `roles.rofl` is `domains/cs/software/code/lang/js/oxc-roles.rofl` (`rofl load
@domains/cs/software/code/lang/js/oxc.files oxc.rofl`), checked by the world `oxc_roles` over
`domains/cs/software/code/lang/js/fixtures/all.ts`.

A node's id is its scanner's: stable under edits, each parser's own
(f_role_ids_name_a_node_by_its_roles); both name the program `<prefix>root` and
give `pos[tree]` in UTF-16 units.
The host facts (`has_*`, `str_*`) are `npm run scan`'s own, written after oxc's facts.

Measured on vscode src (11 055 files, 4 cores, release): 72 s and 99.5 M
facts, 8.9 GB of text, most of the wall writing it; on vscode src/vs/base (499
files) 1.1 s against 18.7 s for `npm run scan`, 304 MB against 241 MB.

### The lifecycle of a resource: use after death, leaks, a process with no stop

```sh
npm run scan -- path/to/src --out code.rofl
rofl ask 'leaks_at[lifecycle](Kind, How, File, Line)' @js domains/cs/software/code/lang/js/lifecycle-host.rofl domains/cs/software/code/lang/js/lifecycle.rofl code.rofl
```

`domains/cs/software/code/lang/js/lifecycle.rofl` is the world `[lifecycle]` over the JS model
(w_lifecycle_world), for the host's resources that `lifecycle-host.rofl` lists
(an fd, a stream, a watcher, a server, a socket, a child process, an interval:
which call bears it, which kills it, which needs it alive, which keep the
process alive). Its answers, each with the kind and the lines:
`used_after_death_at(Kind, File, Born, Killed, Used)`; `leaks_at(Kind, How,
File, Line)`, How `once` or `accumulates` (born in a request handler, an
interval, an event handler or a loop); `leak_unknown_at(Kind, File, Line,
ViaLine)`, a resource that leaves its function there; `no_shutdown_at(Kind,
File, Line)`, a resource that keeps the process alive where no
`process.on('SIGTERM' | 'SIGINT' | 'SIGHUP', F)` exists; `outlives_stop_at(Kind,
File, Line)`, one the stop handler does not reach. The worlds `lifecycle_leaky`,
`lifecycle_clean` and `lifecycle_forgetful` check them over
`domains/cs/software/code/lang/js/fixtures/lifecycle/`.
`overwrites_at(Name, File, Line1, Line2)`: the write of a binding at Line1 is
overwritten at Line2 before anything reads it (both writes whole steps of one
sequence, the binding read by no other function); the world
`lifecycle_overwrites` checks it.

The words of behaviour the model derives live in their worlds (the doc «Словарь
ролей модели JS», «Миры поведения»): `suspends[execution](Seq, I)`,
`hidden_call[execution](N, How)`, `transfers[execution](X, Kind)`,
`fallback[execution](F, Name, Init)`, `coerces[execution](N, X)`,
`narrows[type](O)`; ask them with `@js` alone.

**Rust code, and a JS client of a Rust server.** The Rust model has no command of its own yet: `domains/cs/software/code/lang/rust/scanner/rs_tree DIR
PREFIX > rs.rofl` scans a crate into `[ast_rs]` (scripts/features.sh drives it), and domains/cs/software/code/lang/rust/*.rofl read it into
the same roles and the same words as the JS model (`calls`, `may_be_lit[flow]`, `serves[flow]`, `requests[flow]`). So
one world may hold both: a JS client's `fetch` meets an axum route through @net and @web, and the edge
is in `calls[code]` from the JS function to the Rust handler. The files and the network of such a world are those of
`parity_polyglot` in facts/checks.rofl (examples/parity/polyglot: the scans, `net.rofl` saying which process runs
which directory, the check against what the programs answered).

## A world that asks for its own input

A world can ask for facts it does not have yet. It names a scanner for a kind
of input and asks for paths; each evaluation runs every new request at once,
loads what the scanner prints, and evaluates again, until nothing new is asked.

```
scanner(js, "node --experimental-strip-types domains/cs/software/code/lang/js/scanner/cli.ts examples/scan/src").
scan_request(js, "main.js").
scan_request(js, F) :- depends[code](_, F).
```

`rofl load @js examples/checks/scan-world.rofl` scans `main.js`,
then `lib/greet.js` that it imports, then `lib/shout.js`, and never
`lib/unused.js`. A scanner is any command: the path is its last argument and
what it prints is loaded as ROFL, rules as well as facts. Each request runs
once and leaves `scan_done(Kind, Path, Clauses)`, or
`scan_failed(Kind, Path, Message)` when there is no scanner for the kind or the
command fails. It works wherever the world is evaluated: `rofl load`, the
question verbs and `rofl serve`. A scan that failed (no scanner for the kind,
a command that cannot be started or that exits non-zero) leaves out the facts
it would have brought, so a question verb answers partial: each failure said
on stderr, `[partial: a scan failed ...]` under the rows (`"partial":true` in
`--json`), exit 5. The world itself holds `scan_failed` to ask about.

**A scan is kept.** A scanner that names what it read, a `-- reads: PATH` line
for each file and directory (`domains/cs/software/code/lang/js/scanner/cli.ts` names the file it parsed and
every directory it listed), has its output kept under
`$XDG_CACHE_HOME/rofl/scans` (else `~/.cache/rofl/scans`), each read stamped:
a file by its bytes, a directory by the names in it. The next run takes the
same command for the same path from there while every stamp holds, and runs
the scanner again when one does not. The world cannot tell the two apart. On
`examples/checks/scan-world.rofl` the second run is 2.4 -> 1.7 s, the rest
being the model's evaluation.

A file scanned again for a kept world (`rofl ask` after an edit) is handed
its previous output, the stale kept one, in `ROFL_SCAN_PREVIOUS`, and
`domains/cs/software/code/lang/js/scanner/cli.ts` gives a node it matches there its old id: a local renamed
moves the facts that hold its name, not those of every statement naming it.
What it prints then is kept marked `-- inherited` and answers only such a
rescan; a world evaluated from its files (`rofl load`, `npm test`) scans from
nothing and gets the same ids whatever ran before it.

**Between two rounds the world goes cold.** While the scanners of a round run,
the evaluated world is kept as a volume in the temporary directory and mapped
back: what the rounds before brought in lies in the file, not on the heap, and
the heap it held is given back. The state is the same fact for fact. Measured
on a walk over this repository's `src/` from `repl.ts` (18 files, 4 rounds,
fast build): 75 -> 78 s, and the heap held between rounds falls from 0.6-0.8 GB
to about 0.15 GB. The peak, 2.9 GB, is not lowered: it is the round that adds
14 files at once. Adding them one a round lowers it to 1.4 GB, the largest file
alone, but each small file added to that world costs about 15 s
(`f_a_walk_goes_cold_between_rounds`).

## Lemma stages

**A book the plan names in `cut[fixpointplan](B)` is a world of simpler lemmas.** The engine takes the rules that
read or conclude `[B]`, and below them every rule concluding what one of them reads: that is the lower stage, closed
downward, so it reads nothing the rest concludes (`engine/stages.rs`). It is evaluated first and whole; what it
concluded outside `[B]` and a rule above it reads are its lemmas, kept as given facts; `[B]`'s facts are dropped, and
so is what it concluded that nothing above reads; the rest of the program is evaluated over the lemmas. A question
about a dropped relation is refused, naming why (exit 4), never answered empty. The answers are the whole world's. The JS model cuts oxc's raw tree,
`cut[fixpointplan](ast_oxc)` in domains/cs/software/code/lang/js/oxc-roles.rofl: about 390 rules below (a relation is below or above
whole: every rule concluding one goes with the first taken), the roles and a few more above.
stderr says it: `diag: stage: N rules below, L lemmas, D facts of [B] cut, U nothing above reads; widest below: …`, the last naming the
rules whose own cone pulls most into the lower stage (a rule of the upper model that reads `[B]` drags its whole
cone down with it, and the cut comes late: read the raw tree through a lemma instead, as `in_place[flow]` does).

`rofl ask` and `rofl why` evaluate a world that cuts a book by volumes (below) from 32 MB of corpus on (under
32 MB it is staged in place and kept whole, its answer read back fastest so): the lower stage a file at a time, each in a fork of the core that is let go, the file's unit given only the
file's lemmas and its facts outside `[B]`, so the raw tree of the corpus is never held at once. A lower stage that
reads or concludes `[surface]` is refused there (it runs before anything crosses files), and the world is evaluated
whole. `rofl load` and the other verbs stage the world in place: the lower stage over every file, then `[B]` dropped.

**`own[fixpointplan](Rel, I)` widens what a file's world does** (`Eval::lemma_stage`, `engine/stages.rs`). It says
of a relation a file states that argument I, from 0, of every fact holds a node of that file (`none` for I where no
argument does); the node's name says its file. From that and the shape of the rules the engine derives which rules
above the cut cannot leave a file: the premises that are of a file each hold, as a node of it, a variable they share;
an absence is asked of such a node; an aggregate's cell is of such a node. Those rules are evaluated in the file's
world with its lower stage, and what they conclude is given as the lower stage's
lemmas are, all of it, so every answer is the whole world's; the rules that may cross files fire once over what the
files gave. A closure answered from its tree is walked on both sides and its rows are not given. `why` stops at such
a lemma and `why --all` unfolds it as any other. The promise refuses when broken: a fact with no node of its file
where `own` names one, a relation a file states that no `own` names, and a fact of a named relation that is of no
one file each refuse the world by volumes, naming the fact (then it is evaluated whole). Where the plan names no
`own`, the lower stage alone is evaluated by file, as before. The Rust model declares it for its tree
(domains/cs/software/code/lang/rust/rs-roles.rofl) and the JS model for oxc's (domains/cs/software/code/lang/js/oxc-roles.rofl).

`why` stops at a lemma: `mark[value](n…,class) [lemma roles/types.ts:6]`, the site read off the plan's
`site[fixpointplan](Rel, Book)` (`at[tree](N, File, Line)` for the JS model: the first fact whose first argument is
one of the lemma's; a world that asks has the site in its cone whatever it asks). What is a lemma is the whole program's
lower stage, not the asked cone's. `why --all` (`--why-all`) unfolds each lemma: its file's lower stage is evaluated again in a
fork of the world and its proof set in the lemma's place. A world that cut a book holds lemmas no file names, so it
takes no retraction of a fact its lower stage reads or concludes (refused with the reason); a kept world whose file of such
facts changed is computed anew, not by delta.
The units of a world name what their rules make in one dictionary (`rust/rofl/src/dict.rs`), kept beside them as `<slot>.q<sum>.names`: a term reads the same in every unit and none is spelled to cross.
The world `rofl ask`/`why` keep by volumes (from 32 MB) is the exception to "computed anew": it is kept as its units
(*A corpus larger than one heap*, below) with a registry (`<slot>.q<sum>.scroll`: the sum of the core's text and of each file's; written last, so a set half written is no kept world), and when at most one file in eight moved, none came or went and the rules
did not move, only the units whose answer may have moved are settled again (`volumes: X of Y files edited; A of U
units settled again, S of them concluding what they had`; the unit of the edited file is its four files, settled whole): a unit keeps the stretches it read and the keys it asked,
and is settled again where one of those stretches was replaced or a fact came or went under such a key; a group is
mended, its firings carried where their premises stand, where it read no aggregate (`engine/levels.rs`). The answers
are those of the files evaluated anew (`cargo test -p rofl --test kept`). A file come or gone is computed anew.
**A book laid over the units.** A file of facts alone, none naming a file (a book of assumptions, such as
examples/vscode/assume-linux.rofl), is not the core's when only the rules of the files' units and of the layers above
read its relations (`Eval::overlay_rels`: no rule concludes them, and no rule of the core, of the plan's lower stage, of
a tree, of an aggregate or where units meet reads them): it is laid over the units as a stretch of their own, and the
registry keeps its sum and those relations. Put in, edited or taken out, it goes by delta (`volumes: 0 of Y files
edited, the facts laid over them moved; ...`): a unit of a layer above is settled again where it asked a key a fact
came or went under, a file's unit where one of its rules takes such a fact and each other premise the core holds
none of is answered in the unit under the values that binds. vscode at the bench commit, 250 files, the side-effect
question (fast build, 2026-11-19): evaluated 21 s; the 13 assumptions put in 6.2 s and taken out 5.8 s, 113-118 of
432 units settled again, each answer that of the files anew. A file of facts some other rule reads is the core's,
and a core that moved is computed anew.
A `why --all` of such a world unfolds a lemma over the core and its file alone (the file thawed, as a `whynot` below the cut walks it); a `whynot` nested inside an unfolded
lemma may name another failed premise than the world whole does (`f_levels_are_the_one_path_by_volumes`).
Stages are Rust only: the TypeScript engine evaluates the world whole, and the worlds of the JS model are checked
on Rust (`check_opt(W, one_engine, rust)`). The engine does not yet derive a stage from what is read and asked; a
stage is the plan's mark.

## A corpus larger than one heap

**`rofl ask`, `rofl why` and `rofl whynot` answer a corpus by volumes, by themselves.** When
the world's facts name two or more files (a node id's prefix, `n<16 hex>_`) and
hold 32 MB or more between them (below that the whole world is as fast), the
facts are cut by file and the world is settled BY LEVELS (`engine/volumes.rs`,
`engine/levels.rs`). The core (the model, the question, the facts naming no
file) is frozen once and read by all, not copied. The files are settled four
at a time, on a thread, by the rules that cannot leave a file; their store is
then a UNIT, a frozen stretch of one scroll, numbered once for the world and not
written again (one file a unit made 1700 units of 250 files, and most reads went
through the directories of neighbours). A group of units (eight) is settled over the stretches below it, read
where they lie, and derives only what its children make together; so up, to one
unit, the world, and the same again for each layer of rules above an absence or
an aggregate. A unit takes for its firings the threads no other unit is settled
on. Nothing in the
model declares what crosses files: a unit is found from outside by the facts
that hold, at an argument a rule joins at, a node of another file, and every
unit keeps the directory of such keys below it. The few rules whose shape gives
them to no unit are fired once in a last unit that reads all the others. One
world, the reader, then reads every unit and fires nothing: it answers the
questions, and a `why` is its proof (a lemma of a cut book is where it stops;
`--all` unfolds it). stderr says it: `volumes: N files settled by levels, F
facts in their units`, `diag: levels: of R rules B below, ...` with the
rules left to the last unit by their shape, and `diag: levels: ms a layer, ...`:
for each layer the milliseconds before its units, then at each depth of them
from the files up, and `diag: levels: the reader's unit ... took N ms`: the rules
left to the last unit, fired whole over the layers, which no layer's time holds. What is kept beside the question's
slot under `~/.cache/rofl/worlds`: the reader (`<slot>.q<sum>.vol`, the core it
stands on), the names (`.names`), the units as segments (`.u<n>`, the newest
named in `.units`) and the registry (`.scroll`). The next question over the
same files is answered from them (`volumes: N answered from the kept units,
reading K of their U stretches`), the units read where they lie in the file;
an edited file settles again only
the units it moved (*Lemma stages*, above), which are written as a new segment.
**What a question reads of a kept world**: the reader's core, the dictionary
and a table of the units, each mapped where it lies; a unit's directory, its
stretch of facts and a file's trees are read when the walk first reaches them,
the rest stays on disk. `reading K of their U stretches` on stderr is what the
question opened. A question bound to a value reads the units that may hold it
(its relation's arguments are keys of the units' directories); an unbound one
reads every unit that wrote its relation, so it costs in proportion to its
answers. A thaw reads its file's text from the texts kept beside the units,
not from the sources: segments `.t<n>`, `.texts` naming the newest, whose
entries name every file and the segment its text lies in. An edit writes the
texts of the files it moved in a segment of their own (about that file's text
and 56 bytes a file of index) and carries an older segment into it only where
most of its texts went or it is no larger than what the new one holds, so the
segments hold at most twice the texts. A unit's directories kept in an earlier
segment of units are named there, not written again. A unit an edit settled
again that concludes what it had is written as a patch over the body and the
directories it stood on (the facts whose firings moved, the keys whose holders
moved), or whole where the patch passes a quarter of them; a stretch the edit
replaced stays only while a kept stretch cites it, and a segment no kept
stretch or unit names is deleted. The dictionary keeps its base (`.names`) and
an edit appends the names it made to `.names+`, folded into a new base when the
log passes a quarter of it. Measured (vscode, 300 files, the `fast` build, 4
cores, 2026-11-22), one line edited 20 times: 137.9 MB written an edit before
(163.4 MB where a name came: the dictionary whole) and the world grew 0.14 GB
an edit; 4.2 MB now, a few bytes for a name, the world 1.27 GB after the first
edit and the twentieth (`f_an_edit_writes_its_units_as_what_moved`). The first question
after a world is kept or edited reads only what its walk reads: the writer
noted what it wrote (above). Measured (vscode at the bench's commit, 1000
files, the `fast` build, 4 cores, 2026-11-20), one file of 181 KB edited:
written by the edit 1.19 GB before (texts 0.51 GB, units 0.60 GB, dictionary
74 MB), 0.24 GB after (texts 0.24 MB, units 0.17 GB, the dictionary not
written where no name came); the first question after the edit 0.56 s and
1.25 GB before, 0.19 s and 0.20 GB after, as a repeated one
(`f_an_edit_writes_what_it_moved`). Measured (vscode, release,
4 cores, 2026-11-18), asked again: at 1000 files a bound `ask` 0.10 s and
0.13 GB (7 of 2010 stretches), a bound `whynot` 0.23 s and 0.28 GB (14), the
unbound `calls[code](A, B)` 0.17 s and 0.20 GB (265); at 250 files a bound ask
0.08 s and 0.10 GB (4 of 505). Before, every unit was opened first: 3.6 s and
3.9 GB, 4.0 s and 5.2 GB, 3.5 s and 3.9 GB
(`f_a_question_opens_of_a_kept_world_what_its_walk_reads`).
**The files are read where they lie, and cut to disk.** The sources are mapped, not read onto the
heap, and each file's facts are written as they are cut to a file under the system's temporary directory
(`rofl-cut-<pid>-<n>.txt`, unlinked once mapped on Unix, so a process killed leaves none), from which the unit
that settles the file reads them; the kept texts are written from there a file at a time. What the read holds
is the core and the text being cut, not the corpus; the disk holds the corpus once more while the world is
settled. Measured (the whole of vscode at the bench's commit, 14 485 files, the side-effect question, the
`fast` build, 4 cores, a 14 GB cgroup, 2026-11-21): the scan as columns (1.77 GB) read and cut in 19 s at
0.22 GB of heap, 3.8 GB before; as text (8.1 GB) in 32 s at 69 MB, where before the memory wall stopped the
read at 31 s with no answer (`f_the_read_holds_one_file`).
**Past a quarter of the memory the process may use** (the memory wall's
measure, below), the units done are cooled: written to a segment under the
system's temporary directory (`rofl-units-<pid>-<n>.seg`, unlinked once mapped
on Unix, so a process killed leaves none; elsewhere removed at the end) and
read back mapped from it, so what no unit reads again lies in pages the
system takes back. Stderr says how many times, how many units and how many MB
of disk. A unit is cooled whole: its facts and firings, its directories of
keys, and a unit where children met and made no fact of its own too; the keys
the units' proofs quote are cooled once those come since outweigh those cooled,
and the indexes a reader builds over a cooled unit (the places of its facts, its
facts by key and by relation) lie in one spill file of the same directory
(`rofl-spill-<pid>.bin`, sparse, unlinked once mapped). Over 2 286 vscode files
the heap after the six layers is 3.3 GB where it was 7 GB and the last layer met
the wall (`f_a_unit_cools_whole`); `ROFL_CENSUS=1` prints what the units hold at
each depth, and, where the memory wall stops an evaluation, the relations it and
the units below it hold most rows of (`census at the memory wall`). A world its units refuse (a wall met, a fact that breaks the plan's
`own`) is said on stderr and evaluated whole. Measured on the release build, 4
cores, the side-effect question over vscode, kept too: 250 files 18 to 21 s, 750
files 60 to 68 s from one hour to the next on a shared machine, a third of it
the files' own rules; one fact edited in one file of 250 and asked again, 4.2
to 5.2 s. Four files to a unit is the owner's trade between
the two (sixteen: 20.7 s, 64 s and 9.2 s; one: 24.6 s, 93 s and 3.9 s;
`f_a_layer_is_made_ready_once_and_the_sieve_is_gone`). A `whynot` is walked over the reader, the units read
where they lie, and a file is thawed where the walk goes below a cut
(*Below a cut*, above; not yet measured at the reference scale; a world
evaluated in this run, not read from its kept units, still cuts the file out of
every source on its first thaw). `excise`,
`--state`, `--ticks`, `--retract`, `--explain`, `--below`, `--kept` and
`rofl load` evaluate the world whole, on one heap; at the reference scale (CLAUDE.md,
*The goal*) that is the 23 GB the owner measured.

**The design the owner agreed** (2026-10-25): a file is scanned into a volume of
its own, the volume is cooled to disk and stays there until a question needs
it. What crosses files is no book (owner, 2026-11-07): the engine finds it from
the rules' keys (the relation, the argument a rule joins at, its value), and a
fact of another file comes as a lemma only where a rule reads it (*Lemma
stages*, above). The `[surface]` book of the earlier design, and the driver
that cooled a volume per file beside it, are gone (2026-11-22): do not route a
corpus, a federation or a split by a book (f_surface_is_replaced_by_lemmas_by_keys). The rest of the design is in
docs/volumes-and-residency.md (why a corpus can stay cold) and
docs/staged-evaluation.md (stages, kept volumes, resume, the planner).
**The question verbs evaluate by levels and cool the units under pressure (above).** The other parts and the harnesses that drive
them, each over `rofl serve`:

| what | how to run it | measured | status |
|---|---|---|---|
| the ingest loop: parse a batch, evaluate, cool volumes under pressure | `node --experimental-strip-types runtime/ingest.ts ROOT SUB N [--batch K] [--pressure F]` (boot and `rules/ingest.rofl`, no JS model) | eslint, 1 426 files: 29.9 s, 1 290 volumes cooled to 200 MB, the world never above 1.94 M facts (docs/scaling-a-corpus.md) | the AST only; the JS model is not evaluated |
| stages that fit a memory limit, each a process over the last volume (a TypeScript driver, to give way to the plan's stages, *Lemma stages*) | `node --experimental-strip-types scripts/stage_plan.ts FACTS LIMIT_MB [--files N] [--run] [--check]` | 100 vscode files in 4 stages equal the whole; a ring of files importing one another is one stage (vscode 223 files) | built (staged-evaluation.md, item 4) |
| an evaluation in pieces of a fixed time, each a process resuming the last volume | `node --experimental-strip-types scripts/vscode_pieces.ts FACTS N MS [--state FILE]` | the same state as one run | built (item 3) |
| a question added above an evaluated lower stage | `node --experimental-strip-types scripts/stage_by_asks.ts FACTS N LOWER,... [kept\|volume]` | 0.38 s against 5.2 s whole at 20 files | built |
| files added to an evaluated world one by one | `node --experimental-strip-types scripts/ingest_by_delta.ts FACTS N` | byte for byte the whole world; ~3x a file's share at 20 files | built |
| a level evaluated at a time, other workers' facts admitted between (for workers) | `rofl serve`: `evaluate` with `wall`, `admit`, `evaluate_on` (below), tests/level_wall.rs | 4 workers over vscode 250: the union is the whole world, the slowest worker 12.5 s against 22.8 s | built; the master and shared volumes are the thread *first evaluation in 5 minutes* |

A scan already lies per file: a world that asks for its own input
(`scan_request`, above) keeps each file's scan under `~/.cache/rofl/scans`,
stamped by its bytes. `rofl scan DIR --out F` does not; it writes one file.

Before a run of more than a few hundred files: say which of these it uses, and
if it uses none, that its world is one heap and how large that heap will be:
the JS model over vscode is linear in the base facts, 0.92 GB at 250 files
without a question, so ~12 GB over the 4 308 files of subset S
(w_reference_scale_in_five_minutes in facts/findings.rofl).

**The nodes as processes, on one machine or several.** The same levels can run in several processes, each
settling the units of its block of files (a node, `ROFL_HELD` files) and the root those over more than one node,
each asking the others for the units it reads: their facts by relation, the planner's counts, a tree, the firings
of a fact; ids come from the root's one counter, so an id names one fact in every process and `why` is the same.
It is harness-driven for now, by `ROFL_FAR=DIR` and `ROFL_FAR_ME=N|root` (docs/knobs.md): a unix socket each in DIR,
or TCP where `DIR/peers` names where each listens. Through `rofl serve`: `{"op":"volumes","session":P,"path":F}`
settles the corpus F by levels over the program of session P (forked) and answers the world's session;
`{"op":"volumes_edit","session":W,"files":[{"at":I,"rofl":TEXT}]}` takes an edit of files by their place, the root
sending it to every node first, and a node is asked without `files`: it waits for the root's next edit and takes it.
Each process settles again only its units the edit moved; what they moved crosses as facts. rust/rofl/tests/far.rs
holds the processes and their edits to the whole world.

## `rofl serve`, the protocol

`rofl serve` reads one JSON request a line and answers one a line. The list of
operations and their fields is the header of
`rust/rofl/src/bin/rofl/serve.rs`; `runtime/port.ts` is the TypeScript client
every harness above uses. Besides the question verbs: `open` (a seed, a kept
image or a volume), `fresh`, `fork`, `load` and `assert` (by delta), `retract`, `edit` (below),
`evaluate` and `resume`, `keep` (an image or, with `volume`, a volume),
`cool`, `cool_many` and `reheat` (a volume by its key prefix, to disk and
back), `view` (what a volume's world wrote above its base), `evaluate` with
`wall`, `evaluate_on` and `admit` (a level at a time), `rows`, `fact`,
`firings`, `cell`, `books`, `holding` (the store read piece by piece),
`inbox` and `dispatch` (adapters, docs/intents.md), `watch` and `unwatch`
(below), `tick`, `state`, `facts`,
`close`, and `spans` (no session: `{"op":"spans","text":MD}` answers `{"spans":[[a,b],...]}`,
the lines [a,b) of a `.rofl.md` the reader reads as sentences, and each prose
line that asks; the VS Code extension cuts its bare cells by it). Any request may carry `"limit":{"ms":n,"bytes":n}`.

**An edit in one request.** `{"op":"edit","session":S,"out":["q(a)","q(b)"],"rofl":"q(c).\n"}` takes the base
facts `out` names out in one pass by delta (what rests on them is overdeleted and what another firing still makes
is derived again, as a kept world takes a changed file) and then the facts of `rofl` in by delta: a file's old
facts swapped for its new ones costs the facts that moved, not a request each. It answers
`{"out":n,"added":n,"touched":k,"full":null|WHY}` (`touched`: overdeleted or derived again). It is refused whole,
the world untouched, when `out` names no fact or a derived one; where the engine refuses the delta (`full` says
why) the world is evaluated whole once, at the end of the request, and a watch is told the same net change
(`changes_by` `whole`). Rust only (rust/rofl/tests/edit.rs holds every edit to the world evaluated whole from
what remains, and its watch to the diff of `rows`).

**A rule out, as a fact goes.** A rule is facts of the kernel's book, and `edit` takes one out the way it takes a
fact out: an entry of `out` written as a rule (a clause with a body) is a rule. It is found by its clause, so its
spacing and the names of its variables need not be the program's; where the program holds two rules that differ only
by their variables, a third spelling is refused and each is named as the program writes it.

    remove:   {"op":"edit","session":S,"out":["p(X) :- q(X), not r(X)."]}
    replace:  {"op":"edit","session":S,"out":["p(X) :- q(X), not r(X)."],"rofl":"p(X) :- q(X), not r(X), not s(X).\n"}
    back:     {"op":"load","session":S,"rofl":"p(X) :- q(X), not r(X).\n"}

Each answers `{"out":n,"added":n,"touched":k,"full":null|WHY}` and a watch is told the net change of the request. The rows a load wrote for it go, every firing of it
is withdrawn, what another rule still makes stays, what rested only on it goes with what rests on that, a negation
over what went now holds, and the program is prepared again without it: one DRed pass, in proportion to what the
rule made, not to the world. A rule back is `load` (or `edit`'s `rofl`: a rule there is loaded, so a rule edited is
the old text in `out` and the new in `rofl`, one request), by delta. Refused whole, nothing touched, when the text
holds anything but rules or names a rule the world does not hold; a row of a rule (`rule[$kernel](r…)` and the
rest) is refused by `retract` and `edit` alike, since one row out would leave the rule running. Where the engine does
not work the delta out, `full` says why and the world is evaluated whole: a rule that aggregates, stages `@next`, or
concludes a lattice, a relation answered on demand or a closure; a world that keeps no witness
(`sealed(provenance)`) or is refused an addition for any reason a load is; a rule outside the cone of `asks`, or
lowered by a declaration. Rust only (rust/rofl/tests/rule_edit.rs, run by CI on every pull request, holds each rule out, and back, and
each refusal, to the world evaluated whole from the program without it, rows and `why`, and the watch to the diff of
`rows`).

**A watch: how a question's rows move.** `{"op":"watch","session":S,"rels":[{"rel":"red","book":"b1"},{"rel":"p"}]}`
answers `{"watching":n}`; a relation without `book` is watched in every book (`book` is what `rows` calls `persp`).
From then on every answer on the session (whatever the op: `assert`, `load`, `retract`, `edit`, `inbox`, `reheat`,
`evaluate`, a read that evaluates a world left dirty, an answer that came back from an adapter) carries
`"changes":[{"rel","book","added":[ARGS...],"removed":[ARGS...]}]`, each `ARGS` a row's `args` as `rows` writes
them, for the watched rows whose holding changed since the last answer, and `"changes_by"`: `delta` (the change
was taken by delta, and what the watch paid is the facts of its relations the delta touched), `whole` (the world
was evaluated whole: every derived fact of the watched relations was touched, the cost of a diff), `diff` (a
watched relation is answered from a structure, a tree's closure or an alias, whose rows are read and compared
with the last read) or `lost` (the world's store was replaced by a path that did not carry the watch: read the
relations again). Both are absent where nothing moved. A row taken out and derived again is no change.
`{"op":"unwatch","session":S,"rels":[...]}` stops those (without `rels`, all). A watch keeps its selectors and,
for a relation answered from a structure, its rows; nothing else (src/watch.rs; Rust only, rust/rofl/tests/watch.rs
holds every answer's changes to the diff of `rows` before and after).

**The profile of an evaluation** is the book `profile`, written by the Rust engine after an evaluation in which a rule reads
one of the relations below there (the book is shared with rules/profile.rofl, whose relations do not ask for it), and read in the round after (as a scanner's facts are: `Session::profile_wants`, `Eval::profile_text`).
A world that reads none pays nothing, and a world given profile facts (another world's, the reflection over it) is written none: the profile it holds is read as it is. Per rule `R` (its id, as `premise_lit` names it): `fires[profile](R, N)` firings,
`conc[profile](R, N)` solutions concluded, `fresh[profile](R, N)` rows that were new, `fresh_whole[profile](R, N)` of them those new at the rule's whole firing, `again[profile](R, N)` solutions that added nothing, neither a row nor a witness (where witnesses are kept a solution not new is mostly a new witness, and this is the waste), `delta_fires[profile](R, N)`
firings solved news first, `activation[profile](R, I)` the place of its firing over the whole store in the run's sequence of them (from 1: at that firing a relation is live only where a rule concluding it fired whole before, or it is a closure), `order[profile](R, At, Order, plan | greedy)` the order the rule was solved in on the news at
written position `At` (0 the firing over the whole store), as a `$cons` list of written positions, and whose it was (below,
*The plan as facts*), `written_order[profile](R, Why)` why the planner kept the rule in written order (
`aggregate`, `closure`, `lattice`, `demand`, `negated_demand`, `threshold`, `next`, `one_premise`, `naive`); `lattice`
means the rule reads or concludes a lattice relation, so a rule beside a lattice that touches none is planned as it
would be without it. Per premise
`K` (its written position, from 1, as `premise_lit` counts it): `width[profile](R, K, N)` partial rows that reached it, `width_at[profile](R, At, K, N)` the same by the news position `At` the firing was solved from (0 the whole evaluation; a plan is given per `At`, so the refine loop judges it by these),
`read[profile](R, K, N)` rows read from the store there, `yield[profile](R, K, N)` rows that left it,
`widest[profile](R, K, N)` its widest single read. Per relation of a user's book: `rows[profile](Rel, Book, N)` live rows (by levels, those of every unit summed with the reader's)
and `distinct[profile](Rel, Book, Pos, N)` the distinct values at argument `Pos` (from 1), the planner's own measure; a
relation a rule reads and nothing holds is censused with 0 rows and 0 distinct, so a plan knows it is empty; a constant a rule writes in a column is censused as `selects[profile](Rel, Book, Pos, Const, N)`, the rows that hold it, since the column's average misses the skew a constant picks. A premise writing constants in two columns or more is censused as `picks[profile](R, K, N)`, the rows that hold them all, since the fewest of its columns misses their conjunction.
**The heap** is the one part that is not: a world with a rule that reads `bytes`, `peak_bytes` or `peak_rule` there is
written `peak_bytes[profile](heap, B)`, the most the `rofl` binary's counting allocator held during the evaluation,
`peak_bytes[profile](resident, B)` the most of the process that was resident (`getrusage`), `peak_bytes[profile](Part, B)` what each part held at the last check where the heap had grown by a sixteenth (the store's
`recs`, `args`, `tup_*`, `by_key`, `idx`, `wit`; the names `h_*`; `heights`), `peak_bytes[profile](unaccounted, B)` the
rest of the heap then (partial solutions, a walk's own tables), `peak_rule[profile](R)` the rule firing at the peak where
one was, and `bytes[profile](Part, B)` the parts at the end; models/engine/memory.rofl reads them as `mem_peak`,
`mem_end` and `mem_peak_rule` beside its forecast. Without asking: **`peak:` on stderr** of `rofl load` and `rofl ask`,
where the heap passed a gigabyte, says the same in one line, the largest six parts first (vscode at 250 files with
witnesses, the whole world: `peak: the heap held 3776 MB (3135 MB resident at most); at 3685 MB: wit 1276, idx 500, unaccounted 499, recs 384, args 256, by_key 256 (MB)`).
A world settled by levels (`rofl ask`'s default over a corpus) says the process's peak alone, the highest any unit
saw the heap: a unit is gone with its parts when it is done (the same 250 files:
`peak: the heap held 1825 MB (2298 MB resident at most), while the units were settled`; 750 files: 3943 MB and
5110 MB, the units done cooled to disk past a quarter of the memory the process may use; resident is above the heap
there because a unit read back from disk is resident and not of the heap).
A part is what was asked of the allocator, a vector's whole capacity with it; a capacity never written is not resident,
which is why the heap is above the resident peak (reserving the witnesses' vectors whole beforehand moved the resident
peak by nothing). They vary with the allocator: no golden reads them.

**What an evaluation cost**, in the units of the walls: `rofl load` says on stderr `cost: 892 steps, 961 rows at
peak`, the steps of every evaluation of the run (its rounds and ticks included; what `--budget` bounds) and the most
rows the world held (what `--space` bounds). It is said with the state: a run that answers a question (`rofl ask`, `--ask`, `--why`) says none, and a world
opened from a kept file evaluated nothing and says none. The
two repeat from run to run, so they are blessed: `golden_cost(World, Steps, PeakRows)` in facts/goldens.rofl, and
`npm test` is red on a world that took other steps or rows (`cost: steps 892->901, peak rows 961->961`).
Rows read are deterministic, so the same world profiles the same on every machine; no time is written. The numbers are
the evaluation's before the profile's readers ran, and are written once per session. examples/profile/chain.rofl asks
the questions a rule's author asks of it (a rule kept in written order, a premise that scans where it should look up, a
rule fired once per round); the TypeScript engine writes no profile, so a world that reads it is Rust's alone
(`check_opt(W, one_engine, rust)`). **The kernel's own program is profiled with the world's**: safety.rofl judges every world in an
evaluation of its own (`Eval::safety_answer`), and that evaluation's profile is written to the same book, its rules named
`program[profile](R, safety)` with `kernel_head[profile](R, L)` and `kernel_premise[profile](R, K, L)` their reflection
(the kernel's rules are in no world's `premise_lit`; a builtin premise is written `$builtin(Op, $nil)`, an aggregate
`$agg`), and its relations censused under the book `safety`, so a hypothesis pack judges the kernel's rules as it
judges the world's; its text is built only when the profile is asked, from the kernel's evaluation kept for it, so a world that asks no profile pays nothing for it. A question meant for the world's rules alone joins `concludes(R, _)`, as examples/profile/chain.rofl does. The plan pack plans none of the kernel's rules (`pl_own(R) :- program[profile](R, safety)`): the engine obeys no plan there, and planning its 213 rules cost a small world twice its time. That is how the kernel's quadratic was
found (f_a_lattice_beside_the_js_model_trips_the_kernel_safety_budget): a lattice beside the JS model made
`unw_reach` close the whole lattice-edge graph, 445 036 rows read of 2.3 million in the run.

**The hypotheses over the profile** are models/engine/profile.rofl, a pack loaded beside any world (`rofl load
models/engine/profile.rofl WORLD...`), everything it says in the book `profile`. Verdicts on a rule `R` or its premise
`K`: `scan(R, K, Rel, Read, Out)` a premise that read more than three times what it let through, with `scan_why(R, K,
small_relation | selective)`; `rescan(R, K, Rel)` a premise read whole on every firing (read = fires x rows);
`rederives(R, Conc, Fresh)` a rule most of whose conclusions were known; `barren(R, Read)` a rule that read and
concluded nothing; `hot(R, Pct)` a rule that read a quarter or more of all rows read. Forecasts of a head's size from the
shape of its rules and the `rows` and `distinct` of what they read, each an upper bound: `forecast(Rel, N, projection |
join | product | closure | chain)`, judged by the head's `rows`: `forecast_off(Rel, Kind, N, Actual)` where the head
holds more (the hypothesis is false), `forecast_loose(Rel, Kind, N, Actual)` where it holds under a quarter. `growth(R,
per_row | per_round | kernel)` is the class of a recursive rule, which only two runs of different sizes judge
(rust/rofl/tests/profile_model.rs). The pack's own rules are profiled and left out of what it says. World
`profile_model` over examples/checks/profile-hub.rofl (a chain, a hub, a ladder, each planted for one verdict or forecast),
Rust only.

**A delta as facts** is the book `delta`. It has no command yet: a harness sets `ROFL_DELTA_FACTS=FILE` on a
`rofl ask` that takes a kept corpus by delta, and the engine writes there what the delta did (`engine/meter.rs`),
counts and no time: per relation `out[delta](Rel, N)` facts taken out with what they rested on, `kept[delta](Rel, N)`
facts that lost a firing and stood on another, `back[delta](Rel, N)` facts taken out and derived again,
`tries[delta](Rel, N)` attempts to derive one again; per rule `whole[delta](R, Head, N)` times it was withdrawn and
fired over the whole store and `keyed[delta](R, Head, N)` times it was asked again at the keys a change named; `seed[delta](Step, Cause,
Rel, N)` the facts a step began taking out and what began it (`removed`, `negation`, `nearest`, `tree`, `whole`, `keyed`),
`walked[delta](What, N)` the records a pass over a whole store walked, `spent[delta](What, Ms)` the time of each part of the delta (the one fact that differs from run to run; `time_unforeseen[delta](What, Ms, Pct)` is a part of a twentieth of the time or more whose rules read no row), `read[delta](Step, R, Head, N)` the rows rule `R` read in a step, the delta's weight (`heavy[delta](Step, Head, Rows, Pct)`
names what reads a twentieth of it or more); per
step `step[delta](takes_out|takes_in, N)` and `moved[delta](Step, Facts)`. An edit taken by the units of a world by
levels writes its times (`spent`) and what it walked; the model's hypotheses about copies laid between volumes judge
a mechanism that is gone (`f_levels_are_the_one_path_by_volumes`).
models/engine/delta-model.rofl holds the hypotheses, each a forecast from the shape of the rules and a verdict against
these facts: loaded beside the rules of the world and the file, with no corpus (it reads the reflection), it answers in
seconds `whole_held[delta](Head, R, Rel, N)` (an aggregate whose key a change of `Rel` does not name was fired whole,
as forecast), `returns_held[delta](Rel, Out, Back)` (a relation recursive with itself went and was derived again),
their `_off` (the forecast was false) and `_unforeseen` (the delta did what no hypothesis says).

**The plan as facts** is the book `fixpointplan`: `plan[fixpointplan](R, At, Order)` gives rule `R` (its id, as
`premise_lit` names it) the order to solve its premises in when fired on the news at written position `At` (0 the firing
over the whole store), `Order` the written positions of every premise as a `$cons` list, from 1. The engine takes the
order as it is, whatever its own estimate says, once it holds up (whether a round fires from the news in that order or
in the written one stays the engine's choice, costed over the given order as over its own: taken free, a given order
fired from every news row where the written firing was cheaper, 296 319 rows greedy against 7 381 348 given for one
order of member_value at 250 files), once it holds up: every premise once, the news first, a negation after what binds
the variables it shares, a builtin after one of the sets that run it and where the written order has it. A fact that does
not hold up is left alone and the greedy order is built; a rule kept in written order (`written_order[profile]`) reads
none. The profile says which order was taken and whose it was (`order[profile]`), so the width that order cost
(`width[profile]`, the partial solutions each premise was solved from) judges the fact. examples/checks/plan-given.rofl
(world `plan_given`, Rust only) is the world where the greedy order loses: `out(X, Y, Z) :- a(X), b(Y), c(X, Z), d(Z, Y)`
reaches its premises with 1 + 9 + 90 + 900 partial solutions as the planner orders it (b first, then a) and 1 + 10 + 100 + 100 under the
fact `plan[fixpointplan](r815c0a08, 0, $cons(1, $cons(3, $cons(4, $cons(2, $nil)))))`. The pack that computes the plan
from a profile is `models/engine/plan.rofl`, loaded beside models/engine/profile.rofl, the rule files and the measured
world's profile **in a world of its own** (the reflection reads the measured world's `activation`, and a plan computed over
another world's schedule is a plan for the wrong firing): it costs every order of each rule's premises (a rule of two to seven; an order is a number in base 9) by the engine's own fanout law, the added premise's rows over the distinct values of the columns the premises before it bind, taken together (the census's per column, multiplied and capped at the rows), a declared `function` whose key is bound one row, a premise sharing nothing its rows, a premise holding nothing zero; the cost of an order is the partial solutions each premise is solved from, summed, and the cheapest is `plan[fixpointplan](R, At, Order)`, At 0 and, for a recursive rule, each news position, with `plan_cost[fixpointplan](R, At, C)` the width it forecasts. The firing at 0 is costed in two phases: the full phase, where a premise's rows are those live at the rule's `activation` (base facts, a closure, or a relation a rule fired whole before it concluded, which it did only where every premise of its own was live then, recursively; an alias where its source is, where the world reads it from the source, and as any rule's conclusion where witnesses are kept and its rule fires; a rule whose book is a variable concludes in every book it is read in, productive where its premises are live in that book; a live premise's rows bounded by its base facts plus what the producers fired before concluded, `conc`, summed), else its `base`; and the delta phase, the store as it fills (`rows`), which decides where the full phase ties (every order from an empty premise costs one). In the rounds a rule fires only on the facts its whole firing did not see (the store's length at that firing is its watermark); a relation with a revived fact is delivered whole. A rule whose premises are news at two places fires once from each, and the premise before the one fired from reads the store less this round's news there, so a solution with news at both is found once. A reader of a closure whose tree is empty at its activation (its edges concluded by a rule activated later) fires whole again on the round the tree is complete, under the same order: a third phase, `refire`, judged at the last edge rule's activation, is added to its full cost, a closure is live where its edges are, and where the two firings want different orders no plan is written, since the engine plans each from the live sizes and one fixed order loses to it. The independence estimate folded over sets under a lattice min (a shortest path over the subsets, dividing by the most distinct of a shared variable) was the hypothesis before it and lost to the greedy order where the data is skewed, and the pessimistic end (the fewest distinct) raised every cost alike and moved no choice. The
world is then run with those facts and `width[profile]` judges them. Over plan-world.rofl (world `plan_dp`) it finds b,
d, c, a for `out` and `alt` alike at a forecast of 208, under the hand-given 211, and the world measures 210 under it
(rust/rofl/tests/plan_dp.rs). It is the second of the two modes the owner asked for: reflection in a world of its own,
the answer in the world as it is. `npm run refine -- <files> [--out F]` runs the loop once (scripts/refine.ts): ask,
with a meter beside the world, for the order and width of every rule and for the profile itself; reflect, the two packs beside the rule files (those with a `:-`, and `@` lists) and the profile written as facts, without the data (the pack reads the reflection of the rules and the profile's numbers; a lattice beside the data had the world solved whole again, and the reflection at 250 files of vscode did not answer in 900 s); refine,
the plan facts written to F (or stdout) to be loaded with the world from then on; ask again, the width under them. The first ask, the measure of the world as it is, is kept in .cache/rofl under the hash of the files, the engine binary and the meter (scripts/keep.ts), so a run of the loop over an unchanged world pays the reflection and the measure under the plans alone. The
report on stderr sets before, forecast and after side by side per rule and marks `worse` a plan that cost more than the
order it replaced: that is the estimate's hypothesis false there, and a finding, not a thing to hide. `-- --check`
runs it over plan-world.rofl and judges it. The reflection world asks its two answers alone (`asks(plan)`, `asks(plan_cost)`), and the plan pack's estimate saturates at 10^15: integers are i64 and a product past them is an `arith_overflow` hole, which made every plan a shrug at 250 files (f_the_reflection_at_the_reference_size_overflowed_and_shrugged). Measured 2026-11-01 at 250 files of vscode: the world 88 s, the reflection 45 s. The reflection runs under walls of its own (the packs' world is 2^N x N rows
per rule of N premises, past the default space at the JS model's size) and a partial answer stops the loop with its
text. The facts it writes are the plans the measurement confirmed, the rules whose width fell; a plan that cost
more is in the report and never a fact (keep or revert, per rule), and the last line counts planned, kept, worse and
how many forecasts came within 2x of the measure, and the line after it what was computed and thrown away, before and with every plan: partial solutions dropped at a premise (`width` less `yield`) and solutions concluded that were not new (`conc` less `fresh`), with the wall time of each run beside them, since the aim is both at zero only while the clock falls too. Every run of the loop is under walls of its own (`--space 200000000 --budget 20000000000`), the reference world being past the default space. Measured over the JS model on vscode mini (2026-11-01): the
independence estimate loses to the greedy order on most rules the data's functional dependencies touch
(f_the_join_order_is_a_fact_the_engine_obeys), so what the loop keeps there is the few it confirmed. The agent's skill for the loop (when to run it, how to read the report,
where the facts live) is .claude/skills/refine-plan/SKILL.md.

**What a world holds, forecast from its rules.** Two more packs read the same reflection as plan.rofl, in a world of
their own beside models/engine/profile.rofl, the rule files and a measured world's profile, and have no command yet:
`models/engine/sols.rofl` (`sols_bytes(now|flat, T)`, `sols_blocks(now|flat, T)`, `sols_widest(R, At, K, W, B)`: the
partial solutions a join makes and the widest level it holds, from the variables each premise is reached with in the
order the profile names, times `width_at`) and `models/engine/memory.rofl` (`memory(K, T)`: the witnesses, their nodes
and premises, from `conc` less `again` and the premise count; and the pattern indexes, from the columns each premise is
reached with, the relation's `rows` and the partial rows that asked through them, `idle_*` those asked by one at most).
The profile to read is a world's own, dumped with a rule that asks for it (`refine_profile(Rel, A) :-
asserted_by($fact(Rel, profile, A), _, _).` beside one that reads a relation of the book, as scripts/refine.ts writes
it). At vscode 250 files the witnesses were forecast 13.63M against 13.56M stored, and the pattern indexes matched the
engine's on 555 of its 622, 95% of their bytes (f_the_memory_of_a_world_is_forecast_from_its_rules). The agent's skill for an engine change priced this way first and measured after is
.claude/skills/forecast-engine-change/SKILL.md.
**`hot:` on stderr** is the engine naming a rule that reads far more rows than
it concludes, while it runs (`engine/cost.rs`): the rule, the premise it is
reading and the binding. A rule is hot when it has read more rows than the world
holds facts as it stands and the most of any rule, and again at each doubling;
no number is set. By levels each unit says its own, and once the units are
settled the world says the rule that, summed over them, read more than the
world (`..., summed over the units it fired in`). It is a diagnostic for the
rule's author, not an error; docs/optimising-a-world.md is what to do about it.
`evaluate` returns the same as `hot`. The profile (*The profile of an
evaluation*) is the units' sum too: a world by levels that reads it stays by
levels, and the rules that read it are fired by the reader once the units are
settled.
