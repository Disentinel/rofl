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
rofl ask    'reaches(a, X)'      boot.rofl world.rofl    # the rows, one per line; --json as `rofl serve` answers, --sarif as one SARIF log
rofl why    'reaches(a, c)'      boot.rofl world.rofl    # what proves it
rofl why --all 'total(a, 7)'     boot.rofl world.rofl    # every member of every cell
rofl why --summary 'reaches(a, c)' boot.rofl world.rofl  # for a reviewer: the fact, the source lines the proof touches in order (File:Line and text), the negations counted
rofl whynot 'reaches(c, a)'      boot.rofl world.rofl    # what stops it: the nearest failure; --depth N --nodes N bound the walk
rofl whynot --all 'reaches(c, a)' boot.rofl world.rofl   # every failure the walk met
rofl excise 'calls(a, b)'        boot.rofl world.rofl    # what taking the base fact out changes: - gone, + new
rofl load                        boot.rofl world.rofl    # the whole state: every fact, one line each, sorted; --ticks, --retract, --below as well
rofl load --kept F               boot.rofl world.rofl    # raise the world: evaluated and kept at F (or found fresh there), one line of what it holds, no state
rofl ask 'calls(A, B)' --out V   boot.rofl world.rofl    # the rows asked, whole, written at V as a volume of facts (column form), not printed
rofl explain [--ask L] [--json]  boot.rofl world.rofl    # which rules the evaluation spent itself on, where each is written, and a rewrite
rofl bugreport VERB ARGS... > report.md                  # the command run fresh with its trace, reported with your words and paths hidden (*A bug report*)
rofl down                                                # lower every world a question verb left live (`rofl mesh --live`), a busy one too: its process, what it held and was at
rofl checkpoint drop F...                                # take out the state a stopped run left at F (--checkpoint F, or F.layers for --kept F)
rofl serve [FILE...]                                     # one JSON request a line, one answer a line; the files are session 1
rofl render --out DIR            world.rofl ...          # the sentence form
rofl render --out DIR            world.rofl.md           # back into rules: DIR/world.rofl, DIR/world.phrases.rofl, the report on stdout
rofl nb [--cell N] [--all]       notebook.rofl.md        # run a notebook, printed as `npm run nb` prints it
rofl adapter mcp COMMAND... | URL [KEY...]               # the adapter book of an MCP server, over stdio or HTTP (docs/intents.md, phase 5)
rofl adapter openapi SPEC [KEY...]                       # the adapter book of an OpenAPI document, JSON or YAML, a file or URL (scenario 6)
                                                         # a KEY is HOW[:NAME]=ENV: bearer, basic, header:NAME, query:NAME, client_credentials:TOKEN_URL; or login:ISSUER
rofl adapter login ISSUER [CLIENT_ID]                    # a person signs in at a browser (OAuth 2.1, PKCE); a book's login key sends that token
```

`rofl --help` is the short way in: the two code models, what each cost on 2 GB, the kept world; `rofl VERB --help`
is that verb's flags and the sections of this manual to read (rust/rofl/src/bin/rofl/help.txt).

A question verb is `rofl load` with that one question, so every flag of
`rofl load` applies to it (`--ticks`, `--budget`, `--space`, `--strata`,
`--retract`, `--below`, `--kept`). `rofl load --ask L --why L --whynot L --excise F`
asks several in one run, the answers in that order with an empty line after
each, and evaluates the cone of those questions as a question verb does (an
`--excise`, `--kept` or `--out` needs, or keeps, every rule).

**A program refused for a cycle says where it is written.** Under `program rejected: nothing on the cycle a -> b -/-> a
can be settled first` (or an aggregate that reads its own conclusion) come the rules of one such cycle, each by its file
and line and each reading the one after it, and then the rules every such cycle goes through: before the last of them
was written there was none, so the change that made it is one of those, and not the first aggregate of the library it
passed through.

**A why over a corpus answers, or says where it stopped.** It walks the proof with a stack of its own, as deep as the
derivations go, and reads what the proof goes through, from the kept world in place. Each fact is told by its lowest
derivation where at most a million facts are read to rank them; past that by the first one found, which read only what
was derived before it, so the proof is whole and perhaps not the shortest, and its last line says so: `[perhaps not the
shortest: a limit of 1 M facts read to rank derivations ended the search ...]`, `h=?` where a height was not reached
(exit 0). It is close: of 30 facts of the value walk over 399 files of vscode told both ways, 22 proofs are as deep and
the others at most 29 % deeper (2026-12-24). One
answer tells 64 MB of text; a longer proof ends in `[partial: the proof is longer than the 64 MB one answer tells; it
goes on with: why F]` with the question that goes on from there, exit 5. Over 2405 files of vscode with `@js`
(2026-12-23, 19 GB kept) a `why` through the value walk takes 26 s, a `whynot` 15 s; before, the first overflowed the
stack or met the memory wall.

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

**Below a cut, a whynot walks the world as it stands.** A world that cuts a book (`cut[fixpointplan](Book)`,
*Lemma stages*) is evaluated on mesh, which keeps the cut book whole: the mark says which facts are lemmas, it drops
nothing. So a walk of the lower stage's rules reads the facts it was proved from, and the text is the one of a world
with nothing cut. (The engine before mesh dropped the cut book and thawed the file to walk it, `explain_thawed`;
deleted with it in 2.0, 2026-12-11.) TypeScript evaluates the world whole and cuts nothing.

**An open whynot over a corpus is a table of files.** Asked of a world over files (node ids `n<16 hex>_`) with a variable in the question,
a literal that holds answers `L holds: N answers in F of G files`, then the
files that hold most with their counts and the first that hold none
(twelve of each), nothing walked. A file is named by its
node prefix (`n` and 16 hex digits), an answer is of the file its first node
names. **A row opens with `--in NODE`** (a node of the file, or its prefix):
`rofl whynot 'dead(F, E)' --in n0123456789abcdef ...` walks the question in
that file alone, the candidates of the other files not followed, and closes with `K answers in this file`;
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
A variable may stand inside a term, `u(f(X))`, and in a question it is asked like any other. What the kernel writes of
an evaluation only where something reads it (`derived_by`, `asserted_by`, `dominated_by`, `agg_cell`, `agg_member`,
`lattice_member` and their kin) is written for a question too: the world is evaluated again with a reader of it, so such
an ask costs an evaluation. Under `sealed(provenance)` no row of it is kept, and the ask says so: `[partial: the world
says sealed(provenance), ...]`, exit 5, never `(empty)`. After ticks
`rofl load --ticks N --explain` tells `derived_by` of every tick it ran, and so does a session of `rofl serve`: it keeps
none of them, and evaluates the ticks again from what its journal says it was told, so a session of any length holds no
more for it, and asking costs the ticks before (500 small ticks, 13 s). A question that names its tick,
`derived_by(F, R, 3)`, costs the ticks up to that one. A session opened from a seed or an image has no such journal: it
tells the tick it stands at, says `"partial":true`, and in `"short"` which ticks are missing and why. An excise of a
world that a budget stopped, before or after the fact is taken out, says `[partial: a world stopped at its budget, ...: what is said to go may still hold]`, exit 5.

**An empty answer is never a typo.** Where an ask comes back empty, `rofl` reads the files again: a name no rule
concludes, no fact has and no `edb(NAME)` declares, a number of arguments or a book the relation does not have, is
refused (exit 4, `"ok":false`), with the nearest names. So is a question every rule of which reads such a relation,
however deep, with the rule and its file:

```
$ rofl ask 'typo(F, A)' my.rofl
error: typo can hold nothing over these files:
  there is no relation resolvez: no rule concludes it, no fact has it and no `edb(resolvez)` declares it; the nearest: resolves(_, _)
    read by typo(F, A) :- resolvez(C, F), callee(C, A).  (my.rofl)
```

What the files alone refuse is refused before the world is evaluated, and so is a `why` of a literal with a variable left
open, with the `rofl ask --json` that gives its rows.

`(empty)` then means the relation is there and holds no such row. A table your facts may leave out is declared,
`edb(NAME).`. It is not said where a scan or an adapter of the world may bring the relation, and it does not see two
arguments put in each other's place (src/bin/rofl/cannot.rs).

**An answer names the place of each node.** A value of a row that the world's
plan places (`site[fixpointplan](at, tree)`: `at[tree](N, File, Line)` in the JS
and Rust models, the one a lemma is placed by) is said by its place in the stead of its id, `V: File:Line  text`,
under the row's other bindings (a value handed to a call, in `passes`, by its own text and not its line; code outside every
function, as `the module itself`); `--json` and `rofl serve` carry the id, which the next question may name:

```
F = fs_mutation
  S: vs/base/node/pfs.ts:412  return promisify(fs.utimes)(path, atime, mtime);
```

The line's text is read from the file as named, else from the path a file of
facts says its scan read (`-- reads: PATH`, which `rofl scan` writes at its head);
where neither is found the place is `File:Line` alone. `--json` and `rofl serve`
carry the same as `"places": {"n…": {"file", "line", "text"}}` beside the rows,
which keep the ids. It costs one index probe for each distinct value and the read
of each source named; mesh keeps a cut book, so the site's rows are in the store
(`Eval::sites_of`). **`ask` takes one literal**: a join (`a(X), b(X)`) is refused
with what to do instead, a rule in a file of the world (`q(X) :- a(X), b(X).`)
asked as `q(X)`.

**A call graph by name, each call at its place.** `@js` answers the questions an agent asks of a call graph
by a function's name, so that no answer has to be looked for with grep:
`rofl ask 'callers[code]("f", Site, Caller)' @js code.rofl` is every call of a function named f (a free function
and a method alike), the site and the function it stands in (a file's program at its top level), and
`rofl ask 'callees[code]("f", Site, Callee)' @js code.rofl` every call written in a function named f, its callbacks
included; `rofl ask 'uses[code]("f", Site, User)' @js code.rofl` is those calls and every place f is written as a
value and not called (`retry(f)`, `{ getUrl }`, `o.x ?? f`), which is what a change of f touches. A method call goes by the
objects that come to its receiver, never by the receiver's declared type. Where none came the call is said unknown, with
where the value was lost: `unknown_call[code](Site, Why)`, Why one of `param`, `field(K)`, `result(Call)`, `other`, a bare `f()` alike; and
`callees_unknown[code]("f", Site, Why)` is those written in f, a package not scanned among them (`package(S)`); and
`callers_unsure[code]("f", Site, Caller)` is those of them whose receiver's type allows an f: a list to look through, not
an answer. A receiver often comes from the tests: scan them too. All of these are
nodes, so each is said at `File:Line` with its line's text, and in `places` of `--json`. Over
excalidraw's packages without tests (549 files) `callers` of `mutateElement` is 181 calls in 44 files, where
`calls_in` (by file and the caller's name, no line) said 34 files: it leaves out a call made in a function that has no
name. A name that holds what a call gave back is asked as a function's name too
(`updateScene = batched(fn)`, `const save = useCallback(fn)`): who calls it, what the function written in the wrapper calls,
where it is. A method of one type is asked as `"Type.f"`: `callers[code]("StorageDriver.delete", Site, Caller)` is every call
that may run the delete of StorageDriver or of a class below it, and none of a `delete` of another type; the receiver
is known by its values or its declaration, a field a constructor is handed (`@IFoo private readonly foo: IFoo`), and
what a factory's base returns (`getCurrentDriver(): TDriver` of `DriverFactoryBase<StorageDriver>`). Where a setting
or an environment variable goes is `config_use[taint]("STORAGE_LOCAL_PATH", Read, Use)`: each read (`process.env.X`,
`config.get("X")`, `getValue("update.mode")`, or a helper of the program that reads the
name it is handed, `env("X")`, `requireEnv("X")`) and each call it is handed to, also in a file that imports what it was kept in, comparison that tests it, and field of an
object it was put in read back (`this.options.storagePath`). A global or a library's member is asked by its name the same way (`callers[code]("fetch", Site, Caller)`,
`"setTimeout"`, `"requestAnimationFrame"`, `"setItem"` or `"localStorage.setItem"`, from `api_at[effect]`), and `callees`
names such a call by that name. `effect_of[effect](F, E)` names each function that does E itself (`direct_effect[effect]`) or through
its calls (`transitive_effect[effect]`), at its declaration; a function that runs what it is handed (`promiseTry(fn)`, `executeAction(action)` running
`action.perform()`) passes on only what each call hands it: over excalidraw's packages `effect_of(F, net_request)` was
378 functions through promiseTry and is 246 (157 -> 28 outside the generated woff2 glue).

**Everybody above a function is one question**, `rofl ask 'callers_all[code]("f", Fn, How, Site, Caller)' @js code.rofl`: at Site, in
Caller, Fn is run, and Fn is f or a function that leads to f, any number of calls up. How is `runs`; `later` where Fn is
handed on to be run after the call (`setTimeout(Fn)`, `p.then(Fn)`); `hands_over` where it is handed to code of the program that runs it;
`one_of_many` where the call runs whatever its function was handed or keeps (`new ctor(...args)` of a factory, `listener(e)` of an emitter):
the climb goes on from the one who handed Fn over and not from there, or above most functions of vscode stood 17 000 others. f is what `callers[code]` takes (`"StorageDriver.delete"`, a
global), or the place of one function, `at("src/a.ts", 12)`. The answer is a tree: each root a function so named, under it
the calls of it, under each the calls of the function that call stands in (`<-`). A function is opened once, at its fewest steps
from the root, and `(^ said elsewhere in the tree)` where it is met again; tests come after the program's own code:

```
src/unify.ts:398  export function fromJson(text: string): any {
  src/store.ts:1149  const d = fromJson(json);  <- 1148  static restore(json: string): Store {
    src/api.ts:229  r.store = Store.restore(json);  <- 226  static fromSnapshot(json: string,
```

The tree is cut at 12 calls of one function and 120 lines, the nearest steps kept. It says so: `… 4 more above it` where a branch was cut,
and under the tree `CUT: 120 of 1962 branches are said`, with the functions nothing calls (the tops) and how to go on, by a place.
`--json` has every row. Calls that may run one of these by the type of their receiver alone are under NOT KNOWN
(`callers_all_unsure[code]`). Over 2405 files of vscode the first question takes 84 s, the evaluation of the world, and the next ones, of any
function, 3 s from the kept world. A model declares such a tree of its own relation, `tree_of[fixpointplan](callers_all, code, 1, 4, runs,
one_of_many, "led_from[code]($1, F)").`: the relation, its book, the columns (from 0) a branch grows from and leads to, the value that goes unsaid,
the one the climb stops at, and the question that names the roots.

**What grep would add is said under the answer.** An agent that has the rows greps the name all the same, to see that
they are all (8 of 12 fresh agents, 2026-12-24; facts/findings.rofl, f_an_answer_says_what_grep_would_add). So
`callers`, `uses` and `callers_unsure` of `@js`, `@rust` and `@cs/software/code/graph` close with it: every line of the git repository
that writes the name as a word (`git grep`, tracked files and new ones), less those the rows and the definitions hold,
counted by what stands there: a call with no row, another function's call of the same name, a definition, a value, an
import, a string, a comment, a file of another language, each apart where the scan left the file out. Calls, values and
strings are listed with their lines (12 of a kind, 40 in all), the rest by file:

```
text: "multi_line_with_matcher" is written on 15 lines in 2 files of this repository: 14 in the rows above, 1 of its definition. grep finds nothing more.
```

A file is named by the path that opens it from where the question is asked, though the scan named it from the directory it
scanned (the `-- root:` line of its facts); a question may name it either way
(`unused_export[code](N, "packages/core/src/months.ts", At, How)`), and a file no scan read is said on stderr. A question
that names only libraries the project's world already reads (`rofl ask Q @js`) is asked of that world.

**What the model does not know is said under the answer**, so that `(empty)` never stands for "there is none" where it is "not
known". A model declares which question is short by which, `short_by[fixpointplan](callees, code, "callees_unknown[code]($1, AtCall,
Why)", "what the rows are").` (`$1` the first argument as asked), and one `rofl ask` asks both and prints the second as
`NOT KNOWN, N: ...`, up to 12 places and the question that lists them all; `--json` carries it as `"unknown"` (`question`,
`says`, `vars`, `rows`, `places`). In `@js`: `callees`, `effect_of`, `transitive_effect`, `area_of`, `direct_effect`, `throw_out`,
`throw_caught`, `caught_by`, `tainted`. Nothing is printed where the model knows all. `rofl load` and `rofl serve` do not do
it: ask the relation named.

**The lines around a row are said under it**, for an agent opened the file for them after a right answer (36 of its 109
steps on 12 tasks, 2026-12-24). Up to 40 rows, `callers`, `uses` and `callers_unsure` of JS, TS and Rust say a statement
over several lines `whole` (280 letters), and what it stands `under` in its function, outermost first: an `if`, a loop, a
`case`, a `match` arm, a callback, the condition or the arguments it is written in, and a `try` with what its `catch` does.
An early `return` above is not said, nor what the caller itself stands under. It is read from the text, by its brackets.
A call under `text:` that has no row (its file is outside the scan) says the function it stands `in` and the same lines, tests
aside. `throw_caught[error]` says each `catch` too, and throws that come to the same places stand one under another:

```
Site: packages/excalidraw/components/App.tsx:10865  return await this.initializeImage(
  Caller: packages/excalidraw/components/App.tsx:10863  placeholders.map(async (placeholder, i) => {
  whole, to line 10868: return await this.initializeImage( placeholder, await normalizeFile(imageFiles[i]), );
  under: 10864 try, caught at 10869: catch (error: any) { this.setState({ errorMessage: error.message || t("errors.imageInsertError"), }); return newElementWith(…); }
```

A row says `runs:`, the place of the function it runs, where several have the name. `unused_export[code]` says at each row
where the name is still written: in its own file, in no other, or on which lines; an export whose name code outside the scan
writes is listed apart, under NOT KNOWN TO BE UNUSED. `--json` carries it as `"text"`. Nothing is said outside a git
repository. What is written with a name put together at run time (`ns['x' + name]`) neither the model nor grep finds: where
the module of a JS definition is read whole, the answer says on which lines.

**A definition is answered with its text.** `rofl ask 'defined[code]("f", D)' @js code.rofl` is each function,
method, class, interface or type named f. A model's plan says which question is answered whole
(`whole[fixpointplan](defined, code, span, tree)`: the nodes of an answer of `defined[code]` are placed by
`span[tree](N, File, Line, Body, End)`, which oxc's scan gives by `end[ast_oxc]`), and such a node is said as
`File:Line-End` with its lines under it: whole up to 30 lines, else its signature (the lines up to where its body opens)
and how many lines follow; `--json` carries `"end"` beside `"line"` in `places`, the lines in `"text"`.

**A function is found by what its body does** (domains/cs/software/code/js/rules/js-search.rofl). The question is a
fact the asker writes, `seek[search]("hash string").`, in a file of the world; `rofl ask 'does[search](Q, Rank, F)'
@js code.rofl q.rofl` is the ten functions whose words best match it, each said whole as a definition is
(`whole[fixpointplan](does, search, sr_span, search)`). A function's words are those of its name, the names it binds, reads
and reaches as members, its types, its strings and its operators, cut at a change of case and at any sign; a word
weighs about log2 of the functions over those that hold it, three times in the name and twice as a binding. No
embedding: what is not written in the code is not found (a comment is not yet in the bag). The question is not a
constant of the asked literal because an aggregate cannot be unfolded at a call site; `rofl ask 'does[search]("hash
string", Rank, F)'` says the fact by itself, and `word_in[search]("hash string", Word, F, From)` which words each holds.

**An answer too long to read** (over 40 000 letters of rows about code) is said by its folders: how many rows, how many of
them in tests, the twelve folders with most, the first rows with code before tests, and `CUT` with how many are left; `--json`
has every row (src/bin/rofl/load.rs, `table`).

**A question answered over rows of the kept world.** The rules that weigh a new question against every function would
need a world of their own, evaluated for the question's fact. A model says instead what they read of the code,
`asked_over[fixpointplan](does, search, "sr_key[search](S, I, N, C)").`, a line for each relation: `rofl ask` writes those
rows out of the kept world, whichever question it was evaluated for, and evaluates the file that says so alone, over them
and the fact. Nothing of the code is evaluated, and no second world is kept. Named `asked_often` as well, its rows are ready
behind the scan. `would_catch` is answered so too. The first search over Actual's 977 files takes 0.5 s, where it took 13.7 and kept 1.9 GB more; over
excalidraw's 845 0.6 s for 30; every further one 0.3 to 0.7 s. The rows cost the common world 1.2 s of evaluation, 60 MB at
the peak and 93 MB on disk (excalidraw: nothing measurable, 130 MB, 127 MB).

**A name misspelt** (same file): `rofl ask 'near_name[code]("handelRequest", Name, D)'` is the function, class or type
names that share most pairs of letters with it (Dice, ties all; no bar to pass), each at its definition, and nothing
where it is itself a name. `rofl ask` says the fact `near[search]("handelRequest")` by itself. A question by name (`callers`, `callees`, `uses`, `defined`, `fn_label`, `effect_why`,
`throw_caught`, `throw_out`, `passes`) that finds nothing says the near names by itself under `(empty)`, each with its
line; not with `--json`. Both are answered over rows of the kept world, as a search is: 0.6 s over 977 files.

Where no relation answers, an agent writes the rule: the words of `@js` by task, each a short chunk with rules to
copy, are domains/cs/software/code/js/glossary/README.md (in the npm package too; `rofl --help` names it).

**`undefined`** in an answer of the JS model is the JS value, the atom
`undefined` (the string `"undefined"` is another): the global of that name,
`void`, a `let` or `var` with no initialiser where it is read, a parameter a call
leaves out, a call of a function that may end without a value, a get that may
find no entry (domains/cs/software/code/js/rules/js-dataflow.rofl, section 1). A value of
`side_effect_value` that is `undefined` is that: the argument may be undefined at the site.
`npm run whycheck` holds every one of them to the TypeScript engine byte for
byte over every world `npm test` loads, refusals included; what still differs is owed by name in facts/checks.rofl
(`whycheck_owes`).

**`--json`** prints each answer as one line in the shape `rofl serve` answers:
`{"ok":true,"vars","rows","keys","shrugs","places","partial"}` for an ask,
`{"ok":true,"text","partial"}` for a why, `{"ok":true,"holds","text"}` for a whynot,
`{"ok":true,"removed","added","partial"}` for an excise, `{"ok":false,"error"}` for a
refused question. With no question it prints `{"ok":true,"state","partial"}`.
A run that ends before answering prints `{"ok":false,"error","exit"}`.

**`--sarif`** prints the rows of every ask of the run as ONE SARIF 2.1.0 log, for what reads code-scanning reports
(GitHub code scanning, an editor's SARIF viewer, Archify's Code Analysis atlas as an external source): a rule per
relation asked, a result per row, its message the row's bindings (`reach: F = `request(options, cb) {` (adapters/http.js:727), A = net`),
its location the first value the world places at a file and a line (as `places` of `--json`), the other placed values
its related locations; a row that places nothing is a result with no location. `invocations[0].properties.partial`
says a partial answer. Only asks: with a why, whynot or excise it exits 1. A run that ends before answering prints
`{"ok":false,"error","exit"}` as `--json` does. `rofl ask 'reach(F, A)' @js scan.rofl effects.rofl --sarif > rofl.sarif`.

**A `.rofl.md` file** is a world written as executable Markdown: wherever a file is named, the
binary reads it into rules natively, after the worlds its `reads:` names, as `scripts/read.ts` does
(`npm run mdcheck` holds the two to the byte). Its vocabulary comes from the tree: the nearest directory
above the file holding `boot.rofl` and `facts/phrases.rofl`, else the tree the command came with (below). A plain `.md`
is a document and is refused (exit 2).

**`rofl nb`** runs a notebook the way `npm run nb -- FILE` does and prints the same text and exit code
(0 ok, 1 a never fails, 2 not everything was read, 3 blind or cut), with `--cell N` and `--all`. A notebook over
code (`code:`, `model: js`) is native: its files scanned by `oxc_scan --columns` in one run, nodes said by their
label and line (`[load() at small.js:7]`), and its world evaluated on every core and kept on disk by the notebook's
path (`PATH#cells`, the name `rofl-nb` keeps it under), so the next run takes it on by delta. `draw` and `--json`
are not native yet: it says so on stderr and exits 2.
`npm run nbcheck` holds it to the TypeScript kernel byte for byte over every notebook in its slice.
`npm run nb` evaluates only the cone of what a notebook's lines ask (docs/demand-cones.md); it has no setting.
`rofl ask`, `rofl why` and `rofl whynot` do the same: the world asks the relations
their question names, each in the book it is asked in (`comes[walk](X, Y)` runs no rule of
`comes[taint]`; a world's own `asks(R)` asks R in every book), so only the rules those reach run; asked later
about a relation outside what its kept world asked, that world grows its cone by
delta; a world that dropped what is below a plan's cut (`cut[fixpointplan]`) proves
the lemmas the grown cone needs again from its files, by their lower stage alone,
and takes them in with the asks, said on stderr. Under that cone a fact no premise of its rules can match (by the
constants the premises name, carried down through a view or an alias: `attr[ast_oxc](N, name, V)` keeps the `name`
rows only) is left out as it is loaded; the scanned file stays whole for the next question. `rofl excise`, `--state`, `--ticks`, `--retract` and `--explain` keep every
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

**`enox://HOST/IDENTITY/BOOK`** stands for the book BOOK as IDENTITY signed
it on that Enox node, every batch of the chain checked (guide/ADAPTERS.md,
*A book on an Enox node*). A book that fails a check is refused, exit 2.

## A world kept on disk

**A question verb keeps its world by itself.** `rofl ask`, `why`, `whynot`
and `excise` with no `--kept` keep the world they evaluated under
`$XDG_CACHE_HOME/rofl/worlds` (else `~/.cache/rofl/worlds`, beside the kept
scans), named by its walls and files, the environment the engine reads and the
engine. The same question, or another, over the same files is answered from it
without evaluating, and without reading it whole: the file is read in place, a
question reads the rows of the relations it names and the values of the rows it
answers with, and each part it reads is checked against the sum written with it
(the callers of one function in excalidraw, 842 files, from a world of 3.9 GB:
0.06 s, against 10 s when the file was read whole). A `why` or `whynot` walks that file in place where nothing changed:
only the facts the answer goes through are read, the files of facts not read but what shapes the program, and stderr says `raised from the kept world ... in place: nothing evaluated` (a why in
excalidraw: 2.0 s and 2.8 GB, against 92 s and 14 GB evaluating it; a whynot 1.4 s against 56 s; over 619 files of
vscode 1.0 s and 1.3 GB). A world that asks for its scans is walked so too, its scans not asked again. What the kernel
answers of the rules (`safety.rofl`: which are refused, which are answered on demand) is kept by the rules it judged,
under `~/.cache/rofl/seen/judged`, and read by the next question over the same rules, whatever the world. A part read
that is not as written, or a run asking more than a walk, raises the world from its state instead
(`raised from the kept world ...: nothing evaluated`).

**A proof is sought when it is asked** (mesh/sought.rs, tests/sought.rs). A world an `ask` evaluates records no
derivation and keeps its rows alone, `sealed(provenance)` or not. A `why` over it finds the derivations of each fact the
proof goes through by reading the rules backwards from the fact over the kept rows, and tells the proof the recorded
ones would. claude-mem with its tests (4020 files, 21 M facts, `@js`, 4 cores, release, 2026-12-27): the first answer
after 108 s where it took 167, a kept world of 5.2 GB where it was 17, and a `why` of it 9.5 s where it took 100. After
an edit a `why` takes the edit as an `ask` does, keeps the rows and is sought there (1354 files of it: 20 s, where 28).
The rows do not say every derivation, and a world whose do not records them as it is evaluated, as a world whose first
question is a `why` does, and one kept by `--kept F`: a lattice whose recursion reads its value other than to pass it on
as it is or with something added (`E is D - 1`: the value the last one came from is gone), a join, a relation answered
for any value of a place, a world whose rules read derivations or cells as facts, one with ticks. `MESH_TRACE=1` says which
(`its derivations are kept: ...`).

**Or the world says `kept(provenance).`** and its derivations are recorded whatever is asked: the choice is the world's, by
what it is asked (owner, 2026-12-27). One line in a file of the world (`.rofl/world.rofl`, or a file beside the
question), and three modes by it:

| the world says | it keeps | when it pays |
|---|---|---|
| nothing | the rows; a proof is sought when asked | questions, edits, a `why` now and then: the least to write and to hold |
| `kept(provenance).` | the rows and every derivation | many `why` over a world that stands still: an audit, a tour, an archive |
| `sealed(provenance).` | the rows, and no ledger of derivations | bulk analysis; a rule or a question of `derived_by` is refused |

claude-mem without its tests (1354 files, 6.9 M facts, `@js`, 4 cores, release, 2026-12-27):

| | sought | recorded |
|---|---|---|
| the first answer, and the world kept behind it | 25.0 s, 28.5 | 26.4 s, 35.7 |
| on disk | 1.6 GB | 4.7 GB |
| one `why` | 3.8 s | 1.8 s |
| 20 of them in one run; 100 | 23 s; 68 | 12 s; 26 |
| a `why` after an edit, and the world kept again | 10.0 s, 10.0 | 13.8 s, 22.6 |

So recording is paid back by some four `why` asked one at a time, or a dozen in one run, before the next change, and
costs more the nearer the world is to the memory: with the tests (21 M facts) it is 167 s to the first answer against 113.

A world kept in one mode and asked in the other is evaluated once more. Where the shortest proof is too dear to rank, the
recorded one says so (`perhaps not the shortest`); the sought one may then be shorter.

When something it was computed from has changed, the run
says so in one line on stderr (`the kept world ... is stale: rules/x.rofl
changed since it was kept; computed anew`), evaluates, answers, and keeps the
new world over the old. A world that cannot be kept (a cache that cannot be
written, a scanner that named nothing it read) is answered all the same, with a
line on stderr. The kept worlds together never hold more than `ROFL_CACHE_GB`
gigabytes (by default 50, or a tenth of the disk they are kept on where that is less; 50 holds two worlds of the reference scale: a volume measured
at 0.36 and 0.80 of the evaluation's peak memory, 89 and 76 bytes a fact on
cost_shapes_model and agg_minmax_strata, so up to ~23 GB for a world evaluated
in ~23 GB): a world kept pushes out the older ones, least recently used first;
the volume is written no further than the cap and than the disk can give above
a 5 GB floor. The scans kept beside them (`rofl/scans`) are under the same cap,
pushed out with the worlds and run again when asked; what a live world said on
stderr (`<slot>.mesh.live.err`), and when its scans were last answered
(`<slot>.mesh.live.scanN.rofl`), go once that world has ended.

**What a run leaves in the temporary directory.** A process keeps its
temporary files (a world `rofl serve` holds, the rounds of a scanning world,
the files a live world was edited by) in `$TMPDIR/rofl-PID/`, each removed when
done. A process killed, or stopped by its clock, removes nothing; every run of
`rofl` first takes away the `rofl-PID/` of a process no longer running.

**The world is written behind the answer** (on Unix; elsewhere it is kept
before the answer). A question verb answers, and a child it leaves behind
makes the world ready to be kept (its rows gathered, its values told, its sums) and
writes it while the run ends: the answer waits for neither. The
child holds `keeping.lock` in the directory of the kept worlds until the world
is in place, and the next question verb waits on that lock before it looks for
its world, so it is answered from the world the last run kept. The child says
nothing; a world whose tables do not fit the cap, a cache whose directory
cannot be made, and a run with `ROFL_STORE` keep the world before answering, as
before, and say on stderr why it is not kept. The files the world read are
stamped before the answer, so a file edited while the child writes is seen as
changed by the next run.

**A world larger than its cache is answered whole and not kept.** The cap
holds the world a question verb keeps, never its answers: mesh evaluates in
memory (spilling to disk past the memory wall, below) and writes its kept
world once, at the end. A world whose kept file would pass what the cache gives
it is answered whole, says on stderr `the world is not kept: ...`, and leaves
nothing under the cache; a larger cap keeps it. Each process writes under a
name of its own and renames it into place, so cold runs of one question at once
keep one world; what a process killed while it wrote leaves is removed by the
next run that keeps a world, before it starts to write, and the cap counts every
file of the directory. `rofl load` and every harness never read nor write them: a gate computes. `rofl serve`
keeps there only a world its caller names (`name` of `fresh` or `fork`, below), as `rofl-nb` names each notebook's. Nothing to turn on or off; the cap is the one knob.
(The old engine stopped such a world at the cap and went on from the cut under a larger cap, w_disk_wall; it was
deleted in 2.0, 2026-12-11.)

**The memory a process may use, and what happens past it.** Mesh spills to disk and goes on (*The mesh engine spills past
the wall*, below); what this paragraph says of a stop holds where the disk is full too. Every `rofl` process watches the
memory it may use: the least memory limit of its cgroup less a quarter, against
the cgroup's anonymous and shared memory (so the Node of a notebook in the same
container counts, and a segment cooled to a `/tmp` of tmpfs); without a limit,
what the machine has available down to a quarter of it; on macOS, four fifths of
the machine against the process's physical footprint, what the system counts
against it, about twice the engine's live heap (src/bin/rofl/memory.rs). Past
it, an evaluation stops at its next step or premise, as at a step wall, with
`hole($adhoc, memory_exhausted)`: a question verb answers partial (exit 5), says
on stderr `the world stopped at the memory wall, its answers partial and not kept:
...`, and keeps nothing; `rofl serve`
answers the request with `"stopped":"heap"`, as under a caller's `limit.bytes`,
and refuses every later request but `close` while the memory stays spent, so a
host is told instead of finding the engine killed. **The edge**: a phase that takes no
step (reading the files, one firing that takes more than the quarter left) can
still pass the wall; the watcher keeps the largest rise it saw between two looks,
and when the next would reach the limit itself it says so on stderr and ends the
process, exit 5, before the kernel kills it without a word. Measured on the JS
model over 493 vscode files in a cgroup of 6 GB (2026-11-18): before, killed by
the kernel at 6.1 GB with no line; now stopped at 5.2 to 5.4 GB with the line,
whole. Nothing to turn on or off.

**A limit of the shell is the machine's** where it is the lower (2026-12-23): `ulimit -d` against the memory the
process holds, `ulimit -v` against what it has mapped. Before, the engine did not know of them, and an allocation past one
aborted it (exit 134, no word). `-d` is the one to set: the engine meets it by spilling (vscode's base/node and
base/common, 1.6 GB, answers whole under `ulimit -d 900000`), while the files it spills to are mapped and so count under
`-v`, where it ends with exit 5 and names the limit. A thread's stack is mapped too, so under a low `-v` the system may
refuse a thread: that is said and is exit 5 as well (`the system refused the process one more thread`), and fewer workers
take less (`ROFL_JOBS=1`). macOS keeps the numbers and enforces neither; the engine holds to
them there by its footprint. `ROFL_MEMORY=2G` says the budget outright.

**A nesting without end is a wall of its own** (2026-12-27). A rule that wraps a term in itself, `p(nm(T)) :- p(T)`,
makes a term a level deeper each round and never ends. Past 10 000 levels, in a layer that has run 256 rounds or more,
the world stops with `hole($adhoc, nesting_exhausted)` and `spent(depth, 10001, 10000)`: a question verb answers partial
(exit 5) and names the rule (`the world stopped at the nesting wall: ... rule R: p[main](nm(?T)) :- p[main](?T)`),
`rofl serve` says `"stopped":"nesting"`. A question whose cone does not hold the rule is answered whole. Before, such a
world ran until the memory went. What to do:
bound the rule by a premise that counts or by the terms the world has. A number that climbs without end
(`n(M) :- n(N), M is N + 1`) meets no such wall: `--budget` and the `growing:` line are for it. tests/nesting.rs.

**A term is as deep as its facts make it, a rule's text is not** (2026-12-27). A fact written, read or made in few rounds
may be nested without a bound (a list of 60 000 elements is a term 60 000 deep): every verb prints it, compares it and
asks for it. A rule, or a literal of a question with a variable, may write 1000 levels: deeper it is refused in words
(`a term is nested over 1000 deep`, exit 2 for a file, 4 for a question), and arithmetic over such a value is a value that is not a number. The JSON
of `rofl serve` gives a term over 1000 deep as its text, `{"k":"deep","v":"nm(nm(..."}`. Before, a term some 30 000 deep
ended the process (exit 134), and `rows` of a list of 64 elements the server (exit 70).

**The wall says whose it is.** Every place that meets the memory wall (a partial answer, the stderr line, the
edge, a `rofl serve` request refused while the memory stays spent, a notebook cut short) says one sentence: whose
limit it is (the container's cgroup with its path and size, which every process in it shares; the machine's; the
share of a Mac one process may hold), how much is in use against what this process may use, how much of it is this
process's and how much other processes', and what to do: `other processes hold most of it: free memory there or
raise the limit, and ask again; this question alone did not fill it`, or `this process holds most of it: ask over
fewer files, or raise the limit` (`rofl::engine::memory_said`; tests/memory_wall.rs). A notebook's own heap budget,
`ROFL_NB_MEMORY`, is another wall and says so: `the heap passed this run's own budget of N GB, not a limit of the
machine or the container`.

**Memory freed is held for the next round.** Under seven eighths of the memory it may use, a process keeps what it
frees and uses it again, instead of giving it back to the system and faulting it in anew a round later (a page fault
cost about 9 us on a cloud VM); past that line it gives it back at once (src/bin/rofl/main.rs, `hold_freed`). Resident
memory is then the most the world held at once, not less: on 4 cores flow.rules over 500 files 6.5 -> 6.0 s and
1115 -> 1200 MB, eslint 6.75 -> 6.05 s and 787 -> 876 MB, hono 15.6 -> 15.2 s and 1770 -> 1864 MB, axios the same
time and 249 -> 303 MB (2026-12-01).

(The engine before mesh cooled a world at the memory wall to a volume on disk and resumed it from where it stopped,
`Session::cool_and_go_on`; deleted with it in 2.0, 2026-12-11. Mesh spills past the wall instead, below.)

**The wall puts the world's columns on disk** (2026-11-28). The binary's allocator maps every block
of a megabyte or more by itself (bin/rofl/seed.rs, `large`); the first time the wall is met, every column (a block
written at its end and only read after: a relation's tuples and records, the witnesses, the names) is written to a
file of the system's temporary directory (`rofl-block-<pid>-<n>`, unlinked at once) and mapped in its place, shared,
and from then on every column grows on disk. Its pages are the system's to write back and read again, so they no
longer count against the wall, and the evaluation goes on without a cooling; the tables a firing writes anywhere (the
keys, the pages' indexes) stay in the heap, as a page of theirs written again and again would be written back again
and again. stderr says `the world met the memory wall, put its columns on disk (N GB) and went on`. Only where the
wall was met again was the world cooled. Measured, fast build: hono in a cgroup of 2.5 GB 1.3 GB put on disk,
no cooling, 53 s against 72-77 s with one cooling, the same answer; vscode/src/vs/platform in the 10 GB wall 7.1 GB
put on disk, no cooling, 815 s against 1 100 s with two, the same 338 515 lines. vscode/src/vs/base in 2.5 GB puts 1.0 GB on disk
(measured on the engine before mesh, deleted in 2.0). Nothing to turn on or off.

**The mesh engine spills past the wall and goes on** (owner, 2026-12-06: a world that needs 128 GB finishes on 16 GB,
slower). `rofl mesh` and every verb that evaluates on it do not stop at the memory wall while there is disk
(mesh/spill.rs): from the wall on, until a quarter of the memory is free again, every column a worker makes (a relation's rows and derivations, a
sealed batch and its sorted rows, a round's inserts and the messages waiting for their round) is a file of the
temporary directory (`TMPDIR`; `/var/tmp` where that is in memory) mapped shared and unlinked at once; the columns
made before are moved by their own worker at its next seal; a relation's dedup table and the dictionary's values go
to sorted runs on disk. The world's column-form files are mapped and read straight into rows, never held twice. Only a
full disk (no spill file, or one that would leave less than 5 GB of it free) stops it, and first the kept worlds of
`~/.cache/rofl/worlds` on that disk go, the one asked longest ago first, as many as the run needs (`spill: N kept worlds
made way for it on that disk` on stderr; one a process has open, or a file you keep by `--kept` or `--out`, wherever it lies, never does): then it stops, partial and said
(`memory_exhausted`), and the sentence of the wall then names the disk: `THE DISK RAN OUT, THEN THE MEMORY: past 10.0 GB
of memory the run goes on in /tmp, where 7.0 GB of it lay at most, and it leaves 5.0 GB there free; free more of that disk
and ask again, ...`. The whole of vscode's src/vs under `@js` (6352 files, `sealed(provenance)`, a container of 13.4 GB,
2026-12-29) holds 10.2 GB of memory at most and puts 6.6 GB on disk, so have 12 GB free, the kept worlds counted as free
(before 2026-12-29 it put 16 GB there: with 12.4 GB free beside 12 GB of kept worlds it took 9 GB of them and answered
whole, with 7 it stopped in its largest layer). Under `sealed(provenance)` a relation's rows lie in its stores alone, each
by its key; the set beside them holds a name of 96 bits for each row once it was read as new (`Worker::by_name`).
stderr says `spill: N MB written to disk ... N MB on disk at most`. Measured, fast build, 4 workers,
vscode/src/vs/platform (`calls[code]`): 106 s and 6.85 GB with room; in a cgroup of 1.7 GB 324 s, the same answer byte
for byte; below about 1.2 GB the world's base rows and dictionary alone (about 1 GB) do not fit. Nothing to turn on.
Before the wall, once the memory is five eighths full, what is only kept is moved first, at the end of each layer: the
derivations of the relations no layer concludes any more, and the rows of those none reads. At the wall everything goes,
the dictionary among it, and the running layer reads it back from disk; claude-mem with its tests (4006 files) met it
at 30 s and is now evaluated without meeting it.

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
moves it: `[partial: the world stopped at the memory wall: ...]` (the wall's
sentence, below), `[partial: the step budget of N
steps was spent; --budget sets it, a larger one goes further]`, `[partial: the
row wall of N rows that --space set was met; ...]`, the disk cap, a scan that
failed, or what the question itself met: `[partial: the question went 512 calls
deep into rules answered on demand ...]`. An answer that is not known is no
partial one: it is a row of its own, `? L = _  twice(9, _) is a shrug: ...`, that
names the rule it rests on, whose file, line and reason stderr says (`unknown: ...`); `--json` says `"partial":true`; the exit is 5. Beside it, on stderr, a
line says where to narrow: `narrow: the largest directories of the world by
facts, of 272812: src/vs/base/browser/ui 32% (88592 facts), ...`, the files'
facts summed by directory (a directory most of whose facts are one child's is
said by that child), or the largest files where they share one directory; the
edge of the memory watcher says it too.

**A long question says it is moving.** Every 15 s a question verb (`ask`, `why`,
`whynot`, `excise`) prints on stderr `progress: 30 s, 22.9 M steps, 14.7 M in
the last 15 s, memory 3.3 GB of the 10.0 GB it may use`: steps that still rise
are a slow run, not a stuck one. A run that evaluates nothing itself says what it does instead: `progress: 30 s, waiting for the
run that evaluates this world, which has run 30 s, 60.3 M steps`. `rofl scan` says beforehand how long the first answer takes. `rofl load` and `rofl serve`, the harnesses'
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

**A run of `--kept F` stopped is taken up where it stopped.** While it evaluates, the world writes its state as a
layer starts to `F.layers` (and `F.layers.wN`, one per worker): every worker's sets and what it holds beside them,
written again at a later layer once the time since the last write passed what that write took. A run killed, or
stopped by the machine, and started again with the same files, rules and workers goes on from that layer and says
`checkpoint: taken up at layer K of N` on stderr; its answers are those of a run whole (`npm run check:checkpoint`,
over every world it may take). A run that ends takes the state out. Not written: a layer that holds an unknown, a
world under a wall or ticks, a change taken by delta, a world on several processes, one that widens or reads its
derivations (stderr says which). `rofl mesh --checkpoint F` is the same for mesh's own entry. `rofl mesh --world`
keeps nothing else between runs and takes nothing on: it is the engine's bench. A world asked more than once is asked by `rofl
ask`, which keeps it by itself, or kept at a name by `rofl load --kept F`.

**A run given a time stops there and says what it reached.** `--budget` takes a time as well as steps (`90s`, `30m`,
`1h`): past it the world stops as at the step wall, prints what it derived (with `--state`, or a census of every
relation by `rofl mesh`) and names the hole `budget_exhausted`. With `--kept F` (or `rofl mesh --checkpoint
F`) the last layer written stays, so the same command without the time, or with another, goes on from it: an hour,
a look at the world, another hour. A layer longer than the time is begun again from its start. A question verb given a time (`rofl ask L --budget 5m FILES`) answers what the world derived by then: a partial
answer whose last line is `[partial: the clock wall of N s that --budget set was met; ...]`, exit 5; the clock runs
from the start of the run, the scan of the world's files included. It is given once: a change taken by delta, into the
kept world or a live one, stops at it too, what the change left untouched is taken whole from the kept world, and the
files put back as they were are answered as before (vs/base, 311 files: rules that run away, `--budget 20s`, 30 s; the
rules taken out again, 7 s). A question verb keeps what a stopped world had
whole: every layer that ended before the wall. The same question with more time takes those layers and goes on from
there (2405 files of vscode: stopped at 60 s, then 125 s more to the end), and the answers of the stopped run are never taken for the whole ones. `rofl checkpoint drop F...`
takes a state out by hand: F, its dictionary, every worker's part and what a write left half done beside them (for
`--kept F` the state is F.layers); a file at F that is no state is refused and kept (exit 2). It is the way to free
the disk a stopped run left, not `rm`.

F holds mesh's rows (2.0; mesh/image.rs): the record of what the world was
kept from, every value its rows name, each relation's rows, and the sum of all
of it. An `ask` is answered from the rows without evaluating; `why`, `whynot`,
`excise` and the state evaluate the world again from its files (the rows keep
no witness), F left as it was kept, so every verb answers exactly as from the
files, a `sealed(provenance)` world's `why` and a cone's refusal included. A
question verb keeps its own world (no `--kept`) the same way, as
`<slot>.mesh` under the cache, for `ask` and `why` (`--state` beside them
too). Beside its rows such a world keeps the workers' state (mesh/resume.rs:
each worker's sets with their derivations, the facts given): when only the
text of its files changed since, the next question verb restores that state
and takes the change by delta into the file (`took 1 file by delta: F` on
stderr, `(1 rule in, 2 rules out)` after it where rules came or went: a
derivation by a rule gone no longer stands, a rule come reads every row once),
answering as the world evaluated whole from the files as they are. A file
come or gone is taken so from the nearest world kept with the same walls,
unless it would lose more than an eighth of its facts.

**The questions asked most are evaluated together, behind the scan.** A model names them,
`asked_often[fixpointplan](callers, code).`, and the first question of one evaluates the rules of them all, with what
`rofl ask` says beside each (`NOT KNOWN`, `text:`): no later one is the first of its kind. In `@js`: `callers`, `callees`,
`uses`, `defined`, `unused_export`, `writes_field`, `passes`, `sends`, `throw_caught`, `throw_out`, `caught_by`,
`effect_why`, `effect_of`, `does`, `would_catch`, `config_use`; in `@rust`: `callers`, `callers_unsure`, `callees`, `uses`, `defined`, `needed_by`, `needs`,
`crosses`. A model of your own says its own; a question of none of them evaluates only what it needs, as before. `rofl scan`
of JS or Rust into `.rofl/` asks the first one itself, in a process it leaves behind (said on stderr with its number), and a
run that finds another evaluating its world waits for it (`another run is evaluating this world: this question waits for it`, and every 15 s how far that one is),
but for one with a `--budget` by the clock. Over the web client of Actual (977 files, 4 cores): ready 19 s after the scan,
then each of these kinds 0.04 to 0.3 s the first time, where each took 12 to 25 s; the scan itself still ends in 1.7 s; the
kept file 1.98 GB for 1.81. Over 3284 files of vscode the evaluation is 91 s for 77, its peak 10.8 GB for 9.4, the kept
file 13.1 GB for 10.9.

**Where a delta does not take the change, only the layers it reaches are evaluated.** Every relation of a kept world
carries a hash of what its rows follow from: its rules, its facts, and the hashes of the relations those rules read.
The next run takes each relation whose hash is the same as it is and evaluates the rest. It is the way of a rule gone or
changed in a world with a lattice or a threshold, of a rule come that reads an aggregate, and of a world a wall stopped. stderr
says why there was no delta, how much was evaluated, and where the change began: `the kept world P does not take the edit of js-walk.rofl by delta
(rules come or gone in a world that holds a lattice or a threshold): 168 relations evaluated again (the change is in
has_k[walk]), every other taken from it as it was`. Where the world keeps no derivations, what stands above the edit
is not evaluated for that alone: as each layer starts, the rows it reads are set against the kept ones, and where they
are the same the layer is taken from the kept world too. So a rule that comes to the same rows costs itself and what
it is mutually recursive with, and no reader: a core rule of js-walk.rofl over 2405 files of vscode 32 s, of them 11 the
158 relations of its recursion, against 94 s from the files (4 cores, fast build). An edit that moves rows of the largest
recursion of the world is evaluated in it whole: over 107 files a number changed in one 6.7 s of 8.3, a call added all
8.3. A rule that met a value it can not compute costs itself: the relation it concludes is evaluated again at each run, so
that the hole is said again, and a reader of it is taken as it was where its rows and its unknown rows are the same. Over
the same 2405 files with such a rule planted: 101 s from the files, 38 s the edit, 5 s the question repeated, as without
it. A world whose lattice or aggregate cells are unknown, one that holds a hole and was stopped by a wall, and one with a
hole that keeps its derivations give no layer.
There is nothing to turn on (mesh/layers.rs; world by world against a fresh run, tests/kept_layers.rs). Every way a
kept world answers is held to a world evaluated from the files, under edits at random of made worlds and of the worlds
of examples/checks: `cargo test -p rofl --test kept_random`, all of them with `-- --ignored` (3 minutes); run it after
a change of how a world is kept or taken on.

**A lattice read by its own recursion keeps the history of its changes**: after a delta its rows are those of a fresh
run, their derivations need not be. An `ask` is answered by the delta; a `why` or `whynot` that goes through such a
lattice is evaluated from the files first, so it says what a fresh run says.

**Two projects over one library each keep a world, and a live world, of their own**: a world is taken on from a kept one
of another list of files only where more of its bytes stay than come and go. Naming the project's own files one by one
(`rofl ask L @js .rofl/code.rofl` beside a `.rofl/world.rofl` that loads the same) is asking the project's world, said on stderr.

**An edit leaves the world live**, of facts, of rules or of a source a scan read, whatever the world holds,
`sealed(provenance)` and `asks` too. The live world is raised from the kept state and takes that edit as its first change
(stderr: `F changed since it was kept: the kept world is raised to stay live`), and each next edit costs what it moves (below, *A world kept live*). A world that scans
(`scan_root`, `scan_request`) stays live too: each scan's answer is a file of it, told again when a source it read was
edited, added or taken away; an edit after which the world asks for other scans, or a scan that fails, is evaluated anew.
A live world, and a kept one, holds what the questions so far needed; one that needs more takes in the rules it needs and is
kept with them, so that the next such question evaluates nothing. The questions asked most come in
together (next paragraph). A relation answered on demand (a rule guarded by
`_ is type_of(X)`) is unfolded over the rows as they lie, live or kept:
2405 files of vscode, 4 cores, 238 s from the files, 29 s the first edit, 6 to 8 s each next. A world that seals its
derivations takes an edit so too: what rested on a row gone is found by reading the rules backwards. All of vscode's src,
7216 files of JS and TypeScript, on 4 cores and 16 GB (`@js`, sealed): 15 minutes from the files, then 30 s the
first edit with the world raised for it, 9 to 13 s the second, 2 to 4 s each next, and 0.5 s a question no edit came before.
The kept rows are read where they lie, each relation summed when it is first read (a file damaged is said and the world
evaluated from the files), and the edit writes nothing beside them. The indexes it makes over them stay for the next edit; where
the memory the engine may use is three quarters full, those asked for longest ago go first, no more of them than bring it to
eleven sixteenths. What an edit takes
away costs what rested on it alone: in a recursion a row goes where the derivation it stands on went, and it says which that is
in two bytes; where a rule reads of a premise only that there is one, the row stays while another is there. A row
that much of a recursion rests on, gone, withdraws all of that before it is looked at what stands. Where what a change puts in
doubt comes to more than a thirtieth of the world's rows (a row of a recursion counted twice; never under 500 000 of a worker),
or the change does not fit the memory, the delta is given up and the world evaluated anew and kept, said on stderr (`the change
moves much of the world, dearer by delta than anew`); the next edit goes by delta again. `d.dispose()` of line 339 of vscode's
lifecycle.ts is such a call: taken out, the answer comes in 745 s, a minute or so of them spent before the delta is given up, where the
files take 719 (4 cores, 16 GB).
`MESH_TRACE=1` names the widest as each layer starts, `index 255 MB: child[ast_oxc]
by [1, 2, 3, 4] of [0, 1, 2, 3], last read in layer 34`: its bytes, the lengths of the keys it is asked by, the order of the
columns, its last reader. A world that holds unknowns takes edits so too: an edit says all that is unknown anew, and runs again the
rules that met a fault. A lattice's cell with an unknown among its values is derived again from what is left. Only where an
unknown reaches a threshold, a closure, a dominance, `@next`, a fold shared between rules, or a rule reads `shrug`,
none is raised, and each edit is evaluated by the run that asks. A world whose rules read the
cells of its aggregates or the members of its lattices as facts (`agg_cell`, `lattice_member`) stays live too: after an edit
what moved of the cells is a second change, told by the facts the edit moved: 2 to 8 ms an edit of one fact, at 1 000 facts
of the world and at 100 000. The first edit reads all the cells once, about 9 ms for each 1 000 facts, and so does each edit
of a world with a declared tree, an open relation, a `union`, `hull` or `bitor` lattice, or an `at_least` whose number is no
constant. Not so where a cell rests on the cells, a lattice reads itself, a relation has a
dominance, a rule concludes `@next`, or the world is `sealed(provenance)` or holds an unknown: there each edit is evaluated by the run that asks. A file edited into one the engine refuses is refused as it is with nothing kept: exit 2, the file and why, no row. A rule edited under a live world ends it, and one is raised in its place from
the kept file, which takes every edit since; a file come or gone where no world beside is live is taken on from the kept
state, the world read and written whole again (9 to 11 s at vscode 250, where the files take 26 s). Facts come in number are taken so only while it is the cheaper way: more
than 100 000 of them, and more than a quarter of what the world holds, and it is evaluated anew.

**A world whose explanations fit neither the memory nor the disk is answered without them.** Where a world records its
derivations (above, *A proof is sought when it is asked*) and they do not fit, the run evaluates again without them, answers whole, exit 0,
and says so on stderr (`the explanations of this world fit neither the memory nor the disk: it is answered without them,
and rofl why over it needs a larger machine`). A `why` or `whynot` over a world that stopped at a wall says of what it did
not find `[partial: the world stopped before it was whole, so whether X holds is not known]`, exit 5, never that it does
not hold.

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

Measured on `cost_shapes_model` (the JS model under the lint of rules, 310 368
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
**A rule edited goes by delta too** (the loop of a model's author: change a
rule, ask again). The world records each file's rules, and the rules no file
holds any more are taken out as `rofl serve`'s `edit` takes one (below, *A rule
out, as a fact goes*) after the new texts are in, so a rule edited is the new
one beside the old for a moment and the cone of `asks` never shrinks under it; a
rule the cone of `asks` no longer reaches once one is out goes with it. A
declaration changed or gone, or a rule the engine takes out only whole (it
aggregates, stages `@next`, concludes a lattice or a closure), evaluates whole.
A rule edited costs the opening of the world as well as its delta: the rows and derivations read back, the
indexes built again and the world written again behind the answer. Over 146 excalidraw files with `@js` (3.7 M facts,
17 M derivations, 2026-12-18) a fresh run took 13.9 s, a question answered from the kept world 2.5 s, and a rule edited,
in the question's file or in js-dataflow.rofl, 12.5 s, of which the delta itself 0.07 s (before, 20 s: a rule come or gone
placed every row and derivation again by the ids of the new program, 9.5 s; now where the relations are as they were
only the rule a derivation names is said anew). A kept world holds the height of each fact (the lowest of its firings, one more
than its highest premise), so what a fact taken out reaches is judged lowest
first: a fact that keeps a firing whose premises stand and are lower than it
stands and sends nothing on, and only what goes is derived again where a firing
still proves it. A rule of the pts/calls cycle of flow.rules replaced at 500
files: 12 s, the cycle flooded, before; 0.08 s with the heights.
The run says so in one line on stderr:

```
the kept world took 1 file by delta: db.rofl (35 facts out, 409 overdeleted or derived again; opened and taken in 201 ms, kept again in 12 ms, 9367080 bytes written)
the kept world took 1 file by delta: flow.rofl, 1 rule out (0 facts out, 71972 overdeleted or derived again; opened and taken in 651 ms; kept again behind the answer)
```

**The world kept again holds what stands, and nothing of what the edits took out** (f_a_kept_world_grew_by_its_edits):
the file is written whole, as large as that of the world evaluated anew from the same files, however many edits came
before. A row an edit took out goes with its derivations as the file is written, and a derivation is written as short as
it was. A live world writes no file: while it takes the edits, the kept file stays as it was when the world was raised.
Its memory does not grow by them either (f_a_live_world_grew_by_its_edits): once an edit is answered, and before the next
question, a relation of which an edit took out a part worth the while is made anew of what stands, and the room goes back to the
system. Twelve edits of Budibase, 2973 files, held 4.7 GB of heap and hold 1.9; what is read where the kept file lies is no heap.
A world of `rofl serve` lets go so too, once nothing was asked for a second.

It evaluates whole instead, the reason after `not by delta:` in the stale line,
when a declaration changed, the world was not
read from its files alone (a `.rofl.md`, a world `--below`), a scanner ran in
another directory, a file changed that is neither named nor read by a scanner,
or the engine refuses the delta (a fact read on demand, a well-founded world, an
edit that makes a rule fault anew; a world kept with no witnesses whose rules the
pages do not take by delta, an aggregate, a closure or a declared tree, or a base
fact taken out that a rule concludes too). A world kept with no witnesses
(`sealed(provenance)`) and plain rules, negations among them, is taken by delta:
the pages find what rested on a fact taken out by firing the rules again from it,
and what still stands by finding its firings again (world sealed_retract).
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

Rows of facts gone stay in the kept world (a reader skips them); once they
are more than half as many as stand, the next edit lets them go on its way.

A world cut so takes by delta a file whose facts no rule of the lower stage
reads or concludes, put in, edited or taken out: a book of assumptions laid
over a kept world (`assumed_env[assume]`, `assumed_export[assume]` of the JS
model, examples/vscode/assume-linux.rofl) costs what it moves. vscode at the
bench commit, 250 files, kept whole (fast build, 2026-11-19): evaluated 82 s;
the 13 assumptions put in 3.4 s, taken out 2.6 s, each the answer of the files
evaluated anew. A file whose facts the lower stage reads goes by delta too, its
lower stage proved again for the parts it moved (*Lemma stages*, below).

## A world as a database: raised, asked, its conclusions kept as volumes

**Raise** a world with `rofl load --kept F FILES`: it is evaluated and kept at F, and stderr says what it holds
(`kept F: 3 relations, 6998755 rows, 537607280 bytes`); stdout says nothing. Raised again over files that have not
moved, F is checked and not evaluated (`F is fresh: ...`, 0.28 s at a million rows). `--state` prints every fact,
as `rofl load` without `--kept` does. **Ask** it with `rofl ask L --kept F` (answered from its rows); **lower** it by
letting the process end: F stays on disk and holds every row, base and derived. A file of F's world edited is
refused until `--anew` evaluates it again; the world a question verb keeps by itself takes the edit by delta. A world a
question verb left live after an edit (*A world kept live*) holds its memory until ten minutes pass with no question;
`rofl down` ends every such world under the cache at once, one that is still being raised or takes a change too, wherever
it is, and names each: its process, what it held, resident and heap, and what it was at
(`lowered .../7005de02f7823ee5.mesh.live: process 14828, 408 MB resident, 214 MB heap, being raised for 1 s (layer 2, round 1302)`).
A question that waited on it is answered all the same, evaluated from the world as it was kept, and raises no other in its
place. What a live world is at is told at any moment, without ending it, by an empty line sent to its second socket,
`H.mesh.live.at` (`echo | nc -U H.mesh.live.at`): one JSON line, `pid`, `held`, `at`.

**A volume of conclusions.** `--out V` on `rofl ask` (or `rofl load --ask L ...`, several asks into one volume)
writes the rows the asks name, every argument of each, as base facts in the column form a scanner writes
(*The scanner's contract*, below), and prints none: `rofl ask 'edge2(A, B)' cols.rofl rules.rofl --out e2.rofl`. A
value that is no atom, string or integer goes as a fact of text beside the columns. The rows that place a value
exported (`site[fixpointplan](at, tree)`: `at[tree](N, File, Line)` of the JS and Rust models) go with it, and the
site, so an answer read from the volume names `File:Line` and its text as one from the world did. Any world reads V without the
lexer, so a conclusion computed once is a base fact of the next world: a million rows of facts take 1.0 s to read in
columns against 4.7 s in text, the export itself 0.24 s (fast build, 2026-12-18). From a kept world
(`--kept F`, or the one a question verb kept) the rows are written without evaluating. Only `ask` takes `--out`.
Of a lattice the settled values go, one a cell. What the question leaves unknown is no row and so not in V: it is said
on stderr, a line each, and the exit is 5.

**Several volumes, one world.** Volumes are files of a world like any other: name them, or list them in a world
file. `loads(DIR)` in a world file loads every `.rofl` file and every volume under DIR (a file that opens with the header
`--out` writes, whatever its name: `x.vol` too), its subfolders too, by path, and says on stderr the files it left out.
So a folder of volumes is a collection:

```rofl
-- db.world.rofl
loads("vols/").
loads("rules.rofl").
```

`rofl ask 'callers_of(n5_7, A)' db.world.rofl`: 2000 volumes of 500 rows each, 3.8 s the first question, 1.1 s the
next; a volume added to the folder is taken by delta by the world kept, no dearer than evaluating anew (2000 volumes of
500 rows and one more: 1.4 s by delta, 1.6 s anew; the delta from a kept state still reads and writes the whole state,
*A world kept on disk*, so its gain is in the rules it does not run again). A volume written again is read again.

## A world kept in a shared store

**`ROFL_STORE` shares the kept worlds of the question verbs between engines** (2026-11-29). With
`ROFL_STORE=DIR` (a directory) or `ROFL_STORE=s3://host[:port]/bucket[/prefix]` (an S3 bucket, path-style over
http, keys in `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_REGION`: MinIO, S3 itself), a kept world's files
are cut into pages by their content (about 1 MB, a rolling hash choosing where, so that an edit moves only the
pages it falls in), each page stored under the SHA-256 of its bytes and never written again, and the world's root,
the list of its files and their pages, stored under the world's name (`roots/<name>`) and replaced only over the
root it was read as (compare and swap: `If-Match`, `If-None-Match: *`). Before a question verb opens its kept
world it takes the root; where it differs from what it took last, it fetches the pages it lacks, 32 in flight at a
time, and writes the files (a file it holds whole under another name is linked); after it kept a world it puts the
pages the store lacks and then the root, and says both on stderr (`the world was taken from the store: N of its M
pages fetched ...`, `the world was given to the store: ...`). A root another engine replaced first is left as it
is. The engines must share the paths of the world's files and the engine (the world's name is made of them);
`rust/rofl/src/bin/rofl/remote.rs`. Measured on eslint/lib (a kept world of 683 MB, 521 pages; an S3 server in
Python, moto, behind toxiproxy; the fast build on a busy machine; answers equal everywhere):

| latency | A computes, gives | B takes | B again | A takes an edit, gives | B takes it | C takes all |
|---|---|---|---|---|---|---|
| 0 ms | 37.2 s (8.4 s giving) | 5.5 s | 0.24 s | 4.9 s, 14 pages, 11 MB | 0.91 s | 5.4 s |
| 1 ms | 31.0 s | 3.7 s | 0.27 s | 4.3 s | 0.66 s | 4.7 s |
| 30 ms | 30.4 s | 3.8 s | 0.30 s | 4.3 s | 0.72 s | 5.2 s |

examples/store/ holds a docker-compose of MinIO, toxiproxy and three engines, and bench.sh, which times the same
steps at each latency. Not yet: an evaluation reading its pages from the store as a rule step needs them (the whole
world is fetched before it is opened).

## One world on several engines

**`ROFL_NODE=i/n/run` makes the run process `i` of `n` that evaluate one world together**, for `rofl load`, `rofl ask`
and `rofl mesh`. They meet over Timely's channels (rust/rofl/src/mesh/mod.rs, `node`), in one of two ways: with
`ROFL_STORE=tcp://HOST:PORT,HOST:PORT,...`, an address to each, process `i` listening at the i-th; or with
`ROFL_STORE=lan`. The first process also listens at the port after its own, for what the others concluded: leave it
free. Name ports the system does not give to connections (on Linux below 32768): a process that calls one before its
owner listens may be given it to call from, and all wait. A process the others do not reach in `ROFL_NODE_WAIT`
seconds (60) is refused, exit 3, naming each address that is not found; so is, at once, a process whose own port (or the
one after the first's) is taken. A `ROFL_NODE` not said so, or a `ROFL_STORE` with an address that is not HOST:PORT, exit 2.

**With `ROFL_STORE=lan` the engines find each other in the local network** (2026-12-06,
src/lan.rs): no addresses are given; each says on UDP broadcast, port 21066, that the node of its key
(Ed25519, made at the first run and kept in `~/.config/rofl/node.key`) listens at a free port, signed, and answers
each broadcast of its run straight to the node that said it, so a node that takes no broadcasts in (a phone with its
screen off) still hears the others. `ROFL_NODE=*/n/run` numbers the n nodes by their keys, `i/n/run` as given (said
on all or none); the run's name keeps two runs on one network apart. Once a node has heard the n of its run it says
on stderr `lan: node i of n:` and the list, and goes on as with `tcp://`. Another n for the same run, another `-w` (every node runs as
many workers), or two keys for one number, is refused. Between two networks a router keeps broadcasts from (two Wi-Fi networks, a router behind
another), `ROFL_STORE=lan:HOST,...` says the same also straight to those hosts; a node behind a NAT names the
other side and is answered back through it. On Windows a WSL2 node is seen in the network only with `networkingMode=mirrored` in
`.wslconfig`; a firewall must let `rofl` take UDP 21066 and TCP in. models/process/mesh-lan.rofl says, of a set of
machines, whether they find each other and, where not, what stands in the way. Not yet: nodes outside one network
(a rendezvous at enox.dev, w_mesh_rendezvous).

Every process is given the same files and the same question, and as many workers. Each loads the world and keeps its
part of it: a value named by a file's node falls to the process that file is dealt to (the heaviest files first, each
to the process with the least so far; a file over an eighth of a share is spread), any other by its hash. The first
process prints the answer, the same as one process alone; the others print nothing. Nothing is kept. What needs every
row in one place (a `why`, a `whynot`, an `excise`, a question answered on demand, a world of ticks, and one that turns
out to hold an unknown) the first process evaluates alone, and says so on stderr: the answer is right, and the other
machines were no help. Not yet: a live world (`rofl serve`).
rust/rofl/tests/mesh_cluster.rs and mesh_lan.rs hold the answers of two and three processes against one, and
examples/store/trees.sh those of two worlds with a tree.

**The processes do not meet through a folder or a bucket.** The engine before mesh did (up to 1.9); a `ROFL_STORE`
that names one keeps worlds (above), and beside `ROFL_NODE` it is refused. How that engine divided a world and what it
measured is in facts/findings.rofl (`f_each_engine_holds_its_part`, `f_a_firing_asks_for_the_page`) and
docs/releases/1.9.md.

## Why a world is slow: `rofl explain`

`rofl explain FILE...` evaluates the world fresh under the run's walls (`--budget`, `--space`, the memory wall; no new
ones) and says the five rules it spent the most steps on, a step being a partial row that asks a premise or a row a
premise reads. Each rule comes with the file and line it is written at, its steps for each new fact it made, and per
premise how often it was asked, how many rows it read, how many of them matched, and its widest read with what was bound
there. A rule that spends more steps on a new fact than the world does on its average one, with three premises or more,
comes with a rewrite: the premise it spent the most on joined first with the premise it shares the most unbound
variables with, as a relation of its own keeping only the variables the rest of the rule reads, so the rows the join
threw away at every firing are made once, by a key. A rule that reads a view (`view node_of(E, N).`) is unfolded by the engine into a copy for each way its
views unfold, and is named once, where it is written, its steps the sum of its copies, `copies` how many, and the
premises of its dearest copy (vscode/src/vs/base: `keyed_put` 396 M steps in 9 copies, no copy dear enough alone to be
named). `--ask L` evaluates only the cone of the question, as `rofl ask`
does; with no `--ask` every layer runs, so such a run leaves half of the free disk alone and stops there as at any wall, where
before it filled the disk down to the floor. A world that meets a wall is explained as far as it went (exit 3); one a file of
which does not read is not explained at all (exit 2, `"ok":false`), since a world short of its rules is another world. `--json` gives the same as one object: `facts`,
`steps`, `stopped`, and `rules`, each with `where`, `rule`, `steps`, `new`, `copies`, `budget`, `premises` and `hint`;
`by_rule` is every rule in short, `[text, steps, new, concluded, where, id, asks, rows, unmet]`: at one key its largest join was asked `asks` times for `rows` rows a time, and where it concluded nothing `unmet` is the premise that was asked and never met (0: none).

The world is evaluated on mesh and its profile read (*The profile of an evaluation*): a step there is a partial row that
asks a premise or a row a premise reads, as mesh counted them, and a rule's new facts are the ones it was first to conclude.
Each rule also says the steps of the budget its firings took (`budget`), the count the wall is met by: on mesh the facts
the rule derived and the unknowns carried into the relation it concludes. A rule holed by a
builtin's fault (`str_sub` at a negative index, `str_char` past the end) leaves what it concludes unknown, and the engine carries that
unknown through every rule that reads it; those steps are the budget's and read no row a premise counts. Such a rule is
listed whether or not a wall cut the world, and `rofl ask`, `why` and `whynot` say it on stderr when they evaluate:
`unknown: FILE:LINE: a string builtin read a value that is not a string`. A question of a relation the unknown does not
reach is answered from the rows as in any world; one it reaches says `? ... is a shrug` beside its answers. Mend it with a
guard (`string is type_of(X)`): while it stands, no edit is taken by delta; under `sealed(provenance)` the layers the edit does not reach are still taken as
they were. At a wall the
rules come by their steps of the budget, the header says how many of them were carried (`carried`), and the rules whose
holes began the carry are named where they are written, with why (`holes`, each `where` and `hole`). A partial answer
whose budget went mostly to a carry says so instead of offering a larger `--budget`. Over the Zig corpus zig-clap (12
files) with `@graph` and the effects before #332, the wall of 200 M steps was 200.0 M carried, mostly by
`graph.rofl:163` (53.7 M) and `graph.rofl:140` (37.5 M), begun at `lang/zig.rofl:29`: `@import("std")` is shorter than
`.zig`, and `str_sub(T, 0, -1)` holed the rule.

Over the points-to world of the page toy at 500 files (210 K given facts, 0.96 M in all) its first rule is
`pts(T, O) :- p_load(T, X, F), pts(X, B), hpts(B, F, O).`: premise 1 asked 257 K times read 24 M rows, premise 2 then
asked 15.4 M times matched 0.96 M, and the rewrite is `p_load_pts(T, F, B) :- p_load(T, X, F), pts(X, B).` with
`pts(T, O) :- p_load_pts(T, F, B), hpts(B, F, O).`, the plan Differential Dataflow's points-to takes. Over hono's 189 files without tests and the JS model (`@js`) it
names `js-dataflow.rofl:2692`, `may_be[flow](C, global, G) :- resolves[code](C, F), call_returns[flow](F, E), may_be[flow](E,
global, G).`, 0.94 M steps for no new fact, and the rewrite `call_returns_may_be[flow](F, G) :- call_returns[flow](F, E),
may_be[flow](E, global, G).`. The step budget counts conclusions, so a world whose rules read without concluding runs
past it: explain such a world on a part of its files, or with `--ask`.

`--propose-structures` and `npm run structures` say the same world in their own terms and are to go into it; until then
they stand.

**Which join is an N x M**: after the rules, `rofl explain` lists the ten premises (`--json` every one), over every rule and not the five dearest only, where one key read the most rows: the key said by the premise's own variables (`T = slot(n…, "warn")`), how often it was asked, the rows a time and its share of what the premise read (`products` in `--json`). A value that is one place for many (a slot, a constant column, a shared field) shows there before anyone writes a probe: over 2405 vscode files with `@js`, `js-types.rofl:109` read 60 M rows at `I = 0` alone (8.5 K asks, 7.1 K rows each) and `js-walk.rofl:296` 7.2 M at `K = "_register"`.

**Which rule concludes the same fact again and again**: the last list is of the facts concluded again, each derived, sent to its worker, looked up and thrown away: how many of the world's conclusions they were, and the ten rules that did it most, each with how often it concluded, how many of them were new, and the variables its head drops, by which it finds one fact many ways (none: another rule concludes the same facts). `--json` gives every such rule as `repeats` (`where`, `rule`, `concluded`, `new`, `dropped`) beside `concluded` and `again`. The rewrite is to say the fact of what the head keeps before the join, not after it: over 2405 vscode files with `@js`, `pkg_of[walk](N, S) :- pkg[walk](E, S), pkg_does[walk](E, to(N))` concluded 14.8 M times for 207 K facts, its head dropping `E`, a thing of the package `S`; its jobs walked for the package instead of for each thing of it, all the rules of `pkg` together conclude 1.1 M for the same answers.

**A world too large to wait for is explained by the clock**: `rofl explain --budget 2m --ask L FILES` stops the
world after two minutes (`the world stopped at a wall: the clock, after 120 s`) and says the rules it spent the
time on, as at any wall, and then the layers that took longest, round by round: each layer's seconds, rounds and
news, the relations that led its rounds, and whether its news were still not falling as it ended (a layer that would
not end). `--json` gives them as `layers`. Over the whole of excalidraw's packages (736 files, 2026-12-18, 40 s):
`layer 51: 30.0 s, 95 rounds, 3.7 M news; most: may_be[flow] 531.3 K, wput[flow] 351.7 K, ...`.

## A run over time: the series and `growing:`

Every evaluation that runs past 5 seconds leaves, with no flag, its series: one JSON line a round in
`~/.cache/rofl/runs/<start>-<pid>.jsonl` (`$XDG_CACHE_HOME` if set): `t` seconds since the evaluation began, `layer`,
`round`, `news` (worker 0's share of the round's new facts), `rss_mb`, `firings` and `reads` so far, and `top`, the
four relations that made most of the round's news. The file is flushed twice a second, so a run killed by a timeout
leaves what it did up to then. A run's end is a line of `~/.cache/rofl/runs/runs.jsonl`: its `args`, `cwd`, the
`engine` binary and when it was `built`, `workers`, `seconds`, `rounds`, `steps`, `rows`, `peak_rss_mb` and the
`series` file, so runs of several sizes or builds are set side by side with `jq`. A run shorter than 5 seconds leaves
nothing (`npm test` evaluates some 1 500 such worlds). A world written behind an answer is a line there too, where the
run said `peak:` (*What a run held and took, by phase*).

A layer whose news stop falling is said on stderr while it runs, once it has run 30 seconds and again each time its
time doubles: the news of its last 4 rounds are no fewer than of the 4 before. What it holds is `N MB resident`, and
once it spills `N MB in memory and N MB on disk`: the pages of the spilled files are resident too, but the system takes
them back, so they do not count against the wall (`peak_rss_mb` and the series' `rss_mb` hold them).

```
growing: layer 51 has run 23 s and 58 rounds, its news not falling (202492 -> 407673 over the last 4 rounds), 6970 MB resident; most new: wput[flow] 228732, bare_node[flow] 5286, via_sum[flow] 3943, via_holds[flow] 3924 (series: ~/.cache/rofl/runs/1797586283-25584.jsonl)
```

Every 5 seconds of a run, in a round of minutes too, a line without `news` says `held`: the twenty relations that hold
most rows, by all the workers.

**Which rule runs away: `npm run engine:layers -- FACTS.rofl... [--lib F.files]... [--check]`** (a checkout, not the npm
package). A model (`@js`, or the files of each `--lib`) is taken over the facts with no cone, layer by layer, as the
engine takes any world, and watched by the series: where a relation holds more than four times the rows of the largest
one given (models/engine/by-layers.rofl, `may_outgrow`), the run is told to stop, the relation's rules are printed with
their place and what they read, taken out of a copy of the model, and the run goes on from the layers that were whole.
So one run names every runaway relation, and the model and the facts are as they were. The relation named may itself be
innocent and multiply what a rule below it made too much of: look at what it reads. `--check` sets some two dozen of the
relations left against a world evaluated from the files. It costs the kept image on disk (src/vs: 14 GB, and 30 GB of
spill). A run away shows only at the size it happens at: over vs/base (311 files) `keyed_runs_m` is an ordinary relation.

**A world is told to stop from outside by `kill -USR1 PID`**: it stops as at a `--budget` whose time is up, answers what
it has and keeps the layers that were whole, for the next run to go on from.

**Which rule makes a world explode: `rofl explain --scale world.rofl`.** Over a world file that scans a folder
(`scan_root`, *A world file*), `rofl explain --scale[=N,N,...,all] [--budget 2m] world.rofl` takes the files the
scanner reads in path order, each scanned alone with the configuration it reads beside it (package.json,
tsconfig.json, Cargo.toml) into a file of facts of its own (under the temporary folder's `rofl-scale/`, where the
scanner's storeroom answers a file not changed since). The first point (100, 200, 400 and all by default) is
evaluated in a world kept live (`rofl mesh --live`, *A world kept live*), and each next point takes the files that come
by delta: a step of no more than 128 files one file at a time, so that each file's cost is what it added with every
file before it in the world, said in the live world's firings. Each point says its firings, seconds, the most the
live world was resident, the exponent k of its firings against the point before (firings ~ files^k) and what came in
since (its tests and its folders). Within the steepest step (the most firings a file that came in brought) the five
dearest files are said; a step too long to walk is walked again from its start in a new live world. The world is
then explained afresh without the dearest file and with it, and the rules whose steps it raised most are said, each
with its new facts and its steps for a new fact. The file only sets the rule off; the answer is the rule: a rule
explodes on what files meet, so no file is asked alone. Where the live world refuses a change, every point is
explained afresh under the clock of `--budget`, the steepest part halved with every file before it in the world, and
the points before it explained afresh too, so that a curve is said in one unit; a live world that has taken as many
changes as its clock counts is started again where it stands. Where the live world walked the step, each file's cost is the rows its rules read, and the rules
it made read most are the live world's own count (`{"op":"rules"}`): no world is explained afresh, whose clock an
exploding world stops before its profile says anything. Planted faults (excalidraw, the first 652 files, the rule
`asked` or `key_on` put back as they were before their fixes): both made the world only 0.5 % and 5 % dearer in rows
read, so no file's cost showed them; the rules diff named each first, by 6 and 44 times the next rule where the file
explained was the one the halving found (18 minutes), by 1.4 to 1.6 times where it was the dearest file of a last short
step walked one file at a time (8 minutes). Planted an exploding fault (`node_of` unfolding again every array a
parameter is handed, the cause of f_node_of_is_kept_not_unfolded): the walk of every file (`--scale=1,128,...,652`,
12 minutes) and the curve with its steepest step walked (`--scale=100,200,400,652`, 16 minutes) both name
excalidraw/tests/helpers/api.ts, 2.7 G rows read against 0.22 G with the rules as they are, and first the rule that
reads the unfolded `node_of`, `may_resolve` (0.4 G rows). Beside the rules it names the relation that swelled: of the
relations the dearest rule reads (not under `not`), the one the file made gain most facts, with how much of what it held
before. Planted, files 600 -> 610: `node_of[flow]`, 2.8 M facts more, +146 %; with the rules as they are the same place
says `eff_latent[flow]`, 3 K more, +8 %: nothing swelled. Neither the most facts gained in the world (`may_be`, the
recursion `node_of` feeds) nor the most rows read (`may_be`, `member_obj`) names it first: a hub file grows everything.
Over excalidraw's packages, 568 -> 652 files (all 84 that come in are tests): the method took 20 minutes explaining
each point afresh, 9.5 once a world that scans stopped filling the old store, 12.8 halving in the live world (going
back takes files out, dearer than putting them in), 5.7 walking forward; the dearest file was the tests' helper
excalidraw/tests/helpers/api.ts (8.6 M firings), the rules it set off `member_value` through a spread, `asked`
(f_asked_met_every_call_o_came_through) and `via_sum`. `--json` gives `points` (`files`, `steps`, `unit`, `seconds`,
`peak_mb`, `k`, `stopped`, `came_in`), `each` (every file walked: its path, firings, seconds, rows read, the rule that read most and the relation that gained most) and `culprit` (`file`, `dearest`, `firings_by_delta`, `steps_without`,
`steps_with`, `rules` with `rule`, `more_steps`, `more_new`; from a walk `rules` with `rule`, `rows_read`, `relations` and `swollen` with `relation`, `new_facts`, `held`, `read` with `relation`, `rows_read`). `rofl explain --json` alone gives `by_rule` beside
`rules`: every rule's text, steps and new facts.

## A bug report: `rofl bugreport`

`rofl bugreport VERB ARGS...` runs `rofl VERB ARGS...` as you would (the same files, flags, libraries, directory and
environment), with `MESH_TRACE` on and fresh: no kept world is read and none is written, so the trace is of a whole
evaluation. It prints on stdout a Markdown report to send with an issue: the version and build, the operating system,
cores and memory, the command, the `ROFL_*` and `MESH_*` variables set, the exit (or the signal, Ctrl-C, or SIGKILL
for the system out of memory), the time, the peak resident memory, and the whole of stderr: the trace (each layer's
rounds with their news, firings and reads; the census of what a layer holds; the plans that read the most, with their
rules), `cost:`, `hot:`, the walls, the errors. The answers on stdout are counted, never included. Ctrl-C stops the
command, not the report: what it said until then is reported. `rofl bugreport explain FILES...` reports the profile of
*Why a world is slow* as well.

Nothing the person wrote is left in it. Every word, the words of a string one by one, and every path of the command,
the variables, the trace and the profile is a token; a token is kept when the tree this `rofl` came with already says
it (a word some `.rofl` or `.md` of the tree has: the engine's words and every library's relations; a path to a file
of the tree, written `<rofl>/...`), a number is kept, and every other one is replaced by a pseudonym, `name7` or
`path2` (`rule3` for the engine's id of a rule, a hash of its text), the same token by the same pseudonym throughout. So a rule of the person's model reads
`name4(X, Z) :- name9(Y, X), name4(Y, Z).`, its shape and counts intact, and the rules of `@js` read as written. The
policy is a ROFL world, `rust/rofl/src/bin/rofl/redact.rofl` (`hidden(T, K)`), evaluated by the engine over the
tokens. Past 4000 round lines the trace is thinned to one round in every few and the last of each layer, said in the
report. A word of the person's that the tree happens to use too (`user`, `owed`) is kept: it was public already.
Read the report before sending it; the guide's chapter is guide/BUGREPORT.md.

## Exit codes

| code | meaning |
|---|---|
| 0 | answered, whole |
| 1 | the call is wrong: a flag, a value, a file named in it that cannot be read or written |
| 2 | a file is refused: it does not parse or does not load; the kept world (`--kept F`) is stale, damaged, or cannot be kept; or a file of the engine's own on the way (in `$TMPDIR`) cannot be written or read back: it is named with the system's words, and nothing is answered |
| 3 | the world is refused when evaluated: a broken promise, a negation through a cycle |
| 4 | a question is refused: not ground for a why, not a base fact for an excise, outside the cone, an ask nothing could ever answer (*An empty answer is never a typo*) |
| 5 | answered from a world the budget, the space or the memory cut short, or a scan failed, or an ask whose rows may be short; or stdout took no more of the answer (said on stderr, but for a reader that closed the pipe, as `head` does) |
| 70 | a defect: the engine failed (a panic, or an evaluation that says `defect:`) |

A refusal wins over a partial answer: a run with a refused question exits 4.

A rule that reads a relation at an arity no rule concludes and no fact has, where rules conclude it at another, is
said on stderr and run: `diag: arity: RULE reads has_lit/2, which no rule concludes and no fact has; its rules
conclude it at 1`. The literal matches no row, so a negated one is always true; the other arity may be a form the
data brings, so the world is not refused.
A state dump of a cut world exits 0; its holes are in the dump. `rofl load --kept F` of a world a wall cut keeps none
and prints no state, so it exits 5 and says the wall.

## Model libraries

A model is a library of the engine, kept in a folder of its own under
`domains/`, laid out by domain as Enox lays out knowledge, each with a version
of its own and a manifest, `library.rofl`:

| library | folder | needs |
|---|---|---|
| `roles` | `domains/cs/software/code/roles/` | the vocabulary of code roles every language converter writes |
| `concurrency` | `domains/cs/software/code/concurrency/` | what a race across a wait costs, from roles a language's model writes (`race_at`, `feeds`, `anew`, `guard`, `work`): `race_kind`, `acts_twice`, `harms` (*What a race costs, in any language*, below); `@python` and `@js` read its file |
| `lint` | `domains/cs/software/lint/` | the costly shapes of a model's rules and where a rule loses the call or the object, asked as `shape_alarm(Shape, Head)` over the rules a world loads (docs/optimising-a-world.md, *The lint*); `npm test` lints every language model by it, and `npm run lint:met -- js --write` measures each rule it names: small, or an open item of the worklist, never an excuse in words |
| `js` | `domains/cs/software/code/js/` | `roles` |
| `rust` | `domains/cs/software/code/rust/` | `roles` |
| `graph` | `domains/cs/software/code/graph/` | `roles`: the code graph of Python, Go, Java, C#, Ruby, PHP, TypeScript/JS, C, C++, Kotlin, Scala, Lua, Bash, Swift, Dart, Elixir, Haskell, OCaml, Zig and Objective-C (*A code graph of any language*, below) |
| `python` | `domains/cs/software/code/python/` | `graph`: what CPython 3.14's own modules and builtins do outside the program, read from typeshed's stubs (*Python's standard library*, below) |
| `rust_std` | `domains/cs/software/code/rust/std/` | `rust`: what Rust's std, core and alloc do outside the program, read from the toolchain's rust-src (*Rust's standard library*, below) |
| `rust_checks` | `domains/cs/software/code/rust/checks/` | `rust_std`: errors the compiler lets through in Rust, `check[check](What, At, With)` (*Checks of code*, below) |
| `js_checks` | `domains/cs/software/code/js/checks/` | `js`: the same question over JS/TS (*Checks of code*, below) |
| `js_order` | `domains/cs/software/code/js/order/` | `js`: what a Map or a field holds at the moment of a read, by the order of its writes and deletes: `rofl ask 'read_holds_lit[flow](E, L)' @js_order code.rofl`; `@js` alone reads a collection whole, every value put under the key anywhere (examples/notebook/order.rofl.md) |
| `twins` | `domains/cs/software/code/twins/` | the same code in two places of Rust or JS/TS, and what one copy asks and the other does not (*Code written twice*, below) |
| `java` | `domains/cs/software/code/java/` | `graph`: what the public classes of JDK 25 LTS do outside the program, read from the JDK's own sources (*Java's standard library*, below) |
| `csharp` | `domains/cs/software/code/csharp/` | `graph`: what .NET 10 LTS's base class library does outside the program, read from dotnet/runtime's own sources (*C#'s standard library*, below) |
| `php` | `domains/cs/software/code/php/` | `graph`: what PHP 8.6's functions and classes do outside the program, read from php-src: its stubs and the C beneath them (*PHP's standard library*, below) |
| `cpp` | `domains/cs/software/code/cpp/` | `graph`: what GCC 16.2's libstdc++ does outside the program, read from its own sources (*C++'s standard library*, below) |
| `go` | `domains/cs/software/code/go/` | `graph`: what Go 1.27's standard library does outside the program, read from GOROOT/src down to the system calls (*Go's standard library*, below) |
| `c` | `domains/cs/software/code/c/` | `graph`: what musl 1.2.6's C library does outside the program, read from its own sources down to the system calls (*C's standard library*, below) |
| `kotlin` | `domains/cs/software/code/kotlin/` | `graph`, `java`: what kotlin-stdlib 2.5 does outside the program, read from its own sources over the JDK (*Kotlin's standard library*, below) |
| `shell` | `domains/cs/software/code/shell/` | `graph`: what Bash 5.3's builtins and the GNU userland (coreutils, findutils, sed, grep, gzip, tar, diffutils) do outside the script, read from their C sources over `@c`, the flags given deciding (*Shell's standard library*, below) |
| `html` | `domains/cs/software/code/html/` | what an HTML page makes the browser do (a request, a navigation, a script run; as it loads, as an element comes into view, on a click), read from the WHATWG HTML standard's own algorithms (*HTML, whose runtime is the browser*, below) |
| `swift` | `domains/cs/software/code/swift/` | `graph`, `c`: what Swift 6.4.3's standard library, Concurrency, Synchronization and Foundation do outside the program on Linux, read from their own sources over the C library (*Swift's standard library*, below) |
| `repo` | `domains/cs/software/repo/` | what a model wants from git repositories and what came back: the model writes `want_scan(history\|paths\|tags\|api, Id, Url)` for what it is missing, `scan_intent` is what is not yet scanned, and `python3 domains/cs/software/repo/scanner/git_scan.py --out F FILES...` scans only that (a window of history: commits, authors, how few write half, who pushes; names in a tree; the releases of the window; what a C library offers and the effects of each function, by domains/cs/software/code/c/scanner/clib.ts over @c) and asks again until nothing is wanted; first client models/process/techtree (who keeps alone a piece many runtimes rest on) |
| `net` | `domains/cs/net/` | addresses, URLs, hops |
| `web` | `domains/cs/software/web/` | `net`: a service, its routes and its clients |
| `web_js` | `domains/cs/software/web/js/` | `js`, `web`: fetch and express |
| `web_rust` | `domains/cs/software/web/rust/` | `rust`, `web`: axum and reqwest |
| `control` | `domains/eng/control/` | the controller, once: a loop is `wanted(L, X)`, `sensed(L, X)` and `closes(L, Who, Do)`, filled by a rule each; `error(L, X)`, `task(Who, L, X, Do)`, `quiet(L)` are the library's (models/process/mgmt/tree.rofl and unreached.rofl are loops of it) |
| `ux` | `domains/cs/hci/ux/` | `control`: a UX model, an interface said by what the person goes through: `concern(C, Whose, Kind, Where, Words)` closed only by their yes, a talk as `turn` (the state of the person's picture: stable, shaken, aporia and its kinds, emerging, lost), `acted` (what they do: asking, ordering, objecting, fitting, ...), `used`, `got`, the table `moves(State, Act, Operation)` with `any` for the wider row; `step(T, O)` is the next operation, `score(T, Good, All)` the talk's count, `backed`, `shaky`, `unbacked` the table against the talks (models/process/ux/: the first one); on an FKTS node a talk is a volume: `node.rofl` beside it (synced with ux.rofl by enox `fkts/scripts/library.ts`, in no world of files) reads a turn written as the edges `ux:talk`, `ux:n`, `ux:state`, `ux:act`, `ux:used`, `ux:got` of one key, and `ux_step(T, O)` is asked of the node; no command of its own |

The JS model's folder holds its rules (`rules/`), their tables (`facts/`), its
converter (`oxc-roles.rofl`), its scanner (`scanner/`: oxc_scan and the host
facts) and its rendered docs (`docs/`). The manifest is facts:

| fact | says |
|---|---|
| `library(js, "2.0.0")` | the library and its version |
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

The scanner is a program of its own, never built into the engine. The npm
package @grafema/rofl carries every library of `domains/` whole (owner,
2026-12-04: what a default install need not hold is to be kept elsewhere), and
each platform package lays every library's scanner (`domains/**/scanner/<name>`:
`oxc_scan`, `ts_tree`, `rs_tree`) beside `rofl`; a world names it as its scanner
(*A world that asks for its own input*), and a scanner named by a bare name the
`PATH` does not hold is run from beside the engine. So from the package
`uses("cs/software/code/graph"). scan_root(graph, "src").` in a `world.rofl`
scans a folder of any tree-sitter language with no build (`scripts/npm_check.ts`
holds it). A library's rule worlds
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
comment).

*What it could not read.* A scanner goes on past a file or folder it cannot
read (a link to nothing, a folder shut to it, bytes that are no text, a text
its parser refuses): it writes `-- refused: PATH: why` for each, scans the
rest and exits 2. The world takes the rest, and stderr says at every question
`not scanned under DIR, so the answers know nothing of it: PATH: why`, from the
kept world too. Exit 2 without such a line, or any other exit but 0, is a scan
that failed. `oxc_scan`, `rs_tree`, `ts_tree` and `rofl scan` all do so.

A damaged file (a term of another form, a header of more rows than the
file holds) is refused by its line, exit 2. `rofl scan` writes columns (vscode's `vs/base/common`, 155 files:
16.7 MB against 65.9 MB of text, the same facts), and also where it keeps the
ids of a previous scan (`ROFL_SCAN_PREVIOUS`): a file whose facts are the ones it
wrote then goes through as it is, and only the others are matched node by node.
On eslint's 387 files an edit is answered in 1.1 s from the live world, the first
in 5 s, where evaluating anew takes 12 s (f_a_js_edit_rescanned_as_text).

## A code graph of any language

What code-graph tools build from tree-sitter (symbols, what holds them, calls,
imports, inheritance, the files one file uses), each edge with its proof. The
scanner reads a directory of Python, Go, Java, C#, Ruby, PHP, TypeScript, TSX,
JavaScript, C, C++, Kotlin, Scala, Lua, Bash, Swift, Dart, Elixir, Haskell, OCaml,
Zig and Objective-C (`ts_tree --langs`) into tree-sitter's tree, book
`[ast_ts]`; `ts-roles.rofl` turns it into the roles as each language's
description in `lang/` says (a table of which kinds of its grammar declare,
call, read a member, inherit, import, and a rule or two where a language does
more), and `graph.rofl` reads the roles:

From the npm package `rofl scan DIR --out code.rofl @cs/software/code/graph` runs `ts_tree` (it ships beside the
engine) and `rofl ask 'call_named[graph](From, To, How, Line)' @cs/software/code/graph code.rofl` asks it: of the two
routes the cheaper, 0.35 GB against 1.6 GB on 26 files (2026-12-18). A `world.rofl` of `uses("cs/software/code/graph").` and
`scan_root(graph, "src").` scans `src/` itself and is kept: `ts_tree` names each
file and folder it read (`-- reads:`), so an edited or added file is scanned
again. From the tree:

```sh
cargo build --release --manifest-path domains/cs/software/code/graph/scanner/ts_tree/Cargo.toml
domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree path/to/src --out code.rofl   # --lang python,go
rofl ask 'call_named[graph](From, To, How, Line)' @cs/software/code/graph code.rofl
rofl why 'calls[code](F, G)' @cs/software/code/graph code.rofl
```

`call_named[graph](From, To, How, Line)` is each call by the qualified names
of caller and callee (`pkg/models.py:Response.ok`) and how it was placed:
`scope`, `import`, `member` (of a typed value, a module, a class, through
inheritance), `this` (a method's bare name for a member of its type),
`construct`, or `by_name` (the one symbol of that name in the corpus);
`unresolved[graph](C, outside|ambiguous)` is a call it cannot place, and why;
By name, each column a node and so said at File:Line with its text (2026-12-23): `callers[graph]("f", Call, Caller)`,
`callees[graph]("f", Call, Callee)` and `defined[graph]("f", D)`, `f` the symbol's own name or `Type.f`. A `by_name`
edge is a guess: `guess[graph](Name, Call, F, N)` gives each such call and each `ambiguous` one with every symbol F it
may mean, N of them, so a file added to the world that brings a second `f` turns the edge into two guesses and drops
none in silence. A relative import (`./x`) is read from the folder of the file that writes it.
`contains[graph]`, `depends[graph]` (file to file), `qname[graph]` and
`coverage[graph](Used, All)`, of the files that declare a symbol how many
another file uses. 

**A corpus asked by slices** loses the calls between them: over vscode's src/vs/base without its tests (320 files, 12 375
edges), asking each of `browser`, `common`, `node` and `parts` alone misses 2344. `ts_tree --outline` (`rofl scan DIR PREFIX
--outline --out F @cs/software/code/graph`) writes a slice's declarations without the bodies of its functions, 27 to 39 % of its
facts; each slice asked beside the outlines of the others misses 56, every one of them a `by_name` guess, at 1.5 to 3.1 GB a
slice against 3.2 GB whole. Kotlin's grammar names no body, so its outline is the whole.

A new language is a file in `lang/` and a line in
`graph.files`. Checked by `npm test` as `graph_<lang>` over
`examples/graph/<lang>/`.

What the descriptions do not yet read is said, not dropped:
`domains/cs/software/code/graph/audit.rofl`, loaded beside the model with
`grammar.rofl` (every named kind each grammar can write, from `ts_tree
--kinds`), puts every kind of every described grammar in one class,
`kind_class(L, K, told|plain|open)`, with its reason (`kind_plain`,
`kind_open`), and every call site in one class, `call_class(C,
placed|by_name|local|outside|ambiguous|open)`; `class_nodes(L, Class, N)`,
`calls_in(Class, N)` and `open_kind_nodes(L, K, N)` measure a corpus, and
`told_unknown[audit](L, K)` names a kind a description reads that its grammar
cannot write. Open is the share to lower:

```sh
rofl load --ask 'class_nodes(L,C,N)' --ask 'calls_in(C,N)' @cs/software/code/graph \
  domains/cs/software/code/graph/grammar.rofl domains/cs/software/code/graph/audit.rofl code.rofl
```

Checked by `npm test` as `graph_audit`.

`domains/cs/software/code/graph/work.rofl`, loaded beside the audit, turns
what is open into work: `cover_work[audit](L, What, Target, Gain, Unit)`, an
item per open callee kind (`read_callee`), call with no callee
(`read_bare_call`), ambiguous calls (`disambiguate`), open kind (`describe`,
`judge`) and description row its grammar cannot write (`fix_row`), each sized
by the call sites or nodes it would move; `cover_next[audit](L, What, Target,
Gain)` is the item of each language that moves the most calls. Checked by
`npm test` as `graph_work` over the twenty fixtures together.

What a function does to the world outside its program is
`domains/cs/software/code/graph/effects.rofl` with its tables
`effects/<lang>.rofl` (Bash, C, C++, C#, Dart, Elixir, Go, Java, Kotlin, Lua, Objective-C, PHP,
Python, Ruby, Swift, TypeScript, Zig; an Objective-C message is keyed by its whole selector, libc for C and
Objective-C is in `effects/c.rofl`), loaded beside the model:

```sh
G=domains/cs/software/code/graph
rofl ask 'effect_named[effect](Fn, E)' @cs/software/code/graph $G/effects.rofl $G/effects/*.rofl code.rofl
```

`effect_named[effect](Fn, E)` is each function (or file, for code at its top)
by its qualified name and an effect of the vocabulary `effect(E, Area)`
(net, disk, os, time, random, io; stderr apart from stdout, thread_start, proc_state: the process changes its own directory, umask, user or limits):
by a library call it makes (`call_effect[effect](C, E)`), a library value it
reads and uses (`read_effect[effect](O, E)`: `os.environ[k]`, `ENV["K"]`,
`process.env.X`, `System.err`), a C++ declaration that constructs
(`decl_effect[effect](D, E)`: `std::ifstream in(p);`), or a corpus function
it calls by a proof. Where a table names the argument that decides, its
value decides: the mode of `open`/`fopen` (`api_mode`, a language's own
letters by `api_mode_letter`: PHP's `c`), the stream of
`fprintf`/`print(file=)`/`fmt.Fprintln` (`api_stream`), the number of
arguments (`api_argc`: Swift and Kotlin `Date()` read the clock and `Date(t)`
does not, C++ `std::remove(p)` deletes and `std::remove(b, e, v)` is the
algorithm, Elixir `IO.puts(x)` is stdout), an argument's label (`api_label`:
Swift `Data(contentsOf: u)`), or a literal argument (`api_arg_lit`: Elixir
`IO.puts(:stderr, x)`; a device the model cannot name says nothing). A member
of a value read is written when assigned or deleted (`process.env.X = v`,
`delete process.env.X`, `del os.environ[k]` are env_write), and a method
called on it is that value's (`os.environ.update(d)`). A member a corpus
module does not declare, called (Lua's `fs.delete` of a table luarocks fills
at load time), is one of the corpus functions of that name and has the
effects each of them has (`open_mod_call[effect]`). Zig reads a name bound to
a std chain as the chain (`const posix = std.posix;`) and has the rows of
0.16's `std.Io`. A mapping a table indexes passed whole to a call is read
whole (`dict(os.environ)`, `env=os.environ`); Lua's `io.open` reads its mode,
and `ok, m = pcall(require, "x")` binds `m` as `require` would, also into a
local declared before; a package written out (`java.util.Date()` in Kotlin,
Java, Scala) roots as its import would; Haskell's `hPutStrLn stderr` writes
where its handle says. A generator made with a seed (`Random(42)`, `api_seed`)
and its methods say nothing. pytest's `monkeypatch` parameter is a MonkeyPatch
(`api_param`): `setenv` is env_write, `setitem(os.environ, k, v)` writes the
mapping its argument is (`api_arg_map`).
Where the model stops is said too: `effect_open[effect](F)` holds when F, or
a function it reaches by a proof, makes a call the model neither places nor
finds in a table (a library API no row says, a call of a value, a name several
symbols could mean); `rofl why 'effect_open[effect](F)'` names the call.
In Rust `effect_alloc[effect](F, E)` holds when F asks for memory and the crate's own `#[global_allocator]` does E.
In Rust a world is of the machine that scanned it: `built_for[ast_rs](Key, Value)`, written by `rs_tree`, is what `cfg` says there.
What stands under a `cfg` only another system or processor meets (`#[cfg(windows)]`, `#![cfg(..)]`, `if cfg!(..)`, an arm of `cfg_if!` or
`cfg_select!`, a whole module) is `other_platform[rust](X)`; what it does is in no `effect_of`, and `effect_away[effect](F, E)` says
that F does E only there. A feature that is off changes nothing here: it can be switched on.
In Rust `effect_handed[effect](F)` holds when F runs what it was handed (`f()` of
a parameter): the effects are said of who hands it, and F is not `effect_free`.
`effect_free[effect](F)` is a function with no effect and none open: every
call it makes is placed, or said by an `api_none` row to do nothing outside
(`len`, `sprintf`, `tostring`, test assertions).
`api_unknown[effect](L, Root, Key, N)` lists the library calls no row says,
most called first. Checked by `npm test` as `graph_effects` over
`examples/graph/effects/`.

The JS model writes the same words over the same table (`effects/vocabulary.rofl`, `effects/typescript.rofl`) with
`domains/cs/software/code/js/rules/js-api-effects.rofl`, part of `@js`: the root of an outside call is found by the flow
of values (the module a value came out of, a name an import takes from it, a runtime global), so
`rofl ask 'area_of[effect](F, A)' @js code.rofl` needs nothing more. A global read off the global object (`window`, `self`, `globalThis`, `global`) is that global: `window.localStorage.setItem` writes to disk as `localStorage.setItem` does. `call_effect[effect]`, `effect_of[effect]`,
`area_of[effect]`, `api_unknown[effect](javascript, Root, Key, N)`; checked by `npm test` as `js_api_effects`, over the source of
`graph_effects`'s TypeScript. Why a function has the effects it has, or none: `effect_why[effect](Name, Site, Says, What)`,
each call written in the function named Name and what the model says of it, `"does"` (What the effect), `"does through"`
(a function of the program it runs has What), `"one of several does"` (the call runs what the function was handed or keeps,
`d.dispose()`, and one of the functions it may be has What), `"does unless handed another"` (what is written there as the default has What: `load(url, agent = shared())`), `"one of its heirs does"` (the call runs a method that has What
on objects of some class, and which object it is the call does not say), `"what it was handed does"` (the call runs a function its
caller, or the maker of its object, gave), `"later does"` (`p.then(g)`, g has What), `"a listener does"` (the object it is
called on holds a listener that has What), `"nothing outside"` (What the API or the function of the program, which
has none), `"unknown"` (What the API no table says, `""` where the model does not know what the call runs) or
`"unknown through"` (no effect found in the function it runs, but a call below it is unknown: What is that call); an
empty `effect_of` is read so without reading the code.
What an effect hangs on is `effect_under[effect](F, E, When)` (domains/cs/software/code/js/rules/js-effect-under.rofl), every row of `effect_of`
once: `"always"` (a way to E with no test on it), `"under a test"` (each way goes through a test of something the function keeps or finds out: a field, a loop,
an early `return`, which class of object it is), `"only if"` (through a test of something a function on the way was handed: `if (opts.watch)`,
`if (!isRaw(value)) return`, a list handed in, a default nobody replaced), `"in a catch"` (each way goes through a `catch` or a `.catch(h)`). A way is as unsure as
its least sure step, a function as sure as its surest way. `effect_under_at[effect]("f", Site, When, E)` says it of each call written in f: the
call it hangs on, and there the next function to ask of. Over the recorded tests of 25 projects a run saw
92 % of the effects told `"always"`, 63 % of those `"under a test"`, 27 % of `"only if"` and 5 % of `"in a catch"`. Which value of which argument is
asked for is `effect_when[gate]` (*Guards*, below).
An effect is said of the one who asks for it. `retry(save)` does what `save` does, and `retry` and its other callers do
not; a listener put into one emitter, or an option one object was made with, is done by who fires that object and by no
other user of the class. `effect_of` holds only what the function's own code does and runs: what a listener does, or one of
the several things a parameter or a field may hold (`d.dispose()`, `await p`), is not said of the function and is said at the call.
So is a call of what may be nothing (`this.timing?.start()`: whether it is there, who filled the field knows), of a thing
another function lent (`getLogger()?.info()`, `this.withProvider(uri)`), of an element of a list not written in sight, and
of a method heirs say each in its own way (`this.save()`). Who knows which it is hears it: `store.close()`, where close calls
`this.save()`, does for a caller who has a `FileStore` what a `FileStore` does; `flush(store)` is told of by the one who hands the
store on; the method `close` itself is said to do what any of its heirs does; and where the class filled a field with things
of its own (`this.link = v2 ? new A() : new B()`), a call of the field does what either does. Where the caller may bring his own and need
not (`load(url, agent = shared())`, `opts.fetch ?? fetch`, `this.lookup = opts.lookup ?? this.#ask`), the call does what the default written
in that file does, every one of them where it may be several, and a caller who hands a thing of his own is not told of it. A call a function makes whatever happens is not of that function itself
(`app.use = function (f) { boot.use(f); }`), so of two answers the other is left. The rest is
`by_other[effect](F, Call, E)` (`heard[effect](Call, Listener, E)`, `open_call[effect](Call, G)`), and
`unknown_below[effect](F, Call)` is the nearest such call, or one the model does not know, at F or below it; who hands over a function whose effects are not
known is told so, and who was handed it is not blamed for it at every caller. A method of the language on a value known to be of it
(`rows.get(k)` of a Map) is no unknown. An object the
function made itself is no other's: `autorun(f)` does what f does. Nor is an element of JSX under a runtime of
the program's own: who writes `<Page><Clock/></Page>` and shows it does what Page and Clock do, and `<Clock/>` written and not shown does nothing. What a library does with a function it is handed is a table in
domains/cs/software/code/js/rules/js-libraries.rofl (lodash, react, react-query, redux, mobx, p-retry): `lib_gives(P, F, I)`
the call gives a function that runs argument I, `lib_runs(P, F, I, at_once|later)`, `lib_runs_key(P, F, K)` an option; a row
of your own in a file beside `@js` adds a library (`lib_gives("my-utils", "throttled", 0).`), and a redux thunk runs where it
is dispatched. A message to another thread, process or window (`worker.postMessage`, `process.send`, electron's `ipcRenderer`)
is the effect `msg_send`, area `ipc`. Checked by `npm test` as `js_libraries` and `js_emitters`.
What the language's own globals do (`Math`, `JSON`, `Object`, `Promise`, `Map`, `Date`, the typed arrays, `parseInt`, a
method of a value one of them made: `new Map().get`, `Object.keys(o).sort`) is read from TypeScript's lib.es*.d.ts by
`domains/cs/software/code/js/rules/js-es-effects.rofl`: every member the declaration files name does nothing outside the
program (`api_none`), but `Math.random`, `Date.now`, `Date()` with no argument, `Atomics.wait`, `Intl` and `toLocale*`
(the host's locale), and what `Date` computes in local time (`getHours`, `getTimezoneOffset`, `toString`, `Date.parse`,
`new Date(y, m, d)`: the host's time zone, `os_info` as the locale is); `eval`, `Function`, `WeakRef` and `FinalizationRegistry` are left unknown. `api_host_unsaid[effect](Root, Key)`
lists the members of node's globals (`console`, `process`, `Buffer`) no row of the table says, whatever a program calls;
checked by `npm test` as `js_es_effects`, one function per surface.
**Fields** (what a call is handed, field by field, and where a field is written) are
`domains/cs/software/code/js/rules/js-fields.rofl`, part of `@js`. `rofl ask 'sends[field]("fetch", C, Path, V)' @js code.rofl`:
each call written with that name (`fetch`, `x.post`, `mutateElement`), and for each object it is handed (an object
literal, a `FormData`/`URLSearchParams`/`Headers` filled by `append` or `set`, `JSON.stringify(o)` read as o) each
field Path, two levels deep (`method`, `headers.Accept`, `body.title`), and the expression V that fills it, each
literal it may be, and the object the flow says it holds where that is made elsewhere (`body: payload.buffer` names
`const payload = await compressData(...)` too). `rofl ask 'passes[field]("at", "index", C, V)' @js code.rofl`: each
call of a function written `at` and what it hands the parameter `index` (the name where the callee is seen, else its
place from 0): each literal the argument may be, else the argument and where its value is made.
`rofl ask 'writes_field[field]("isDeleted", true, S)' @js code.rofl`: each place S the field is written, `o.k = v` or a
property `{ k: v }` (beside a spread, or handed to an updater), with each literal the value may be through the flow,
and the expression itself where none is known. What a database is asked for (`where`, `select`, `include` of a `findMany`, an `update`) is no write. Checked by `npm test` as `js_fields`.
**Taint** (an outside input that reaches a sink) is `domains/cs/software/code/js/rules/js-taint.rofl`, part of `@js`:
`rofl ask 'tainted[taint](Sink, Source, Kind)' @js code.rofl`, and
`rofl why 'tainted[taint](S, Src, K)' ...` is the path. Both ends are the effect tables: a call that reads from outside
(`env_read`, `disk_read`, `stdin`, `net_request`; `process.env`, `process.argv`; the parameters of a function handed to
one, or to a server) is an input; the argument that says what a call does outside is a sink, `Kind` `command` (what a
shell reads, or the program started), `argument` (the list handed to a program started without a shell), `path`
(`disk_*`), `request` (a URL, an SQL string: `net_request`, `net_connect`) or `code` (`eval`, also as `(0, eval)`,
`Function`, `vm.*`). A module turned to promises keeps its rows (`util.promisify(exec)`, `mz/child_process`). The value goes where the value layer reads it go, and through `+`, a template, a member
or a method of it, an object or array that holds it, and an outside function with no effect (`path.join`); a number
(`Number`, `parseInt`, `Math`, `.length`, `a - b`) cuts it. `carries[taint](E, L)`: E carries `src(S)` or the parameter
`arg(F, I)`, or `only(Kind, L)`, what a check has left of it; `sinks_arg[taint](F, I, Sink, Kind)`: the function F hands its parameter I to a sink, the summary a call
in another file applies. Not followed: a field of an object read outside its class, an outside library with no row; a call that took an input there, or a list
it was put in, is `input_lost[taint](Call, Source)`, said under the answer. It costs
+2 % steps and +0.5 % memory over `@js` without it, and the checks +2.7 % steps more (webpack/lib). Checked by `npm test`
as `js_taint` over `examples/checks/taint/src`: every `tainted_*` case has a path, no `clean_*` case has one, and each `lost_*` case is named by `input_lost`.
**What cleans an input on its way** is `domains/cs/software/code/js/rules/js-taint-checks.rofl`: where a test has passed
(`/^\w+$/.test(x)` read character by character, `===` to a value written, a list of allowed names, `net.isIP`, no `..`
in it, `startsWith` of a path put in order), under its arm, after an `if` that throws or returns, in a function of its own
(`isName(x)`, `mustBeName(x)`), and by a call that takes the danger out (`path.basename`, `replace(/[^\w]/g, '')`). Each
is good for a kind of sink and not for all: `cut[taint](E, Kind)` names the place E where an input stops being a danger to
Kind, `rofl why 'cut[taint](E, Kind)'` the check. A pattern that lets the danger in (`/^[a-z]+.js$/m`, a dot nobody
escaped) is no check. Not seen: one by a library with no row. A check in the caller changes nothing in `sinks_arg`, which speaks
of the function alone; `way_in[taint](F, I, Sink, Kind)` leaves out a function whose every caller has checked what it hands
it, itself or further up, and keeps what the package's entry or a file nobody imports gives out: ask it of a whole program.
An input one method puts in a field of its object (`this.file = f`) goes on where another method of the class reads it.
**Errors** (what may fail, where it is caught, what nobody catches) is `domains/cs/software/code/js/rules/js-errors.rofl`,
part of `@js`: `rofl ask 'escapes[error](F, How)' @js code.rofl` names each entry (an exported function, or what
`module.exports` is and the functions it holds) that lets a failure out, `How` `throws` or `rejects`, and
`rofl why 'escapes[error](F, throws)' ...` is the chain down to the site. A failure starts at `fail_at[error](N, How)`:
a `throw`, a library call that throws on its own (`JSON.parse`, `new URL`, `assert`, what the ES lattice says `exn`),
a sync outside call (`readFileSync`: disk, net, a process), an awaited promise that may reject, a call of a function
that may fail (`may_fail[error](F)`; an async F rejects). `caught_at[error](N, Try)` is the try that catches it.
`unhandled[error](X, How)`: a promise that may reject dropped as a statement (`load(p);`, `p.then(f)`, `Promise.reject`),
an async callback of a timer or an emitter that may reject (`rejection`), a sync one that may throw (`uncaught`).
`swallowed[error](Try)`: an empty handler; `rethrown[error](Try, S, same|wrapped)`; `ends_process[error](C)`:
`process.exit`. It
costs +0.3 % steps and no time or memory over `@js` without it (webpack/lib, 450 files: 19 s, 3.3 GB on the fast build).
Checked by `npm test` as `js_errors` over `examples/checks/errors/src`: each case owes what its name says.
Where one `throw` ends: `rofl ask 'throw_caught[error]("f", Throw, Try)' @js code.rofl` names the try that catches
each `throw` written in the function f (one in an unnamed callback or executor is said of the named function around it),
in its own body or around a call of f at any depth, an awaited async call too; `caught_by[error]("f", Throw, Catch,
Then)` names the `catch` clause or the `.catch(h)` itself and what it does: `stops`, or throws on, the `same` error or a
new one (`wrapped`); `throw_out[error]("f", Throw, Out)` each function the throw gets out of with no try
above: an exported one, a callback the event loop runs (`setTimeout`), or one nothing in the corpus calls. A
`reject(e)` in the executor of a `new Promise` f makes, or a throw there, and `Promise.reject(e)`, is one of f's throws.
A promise is followed as any value is, through names, fields, patterns, arguments and results, to the place that waits
for it: a try around the `await`, `.catch(h)` or `.then(f, h)` takes the rejection; a promise dropped on the floor lets
it out. A generator throws where its elements are asked for: the loop, `yield*`, `.next()`. A promise an `async` function returns
(`return g()`) goes to who called it, past any try around the `return`. What a function throws that was handed over, `w(f)`, comes out
at the call that handed it, through any number of helpers, and at no other caller of `w`; a try inside `w` takes it there
(`hands_at[walk]`, `stopped[walk]`). A function handed to a call the model does
not see into, a package's or the body of a test, is claimed neither way. What if f began to throw: `rofl ask
'would_catch[error]("f", Call, Catch, Then)'` (`rofl ask` says the name as the fact `began_to_throw[error]("f").`; a
world of your own writes it itself): for each call of f, the handler a throw would come to from there and what
it does, or the entry it `gets out` of. The way up is kept once for all throws (`up[walk]`, js-walk-throws.rofl), and
`throw_caught`, `throw_out`, `caught_by` and `thrown_by[flow]` are views over it: no row for each function and throw.
Checked by
`npm test` as `js_throws` over `examples/checks/throws/src`.
**A bundle** is read as the modules it was packed from (`domains/cs/software/code/js/rules/js-bundles.rofl`): in a file
webpack or esbuild wrote each module has its own `exports`, `__webpack_require__(12)` and `require_door()` name their
module, and `asks_unit[walk](Call, Module)` says which. Nothing to switch on.

**JSX** is read by `@js` itself (`domains/cs/software/code/js/rules/js-jsx.rofl`): `<App onSave={f}>text</App>` runs
App with `{ onSave: f, children: text }`, a function or a class (its `render` and the methods React calls on it), through
`memo`, `forwardRef`, `<Menu.Item>` and `{...props}` alike, so `callers[code]("App", Site, In)` names its elements and
f is run where App runs `onSave`. Such an error leaves by React: no `try` around the element catches it. Where the
program has a `jsx-runtime` module of its own, an element is a call of that. What a render makes the browser do is `@react`.
Checked by `npm test` as `js_handed` and `js_own_jsx`.
What else hands a function on, a promise (`resolve`, `reject`, `then`), a table of handlers, a tag, a pattern, is in
`js-walk-forms.rofl`; `examples/notebook/forms.rofl.md` lists the forms, and V8 judges it (`npm run test:nb -- --only forms`).
**Dead exports** are section 10 of `domains/cs/software/code/js/rules/js-modules.rofl`: `rofl ask
'unused_export[code](Name, File, At, How)' @js code.rofl` names each export no file of the corpus imports, by name,
as the default, or through a file that re-exports it (`export *`, `export { a as b } from`), with `How` `unused`
(nobody can), `public` (a package's entry offers it: a target its manifest names exactly under `exports`, `source`
or `main` that is a file of the corpus; a `./*` pattern makes no entry) or `read_whole`: nobody uses it by its name, and
somebody reads the module whole (`ns[k]`, ns handed on, `import()` unless its members alone are read, `require`, `export * as ns from`) and may take any name, or `by_path`: a framework
reads the file by where it stands and takes that name of it (Next's pages and routes, React Router's and Remix's routes, the default of a `NAME.config.ts`; the tables
`by_folder`, `by_name`, `takes_name` of that file name them, and a fact of yours adds one), or `at_home`: no file imports it, and its own file uses it outside its own declaration, so only the word
`export` is dead;
`read_whole[code](File, Site)` is that code. `ns.f` uses f alone, and `typeof ns` in a type nothing. A use inside the file itself is not a use of the
export, it is what `at_home` says. On excalidraw's 549 files: 647 exports, 268 `unused`, 379 `public`, 23 s cold. Checked by `npm test` as
`js_deadcode` over the monorepo `examples/checks/deadcode`.
**Concurrency** (what runs as a task of its own and what two tasks share) is
`domains/cs/software/code/js/rules/js-concurrency.rofl`, part of `@js`: `rofl ask 'race[task](W, A)' @js code.rofl`
names each write W of a binding that lives outside its async function (a module's `let`, a closure's) made from what was
read of it before the await A (`x += await f()`, `if (!c) c = await f()`): another task may write it during A.
`floating[task](X)`: a promise nobody waits for (`load(p);`, `p.then(f)`; `.catch(f)`, `.then(f, g)` and `void p`
are waited for). A function that is not async and gives a promise back counts (`return new Promise(..)`, `return
load(p)`), but not a call that hands it the callback it takes instead; a call that gives a promise at one end of its
function and something else at another is `floating_sometimes[task](X)`. Outside calls are promises by a table
(`api_promises[error]`: fs/promises, fetch, axios, pg ..), so `socket.write(..)` is none. By the tests of avvio, pino,
async and fastify, watched by Node's own promise hooks: 179 of the 300 promises left alone are named (108 of the others
are of a package not scanned), 4 of 181 named are not so. A function that gives back what the one handed to it gives
(`invokeFunction(f)`) is a promise only where f is; `app[name](..)` and a callback that is async in one place alone are
sometimes one. `loop_wait[task](A, L)`: an await on every turn of the loop L whose result no later turn needs.
`serial[task](A, B)`: `const x = await f()` and right after it an await that reads none of what it declared, one
`Promise.all`. `detached[task](F, C)`: an async callback whose caller drops its promise (`forEach`, `filter`, a timer,
an outside call's callback). `task[task](F, How)` (async, microtask, macrotask, io), `thread[task](C)` (`new Worker`),
`shared[task](D, F)`: a binding one task writes and another touches. Not followed: the fields of `this` and of objects,
an emitter's callbacks, a worklist a loop mutates through an object (it is not seen as carried). It costs +0.14 % steps
and no memory over `@js` without it (webpack/lib, 450 files: 0 races, 10 loops ESLint's `no-await-in-loop` names too,
2 serial pairs, 10 floating promises, 6 shared bindings). Checked by `npm test` as `js_concurrency` over
`examples/checks/concurrency/src`: each case owes what its name says, and ESLint's `require-atomic-updates` and
`no-await-in-loop` agree line by line.
A callback run in a later turn is a wait too: `race[task](W, C)` with C the call that hands it on,
`stale_use[task](Use, Test, C)` a place asked before the turn and used after it while another function writes it, and
`stale_path[task](W, A)` a file asked about at A and changed at W in a later turn, by the same path, in a callback or in a later
step of one chain of promises. Three answers ask in which order turns may come: `stuck_flag[task](W, C, A)`: W raises a
flag only the timer C takes down, and the turn of A drops the timer and leaves it up (`this.busy = true; t = setTimeout(..)`, and
elsewhere `clearTimeout(t)` alone); `port_let_go[task](R, C)`: R uses a port behind the close C of the server that held it;
`reads_unfilled[task](R, W)`: R reads at the end of one stream what W puts there from another the first feeds. Two
ask what another turn let go while this one waited (an `await`, or a callback of a later turn):
`used_after_gone[task](R, A, W)`: behind the wait A, R uses a place that W emptied (`await load(); this.sock.write(x)`, and elsewhere
`close() { this.sock = null }`); `made_after_gone[task](W, A, C)`: behind the wait A, W makes a thing where C has already let the old one
go, and nobody will let this one go (`await poll(); this.t = setTimeout(..)`, and elsewhere `clearTimeout(this.t)`). Neither is said where the
woken turn looks first (`if (this.closed) return`, `token.isCancellationRequested`), or the closer drops the timer the turn hangs on. The order
is of lines. Three ask what two turns do that both found the same and both waited: `filled_twice[task](W, A, T)`: T finds the place empty,
A waits, W fills it with a thing that has to be let go, so the first one never is (`if (!this.ref) this.ref = await open()`, and elsewhere
`this.ref?.dispose()`), or T asks whether a whole table is empty and W adds to it; `added_twice[task](W, A, C)`: C empties a list, A waits,
W adds to it (`this.xs = []; for (const x of await get()) this.xs.push(x)`); `wiped_newer[task](W, A, R)`: R hands on what lies in a place, and
W empties the place behind the wait, though a newer thing may have been put there. An answer kept for later (`if (!this.tags) this.tags =
await read()`) is not said: the second work is only spent. Not followed: which of several objects of one pool a turn holds, a flag asked before a wait and not after it, and events of
the program around (`w_js_races_by_the_order_of_events`, `w_js_races_mended_in_packages`).

**Which shape a race has**: `rofl ask 'turn_race[task](How, W, A, E)' @js code.rofl` (`js-races.rofl`): 24 shapes, each read out of a race that was
found in a real package and mended. W is the place that goes wrong, A the wait or the hand-over before it, E what the other turn does; How says
which it is. An end one turn does not hear: `added_after_sweep` (W adds to a list E has gone through and closed), `stand_in_used` (the `true`
that stands for a thing while it is fetched is used as the thing), `state_set_back`, `loose_timer`, `put_off_outlives`, `made_past_the_closer`,
`pushed_after_end`, `one_turn_forgets`, `begun_again`, `kept_callback`, `told_too_soon`. A second asker: `timer_laid_twice` (the first timer is never
cleared), `disk_work_twice`, `two_processes_make`, `closed_twice`, `filled_by_helper`, `setting_shared`, `disk_change_unwaited`. An older answer over a
newer one: `read_as_own`, `request_laid_over`, `answer_to_old_ask`, `joined_other_ask`, `list_laid_over`, `word_of_older_ask`. The head of the file
says each in a line, examples/checks/concurrency/src/shapes.js has each beside its mend. Few rows are usual: 10 over the 6352 files of vscode's src/vs. **No row
says nothing**: of 80 real races of packages no rule was read from, all race answers together name 3 and `turn_race` none (2027-01-02). Of the
52 places they named there 17 were right, 23 can happen and spoil nothing, 12 cannot happen: read each before you mend it.

**Code that never runs**: `rofl ask 'dead_site[code](C)' @js code.rofl`, every call in an arm no run enters or after a step that
always leaves; `guarded[code](C)` one that may not run when its function runs, and neither of the two one that runs each
time. A test is decided (`decided[code](T, B)`, js-dataflow.rofl) only by what is written in sight: a literal, a name written once, a
comparison of them, a place of an object or a list (`{ on: false }.on`, `[1, 0][1]`, `xs.length`) that nobody writes, renames or hands on,
what a function called where it is written returns, and a parameter all calls hand one way: a flag nobody passes, `trace(x, false)`
everywhere, an option no caller names (`{ loud }`, `o.loud`), `mode === 'c'` where the calls say 'a' and 'b'. All calls are known only of a
function or class whose name is called and nothing else in its file, never exported, stored or handed on. A name written again is decided where
every write that may reach the test decides it one way (`let t; if (x) t = undefined; if (t)`); `finally` and a handler are taken to run before the block's writes too. A field of an instance decides nothing.

**Guards** (when an effect happens) is `domains/cs/software/code/js/rules/js-guards.rofl`, part of `@js`:
`rofl ask 'effect_when[gate](F, E, Kind, Who, Key, How)' @js code.rofl` gives each way by which F has the effect E:
`always`, or only when a value is `truthy` or `falsy`, or How is `is(V)` or `isnt(V)`, a literal it is compared with (`===`, `!==`, a `switch` case): F's parameter Who (Key `""`) or its option field Key
(`if (opts.write) fs.writeFileSync(...)`, `if (dry) return;` before it, `if (!o.silent)`, `opts && opts.sync`), or the
environment variable Who (`if (process.env.DEBUG)`); `open` where a callee's condition takes an argument the model
cannot read. A call carries its callee's ways: a literal argument decides (`save(p, d, { write: false })`), the
caller's own parameter or its field carries the condition one function up. `effect_if[gate](F, E)`: F has E only under
a condition. `effect_off[gate](S, E)` (`effect_off_at(File, Line, E)` by line): the call S turns off an effect its
callee may have; `rofl why` names the argument. `effect_dead[gate](C, E)`: an outside call under a literal test
(`if (false)`), which js-dataflow.rofl now reads as a dead arm. Of the outside calls, an argument decides the effect
where Node says so (`api_arg_guard` in js-api-effects.rofl): `fs.open`'s flags (`'r'` reads, `'w'`/`'a'` write, `+`
both, none `'r'`), a descriptor written 1, 2 or 0 (`fs.writeSync(1, s)` is standard output, `fs.readFileSync(0)`
standard input), `process.kill(pid, 0)`; any other value keeps the table's rows. Several tests over one site
(`a || b`, an `if` in an `if`, cases that fall into one another, a parameter with a default) are weighed at each call that
writes its arguments in place. A test the model cannot read (a call, `typeof x`) is no condition: the way stays `always`; an
argument it cannot follow (`f.call(o, x)`, a spread, a function handed on to be called) leaves the effect `open`, never off. It costs +1.8 % steps and no memory over `@js` without it
(webpack/lib, 450 files: 31 functions whose effect only a condition opens). Checked by `npm test` as `js_guards` over
`examples/checks/guards/src`: each case owes what its name says.
**Types** (which method a typed receiver runs) is `domains/cs/software/code/js/rules/js-types.rofl`, part of `@js`:
where the values do not reach a receiver (a parameter of an exported function, a field a constructor was handed, a
result), the TypeScript declaration says what it is, and `dispatch[typed](C, M)` is every method that type allows the call to run (the call graph, effects, taint and
errors do not take it for an answer: they go by the objects that came, see `unknown_call` above): the type's own and those of every class
below it, an interface's implementations, each by its own method or the nearest inherited one. Type arguments travel
(`targ[typed](E, I, T)`): a class's method returning its type parameter (`Box<Store>.get()`), a library member that
returns one (`lib_returns_arg`, read from lib.es*.d.ts: `Map.get`, `Array.pop`, an element of `for ... of`), an element
by index, what is awaited, and the parameter of a function handed to the library (`xs.map((x) => ..)`) or to a function
of the corpus. `place[typed](E, Y)` is where the type of E is written, its arguments with it, at any depth
(`Promise<Key[]>`); checked as `js_type_places` over `examples/checks/type-places/src` by the same oracle. A union
is read part by part and narrowed by `instanceof` both ways and by a guard whose function says `x is T`;
`unknown_call[typed](C, any)` is a call on `any`, said unknown rather than guessed. Checked by `npm test` as `js_types`
over `examples/checks/types/src` against TypeScript's own language service (`examples/checks/types/oracle.mjs`, "go to
implementation"). vscode's src/vs/base (309 files): call edges 15.9 K -> 25.2 K (4 735 calls no value reached), steps
+7.8 %, time +4 %, the heap 5.2 -> 7.4 GB: the call graph's closure, stored whole on mesh, grew 2.8 -> 6.9 M pairs, mostly `dispose()` on
an `IDisposable`, which every disposable class implements. The model asks no closure of its calls since 2026-12-23: a
call on a cycle is `eff_ring[code](F, G)`, found among the calls that share the heaviest function above and below.

**Python's standard library** is the library `@python` (`domains/cs/software/code/python/`), over `@graph`'s
Python and its effect table: `rofl ask 'effect_named[effect](Fn, E)' @python code.rofl`, where code.rofl is what
`ts_tree DIR` wrote. What CPython 3.14's modules declare is read from typeshed's stubs, not typed member by member:
`scanner/typeshed.ts TYPESHED` scans `stdlib/*.pyi` with ts_tree and asks `scanner/stubs.rofl` for each module's
functions, classes, their members, the class a function returns, the classes a class extends and its re-exports
(`from _socket import gethostbyname as gethostbyname`, `from posixpath import *`), keeping the modules
`stdlib/VERSIONS` gives 3.14 and the branches `if sys.version_info` takes on it; it writes
`domains/cs/software/code/python/facts/stdlib-surface.rofl` (`py_module`, `py_member`, `py_method`, `py_returns`, `py_base`, `py_import`).
`stdlib-effects.rofl` says from it: every member of a module that works on memory alone (`re`, `json`, `hashlib`,
`collections`, `os.path`'s names, ... `py_quiet(Spec)`) and every method of a value one of them made (`re.compile(p).match`,
`hashlib.sha256(b).hexdigest`, `os.path.join(a, b).count`) does nothing outside, unless a row of the table says it does;
so do builtins (`len`, `str(x).split`, `dict(a).get`) but `print`, `input`, `open` (typed) and `exec`, `eval`,
`compile`, `breakpoint`, `help` (left unsaid); a file `open()` gives reads the disk by its `read*` methods and writes it
by `write*`, `flush`, `truncate`. `py_unsaid[effect](Spec, Name)` is the work list, a function of a module that is
neither quiet nor said, whatever a program calls; `py_typed_off_surface[effect](Spec, Name)` a row naming a member
the stubs do not declare (`time.clock`, gone in 3.8). Checked by `npm test` as `python_oracle`: the functions of
`examples/python/oracle/src` with their effects written beforehand (`expected.rofl`), `oracle.rofl` saying
`oracle_score(Pass, Unknown, Wrong, N)` (18, 3, 0 of 21; the three unknown call a method of a value of no known type).

**Where a value of Python goes**: `flows[py](X, Y)` of `@python` (`domains/cs/software/code/python/flow.rofl`), the value at X
may be the value at Y unchanged: a name read, an assignment and a tuple unpacked, an argument into its parameter by position,
keyword, `*args` and `**kwargs`, a result into its call, an attribute written and read through `self` or an instance, a name
of another module. A place with no node is a term: `var(Scope, Name)`, `fld(Class, Key)`, `res(F)`, `elem(P)`; a walk from a
value is the closure of `flows[py]` from its node. Checked by `npm test` as `python_flow` (`examples/python/flow`, its
`expected.rofl` written before the rules; `flow_score(Hit, Missed, Wrong, N)`, 31, 0, 0 of 31).

**What a Python function does with its inputs**: `summary[py](F, In, Out)` of `@python`
(`domains/cs/software/code/python/summaries.rofl`), said once for every call of F: the value its input In (a parameter
`var(F, Name)`, `elem(var(F, Name))` for what `*args` or `**kwargs` collect, an attribute `fld(C, Key)` it reads) is
given may be unchanged its result `res(F)`, an attribute `fld(C, Key)`, or argument I of a call with the effect E,
`eff(E, I)`. A call inside F is crossed by its callee's summary, so summaries compose and a recursion is a fixpoint; a
function held by a value (passed by name, given to a decorator) is what the call of that value runs, and `f(*a, **kw)`
hands the elements on. Checked by `npm test` as `python_summaries` (`examples/python/summaries`, `expected.rofl` written
before the rules and confirmed by Python running `trace.py`; `sum_score(Hit, Missed, Wrong, N)`, 22, 0, 0 of 22).
**Taint in Python** (an outside input that reaches a sink) is `domains/cs/software/code/python/taint.rofl`, part of
`@python`, in the words of `@js`'s: `rofl ask 'tainted[taint](Sink, Source, Kind)' @python code.rofl`, and `rofl why` of
it is the path. Both ends are the effect table: an input is a call or a read of `env_read`, `disk_read`, `stdin`,
`net_request` (`os.environ[...]`, `os.getenv`, `input()`, `open(p).read()`, `urlopen`) or `sys.argv`; a sink is the argument
of `proc_spawn` (`command`, every argument), `disk_*` (`path`), `net_request` (`request`), `execute` of a database the table
names (`sql`) or `eval`/`exec`/`compile` (`code`). Inside a function the value goes where `flows[py]` moves it and through
`+`, `%`, an f-string, an attribute, an element or a method of it, a list that holds it and a library call with no effect
(`os.path.join`, `"{}".format`); `int`, `len` cut it, `shlex.quote` cleans it for `command` only (still a `path`). A call of
the corpus is crossed by what the callee says once of its parameters: `sinks_arg[taint](F, P, Sink, Kind)`, F hands its
parameter P to the sink. +1.5 % steps on 1000 files of Django, time and memory in noise. Checked by `npm test` as
`python_taint` (`examples/python/taint`: Python ran every case with each input marked and an audit hook on every sink,
`trace.py`; `taint_score(Hit, Missed, Wrong, N)`, 16, 0, 0 of 16, no path from the 7 clean cases).
**Where a value of Java goes**: `flows[java](X, Y)` of `@java` (`domains/cs/software/code/java/flow.rofl`), the value at X
may be the value at Y unchanged: a name read or assigned, an argument into the parameter of the overload whose arity the call
has (varargs into its elements), a result into its call, a constructor's argument (`new`, `super(..)`, `this(..)`), a field
written and read through `this`, an instance, the class or a bare name, a lambda run by the call of its interface. A place
with no node is a term: `var(Scope, Name)`, `fld(Class, Key)`, `res(F)`, `elem(P)`. Checked by `npm test` as `java_flow`
(`examples/java/flow`, its `expected.rofl` written before the rules; `flow_score(Hit, Missed, Wrong, N)`, 47, 0, 0 of 47).
**What a Java method does with its inputs**: `summary[java](F, In, Out)` of `@java`
(`domains/cs/software/code/java/summaries.rofl`, over `flows[java]`), said once for every call of F: the value its input
In (a parameter `var(S, Name)`, `elem(P)` for what a varargs parameter collects, a field `fld(C, Key)` it reads) is given
may be unchanged its result `res(F)`, a field `fld(C, Key)`, or argument I of a call with the effect E, `eff(E, I)`. A
call inside F is crossed by the summary of what it runs (the overload of its arity, every override below the method
placed, a lambda that reaches its receiver, `super(..)`), so summaries compose and a recursion is a fixpoint. Checked by
`npm test` as `java_summaries` (`examples/java/summaries`, `expected.rofl` written before the rules and asserted by
`verify/Verify.java` under `java -ea`; `sum_score(Hit, Missed, Wrong, N)`, 34, 0, 0 of 34).
**An outside input of Java that reaches a sink**: `tainted[taint](Sink, Source, Kind)` and `sinks_arg[taint](F, P, Sink,
Kind)` of `@java` (`domains/cs/software/code/java/taint.rofl`), the words of `@js` and `@python`. Inputs are the effects
(`env_read`, `disk_read`, `stdin`, `net_request`), `System.in` and `main`'s argv; a call that makes a handle the table says
methods of (`url.openConnection()`) is no input yet, a stream is. Sinks: a command (any argument of a `proc_spawn`, or the
`ProcessBuilder` started), a path (the file a static call or a constructor names), a request (the argument, or the `URL`
opened), SQL (JDBC's `executeQuery`, `prepareStatement`...), a class name (`Class.forName`, `loadClass`), a stream
deserialized (`readObject`). Carried by `flows[java]` inside a method, by `+`, arrays, a library call, what is added to a
collection or a builder, and across a call of the corpus by what its method says of its parameters (its result, a sink, a
field); a JDK call whose every overload returns a number or a boolean carries nothing. Ask
`rofl ask 'tainted[taint](S, Src, K)' @java code.rofl`. Checked by `npm test` as `java_taint` (`examples/java/taint`: Java
ran every case under strace with each input marked, `trace.py`; `taint_score(Hit, Missed, Wrong, N)`, 16, 0, 0 of 16, no
path from 9 clean cases).
**Whether Python code runs**: `control.rofl` of `@python` (`domains/cs/software/code/python/control.rofl`), in the words of
js-controlflow: `guarded[py](X)` a call or statement may not run when its def runs (an arm of if/elif/else, a case, a loop's body,
a handler, the right of and/or, `?:`, a comprehension, a lambda, a step after one that may leave), `dead[py](X)` it never runs
(after a return, raise, `sys.exit` or a call of a function that never returns; in a handler nothing reaches; in a def nothing
runs), `never_returns[py](F)`, `f_raises[py](F, Class)`, `reached[py](F)` (runs on every run from a module's top or its
`__main__` block), `unreached[py](F)` (private and named nowhere). Checked by `npm test` as `python_control`
(`examples/python/control`, its `expected.rofl` written before the rules and checked by `python3 trace.py`;
`cf_score(Right, Loose, Wrong, N)` 54, 0, 0 of 54, `fn_score` 24, 0, 0 of 24).
**What may fail in Python and where it is caught**: `errors.rofl` of `@python`
(`domains/cs/software/code/python/errors.rofl`, book `[error]`, the words of `@js`'s `js-errors.rofl`):
`fail_at[error](X, How)` (raise, builtin, io, exit, call), `raises[error](F, Class)`, `caught_at[error](X, Handler)`,
`escapes[error](F, Class)` (a public def that is not nested lets it out), `unhandled[error](F, thread)` (a
`threading.Thread` target that may raise), `swallowed[error](H)` (an `except` that only passes, a `finally` that
returns), `rethrown[error](H, X, same|chained|hidden|wrapped)`, `ends_process[error](X)`. A failure starts at a `raise`,
a library call that raises on bad input (`int`, `json.loads`, `subprocess.check_output`: the table `err_lib` of the
file, written by hand since typeshed says no raises), a call with an effect of the disk, the network or a child process
(OSError), `sys.exit` (SystemExit) or a call of a function that may raise, and climbs to the first handler that takes
its class or a base (builtins, the table's classes and the corpus's own by their bases), a `contextlib.suppress`, a
`with` of a class whose `__exit__` returns True, a `finally` that returns. Not followed: `d[k]` (every subscript),
a missing attribute, a closure, a library's callback. Ask `rofl ask 'escapes[error](F, C)' @python code.rofl`; `rofl why`
of it is the chain down to the site. +1.3 % steps on 1000 files of Django, time and memory in noise. Checked by
`npm test` as `python_errors` (`examples/python/errors`: Python ran every case, `trace.py`; `err_score(Kind, Hit,
Missed, Wrong, N)`, 41 of 41 over escapes, handled, rethrown, swallowed and unhandled, 0 wrong).
**What runs apart in Python and what it loses**: `concurrency.rofl` of `@python`
(`domains/cs/software/code/python/concurrency.rofl`, book `[task]`, the words of `@js`'s `js-concurrency.rofl`):
`task[task](F, async|thread|process|callback)`, `starts[task](X, F, How)` (the call that hands F to a thread, an
executor, a pool, `asyncio.to_thread`, `loop.call_soon`), `thread[task](C)`, `floating[task](X)` (a coroutine or a
task dropped), `never_runs[task](X)` (a coroutine nobody awaits), `detached[task](F, X)` (an `async def` handed where
nobody awaits it), `race[task](W, Await)` (read before the await, written after it, outside the function: a module's
name, `global`, `self.attr`, `d[k]`), and what it costs from `@concurrency` (below), `unlocked[task](W, Place)` (a thread's write with no `with lock:`),
`loop_wait[task](Await, Loop)`, `serial[task](A, B)`, `shared[task](Place, F)`. What the library does is read from
typeshed's stubs (`py_async`, `py_takes_fn`, `py_alias` of `domains/cs/software/code/python/facts/stdlib-surface.rofl`); where a handed function runs is
the table `conc_where` of the file, by class. Not followed: a write by a method call (`d.update`), `acquire()` and
`release()` as calls, what a thread's target calls, `loop.create_task`. Ask `rofl ask 'race[task](W, A)' @python
code.rofl`. +0.5 % steps on 1000 files of Django, memory in noise. Checked by `npm test` as `python_concurrency`
(`examples/python/concurrency`: Python ran every case, `trace.py`, each race twice at once and one after the other;
`conc_score(Kind, Hit, Missed, Wrong, N)`, 31 of 31 over 43 cases, 0 wrong; a lost update is seen as a state that
differs from the runs one after the other, work done twice as more calls, an act done twice as more lines in a file).
**What a race costs, in any language**: `@concurrency` (`domains/cs/software/code/concurrency/races.rofl`) says it once
from roles a language's model writes in book `[race]` (as `@roles` is one vocabulary for every parser): `race_at(W, Await)`,
`feeds(W)` (the value written is made of what was read before the wait), `anew(W)` (`x -= a`), `guard(W, Await,
done|value)` (a check of the place decides the write: is it there yet, or how much), `work(Await, Effect)` (the effect
of what is awaited). It answers `race[task](W, A)`, `race_kind[task](W, A, lost_update|stale_check|effect_twice|done_twice|blind)`,
`acts_twice[task](W, A, Effect)` (a done check lets two tasks both do an act outside that is not idempotent: write,
send, spawn, print; reading the disk, the clock, the environment is) and `harms[task](W, A)` (lost_update, stale_check,
effect_twice: state lost or an act repeated; done_twice and blind only spend work). `@python` (`concurrency.rofl`) and
`@js` (`js-concurrency.rofl`) both write the roles; `rofl ask 'harms[task](W, A)' @python code.rofl`. Checked by
`python_concurrency` (Python ran it) and `js_concurrency` (`kind_missing`, `kind_extra` by hand per case; ESLint's
require-atomic-updates does not see a stale check, `balance -= n` after `if (balance >= n) await ...`). Django 1000
files: 1 lost update (sessions `apop`), 7 done twice, no act twice; cost in noise.
**Where a value of C# goes**: `flows[csharp](X, Y)` of `@csharp` (`domains/cs/software/code/csharp/flow.rofl`), the value
at X may be the value at Y unchanged: a name read or assigned, an argument into the parameter of the overload whose arity
the call has, by position or by name, a default where the call leaves one out, a `ref` or `out` parameter back into the
caller's variable, a result into its call, a constructor's argument (`new`, `: base(..)`, `: this(..)`), a field or an
auto-property written and read through `this`, an instance, the class or a bare name, a property with a body through its
setter's `value` and its getter's result, a lambda run as a delegate (`f(x)`, `f.Invoke(x)`). A place with no node is a
term: `var(Scope, Name)`, `fld(Class, Key)`, `res(F)`. Checked by `npm test` as `csharp_flow` (`examples/csharp/flow`, its
`expected.rofl` written before the rules and run by `dotnet run` in `verify/`; `flow_score(Hit, Missed, Wrong, N)`, 73, 0, 0 of 73).
**Where a value of PHP goes**: `flows[php](X, Y)` of `@php` (`domains/cs/software/code/php/flow.rofl`), the value at X may
be the value at Y unchanged: a variable read or assigned (a variable is the whole function's; an arrow function sees those
around it, a closure only its parameters and what `use` hands it), an argument into its parameter by position or by name, a
default where the call leaves one out, the rest into a variadic one's elements, `...$a` spread into the parameters, a
by-reference parameter back into the caller's variable, a result into its call, `new` and `parent::__construct`, a promoted
parameter into its property, a property or constant through `$this`, an instance, `self::`, `static::` or the class, a closure
run by a call of the variable holding it, `??` and `?:`, an array's elements (`[..]`, `$a[] =`, `$a[k]`, `[$x, $y] =`,
`list(..) =`, `foreach`). A place with no node is a term: `var(F, Name)`, `fld(Class, Key)`, `res(F)`, `elem(P)`. Checked by
`npm test` as `php_flow` (`examples/php/flow`, its `expected.rofl` written before the rules and run by
`php -d zend.assertions=1 verify/verify.php`; `flow_score(Hit, Missed, Wrong, N)`, 79, 0, 0 of 79).
**What a PHP function does with its inputs**: `summary[php](F, In, Out)` of `@php`
(`domains/cs/software/code/php/summaries.rofl`, over `flows[php]`), said once for every call of F (a function, a method,
a closure, an arrow function): the value its input In (a parameter `var(F, Name)`, `elem(P)` for what a variadic P
collects, a property `fld(C, Key)` it reads, a variable a closure sees) is given may be unchanged its result `res(F)`, a
property `fld(C, Key)`, a by-reference parameter `var(F, Name)`, or argument I of a call with the effect E, `eff(E, I)`.
A call inside F is crossed by the summary of what it runs (every override below the method placed, so `static::` reaches
the class called; a closure; a callable named by a string, `[C::class, 'm']` or `call_user_func`). Where an input reaches
a call or a read that `__call`, `__callStatic` or `__get` answers, `summary_open[php](F, In, C)` says so instead of a
guess. Checked by `npm test` as `php_summaries` (`examples/php/summaries`, `expected.rofl` written before the rules and
asserted by `verify/verify.php` under php; `sum_score(Hit, Missed, Wrong, N)`, 44, 0, 0 of 44).
**An outside input of PHP that reaches a sink**: `tainted[taint](Sink, Source, Kind)` and `sinks_arg[taint](F, P, Sink,
Kind)` of `@php` (`domains/cs/software/code/php/taint.rofl`), the words of `@js`, `@python`, `@java`, `@csharp` and
`@rust`. Inputs are the effects (`env_read`, `disk_read`, `stdin`, `net_request`; a read of `STDIN` or `php://stdin` is
stdin, `php://input` the request) and the superglobals (`$_GET`, `$_POST`, `$_COOKIE`, `$_REQUEST`, `$_FILES`, `$_SERVER`
the request, `$_ENV` the environment). Sinks: a command (the first argument of a `proc_spawn`, backticks), a path (the
first argument of a function that reads, writes or deletes a file; `include` and `require`, which are code too), code
(`eval`), SQL (`PDO`, `mysqli`, `SQLite3` and `mysqli_query`, `pg_query`), `unserialize`, `header`, `curl_init`'s URL,
and the page (`echo`, `print`, and a call whose C in php-src writes PHP's output: `printf`, `print_r` unless it returns
the text). Carried by `flows[php]` inside a function, by `.`, `.=`, a string, a heredoc or backticks it is written into,
a cast to text, an array, an element or a library property read off it, a call of the library, and across a call of the
corpus by its summary (its result, a property, a by-reference parameter, a closure's `use()`); a call whose stub in
php-src returns a number or a boolean (`intval`, `strlen`, `count`: `php_scalar` of `domains/cs/software/code/php/facts/php-surface.rofl`) or a cast
to int, float or bool carries nothing, and `escapeshellarg`, `htmlspecialchars`, a driver's `quote` clean a value for
their kind of sink. Ask `rofl ask 'tainted[taint](S, Src, K)' @php code.rofl`. Checked by `npm test` as `php_taint`
(`examples/php/taint`: PHP ran every case under strace with each input marked, `trace.py` and `verify/run.php`;
`taint_score(Hit, Missed, Wrong, N)`, 30, 0, 0 of 30, no path from 13 clean cases).
**Whether PHP code runs**: `control.rofl` of `@php` (`domains/cs/software/code/php/control.rofl`), in the words of
@csharp's: `guarded[php](X)` a call or statement may not run when its function runs (an arm of `if`, `elseif` and `else`,
a section of `switch`, an arm of `match`, a loop's body, a handler, the right of `&&`, `||`, `and`, `or`, `??`, `??=`,
`?:`, a call after `?->`, a closure's body, a step after one that may leave, after a `yield`, or after a call of one known
function whose own throw may leave it), `dead[php](X)` never (after `exit`, `die`, a throw or a call that never returns,
`if (false)`, a handler the body cannot reach or one that surely misses what the body's first statement throws, a private
method nothing names), `ends[php](S)`, `never_returns[php](F)` (a throw on every way out, `exit`, `die`, a loop with no
way out, a call of such a function, or the return type `never`; a generator never), `f_raises[php](F, C)` (classes by
their chains: php-src's stubs, the corpus's `extends` and `implements`, `throw $e` in a handler what it names),
`reached[php](F)` (called, unguarded, from a file's top-level code) and `unreached[php](F)` (private, not magic, its name
read nowhere: not in a call, a string, a callable). A switch counts as a loop for `break` and `continue`; `break 2` is
followed to the function's body. Checked by `npm test` as `php_control` (`examples/php/control`, its `expected.rofl`
written before the rules and checked by PHP running the program, `verify/run.sh` writing `runs.rofl`;
`cf_score(Right, Loose, Wrong, N)` 85, 1, 0 of 86, `fn_score` 28, 1, 0 of 29, `run_refutes` empty).
**Whether C# code runs**: `control.rofl` of `@csharp` (`domains/cs/software/code/csharp/control.rofl`), in the words of
@java's: `guarded[csharp](X)` a call or statement may not run when its method runs (an arm of `if`, a section of `switch`
or an arm of a switch expression, a loop's body, a handler, the right of `&&`, `||`, `??`, what follows `?.`, `?:`, a
lambda, a region of `#if`, a step after one that may leave or after a `yield return`), `dead[csharp](X)` it never runs
(after a return, throw, goto, `yield break` or a call that never returns; in a handler nothing reaches; in `if (false)`;
in a method nothing runs), `ends[csharp](S)`, `never_returns[csharp](F)` (a throw on every way out, `Environment.Exit`,
a method of .NET marked `[DoesNotReturn]`; never an `async` method or an iterator), `f_raises[csharp](F, Class)` with
.NET's classes of exceptions from its sources, `reached[csharp](F)` (runs on every run from `static Main` or the top-level
statements; a `using` runs its `Dispose`), `unreached[csharp](F)` (private, no attribute, named nowhere). A file the
grammar could not read whole (a `#if` between two sections of a switch) is judged neither dead nor unreached. Checked
by `npm test` as `csharp_control` (`examples/csharp/control`, its `expected.rofl` written before the rules and checked by
.NET running the program, `verify/run.sh` writing `runs.rofl`; `cf_score(Right, Loose, Wrong, N)` 95, 5, 0 of 100,
`fn_score` 43, 2, 0 of 45, `run_refutes` empty).
**What a C# method does with its inputs**: `summary[csharp](F, In, Out)` of `@csharp`
(`domains/cs/software/code/csharp/summaries.rofl`, over `flows[csharp]`), said once for every call of F (a method, a
constructor, an accessor, a lambda): the value its input In (a parameter `var(S, Name)`, an extension's receiver, a
setter's `value`, `elem(P)` for what a `params` P collects, a field `fld(C, Key)` it reads) is given may be unchanged its
result `res(F)` (of an async method what its task gives), a field `fld(C, Key)`, a `ref` or `out` parameter `var(S, Name)`,
or argument I of a call with the effect E, `eff(E, I)`. A call inside F is crossed by the summary of what it runs (the
overload of its arity and names, every override below the method placed, a lambda run as a delegate, `: base(..)`, a
property's getter and setter), so summaries compose and a recursion is a fixpoint. Checked by `npm test` as
`csharp_summaries` (`examples/csharp/summaries`, `expected.rofl` written before the rules and asserted by `verify/` under
`dotnet run`; `sum_score(Hit, Missed, Wrong, N)`, 50, 0, 0 of 50).
**An outside input of C# that reaches a sink**: `tainted[taint](Sink, Source, Kind)` and `sinks_arg[taint](F, P, Sink,
Kind)` of `@csharp` (`domains/cs/software/code/csharp/taint.rofl`), the words of `@js`, `@python` and `@java`. Inputs are
the effects (`env_read`, `disk_read`, `stdin`, `net_request`) and `Main`'s args; a read that answers a number
(`reader.Read(buf, 0, n)`) gives none. Sinks: a command (any argument of a `proc_spawn`, or the `Process` started), a path
(the file a static call or a constructor names), a request (only where @graph's table says the call is one:
`client.GetStringAsync(url)`, not `writer.Write(s)`), SQL (a command's `CommandText`, `new SqlCommand(sql, ..)`), a type
name (`Type.GetType`, `Assembly.Load`), a document deserialized (`DataContractSerializer.ReadObject`,
`XmlSerializer.Deserialize`, `BinaryFormatter.Deserialize`). Carried by `flows[csharp]` inside a method, by `+`, `??`,
`?:`, interpolation, arrays, a library call, an object initializer of the library, what is added to a collection or a
member answering its own type (`sb.Append(x)`, `p.StartInfo.ArgumentList.Add(x)`), and across a call of the corpus by
what its method says of its parameters (its result, a sink, a field); a call or a property of .NET every member of
which by that name returns a number or a boolean (`int.Parse`, `s.Length`, `s.Equals`) carries nothing, read from .NET's
sources. Ask `rofl ask 'tainted[taint](S, Src, K)' @csharp code.rofl`. Checked by `npm test` as `csharp_taint`
(`examples/csharp/taint`: .NET ran every case under strace with each input marked, `trace.py`; `taint_score(Hit, Missed,
Wrong, N)`, 18, 0, 0 of 18, no path from 9 clean cases).

**Rust's standard library** is the library `@rust_std` (`domains/cs/software/code/rust/std/`), over `@rust`:
`rofl ask 'effect_named[effect](Fn, E)' @rust_std code.rofl crate.rofl`, where code.rofl is what `rs_tree DIR ""` wrote of
a crate's `src` and crate.rofl names its root, `crate_name("lib.rs", "mycrate")`; `effect_free[effect](F)` and
`effect_open[effect](F)` (with `rofl why` naming the call) say the rest, `api_unknown[effect](rust, Root, Key, N)` counts
the calls left open. What std declares is read from its own source, not listed:
`scanner/std_src.ts TOOLCHAIN` (a rustup toolchain with `rust-src`, 1.100 today) scans library/std, core and alloc with
rs_tree and asks `scanner/std.rofl` for each module's functions, types, methods, trait impls, trait functions, macros and
return types, writing `domains/cs/software/code/rust/std/facts/std-surface.rofl`. `std-effects.rofl` says from it: whatever core and alloc define does
nothing outside (they build without an operating system), nor does what std defines in a module that works on memory
(`rs_quiet`) or on a type that holds what was already read (`rs_quiet_type`); a table keys what does (`"std::fs"`
`read_to_string`, `File` `create`, `println!`), and every Read, Write, BufRead or Seek method on a File, a TcpStream or a
standard stream has the effect `rs_io` gives. A method call is typed from what made its receiver (a std call's return
type, `?`, a local, a parameter's or a field's declared type), else said by its name only when no std owner of the name
is loud and no library outside std made the value. `rs_unsaid[effect](Mod, Owner, Name)` is the work list. Checked by
`npm test` as `rust_oracle` (`examples/rust/oracle`, `oracle.rofl`): 24 pass, 0 unknown, 0 wrong of 24.
**What a Rust function does with its inputs**: `summary[rust](F, In, Out)` of `@rust`
(`domains/cs/software/code/rust/summaries.rofl`, over flow.rofl's `copy` and `wrap`), said once for every call of F: the
value its input In (a parameter's pattern, `self` as F itself, a field `fld(S, Key)` it reads) is given may be, unchanged
or inside a container of the standard library (`Some`, `Ok`, a `Vec`, an iterator chain's closures), its result `res(F)`, a
field `fld(S, Key)`, a `&mut` parameter (what the caller's place holds after the call), or argument I of a call with the
effect E, `eff(E, I)` (effects from `@rust_std`; without it none). A closure written in F is part of F; a call of the
crate is crossed by the summary of every function it may run (a path, the type the receiver holds, every impl of a trait
through `dyn` or a bound), and a closure handed to a function of the crate that calls it by that function's
`darg(P, I)` and `dres(P)`, so summaries compose and a recursion is a fixpoint:
`rofl ask 'summary[rust](F, In, Out)' @rust_std code.rofl crate.rofl`. Checked by `npm test` as `rust_summaries`
(`examples/rust/summaries`, `expected.rofl` written before the rules and asserted by `verify/` under `cargo run`;
`sum_score(Hit, Missed, Wrong, N)`, 38, 0, 0 of 38).
**Which values come to a Rust expression, and where the model does not know all of them**: `may_be_lit[flow](E, V)` and
`may_be_node[flow](E, O)` of `@rust` (`domains/cs/software/code/rust/values.rofl`) name the literals written in the crate and the
objects made there (a struct, a variant, a tuple) that may come to E, a read of a local only what the writes before it left
(`domains/cs/software/code/rust/order.rofl`); `value_open[flow](E)`
(`domains/cs/software/code/rust/unknown.rofl`) says there may be more, and `unknown_from[rust](E, Why)` is a place where that
starts: `call` (what it runs is not known), `computed`, `input` (nothing in the crate fills the parameter), `unread`,
`written`. A text the model names at E, and whose way there passes a condition it does not read, is `value_unsure[flow](E, V)`: "do not
know" (`domains/cs/software/code/rust/entries.rofl`). Where it reads the condition (a variant, a text or a flag the function was
handed, none of the arms above, what the text itself answers: `contains`, `==`, `starts_with`, `is_empty`, `len`, a letter of it,
`domains/cs/software/code/rust/texts.rofl`) a branch has the inputs of the calls that open it and no other. An E that is not open is a claim, these are all of them:
`rofl ask 'value_open[flow](E)' @rust code.rofl`, `rofl why 'value_open[flow]("NODE")' @rust code.rofl` for the way it came. Measured
beside what 51 foreign crates held when their tests ran: models/process/analysis/measure.rofl. Checked by `npm test` as `rust_values`
(`examples/rust/values`, `seen.rofl` printed by `cargo run`; `val_score(Named, Open, Missed, Extra, N)`, 119, 10, 0, 16 of 129).
**What a change of a Rust function may touch, any number of calls deep**: `needed_by[rust](Name, F)` is every function that
leads to Name, `needs[rust](Name, G)` every one it leads to, and `crosses[rust](From, To, F, G)` every F of a file whose path
starts with From that itself runs a G of a file whose path starts with To
(`rofl ask 'crosses[rust]("rust/rofl/src/session.rs", "rust/rofl/src/mesh/", F, G)' models/engine/code.world.rofl`). Name is a
function's name, or the place of its `fn` for one of many so named: `at("rust/rofl/src/store.rs", 2340)`, which
`callers[rust]` and `callees[rust]` take too. `reaches[rust](A, B)` says whether
A leads to B, both given, and `rofl why 'reaches[rust]("main", at("rust/rofl/src/store/volume.rs", 215))' WORLD` is the calls
from the one to the other. needs and needed_by follow the `drop` at the end of a scope, which is written nowhere; crosses
leaves it out. They are answered at the question and never all kept (`domains/cs/software/code/rust/reach.rofl`); over 24
functions of the engine picked at random they name 4 581 of the 4 583 pairs the compiler's own list of calls comes to.

**Which function a Rust call runs, by the type of what it is called on**: `rofl scan DIR --out .rofl/code.rofl @rust` writes
the facts and the crates' names from Cargo.toml (`extern_crate`), and `callers[rust]("f", Site, Caller)`, `callees[rust]`, `uses[rust]`
(those calls and `map(f)`), `defined[rust]("f", D)` (a function or a type, with its text) answer by a name, a long one too:
`"whynot::fill"` is the fill of that module, `"Held::fill"` of that type or trait. They and
`runs[rust](C, G)` of `@rust` go by `ty[rust](E, T)` (`domains/cs/software/code/rust/types.rofl`): the type of an
expression through fields, generics, traits, `Deref`, `Index`, operators, a closure's parameter and the methods of the
standard library by what they give. A call the compiler writes is said too (`*b`, `v[i]`, `a + b`, a `?` that turns its
error by `From`), and a function handed on by its name. A receiver of no known type is a row of `untyped[audit](C, Name)`,
and nothing is guessed by the method's name. A call on a type parameter `T: Shape`, or on what a trait calls `Self::Item`,
runs what the types that come to T answer: a type is led from each call of the generic function, by instance, through the
arguments, the fields and the closures. Where none comes nothing is named: `unknown_call[rust](C, Why)`, Why being
`param` (no call brings a type), `argument` (the impl is picked by an argument of no known type), `impl` (the type is known
and no impl of the crate answers) or `receiver`, and the functions it may be are `callers_unsure[rust](Name, C, F)`. What the library
runs of the crate is said too (`domains/cs/software/code/rust/asked.rofl`): the `next` under `it.collect()`, the `hash` and
`eq` of a map's key, the `from` behind `x.into()`, the `clone` of each field of a `#[derive(Clone)]`, by the type that is
there; `lib_asks[rust](N, T, W, Name)` says it before an impl is chosen. A `Box`, an `Rc` or an `Arc` the crate gives an
impl of its own runs that one (`boxed.rofl`), also in the function it was given to for an `x: &impl Tr`, and what a parser of winnow or nom hands its closure is typed from the
parser (`parsers.rofl`). Of two versions of a function under `#[cfg]` the one of this build is named: the features are the
default ones of the Cargo.toml, and where its text does not decide (`windows`, `unix`, `test`) both stay
(`cfg.rofl`). What is sent into a
channel is what its `recv` gives, a `thread_local!` is the value its `with` lends, a closure given to `thread::scope` or
`catch_unwind` is run there, and a `let` a macro writes is seen by the lines after it (example:
`examples/rust/runs/src/ways.rs`). Between a format and a type stand serde's own
impls and what `#[derive(Serialize, Deserialize)]` writes (`domains/cs/software/code/rust/serde.rofl`): from
`value.serialize(&mut ser)` the model names the `serialize_struct`, `serialize_field` and `end` the type comes to, from
`T::deserialize(d)` the `deserialize_struct`, the `next_key_seed` of its reader and so on down, and of
`serde_json::from_str::<Config>(text)` each `deserialize` the crate wrote for a part of it (example:
`examples/rust/runs/src/format.rs`). A package may be scanned whole, `rs_tree DIR ""` with its tests/, examples/ and src/bin/: each is a crate of its own that calls
the library by its name (example: `examples/rust/whole`). A value shown (`println!("{} {x:?}", y)`, `write!`, `panic!`, `y.to_string()`) runs the `fmt` of the crate for it
and for what a list or an `Option` holds; the call stands at the format string (`shown_at[rust](S)`,
`domains/cs/software/code/rust/shown.rofl`), and the variable a hole names is a use of it. `drops[rust](B, G)` is the `Drop::drop` the end of a scope runs, in the function that
owned the value. What a `macro_rules!` of the tree writes is code as any other: `rs_tree` writes each call of it out
(`expanded[ast_rs]`), functions, impls, methods inside an impl, statements, a macro in a macro, only the arm the call takes,
and each node stands at the line of the call, with its lines in the macro's body as `written[ast_rs](N, File, From, To)`; a
macro of another package (`parses_to!`, `bitflags!`) is written out the same way where its arguments are no plain
expressions, from that package's sources in `~/.cargo/registry` at the version of the `Cargo.lock` over the tree (`written`
names the file `pest-2.9.7/src/macros.rs`); where the machine has them not, `rs_tree` says so on stderr and the call keeps
its arguments, as `json!`, the plain ones (`log::debug!`) and a procedural macro do. `paste!` is written out too. What a function
of another package gives, and what it hands a closure, is read from its signature in the same sources: of the packages
Cargo.toml names, the names the tree says (`far_fn[ast_rs](Owner, Name, In, What)`, `far_hands[ast_rs](Owner, Name, I, J, What)`,
an alias that is a borrow of its own J-th argument is `far_alias[ast_rs](Name, J)`, and what a method of a trait gives has for a type of that trait, `Value` of a strategy of
proptest, `far_part[ast_rs](Trait, Name, Part, What)`, handed to a closure by `far_hands_part[ast_rs](Trait, Name, I, J, Part)`; `scanner/rs_tree/src/far.rs`), so `x.pipe(|l| l.into_bud()).small()` goes on where the package is not scanned; a package this
machine has no sources of gives no type, and the calls after it are said as unknown. Against the calls rustc lists for this engine, 10 305
of 10 436; against a run under callgrind 5 280 of 5 284; against the tests of 28 crates of other people 32 338
of 32 391, of nineteen first seen after that 12 042 of 12 087, gimli 5 155 of 5 158, winnow 754 of 769, bitvec, nearly all of it associated types, 3 494 of 3 523 (f_rust_a_value_after_a_chain, f_rust_a_type_said_by_a_trait, f_rust_blind_on_crates_never_opened, f_rust_macros_of_other_packages, f_rust_false_names_by_the_reference), and of what it names there 0 to 10 % is a call the compiler never wrote (*The Rust model
against a run*, below). At scale (release build, 4 cores, 16 GB): tokio with rustix and futures-util, 878 files and
3.6 million facts, answers its first question in 17 s at 4.4 GB; thirteen crates, 1949 files and 10.5 million facts, in
60 s, 10 GB for the evaluation and 14 GB while the world is written, and the next in 0.4 s (f_rust_memory_at_scale). After an edit a question is answered in 0.2 to 0.6 s from the live world where the
edited file's facts are a `.rofl` of their own. A folder that `scan_root` scans is scanned again at each edit, on all cores: tokio's
381 files in 1.3 s, and an edit or a file added is answered in 1.9 to 2.9 s, the first edit in 3.6 s (its world is raised), a question of another
kind than those before in 2.6 to 4.3 s, where evaluating anew takes 13 s (f_a_world_that_scans_stays_live,
f_a_live_world_is_raised_with_its_cone).
Give several crates as several files. A crate that is mostly impls over generic matrices (nalgebra) does not fit in 9 GB
(f_rust_model_at_two_thousand_files). **What nothing runs**: `unused_fn[code](F, Who)`, Who being `nobody`, only `tests`, or `another_build` (off under `#[cfg]` in the default one);
a `pub` function another crate calls is said as well. A function turned into an address (`told as *const ()`) is run by whoever turns it, and what a `#[used]` static holds by the loader.
**What may fail in Rust**: `raises[error](F, K)` of `@rust_std` (`std/errors.rofl`; K is `err`, `none`, `any` from a crate
not read, `outside` for the disk, a process, the network), `early[error](N, K)` the `?` it leaves by
(its kind read from what the function, the closure or the async block around gives, where the source is not known),
`swallowed[error](N, How)` where an error is dropped and `lost_outside[error](N)` where it was one from outside,
(a failure of a function handed as a value goes to the call that handed it, `each(xs, |x| Err(..))`, and to no other),
`panics[error](F, How)` and the line `panic_at[error](N, How)` (`outside`: an unwrap of what the outside gave). Whose panic
it is says `panics_by[error](F, Who)`, `panic_from[error](N, Who)`: `author` wrote it (`assert!`, `panic!`, an unwrap), or it is one any
`operation` of the kind has (an index, a division, a method that says it panics). An operation the text proves safe is not named;
`ruled_out[error](N, Why)` lists it: `array`, `bound` (what the tests, loops and lets before it say of numbers and lengths, added up: `std/bounds.rofl`), `again` (the same list, or one made as long, was read at that index or a higher one before, and
nothing changed either since), `whole`, `nonzero`, `as_long` (`a[..n].copy_from_slice(&b[..n])`), `set`, `null` (a name a JSON does not have) (`std/panics.rofl`;
`examples/rust/panics` runs its look-alikes). An `?` or
an unwrap no failure is known to reach is `early_open`, `unwrap_open`. Checked with the calls by `npm test` as `rust_runs`
(`examples/rust/runs`: its `verify/` runs the crate and writes `expected.rofl`; `runs_score(Hit, Missed, Extra)`, 810, 0, 89).
**An outside input of Rust that reaches a sink**: `tainted[taint](Sink, Source, Kind)` and `sinks_arg[taint](F, P, Sink,
Kind)` of `@rust_std` (`domains/cs/software/code/rust/std/taint.rofl`), the words of `@js`, `@python`, `@java` and
`@csharp`. Inputs are @rust_std's effects (`env_read`, its `args` and `args_os` as `argv`, `disk_read`, `stdin`,
`net_request`), and what such a call writes into a `&mut` argument (`stdin().read_line(&mut s)`). Sinks: a command (the
`Command` a `.output()`, `.spawn()` or `.status()` runs), a path (the first argument of a call of `std::fs` or `File`
that reads, writes or deletes), a request (`TcpStream::connect`'s address), a foreign call (any argument of a function an
`extern` block declares). Carried by summaries.rofl's edges inside a function (copies, `?`, `Some`, a `Vec`, an
iterator's closures, a field of its type), by `+`, a macro (`format!`, an inline `{name}`), a call of the library with no
effect (`Command::new(x)`, `.arg(x)`, `.trim()`), into the value it is called on where that value keeps it (a type std
makes `Extend`, a method answering its own type: `c.arg(x)`), and across a call of the crate by what its function says
of its parameters (its result, a sink, a field). A number carries nothing: a method every return of which std's surface
types a number or a bool (`s.len()`), a comparison, `parse::<u32>()`, a local declared a number.
**A check stops the danger it speaks of, and no other** (`taint-checks.rofl`): a path climbs (`..`), is absolute, or is
a link in a listed folder; a command is another program, a flag, a text a shell reads. `cut[taint](X, Danger)` is where
one ends: `contains("..")` left by a `return`, `components()` that are all `Normal`, `canonicalize` with `starts_with`,
`file_name()`, a set of allowed characters or words, a `--` before the argument, `is_symlink` skipped, and the same in a
function of the crate that answers yes, `Ok` or `Some` only then. The text of an error carries nothing. The calls of
tokio, async_std, smol and fs_err that repeat std's, `OpenOptions`, `symlink`, the second path of a copy, and the
requests of reqwest, ureq and curl are sinks too (`taint-sinks.rofl`). Ask `rofl ask
'tainted[taint](S, Src, K)' @rust_std code.rofl crate.rofl`. Checked by `npm test` as `rust_taint` (`examples/rust/taint`:
the program ran every case under strace with each input marked, `trace.py`; `taint_score(Hit, Missed, Wrong, N)`, 40, 0,
0 of 40, no path from 28 clean cases).

**Java's standard library** is the library `@java` (`domains/cs/software/code/java/`), over `@graph`'s Java and its
effect table: `rofl ask 'effect_named[effect](Fn, E)' @java code.rofl`, where code.rofl is what `ts_tree DIR` wrote.
What JDK 25's public classes declare and do is read from the JDK's own sources, not listed: `scanner/jdk.ts JDK` (a JDK
25 build: Temurin's `lib/src.zip`) scans the packages java.* of java.base and java.net.http with ts_tree, a package at a
time, and asks `scanner/jdk.rofl` for each public type (and one level of nested ones, `Base64.Encoder`), its members
with their parameters, what each returns, what it extends, what its file imports, and the calls each member's body
makes (not those that only build an exception's message); it writes `domains/cs/software/code/java/facts/jdk-surface.rofl`
(`jdk_type`, `jdk_member`, `jdk_param`, `jdk_returns`, `jdk_base`, `jdk_import`, `jdk_star`, `jdk_call`, `jdk_arg`, `jdk_arg_call`).
`jdk-effects.rofl` says from it: every public member of a type of a package that works on memory (`java.lang` but
System, Runtime, Process, Thread, ...; `java.util`, `java.util.stream`, `java.time`, `java.math`, `java.text`, ...
`jdk_quiet_pkg`) or of a quiet type elsewhere (`BufferedReader`, `URI`, `MessageDigest`, `HttpClient`, `jdk_quiet_type`)
does nothing outside, unless its body reaches a member that does: a row of the table (`System.currentTimeMillis`), a
seed (`Locale.getDefault`, `TimeZone.getDefault`, `Clock.systemDefaultZone`, `HttpClient.send`, `InetAddress.getByName`,
`jdk_seed`), or a member of a quiet type that reaches one, through the overloads a call can mean (an argument whose class
does not fit a parameter rules that overload out). So `s.toLowerCase()` and `String.format(f, x)` read the host's locale
(`os_info`, said by count of arguments: `toLowerCase(Locale.ROOT)` is quiet), `new Date()` the clock and
`LocalDateTime.now()` the clock and the host's zone, all from the JDK's own bodies. A value a member returns is of its
type wherever the program takes it (`api_returns`, read by @graph: `Pattern.compile(p).matcher(s).find()` is find of
"java/util/regex.Matcher"). `jdk_unsaid[effect](Pkg, Cls, Name)` is the work list, a static member of a loud type no row
says. Checked by `npm test` as `java_oracle` (`examples/java/oracle`, `oracle.rofl`): 22 pass, 1 unknown, 0 wrong of 23
(the unknown calls a method on a lambda's parameter of no declared type).

**Whether Java code runs**: `control.rofl` of `@java` (`domains/cs/software/code/java/control.rofl`), in the words of
@python's: `rofl ask 'dead[java](X)' @java code.rofl`. `guarded[java](X)` a call or statement may not run when its method
runs (an arm of if/else, a group or rule of switch, a loop's body but a do's or `while (true)`'s, a handler, the right of
`&&`/`||`, `?:`, a lambda's body, a statement after one that may leave, labelled breaks and switch fall-through
included), `dead[java](X)` it never runs (after `System.exit` or a call of a method that never returns, in a handler
nothing reaches, in `if (false)`, in a method nothing runs), `never_returns[java](F)`, `f_raises[java](F, Class)` (the
JDK's classes of exceptions by their own sources), `reached[java](F)` (runs on every run from a `static main`; a
try-with-resources runs its resource's `close`), `unreached[java](F)` (private, not annotated, named nowhere). A call
counts as never returning only where @graph puts it on one static, private, final method or constructor, on no object,
`this`, a class or a value just constructed. Checked by `npm test` as `java_control` (`examples/java/control`, its
`expected.rofl` written before the rules and checked by `Trace.java`, the JVM under JDI; `cf_score(Right, Loose, Wrong,
N)` 64, 4, 0 of 68, `fn_score` 37, 2, 0 of 39).

**What may fail in Java and where it is caught**: `errors.rofl` of `@java` (`domains/cs/software/code/java/errors.rofl`,
book `[error]`, the words of `@js` and `@python`): `fail_at[error](X, How)` (throw, builtin, call), `raises[error](F,
Class)`, `caught_at[error](X, Handler)`, `escapes[error](F, Class)` (a public method or constructor lets it out),
`unhandled[error](F, thread|main)` (a thread's lambda, a Runnable's or a Thread's `run`, a `static main` that may
throw), `swallowed[error](H)` (a `catch` with no statement, a `finally` that returns), `rethrown[error](H, X,
same|wrapped|hidden)` (`throw e`, `throw new X(e)`, a new one that drops it), `declared_quiet[error](F, Class)` (a
`throws` nothing in the method throws, every call in it followed, overrides left out), `checked[error](Class)`,
`ends_process[error](X)`. A failure starts at a `throw`, a call of the JDK whose member throws by its own sources
(`jdk_throws` of `domains/cs/software/code/java/facts/jdk-surface.rofl`: what its `throws` names and what its body throws outside every try; the
overload by arity, varargs and a string literal), or a call of the corpus whose method may throw or says so in its
`throws` (every override below the one named), and climbs to the first `catch` of a try whose body or resources hold
it that names its class or a base (the JDK's and the corpus's), or a `finally` that returns; `throw e` lets out only
what the handler took. Not followed: a resource's `close()`, an array index or a null field, what the JDK throws
through the members it calls, an Executor's task. Ask `rofl ask 'escapes[error](F, C)' @java code.rofl`. +3.0 %
steps on the 1 140 files of Guava, commons-io and commons-lang3. Checked by `npm test` as `java_errors`
(`examples/java/errors`: the JVM ran every case under JDI, `Trace.java`; `err_score(Kind, Hit, Missed, Wrong, N)`, 40
of 40 over escapes, handled, rethrown, swallowed, unhandled and declared_quiet; 2 said that did not happen, a
`t.join()` that may be interrupted).

**What may fail in C# and where it is caught**: `errors.rofl` of `@csharp` (`domains/cs/software/code/csharp/errors.rofl`,
book `[error]`, the words of `@java`): `fail_at[error](X, How)` (throw, builtin, call), `raises[error](F, Class)` (of an
async method, what its task fails with), `caught_at[error](X, Handler)`, `escapes[error](F, Class)`,
`unhandled[error](F, main|thread|async_void)` (a `static Main` or top-level statements, what `new Thread(..)` runs, an
`async void` method that may throw: each ends the process), `lost[error](X)` (the task of an async method that may
fail, dropped: a statement of its own or `_ = ..`), `swallowed[error](H)`, `rethrown[error](H, X,
same|reset|wrapped|hidden)` (`throw;`, `throw e;`, `throw new X(.., e)`, a new one that drops it),
`ends_process[error](X)`. A failure starts at a `throw` (a statement or an expression), a call of .NET whose member
throws by the sources of dotnet/runtime (`bcl_throw`, `bcl_throw_call`, `bcl_tmakes` of
`domains/cs/software/code/csharp/facts/bcl-surface.rofl`: what a body throws outside a try that keeps it, and what the
members it surely calls throw; a precondition, an argument or a state, only where it is checked or a [DoesNotReturn]
helper throws it; a throw on a null parameter only where the call gives one that may be null), or a call of the corpus,
and climbs to the first `catch` that surely takes it: its class or a base, a bare `catch`, a filter `when (e is T)`; any
other filter only may. Not followed: an index (`d[k]`), a member of null, a cast, `Dispose`, a task of `Task.Run`.
Ask `rofl ask 'escapes[error](F, C)' @csharp code.rofl`. +5.9 % steps on the 933 files of Newtonsoft.Json. Checked by
`npm test` as `csharp_errors` (`examples/csharp/errors`: .NET ran every case in a process of its own, its handlers
instrumented, `verify/run.sh`; `err_score(Kind, Hit, Missed, Wrong, N)`, 44 of 45 over escapes, handled, rethrown,
swallowed, unhandled and lost; missed: `d["k"]`, an index; 10 said that did not happen, each a class .NET may throw there
and did not on that input: `int.Parse("x")` an OverflowException, a file an UnauthorizedAccessException).

**C#'s standard library** is the library `@csharp` (`domains/cs/software/code/csharp/`), over `@graph`'s C# and its
effect table: `rofl ask 'effect_named[effect](Fn, E)' @csharp code.rofl`. What .NET 10's base class library declares
and does is read from dotnet/runtime's own sources (tag v10.0.9), not listed: `scanner/bcl.ts RUNTIME` scans the Linux
build of System.Private.CoreLib, System.Collections, System.Linq, System.Text.RegularExpressions, System.Console,
System.Diagnostics.Process, System.Net.Http, System.Net.NameResolution, System.Private.Uri and System.Text.Json (a file
for another platform, `.Windows.cs`, `.OSX.cs`, ..., is left out) with ts_tree, a directory at a time, and asks
`scanner/bcl.rofl` for every type, its members (methods, constructors, properties with a getter, extension methods,
local functions), parameters with their types and defaults, bases, usings, and the calls and reads each body makes with
what each argument is (a literal, `null`, an enum member, a parameter, a typed local); it writes
`domains/cs/software/code/csharp/facts/bcl-surface.rofl`. `bcl-effects.rofl` resolves each call to the members it can
mean (the receiver's type, its bases, extension methods; an overload whose parameter does not fit the argument's type is
ruled out) and carries effects up from a few natives (`Interop.Sys.*`: the clock, environment, files, processes, DNS,
randomness, and the bytes read and written on a file or a socket already open) and seeds (`CultureInfo.CurrentCulture`,
`TimeZoneInfo.Local`), the table's rows standing for their bodies. A call of an abstract or virtual member may do what
any override at or below the receiver's type does (`fs.Flush(true)` is `_strategy.Flush` of FileStream's strategies:
disk_write); one on `this` is dispatched on the type the outer call was made on, so `FileStream.CopyTo` is FileStream's
`Read`, not every stream's. An interface's member is not followed.
An effect a body reaches only when an argument is `null` (`p ?? CultureInfo.CurrentCulture`) is said as `api_if_null`,
and one reached only for an enum member (`new FileStream(p, m, FileAccess.Write)`) as `api_if_value`; @graph reads both
against the call's arguments, so `int.Parse(s)` reads the host's culture and `int.Parse(s, CultureInfo.InvariantCulture)`
does not. A property's effect is `api_read_effect` (`DateTime.Now`). Checked by `npm test` as `csharp_oracle`
(`examples/csharp/oracle`, `oracle.rofl`): 30 pass, 3 unknown, 1 wrong of 34; the wrong one is a branch taken by a
value the model does not follow (a format string's letters in `DateOnly.ToString("yyyy-MM-dd", ...)`), said as reading
the host's culture.
**PHP's standard library** is the library `@php` (`domains/cs/software/code/php/`), over `@graph`'s PHP and its effect
table: `rofl ask 'effect_named[effect](Fn, E)' @php code.rofl`, where code.rofl is what `ts_tree DIR` wrote. What PHP
8.6's functions and classes are, and what they do, is read from php-src at its release tag, not listed:
`scanner/php_src.ts PHP_SRC` reads the stubs (`*.stub.php`: every function, class and method a program can call, the
`@alias` that says which C implements it) and the C beneath them (Zend, main and 29 bundled extensions: every function
and the calls its body makes), both with ts_tree a directory at a time, after saying plainly the forms the grammar
cannot read without a preprocessor (`PHP_FUNCTION(f)` is `zif_f`, `PHP_METHOD(C, m)` is `zim_C_m`, a function-like
macro is a function that calls what its text calls), and asks `scanner/php_src.rofl`; it writes
`domains/cs/software/code/php/facts/php-surface.rofl` (`php_fn`, `php_class`, `php_method`, `php_param`, `php_doc`,
`php_cfn`, `php_ccall`, and three kinds of guarded call: `php_cnull`, a call made only where a parameter is left out
(`if (ts_is_null) ts = php_time();`), `php_cgiven`, only where a boolean one is given, `php_cflag`/`php_cfalse`, only
where the caller passes a flag other than 0). `php-effects.rofl` says the effect once, where the C meets the system
(`php_seed`: `gettimeofday` the clock, `getaddrinfo` the DNS, `getenv`, `popen`, `php_output_write` stdout,
`_php_stream_open_wrapper_ex` the disk), cuts the bodies that only report or manage memory (`zend_error*`,
`zend_throw*`, `zend_mm_*`, `php_quiet_pre`), and derives the rest up the C call graph: `strtolower` reaches no edge,
`uniqid()` the clock (and random only as `uniqid($p, true)`), `date($f)` the clock and `date($f, $t)` nothing, said by
count of arguments (`api_argc`); `hash()` does not open a file and `hash_file()` does (the flag `isfilename`). A row
`graph/effects/php.rofl` types by hand (`api_effect`: `fopen` by its mode, `fread` of a stream already opened) wins; one
it says quiet is joined by what the sources show. `php_unsaid[effect](Owner, Name)` is the work list, a function or a
method whose C the sources read do not show. Checked by `npm test` as `php_oracle` (`examples/php/oracle`,
`oracle.rofl`): 32 pass, 0 unknown, 2 wrong of 34 (curl_setopt may read or write a file by the option it is given;
`exit($code)` is a statement to @graph's PHP, not a call).
**Go's standard library** is the library `@go` (`domains/cs/software/code/go/`), over `@graph`'s Go and its effect table:
`rofl ask 'effect_named[effect](Fn, E)' @go code.rofl`, where code.rofl is what `ts_tree DIR` wrote. Go's library is
written in Go down to the system call, so what it does is read from its sources, not listed: `scanner/go_src.ts GOROOT`
takes a release's source tree (go.dev/dl, `go1.27.5.src.tar.gz`), keeps the files a linux/amd64 build without cgo
compiles (their `_linux`/`_amd64`/`_test` names and `//go:build` lines), reads each of its 367 packages with ts_tree and
asks `scanner/go_src.rofl`, which writes `domains/cs/software/code/go/facts/go-surface.rofl`: every function and
method (`go_func`, with its parameters counted and whether it has a body), its results, the structs, their fields and
what they embed, and the calls each body makes as far as the scan can name them: of a package's function, of a method
of a variable whose type a declaration, a parameter, a value made, a function's result, a field or a method's result
says (`go_lcall` with `go_vtype`, `go_vcalled`, `go_vfield`, `go_vmcalled`), of a field's method (`go_fcall`), a
function handed on to be called (`go_ref`: `localOnce.Do(initLocal)`), a package variable set to a function
(`go_fnvar`), and the system calls a body names (`go_sys`: `Syscall(SYS_OPENAT, ...)`). A branch the build's constants
close (`if runtime.GOOS == "windows"`, `if !supportsCreateWithStickyBit`) is not read. `go-effects.rofl` says the
effect at two places, the system call (`go_sys_effect`: openat reads the disk, unlinkat deletes, connect, getpid...; a
call on a descriptor already open is none, the open was the effect) and the runtime's entry points a package declares
without a body or a call the sources cannot follow (`go_seed`: `time.now` the clock, `syscall.runtime_envs` and
`copyenv` the environment, `runtime_rand` random, `time.initLocal` the host's zone, `http.Client.Do` through its
transport, the resolver's lookups dns), and derives the rest through the call graph; a method called through an
interface is the value's, said where the value was made. What a program meets: a function of a public package is
`api_none` where it reaches nothing (4 491 functions and methods), `api_argc` by every count of arguments where it does
(483); a method is read under "path.Type" (`time.Time`, `strings.Builder`, `net/http.Client`), with `api_returns` for
the type each returns (1 112), and @graph's Go now knows the type of a value declared, made (`&http.Client{}`,
`new(strings.Builder)`) or returned. A row `graph/effects/go.rofl` says (`api_effect`) wins. `go_unsaid[effect](Root,
F)` is the work list: an exported function no row says and the derivation finds loud. Checked by `npm test` as
`go_oracle` (`examples/go/oracle`, `oracle.rofl`): 51 pass, 0 unknown, 1 wrong of 52 (a time made in UTC and formatted
is said to read the host's zone, as one of `time.Now()` does: the model does not follow which `*Location` a value
holds).

**C++'s standard library** is the library `@cpp` (`domains/cs/software/code/cpp/`), over `@graph`'s C++ and its effect
table: `rofl ask 'effect_named[effect](Fn, E)' @cpp code.rofl`. What libstdc++ declares and does is read from GCC's own
sources (tag releases/gcc-16.2.0; GCC has no LTS line: the current release), not listed: `scanner/libstdcxx.ts GCC_SRC`
takes the headers (include/std, bits, c_global), the library's own .cc files (src/, config/io, config/locale/gnu,
config/os/gnu-linux) and libsupc++, keeps of each `#if` the branch GCC 16 takes for the newest standard on Linux (a name
the file defines counts only past its `#define`), turns a macro that calls into a function, and asks
`scanner/libstdcxx.rofl` over ts_tree for every class, alias, namespace, declaration with its argument counts, body,
call (plain, qualified, on `this`, on a variable or field, a construction), argument variable, placement `new` and
function address kept in a field; it writes `domains/cs/software/code/cpp/facts/libstdcxx-surface.rofl`. `cpp-effects.rofl`
resolves each call where C++ would (the class and its bases, the namespaces around the call, class-scoped aliases;
an overload whose parameter does not fit the argument's class is ruled out) and carries effects up from the C library's
functions the table names and a few seeds (`get_nprocs`, `getcwd`, `pthread_create`, `__x86_rdrand`), a call that only
reports a failure (`__throw_*`, `terminate`) cut. So `std::thread::hardware_concurrency()` reads the host,
`std::filesystem::temp_directory_path()` the environment and the disk, `std::locale("")` the environment, and `rd()` on a
`std::random_device` is random through the function address `_M_init` keeps; `std::cout << x` writes stdout because
`ios_base::Init` builds `cout` in place over a buffer built over `stdout`. @graph reads `a << b` and `a >> b` on a name,
and a value called itself (`"()"`), as calls, and a declaration that constructs by its argument count. Rows are said by
argument count (`api_argc`), quiet ones as `api_none`, and what a call returns as `api_returns`. `cxx_unsaid[effect](C, N)`
is the work list, a public member whose body the sources do not show. Checked by `npm test` as `cpp_oracle`
(`examples/cpp/oracle`, `oracle.rofl`): 45 pass, 1 unknown, 4 wrong of 50; the wrong four are `std::filesystem::exists`
placed by @graph on the program's own `exists`, `current_path(p)` and `current_path(ec)` of one count, `std::locale("")`
missing the host's locale files (newlocale is reached only for a named locale), and `rd()` said to also read the disk
(the /dev/urandom fallback).

**C's standard library** is the library `@c` (`domains/cs/software/code/c/`), over `@graph`'s C and its effect table:
`rofl ask 'effect_named[effect](Fn, E)' @c code.rofl`, where code.rofl is what `ts_tree DIR` wrote. The runtime is musl
1.2.6 (C has no runtime of its own and no LTS line; musl is the libc of Alpine and of static Linux builds, and unlike
glibc it is plain C down to the system call): `scanner/musl.ts MUSL_SRC` takes a checkout at the release tag, keeps what
musl builds for x86_64 (src/D/N.c unless src/D/x86_64 holds N of its own, mallocng, the headers of src/ and
arch/x86_64, include/ for what a program can call), says the preprocessor's forms plainly (a function-like macro is a
function calling what its text calls and naming the `SYS_` calls it names; `__SYSCALL_DISP` and `socketcall(connect,
..)` paste names, so they are written out; `weak_alias(a, b)` is b calling a), reads each directory with ts_tree and
asks `scanner/musl.rofl`, which writes `domains/cs/software/code/c/facts/musl-surface.rofl`: every function with a body
(`c_def`, static or global, its argument counts), what each body calls (`c_call`), hands on to be called
(`c_fnarg`: `__clone(child, ..)`), and names (`c_names`: a system call, `stdout`, `stderr`, `stdin`, `__environ`;
`c_sets` where it assigns it), the prototypes of include/ (`c_decl`), what each file includes (`c_include`), and the
assembly functions of x86_64 that make no system call themselves. `c-effects.rofl` joins calls as the linker does (a
function of the caller's own file first, the weak stand-in a file keeps for a part only some programs link included;
then one a header it includes defines, a header's own before one of a header it includes; else any file's), says the
effect at the system call (`c_sys_effect`: open and openat open the disk, connect, getpid, clock_gettime...; a call on a
descriptor already open is none) and at the streams and the environment a body names, and derives the rest. One act is
one seed (`c_seed`: a name looked up, a process started); a call that only reports a failure (`__assert_fail`,
`a_crash`, `__cancel`) and a wait for another thread (`__timedwait`) are not followed. What a program meets: a name the
table types by hand keeps its rows; any other function or function-like macro of include/ is `api_none` where it reaches
nothing (1 370) and `api_argc` by its counts of arguments where it does (185: `localtime`, `mktime` and `setlocale` read
the environment and the zone or locale file, `getpwnam` reads /etc/passwd and asks nscd over its socket, `syslog`
connects, `tmpnam` reads the clock). `c_unsaid[effect](N)` is the work list: a function include/ declares that musl does
not define (`getcontext`, `alloca`). The table learned on the way: `perror` writes stderr, not stdout, and `stdin`
given to fgets, fgetc, getc, fread, fscanf, getline or getdelim is standard input. Checked by `npm test` as `c_oracle`
(`examples/c/oracle`, `oracle.rofl`): 58 pass, 0 unknown, 3 wrong of 61 (getpwuid keeps the table's row and misses
/etc/passwd and nscd; strftime may name the zone (`%Z`), so it is said to read it whatever the format; fprintf to a
stream fmemopen made is said as stdout, the table's row for a stream the model cannot name).

**Kotlin's standard library** is the library `@kotlin` (`domains/cs/software/code/kotlin/`), over `@graph`'s Kotlin and its
effect table and over `@java` for the JDK beneath it: `rofl ask 'effect_named[effect](Fn, E)' @kotlin code.rofl`, where
code.rofl is what `ts_tree DIR` wrote. The runtime is kotlin-stdlib 2.5.0 on the JVM (Kotlin has no LTS line; the current
release). `scanner/kotlin_std.ts KOTLIN` takes a checkout of JetBrains/kotlin at the release tag (a sparse clone of
libraries/stdlib is enough), copies src, common/src (the generated collection functions), jvm/src, jdk7/src, jdk8/src and
jvm/builtins, blanks the annotations that stand on lines of their own (tree-sitter-kotlin reads `@SinceKotlin("1.3")` over
`internal fun f() { .. }` as a call and loses the function), reads it with ts_tree as one corpus and asks
`scanner/stdlib.rofl` over @graph, @java and `kotlin-effects.rofl`, a pass at a time: each public function with what @graph
derived of it through the library's own bodies (free, an effect by a proof, or open), its arity, receiver, owner and
return type, and the names quiet on any value. The second pass assumes what the first left open free once, so the
library's cycles of calls settle (trimEnd calls trimEnd); the passes after it take back what stays open for a reason of its
own; it stops when a pass adds nothing (six, about 90 s on 4 cores). It writes
`domains/cs/software/code/kotlin/facts/kotlin-surface.rofl`: 5 272 functions (3 799 free, 100 with an effect, 1 373 open).
Inside the library a function given as a parameter, and a member called on a value the library does not type (an
element, a collection, a comparator it was given), are the caller's, as a lambda is; the contracts of kotlin.contracts
run nowhere; the compiler's own types (jvm/builtins: arrays, primitives, String, the collections' interfaces) are quiet;
a member with no body of a library class is what an override does, open; a call placed on an `expect` is its `actual`'s.
`kotlin-effects.rofl` turns the rows into the table's words where a program meets them: a top-level function under its
package and bare where the package is imported by default, an extension under its receiver and the types below it
(`Iterable<T>.windowed` is List's) and under the JDK package of a JDK receiver (`URL(u).readText()`), a member under its
class; a key is api_none where every function under it is free and api_argc where one has an effect; @java's rows answer
the JDK's keys; a row of graph/effects/kotlin.rofl wins over every derived one of its key. For every Kotlin program it
also reads a member called on a value cast (`(this as java.lang.String).toUpperCase(..)`), on `object : T() { .. }`, a
name called bare in an extension as a member of its receiver, `!f(x)` as a call of f, and the call `f(x) { .. }` once;
and a name quiet in the whole library (kt_quiet_name, 663) is quiet on a value of no known type unless the program
defines a function of that name. `kt_unsaid[effect](P, N)` is the work list (563). The table learned on the way: a
kotlin.random `Random(seed)` is XorWowRandom, a seeded generator (api_seed). Checked by `npm test` as `kotlin_oracle`
(`examples/kotlin/oracle`, `oracle.rofl`): 25 pass, 18 unknown, 3 wrong of 46 (the table alone 16 / 23 / 7). WRONG:
`thread { }` and `Uuid.random()` stay open (the Thread and the SecureRandom are held in an object's property the scan does
not type), and `s.lowercase(Locale.getDefault())` misses the host's locale (@graph reads no call in that argument).

**Shell's standard library** is the library `@shell` (`domains/cs/software/code/shell/`), over `@graph`'s Bash and its
effect table: `rofl ask 'effect_named[effect](Fn, E)' @shell code.rofl`, where code.rofl is what `ts_tree DIR` wrote. A
shell's runtime is two things: the interpreter a script's shebang names (bash, dash, zsh, busybox sh) and the userland
its commands run (GNU, BusyBox, BSD). The default is GNU/Linux: Bash 5.3 and coreutils 9.12, findutils 4.11.0, sed 4.10,
grep 3.12, gzip 1.15, tar 1.35, diffutils 3.12; another interpreter or userland is another version of the library. A
command outside the userland (git, curl, docker, npm) is a package, for the package knowledge base. `scanner/userland.ts
SRC` takes the release tarballs unpacked in SRC, keeps what each package builds into which command (coreutils'
src/local.mk, the program directories of the others, bash's top level and builtins/*.def), says the preprocessor's forms
plainly for Linux (the first branch of a conditional, a function-like `#define` a function calling what its text calls),
reads them with ts_tree in units of about 400 KB and asks `scanner/userland.rofl` per unit (what each body defines,
calls, names, under which condition, with which `open` mode; the option loop of `getopt`, `getopt_long` or argp: which
letter or long option sets which variable on or off), then `scanner/link.rofl` over all of them and over `@c`, which writes
`domains/cs/software/code/shell/facts/userland-surface.rofl`: 179 commands (65 builtins) and what each does as
`sh_eff(N, E)`, `sh_eff_if(N, E, Opt)` (only with that option: `sed -i` writes the file it edits, `ls -l` reads the
clock), `sh_eff_unless(N, E, Opt)` (without it), the long options (`sh_long`), the short option string (`sh_optstr`: which
letters take an argument), the environment variables it reads (`sh_env`) and through which function an effect comes
(`sh_via`, for `why`). The link is the linker's: a function of the command's own file first, then of its package, then
of its library (gnulib), then musl through `@c`; a gnulib replacement named as a libc function is not linked to libc. Not
followed: a utility's start-up (locale, POSIXLY_CORRECT) and its failure reports (`error`, `die`, `usage`), a fork (an
exec is a process started), and in bash the code it runs anew (`parse_and_execute`, `execute_command`, expansion). A
switch on a character that is no option loop guards by that character in an argument (`printf '%(..)T'` reads the clock).
`shell-effects.rofl` says it where a script meets it: a command is said by the flags written at that call (letters
bundled, `--long` and `--long=value`), a stream piped, captured or redirected is no stdout or stdin of the script, a
command reading its standard input with no file operand reads no file, `>&2` writes stderr; and what the shell itself does:
a redirection to a file writes or reads the disk, `$RANDOM`, `$SECONDS`, `$UID`, a variable read and never set (the
environment), `export`, the file tests of `[[ ]]`. A row of graph/effects/bash.rofl wins only where no derived command
answers. Checked by `npm test` as `shell_oracle` (`examples/shell/oracle`, `oracle.rofl`): 21 pass, 0 unknown, 24 wrong
of 45 (the table alone 12 / 1 / 32). WRONG: mostly over-approximation, an effect a command may have on a path the call
does not take (gzip on standard input, tar's remote archive, `sort`'s threads and temporary files, `rm`'s prompt by an
enum, sed's `e` and `w` read as struct fields, find's `-exec` is no getopt option and is missed); `cp` and `mv`
read SIMPLE_BACKUP_SUFFIX at every call (set_simple_backup_suffix), which the oracle did not expect.
**Where a value of a shell script goes**: `flows[sh](X, Y)` of `@shell` (`domains/cs/software/code/shell/flow.rofl`), the
value at X may be the value at Y unchanged: a variable read or assigned (`x=$y`, `x="$y"`, `local`, `declare`, `export`),
an argument into a function's positional parameter, `shift` moving `$2` to `$1`, `"$@"` and `$*` handing them all on, what
a function or `echo`/`printf` writes to its stdout into the `$( )` or `<( )` that captures it (`> f` and `>&2` take it
away), the next part of a pipe, a here-string or a `< <( )` into what `read` and `mapfile` set, `printf -v`, `for`, the
default of `${x:-d}`, an array's elements (`a=(..)`, `a+=(..)`, `a[i]=`, `${a[i]}`, `${a[@]}`). A place with no node is a
term: `gvar(Name)`, the global of every file the script sources; `var(F, Name)`, a local of F; `pos(F, I)`; `res(F)`, what
F writes to its stdout; `elem(P)`. Bash scopes dynamically: a name a function does not declare local is the global and the
local of that name of each function that calls it. Checked by `npm test` as `shell_flow` (`examples/shell/flow`, its
`expected.rofl` written before the rules and run under bash by `verify/verify.sh`; `flow_score(Hit, Missed, Wrong, N)`, 57,
0, 0 of 57).

**HTML, whose runtime is the browser**, is the library `@html` (`domains/cs/software/code/html/`): `rofl ask
'effect_of[html](N, E, W)' @html page.rofl`, where page.rofl is what `ts_tree DIR` wrote of the .html files (ts_tree reads
HTML and CSS with tree-sitter-html and tree-sitter-css); `element_key[html](N, K)` names the element as `file#id`. E is
net_request, navigate, run_script (dns and net_connect where a step names them), W is `load` (the page loads or its tree
changes), `view` (a lazy element comes into view) or `user` (a click: activation behavior). The runtime is the browser,
and its program is the standard: `scanner/whatwg.py SOURCE` reads whatwg/html's `source` (commit 3ef9c3c, 2026-12-13)
into `domains/cs/software/code/html/facts/whatwg-surface.rofl`, each `<div algorithm>` a block, the term its first paragraph defines the algorithm's
name, each link in a step a call, each `data-x="attr-..."` an attribute a step reads, and `html-effects.rofl` walks the
call graph down to what HTML imports from other standards (Fetch's fetch, ECMAScript's evaluation) and to navigate. A URL
attribute is one a step parses as a URL; a step guarded by an attribute, an "Otherwise", a value section (`rel=stylesheet`)
are read from the steps; `loading=lazy` moves load to view, a `#fragment` URL makes no request. Checked by `npm test` as
`html_oracle` (`examples/html/oracle`: 53 elements of two pages, what Chromium did with each recorded first by
`scanner/chromium.ts`): 42 right, 11 wrong. WRONG: a value's guard the standard says in prose (`script nomodule`, `type=text/plain`
still said to run), a button's `formaction` over its form's `action`, `ping` (hyperlink auditing), `embed`, `object` and
`input type=image` (their fetch is in prose), `srcset` and `picture` (the source selection). The 987 files of
web-platform-tests' html/semantics/embedded-content: 2.7 s, 0.5 GB (fast build).

**How `@js` follows a value across functions.** It starts from a use (`f()`, `x.k()`, `await p`, the address of a request) and walks
back over the text to where the value is born (`rules/js-walk*.rofl`), so a value stays with the object and the call it came from.
What stands in one function is read forward, by the text: `may_be[flow]`, `lit_of[flow]`, `resolves[code]`, `runs[code]`. What takes
another function to know is the walk's: `may_run[code](C, F)` (a call and what it may run), `lit_at[flow](E, V)` and `node_at[flow](E, N)` (what
the value E is, for each E named by `value_asked[flow](E)`), `external_call[code](C, Spec)` (a call of an outside library, on an object that
library made as well). `callers`, `callees`, `throw_caught[error](Fn, Throw, Try)`, `config_use[taint]` and the effects read both.
`direct_effect[effect](F, E)` is what F does by a call written in it, `transitive_effect[effect](F, E)` what it does by a function it runs,
hands to one that runs it, or waits for; `effect_of[effect]` is either. Against what the 14 025 tests of vscode ran, over 2405 of its files: calls
31 471 of 32 424, a throw and the try that takes it 317 of 334, a function and its effect 1208 of 1640 (of the 432 others 131 are said
at a call of the function as another's, for 276 the call nobody knows is named, `unknown_below[effect]`, and 25 are silent), in 92 s and one
`rofl mesh -w 4` run, reading the files included. A loop meets the elements of a list only where the list is written in sight or at the very call
(w_js_loop_over_a_list_handed_in). The whole of vscode does not converge yet (w_js_walk_whole_corpus).

**React** is the library `@react` (`domains/cs/software/code/react/`), over `@js` and `@html`: `rofl ask
'effect_of[react](N, E, W)' @js @html @react code.rofl`, where code.rofl is what `npm run scan -- DIR` wrote of the app
(.jsx and .tsx read with JSX on). E and W are @html's (net_request, navigate, run_script; load, view, user) and @js's
for what a handler or a hook calls (fetch, location.assign, the clock ...). A host element (`<img>`, `<a>`, `<form>`) is
handed to @html as the element react-dom makes of it: which prop is set as which attribute, which is a URL, which is an
event, which tag React makes inert (`<script>` but an async one with a src) is read from react-dom 19.3.1's own sources
by `domains/cs/software/code/react/scanner/react_dom.ts REACT_SRC` (run where flow-remove-types is installed) and
`domains/cs/software/code/react/scanner/react-dom.rofl` into `domains/cs/software/code/react/facts/react-dom-surface.rofl`. A component is called with its props as the fields of its first parameter, so @js
follows `function Avatar({ src })`; a handler (`onClick`, a form's `action={fn}`) has what @js says the function does,
on `user`; a function given to useEffect, useLayoutEffect or useInsertionEffect runs on `load`, said of the elements the
component returns. `element_key[react](N, Page, Id)` names an element by the page its file is built into and its id.
Checked by `npm test` as `react_oracle` (`examples/react/oracle`: two apps, 17 components, run in Chromium by
`domains/cs/software/code/react/scanner/pages.ts` and @html's recorder first): 20 right, 1 wrong (a lazy `<img>` React makes loads at once). Not said: a
branch never taken, props spread, a component held in a variable, onLoad/onError on load. excalidraw (834 files): @js
25.9 s, 4.7 GB; with @html and @react 27.1 s, 4.8 GB (fast build), 169 effects of 1 898 host elements.

@react also answers what a React developer asks of hooks and renders, across components (`domains/cs/software/code/react/react-deps.rofl`):
`dep_missing[react](C, S)`, the dependency S (`props.foo`) the list of the hook call C misses, as React's linter says
it (`react_deps`: the 275 cases of eslint-plugin-react-hooks's exhaustive-deps tests, written as files by
`domains/cs/software/code/react/scanner/lint_cases.ts`, 275 agree); `dep_fresh[react](C, S, N, How)`, an item of the list made anew on
every render at N, `here` (what the linter says too) or `given` (by the parent's JSX through a prop, by a hook or a
helper the render calls: what one component at a time cannot see); `effect_loop[react](C, X)`, an effect that runs for
ever through the state set at X, its own component's or a parent's through a callback prop; `renders_again[react](X,
F, W)`, the setter call X renders the component F again, on `user` or `load`. Which hooks take a list is read from
React's ReactHooks.js (`react_deps_hook`); which values React keeps across renders is a hand list (`react_stable`).
Checked by `react_cross` (`examples/react/deps-cross`, answers written by hand: 14 agree). excalidraw: no time added,
+0.1 GB.

**Swift's standard library** is the library `@swift` (`domains/cs/software/code/swift/`), over `@graph`'s Swift and its
effect table and over `@c` for the C library beneath: `rofl ask 'effect_named[effect](Fn, E)' @swift code.rofl`, where
code.rofl is what `ts_tree DIR` wrote. The runtime is Swift 6.4.3 on x86_64 Linux (no LTS line; the current release):
the standard library (stdlib/public/core), Concurrency and Synchronization of swiftlang/swift, swift-foundation's
FoundationEssentials and swift-corelibs-foundation's Foundation and FoundationNetworking, each at tag
swift-6.4.3-RELEASE (sparse clones). As with Kotlin no call graph is written for it: `scanner/swift_std.ts SRC` decides
every `#if` as a Linux build does (`scanner/linux.ts`: os(Linux), arch(x86_64), canImport of Glibc and the Foundation
modules, the stdlib's own build flags, not Embedded), gives a bodiless `@_silgen_name("f")` declaration the body `{ f() }`
so the runtime's C++ entry is a call, reads the files with `ts_tree` and runs `scanner/stdlib.rofl` over @graph, @c and
`swift-effects.rofl` a pass at a time to a fixpoint (six passes, about a minute and 6.5 GB each), writing
`domains/cs/software/code/swift/facts/swift-surface.rofl`: 5 451 functions and initialisers (1 831 free, 131 with an
effect, 3 489 open) and 4 934 computed properties (3 054 free, 61 with an effect), the protocols each type conforms to and
whether a member is static. The runtime's C++ below the library is seeded in `swift-effects.rofl` (stdout's fwrite,
readLine, the random source, the environment, the clocks, sleep, exit), and the rest of its entries said quiet by name;
gyb templates are not expanded: the numeric and pointer types they make are quiet by name. A member is keyed by its own
type, by every type that conforms to a protocol it belongs to (sw_below) and bare; a static property is keyed `T.p` apart
from an instance one (`Date.now` reads the clock, `d.timeIntervalSince(e)` does not). Checked by `npm test` as
`swift_oracle` (`examples/swift/oracle`, `oracle.rofl`): 39 pass, 10 unknown, 5 wrong of 54 (the table alone 25 / 20 / 9).
WRONG: `Process.run` keeps the table's row and misses the PATH and the stat it does, typed instance reads of a clock stay
open, `Data(contentsOf:)` is said to write too (a branch it does not take), FileHandle's write on stderr is a disk write
(an open descriptor's write is an effect). Unknown is mostly a call on a value of no known type whose name some type of the
library makes loud. A 1 000-file Swift project (SwiftPM, swift-nio, swift-argument-parser: 976 files, fast build, 4
cores) costs 47 s and 5.2 GB with @swift, 48 s and 4.9 GB with @graph's table alone, nearly all of it @graph reading the
tree; library calls said 4 107 -> 5 934 of 31 906.

**Ruby's core** is the library `@ruby` (`domains/cs/software/code/ruby/`), over `@graph`'s Ruby and its effect table:
`rofl ask 'effect_named[effect](Fn, E)' @ruby code.rofl`, where code.rofl is what `ts_tree DIR` wrote. The runtime is
Ruby 4.0.10 (MRI) on x86_64 Linux (no LTS line; the current release, the tarball of cache.ruby-lang.org): the C of its
classes and modules, its builtin .rb (kernel.rb, dir.rb, timev.rb, ..) and the extensions socket, etc, pty, stringio,
io/console and json. `scanner/mri.ts SRC` decides the preprocessor as a Linux build does (the `HAVE_*` that `./configure`
defines there, `scanner/have-linux.txt`; build options off by default and debug switches nobody defines are not built,
asserts dropped), reads the C with `ts_tree` and `scanner/mri.rofl` (which C function each `rb_define_*` makes which
method of which class, a `Primitive.f` of a builtin .rb, a class's method called by its name from C) and links it in
`scanner/link.rofl` over `@c`'s rows for the C library (an open by its mode, a call on an open descriptor saying
nothing more; failure reporting, callbacks, the VM, GC and loading cut), writing
`domains/cs/software/code/ruby/facts/mri-surface.rofl`: 5 240
methods of 271 classes and modules, 4 241 free and 999 with an effect, inherited along the superclasses, about 15 s.
`ruby-effects.rofl` says a call by them: a typed key by its row, a method name no class makes loud quiet on a value of no
known type (`xs.map`, `n.to_s(16)` by its argument count), never a name the program defines itself. Rows of
graph/effects/ruby.rofl win per key, and some were corrected by these sources (a command looked up in PATH, Dir.pwd's
getcwd, Dir.home's password database, TCPSocket's name lookup). The standard library written in Ruby (lib/: open3,
net/http, fileutils, ..) is still the table's (w_stdlib_ruby_lib). Checked by `npm test` as `ruby_oracle`
(`examples/ruby/oracle`, `oracle.rofl`): 63 pass, 2 unknown, 0 wrong of 65 (the table alone 31 / 25 / 9). Unknown: a
`select` some library class of the table makes loud, a URI object's host (lib/). rubocop's lib/ (962 files, fast
build, 4 cores) costs 6 s and 1.36 GB with and without @ruby; library calls said 2 812 -> 10 033 of 40 344.

**Dart's libraries** are the library `@dart` (`domains/cs/software/code/dart/`), over `@graph`'s Dart and its effect
table: `rofl ask 'effect_named[effect](Fn, E)' @dart code.rofl`, where code.rofl is what `ts_tree DIR` wrote. The runtime
is Dart 3.14.4 (the current stable) on the VM on x86_64 Linux: sdk/lib (core, async, collection, convert, io, isolate,
math, typed_data, _http, _internal) with the VM's patches of sdk/lib/_internal/vm applied as the compiler applies them
(`scanner/patch.ts`: an `@patch` class's members replace the `external` ones of the library's class), and the natives
those patches name (`@pragma("vm:external-name", "File_Open")`) in C++ under runtime/bin, runtime/lib and runtime/vm's
OS layer, read by `scanner/natives.ts` (its own `#if` of a Linux x64 build) as a call graph over `@cpp` and `@c`
(`scanner/natives.rofl`; an IO service request `_IOService.fileOpen` is the handler `File::OpenRequest` of
runtime/bin/io_service.h). `scanner/dart_sdk.ts SDK` reads the Dart with `@graph` and `scanner/stdlib.rofl` in passes to
a fixpoint (the first optimistic, as @kotlin and @swift; five passes of about 12 s, 1.5 GB), writing
`domains/cs/software/code/dart/facts/dart-surface.rofl`: 5 091 functions, 4 237 free, 336 with an effect, 518 open. A
member a `final` class declares without a body (String's `codeUnitAt`) is what its implementations below it do (the VM's
_OneByteString and _TwoByteString), a recognized native (`vm:recognized`) is the compiler's and calls nothing.
`dart-effects.rofl` says a call by them: a typed key by its row, a public type by the hidden one its constructors make
(`File` by `_File`), a top-level getter by its type (`utf8.encode`), a name no function makes loud quiet on a value of no
known type; a FileMode decides `open`/`openSync` (read, write, append, writeOnly as File::Open's flags), the parameter's
default when the call gives none. Rows of graph/effects/dart.rofl win per key, and some were corrected by these sources
(Directory.list reads metadata, Process.run and start read the environment and start a thread). Checked by `npm test`
as `dart_oracle` (`examples/dart/oracle`, `oracle.rofl`): 52 pass, 10 unknown, 0 wrong of 62 (the table alone 23 / 24 /
15). Unknown: Uri.parse, padLeft, split, toStringAsFixed, jsonDecode, join, fromMillisecondsSinceEpoch, each down to a
member called on a value of no type the SDK writes (w_stdlib_dart_rest). dart-lang/pub and dart-lang/test (1 109 files,
fast build, 4 cores) cost 20.2 s and 2.24 GB without @dart, 19.6 s and 2.25 GB with it (noise); library calls said 1 110 of 9 317 ->
4 921 of 9 600.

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
| `npm run scan` | node: `domains/cs/software/code/js/scanner/cli.ts` | every `.js .ts .tsx .mjs .cjs .jsx .mts .cts` under the directory, a `node_modules` git does not track (how many packages, and where, is said on stderr; one it tracks, as node-red's own packages, is read), dot directories, `.d.ts`, `.min.js` and what is minified under any other name (half of the text on lines past 500 characters, and code; how many and which is said on stderr, `rofl scan DIR FILE` reads one) and what git ignores (`dist/` of a package built, by `git ls-files`; how many and where is said on stderr, and a folder git ignores that is named as DIR is read) left out, `.svelte`, `.vue` and `.astro` files counted on stderr as not read, a file that cannot be read (a link to nothing) named on stderr as refused, exit 2, and the rest scanned, and the paths each `--skip GLOB` names (*A world file*, `skip`) | `code.rofl` |
| the scanner | `domains/cs/software/code/js/scanner/oxc_scan` (oxc, parallel; built by cargo on first use, else the one beside the installed engine) | one file's text, named by its path from the directory | `node[ast_oxc](Id, Kind, File)`, `line[ast_oxc](Id, Line)`, `start[ast_oxc](Id, Offset)`, `child[ast_oxc](Parent, Field, Index, Child)`, `attr[ast_oxc](Id, Key, Value)`, `file[ast_oxc](Root, File)`, `parse_error[ast_oxc](File, Message)`; the contract is the header of `domains/cs/software/code/js/scanner/oxc_scan/src/main.rs` |
| the host facts | `domains/cs/software/code/js/scanner/host_facts.ts` `hostFacts` | the paths | `has_file[fs](Dir, Name)` and `has_dir[fs](Parent, Name)` (the files and directories in their own ledger, a directory named by its path, `"."` the root; the model joins a path with `concat`); a specifier is cut by the model itself (`str_segs[code]`, `str_seg[code]`, `str_char0[code]`, `str_scheme[code]` in domains/cs/software/code/js/rules/js-modules.rofl), so editing a string is an edit of its file alone and is taken by delta ; and what the manifests under the directory say about a bare specifier: `pkg_name[fs](Dir, Name)` and `pkg_target[fs](Dir, Subpath, Rank, Path)` of each `package.json` (its `exports` under every condition, else `source`, `module`, `main`), `ts_config[fs](Dir)`, `ts_scope[fs](File, Dir)` (the deepest tsconfig above a file) and `ts_path[fs](Dir, Pattern, Rank, Path)` of each `tsconfig.json` or `jsconfig.json` (`paths` and `baseUrl`, `extends` followed), and `built_dir[fs](Dir, Name, Source)` where it builds into an `outDir` (a path into a folder that was not scanned is read in the source it is built from), a package not built yet, whose targets name no file there is, is read in the file of the same path under its `src` (or in the index of its `src`, for a bundle of another name), so that `import x from "@acme/core"` in a monorepo, or `"@/lib/x"` by a tsconfig pattern, names the file of the corpus it means (`bare_file[code](File, Spec, Target)`, js-modules.rofl section 3c; world js_workspace) and not an outside package |
| the model | `rofl`, Rust | `@js` and `code.rofl` | the model's relations: `calls`, `flows`, `effect_of`, ... (`domains/cs/software/code/js/docs/` renders each file of it in sentences). `domains/cs/software/code/js/oxc-roles.rofl` reads the raw tree into the roles of `roles.rofl`; the rules read the roles |

`npm run scan` prints the facts to stdout without `--out`, names every file no
parser read on stderr and then exits 2. The facts are the ones the notebook
host gives a `.rofl.md` with `model: js` (`npm run nb`, the VS Code worker): both scan with oxc, the notebook host and the
browser page (playground, workbench) through `domains/cs/software/code/js/scanner/oxc_scan` compiled to wasm (`domains/cs/software/code/js/scanner/oxc_wasm.ts`, the facts of
`--no-start` byte for byte; `oxc_scan.wasm` is built by `cargo build --release --lib --target wasm32-unknown-unknown` in
`domains/cs/software/code/js/scanner/oxc_scan`, and `rustup target add wasm32-unknown-unknown` is its one prerequisite), `domains/cs/software/code/js/scanner/cli.ts` for a
directory through the native binary. A notebook also reads `ast_node`, `ast_child`, `ast_attr` over oxc's tree
(`domains/cs/software/code/js/oxc-to-code.rofl`).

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

### Checks of code: `@js_checks`, `@rust_checks`

One question names the places where a program loses data or stands still and no compiler says so; `At` is where to look, `With` the
other end of it. A second gives what is true too and most often harmless or meant, with why it is not said first:

```
rofl ask 'check[check](What, At, With)' @js_checks .rofl/ts.rofl    # in a project scanned into .rofl/ no file is named: the answer is ready with the first question
rofl ask 'check[check](What, At, With)' @rust_checks code.rofl crate.rofl
rofl ask 'aside[check](What, At, With, Why)' @js_checks .rofl/ts.rofl
```

| What | in | what is wrong | known projects | unseen projects | mends it names |
|---|---|---|---|---|---|
| `past_the_handler` | JS | `return load(u)` or `load(u);` in a `try`, not awaited: the promise fails after the try is over, and its handler `With` never runs (or its `finally` ran too early) | 37 / 17 / 0 | 20 / 36 / 0 | 5 of 14, now 9 |
| `waits_for_nothing` | JS | `At` waits for a list the callback `With` puts no promise in, or goes on past `forEach(async ..)` | 2 / 1 / 0 | 1 / 7 / 0 | 18 of 25, now 20 |
| `promise_as_value` | JS | `At` asks the promise of the async function `With` as if it were its answer, at the call or by the name it was given: `if (!allowed(u))` is never so; or throws it; or hands it to a function that reads a field of it, `update({ data: populate(d) })` | 2 / 2 / 0 | 6 / 0 / 28 | 3 of 15, now 4 |
| `never_taken_off` | JS | `At` takes off a listener made on the spot (`this.f.bind(this)`): the one put on stays | 2 / 0 / 0 | 3 / 0 / 0 | 4 of 4 |
| `pattern_remembers` | JS | `At` tests by the `/g` pattern `With` kept between calls: every second answer is a no | 3 / 0 / 0 | 2 / 0 / 0 | 1 of 2 |
| `read_as_empty` | both | a file that did not read is taken for an empty one (`unwrap_or_default()`, `catch {}`), and `With` writes over it | 7 / 9 / 6 | 2 / 7 / 5 | |
| `new_value_dropped` | JS | `At` makes a new text or list and drops it: `s.trim();` | 1 / 0 / 0 | 2 / 0 / 7 | |
| `sorted_by_yes_no` | JS | the order `With` given to the sort `At` says yes or no and never "less" | none met | 2 / 0 / 0 | |
| `locked_twice` | Rust | `At` takes a lock (or a `RefCell`'s borrow) that `With` still holds; the lock of `if let Some(t) = m.lock().await.as_ref()` over its `else` too before the edition 2024, by the `Cargo.toml` over the file | 1 / 0 / 0 | none met | 2 of 4, now 3 |
| `two_orders` | Rust | `At` takes a lock while another is held, and `With` takes the two the other way round: two threads wait for each other. A lock a called function makes for itself is not its caller's, so a function that calls itself does not meet its own locals | none in the engine's own code; 40 in 2 of 21 projects, not read yet | | |
| `not_flushed` | Rust | `At` writes to a file of tokio, opened at `With`, dropped with no flush: the last bytes may come late or never | 2 / 0 / 0 | 1 / 0 / 0 | |
| `one_by_hash` | Rust | `At` takes one element of the `HashMap` or `HashSet` `With` (`next`, `find`), or orders them by value alone: which one it is changes from run to run | 10 / 0 / 3 (16 crates) | not asked yet | |
| `rights_not_set` | Rust | the failure of `set_permissions` is dropped: a file of secrets stays open to others | 2 / 0 / 0 | 1 / 0 / 0 | 0 of 8: no rights asked for at all |
| `waits_in_async` | Rust | `At` blocks the thread (a sleep, a child process, a connection) and the async function `With` comes to it beside other tasks. Not where the call hands a `true` or `false` with which the function called never gets there (`lock_inner(path, false)`); `locked_twice` and `two_orders` read the same | 4 / 15 / 1 | 2 / 37 / 2 | 0 of 2 |
| `told_by_text` | both | an error is told by its text, and the text is this program's own (`With`): a reworded message changes what it does | 0 / 31 / 0 | 0 / 26 / 0 | |
| `prop_ignored` | JS | a tag gives a component a prop its type names, and the component `With` never takes it | 0 / 67 / 0 | 1 / 51 / 1 | |

Three numbers are findings that are real, true and harmless, and wrong, read by one reader (2026-12-24): first in 103 open projects, on
which the rules were mended; then in 138 others, in two rounds, each by rules nobody touched after they saw its projects. Of the 65
projects of the first round **12 of 129 were real and 34 wrong**, 25 of the wrong ones from one cause, closed since. What told the real
ones from the rest then became `aside`, and in the 73 of the second round (four gave no answer in time) `check` gave **21 real of 69, 9 wrong**, and `aside` 10 real of 52, nine
of them in one file whose handler has words for the user ready before it throws the same error on; it is said first since.
The last column is what the checks miss: 110 mends people made of errors of these kinds, each
asked of the code before it: they named 33, and after the misses were read 43 (five did not answer in 150 s). **A silent check is no proof**: the commonest mend, an `await` forgotten on a
call whose answer nobody takes (31 of the 110), is named only inside a `try` with a handler, since most such calls are meant so. The last two rows are
for tidying, not for bugs, and are aside. A project of over two thousand files is asked folder by folder (`rofl scan apps/web`): each
takes seconds where the whole takes minutes, and what one folder calls in another is not seen.

| Why aside | what tells it from an error |
|---|---|
| `tidying` | the program's own text, or a prop given and not taken: it works until somebody rewords it. A prop that tells of a failure (`error`) is said first |
| `not_shipped` | a script, a template, a test, a page of docs (`scripts/`, `templates/`, `test/`) |
| `passed_on` | the handler ends in `throw e` and adds nothing to `e`: the failure goes out the same way, by it or past it |
| `says_it_itself` | the function called takes every failure of its own |
| `same_way` | the handler answers by the same function: where the one fails, so does the other |
| `as_above` | the same call before the same handler, a few lines up |
| `made_anew` | a key or an id that does not read is made anew |
| `a_pause`, `answers_at_once` | a sleep, or a program that tells one thing of the machine and ends (`ps`, `sw_vers`) |

What was found in projects of others and seen to fail there is kept in models/process/reports/cases, with how to see it again; how far
each is from being told to its authors is a question: `rofl ask 'next_step(B, Do)' models/process/reports/reports.rofl models/process/reports/cases.rofl`.

They are libraries of their own, so a world that does not name them pays nothing; asked, the Rust ones take a tenth of the steps of the
model below them (bat, 40.0 M steps for 36.2 M); the first three of JS took 0.6 %, the ten of today are not measured. A crate or package scanned alone does not see what another one does. `why 'check[check](..)'` is the proof. Checked by
`npm test` as `checks_js` and `checks_rust` against lines marked in `examples/checks/code` (`npm run checks:fixture` writes their facts anew).

### What a function that nothing runs is: `sh scripts/code_state.sh`

`sh scripts/code_state.sh [REF]...`, in this repository only, says of each function of the engine what it is for and
where it stands: it works for a goal, works for a feature no goal names (`aimless`), waits for a work item, was lost
(it ran in an earlier version and nobody took its work over), or is dead, with the rest of the states in
models/product/state.rofl. The versions named are read before the tree as it stands (by default 1.9, 2.0 and 2.1),
about half a minute each and kept after that. What only a person knows is said in models/product/state-said.rofl.

### Code written twice: `@twins`

Two questions over Rust and JS/TS that need no model of the language, only the scanners' `--twins` (built with `cargo build --release` in
their folders, domains/cs/software/code/rust/scanner/rs_tree and js/scanner/oxc_scan), which writes each statement's hash in the stead of the tree:

```
rs_tree src src/ --twins > twins.rofl            # Rust
oxc_scan src --twins >> twins.rofl               # JS and TypeScript
rofl ask 'apart[twin](What, At, With)' @twins twins.rofl
rofl ask 'same_code[twin](Size, At, With)' @twins twins.rofl
```

`apart` names two copies that differ by a check: before and after the `if` at `At` the two are the same and `With` has no such `if`
(`guard_missing`), or both do the same when they hold and `At` asks one thing more, or lets one case more (`condition_shorter`). `same_code` names the
statements written again from `With` on, `Size` nodes of the tree in all, the longest run once. Names count, comments do not.

It is a list to read, not a verdict: which of the two copies is right only the code says. On the engine (110 files, 0.5 s) reading
its pairs and their near kin gave three real bugs of about 100; 27 places in 22 crates of others (1.1 M lines, 4 s) gave none. `same_code`
is the list of what to make one function of: 19 functions of the engine were made of its pairs. What is written in more than 12 places is taken for a
habit of the language; the sizes are facts in twins.rofl. Checked by `npm test` as `checks_twins`.

### The side-effect question: which value reaches a call that changes the world

`examples/vscode/side-effects.rofl` asks, over the JS model, which value may reach the first argument of each call that
starts a process, changes the file system, listens on a port, makes a request or speaks on an IPC channel, through a
package directly or through a function of the corpus that hands its parameter on. Its answer relations are
`side_effect_value(Site, Family, Value)`, `side_effect_site(Site, Family)`, `side_effect_env(Value, Key)`,
`side_effect_form(Site, Family, Form)` and `side_effect_count(Family, Sites, Valued)`. Two commands:

```sh
npm run scan -- path/to/src --out code.rofl
rofl ask 'side_effect_value(S, Family, V)' @js examples/vscode/side-effects.rofl code.rofl
```

`rofl why` and `rofl whynot` take the same arguments for the reason of a row or of its absence;
`examples/vscode/side-effects.rofl.md` (`npm run nb -- examples/vscode/side-effects.rofl.md`) asks it with the reasons
over a small corpus. For N files on M GB there is one path, the command above: the world is evaluated whole, mesh spills
to disk past the memory it may use and goes on slower, and a repeated question is answered from the kept world.

### The roles layer (w_l2_roles), which the model reads

`domains/cs/software/code/js/` is the next layer under the JS model: `roles.rofl` is one
vocabulary of roles (`ref`, `binds`, `callee`, `nth`, `executes_if`, ...) in
two worlds, `[value]` and `[type]`, over one tree, `[tree]`; `oxc-roles.rofl`
writes them from oxc's tree in `[ast_oxc]` (the raw relations are `node`, `child`, `attr`,
`line` and `file`: a ledger is named by its book, not by a prefix). `domains/cs/software/code/js/rules/js-*.rofl` read
the roles of the oxc converter (`domains/cs/software/code/js/js.files`); `npm run test:roles` drives the layer, and
`rofl load @domains/cs/software/code/js/oxc.files code.rofl` writes the roles of a corpus scanned by `npm run scan`. The whole state of hundreds of files can pass the
default step budget: a cut state holds `hole($kernel)(..., budget_exhausted)`; pass a larger `--budget`.

The positional heads of the roles an agent asks (a sentence of `domains/cs/software/code/js/docs` says the subject first; a question is asked in the
order of the columns, listed under *Heads* in `domains/cs/software/code/js/docs/index.md`): `at[tree](Node, File, Line)`, `program[tree](Program, File)`,
`pos[tree](Node, Offset)`, `edge[tree](Parent, Child)`, `inside[tree](Outer, Inner)` (the closure of `edge`: the first
holds the second, at any depth), `nth[tree](Sequence, Index, Step)` (the step at that position of a sequence). Over the
model, `nearest_fn[code](Function, Call)` and `host_effect_at(File, Effect, Line, Why)`.

### What to measure in a code model, and by what

`models/process/analysis/measure.rofl` holds each answer the JS and the Rust model give, how it can be wrong, who can catch it
and what was measured last. `rofl ask 'next(L, Q, J, E)' models/process/analysis/measure.rofl` is what is not measured
yet and its cheapest judge, `share(L, Q, E, P)` the measurements in tenths of a percent, `no_judge(L, Q, E)` the ways to be
wrong nobody watches. A new measurement is a fact `got` there.

A run of tests never shows that a name is false, since the tests may not have gone there. Programs without input do: one
run is all they can do. `npm run js:v8 -- --random 200 --seed 7` writes such programs and compares the values; copied to a
directory of their own, `npm run js:record -- DIR --src '*.js' --run 'for f in *.js; do node $f; done'` compares calls,
getters and throws. They are small, so they find a form of writing the model does not know, and not what goes wrong by the
size of a program: for that a sample of the rows no test saw is read by hand.

### The JS model against a run: `npm run js:record`

What @js says of a repository, set against what the repository's own tests do. One command, on a repository whose
dependencies are installed:

```
npm run js:record -- ~/undici --src 'lib/**/*.js' --src 'index*.js' --run "npx borp -p 'test/*.js'"
```

A copy of the directory is made; the files each `--src` names are instrumented there (`!GLOB` takes files out; no line
moves), each `--run` runs in the copy (from `--in SUB`), and what ran is written as facts in `[ran]`: which written call
entered which function, what was thrown and where it was caught, which function did what to the host. `check.rofl`, a
model of its own beside @js, compares. It prints found and missed for calls, functions the engine's own code ran while a
call lasted, getters, throws and effects; then what @js names at a call that ran and no test saw, which is an upper bound
of what is false (a function of a file no `--src` recorded is `unrecorded` and not in it), and `impossible`, which is
false whatever the tests did. Every pair with its two lines of code is in
`OUT/pairs.txt` (OUT is `.cache/js-record/NAME`), and the tests' own output in `OUT/log.txt`: compare its passes with a
run of the untouched repository, since a test that reads its own source text can fail on an instrumented one.

`calls whose function only the tests brought` stands beside the first row and is not in it (record/outside.rofl): the
value called is followed back by the calls that really ran, and every road ends beyond the sources, at what code that was
not recorded handed in (a test, a package that ran a test's callback) or at a member of the host a test had replaced
(`console.log = ..`). One road that breaks off, or that meets the object or class the function belongs to, and the call is
the model's miss: the row is a lower bound. Each of its pairs is `call_outside` in `pairs.txt`.

Which calls of the host are seen is asked of the model itself: run.ts prints its tables (`api_effect`, `api_argc`, `api_arg_lit`,
`api_arg_guard`) into `OUT/hosts.json`, and the recorder wraps every row of them, with what the argument says where the table asks it
(`new Date()` reads the clock, `new Date(0)` does not). A `fetch`, a clock or a console a test put in the host's place says too that
the code called it. A row the recorder cannot wrap is a red of `npm run test:nb -- --only js_record`.

Beside the row of effects stands `effect_elsewhere`, neither found nor missed: the function runs what somebody handed it, and
the model says the effect of the one who handed it over, by name. Of the missed, `effect_unsure` counts those where the model names every
call on the way and nobody has the effect by it: it says "one of several" there, and that is still a miss.
`effect_silent` counts those where it says nothing at all of it: neither that, nor, at the function or below, an unknown call that
led to the effect in the run. The rest of the missed name that call (`unknown_below[effect](F, C)`).

Name the code that calls the library, its tests or examples, in `--src` too: the library alone hides what goes wrong
between two programs (yargs 99 % alone, 16 % together, before an import of the built folder was read as its source).

After a change of the rules, `npm run js:record -- DIR --again` asks the same record again in seconds; `--model
TREE/domains/cs/software/code/js` asks the model of another checkout. `domains/cs/software/code/js/record/ways` is a small
repository with one file for each way of writing the model misses (facts/worklist.rofl, the items of 2026-12-23):

```
npm run js:record -- domains/cs/software/code/js/record/ways --src '*.js' --src '*.ts' --run 'node --experimental-strip-types main.mjs'
```

`examples/checks/record` is another, for the recorder itself and for what only a test brings: the world js_record holds
its record against the model, and `npm run test:nb` takes the record again.

Which of the missed calls are causes and which only follow: `record/roots.rofl`. Every missed pair is told to the walk at
once, and each is asked whether its question arrives by itself now (`free`) or not (`rooted`); undici's 422 are 75 roots:

```
J=domains/cs/software/code/js; ask() { rofl mesh -w 2 --world --print 'n[seen]' @js OUT/src.rofl OUT/ran.rofl $J/record/check.rofl "$@"; }
ask | sed -n 's/^n\[seen\](call_missed, /tell[seen](/p' > told.rofl && ask told.rofl $J/record/roots.rofl | grep rooted
```

Every known defect of the models by its class, one repair for a class and the waves in which no two write one file:
`rofl ask 'plan(W, R, C, N, What)' models/engine/defects.rofl facts/worklist.rofl`.

### The JS model against V8: `npm run js:v8`

What the language itself does, by small programs. A program says `use('tag', x)` where a value is read and `hit('tag')`
where a function runs (`test('name', f)` is there too, and runs f); each `.js` or `.ts` file of the directory is run in V8, and what it showed is set beside what @js names there:

```
npm run js:v8                   # examples/checks/v8/src, the programs of the world js_v8
npm run js:v8 -- ~/probes       # any directory of such files
npm run js:v8 -- --write        # keep what V8 showed and the scan, for `npm test`
npm run js:v8 -- --check        # does this Node still show what is kept
```

It prints `v8_missed`, a value V8 has that the model neither names nor says it does not know (exit 1: the model is
wrong there); `v8_open`, one the model does not name and says so; `v8_more`, one it names and V8 did not show (the other
branch, or a set wider than it need be); `v8_unrun` and `v8_idle`, a function run by one of the two alone. The model says
it does not know by `value_unknown[flow](E)`: with no such row the values `lit_at[flow]` and `node_at[flow]` name for E
are all there are. Of a comparison of what it does not know it says `two_ways[flow](E)`: `true` or `false`, either. It
answers for what is asked: conclude `value_asked[flow](E)`.

Over code nobody marked, every expression says its value: a copy of the directory is rewritten (the text of the program
stays where it was, each expression wrapped in a call that hands it on), each `--run` runs there, and what V8 showed at
an expression of the `--src` files is set against what @js names at it:

```
npm run js:v8 -- ~/src/qs --src 'lib/*.js' --src 'test/*.js' --run "npx tape 'test/*.js'"
npm run js:v8 -- ~/src/qs --again        # after a change of the rules: the kept run asked anew
npm run js:v8 -- --random 200 --seed 1   # 200 programs nobody wrote, the same ones for the same seed
```

It prints how many places were named whole, how many of them for certain (the model also says that is all), how many are
open and how many missed; `OUT/values.txt` (`--out`, `.cache/js-values/NAME`) has a line for each: `missed`, `open`,
`whole`, `sure` or `more`, the kind of the expression, file:line:column, the value and the code. Put the tests in `--src`
as well, or what they hand the library is unknown. A place with more than eight values, or a text longer than eighty
characters, is counted only by the values kept; a promise is asked for what it brings.

### The Rust model against a run: `npm run rs:record`

What @rust says of a crate, set against what its own tests do. It needs `valgrind`, `objdump` and `cargo`:

```
npm run rs:record -- ~/crates/petgraph --run 'cargo test --lib'
```

A copy of the directory is made, with what its git repository holds beside it (a build may read `../../boot.rofl`), and
each `--run` (`cargo test` when none is said) runs there, unoptimised. The test binaries cargo starts are run under
callgrind, which writes each call of a function by a function with its line; nothing is instrumented. Their tests go in
processes of their own, as many at once as there are cores (`ROFL_JOBS`), each on one worker. A test that does not end
in 60 seconds is stopped and named; what it did until then is in the record. The engine itself is one command,
`npm run rs:record -- rust/rofl`, 77 minutes on 4 cores and 25 GB of disk; `--run 'cargo test --test kept'` for one file of its tests. A
test that measures its own time, or empties the temporary folder valgrind writes in, fails there and is recorded all the same.
Those between two functions of `--src` (`src`) are the facts `[ran]`, and `check.rofl` compares. It prints the calls the
model names of those that ran; what it names at a line that ran and no test saw, and how much of that is false: the test
binaries are disassembled (`objdump`), and a call the compiler wrote into one, for a type it knows, is no mistake though
no test took it, nor is one through `dyn` or by the library, which has no name to read there; of the false it says how
many name a function no test ran anywhere, which the run cannot judge. A test file no build of the run compiled
(`#![cfg(feature = "quickcheck")]`) is left out and named; how many of the missed the
model gives as candidates (`callers_unsure`); the same for `Drop::drop` at the end of a
scope. Every pair with its line of code is in `OUT/pairs.txt` (OUT is `.cache/rs-record/NAME`), the tests' own output in
`OUT/log.txt`. After a change of the rules `npm run rs:record -- DIR --again` asks the same record again in seconds;
`--model TREE/domains/cs/software/code/rust` asks the model of another checkout. A crate of a workspace is given whole:
the directory with the workspace's Cargo.toml, and `--src crates/NAME/src`. With `--src src --src tests` the calls written in
tests/ are judged too. A function a macro of another package wrote is no function of the lines of its call. `OUT/pairs.txt` also says what the library ran of the crate: `led` where the model
names the function at that caller, `behind` where it does not, `unled` a function entered that no call of the model runs.

### The second parser: oxc, in Rust

```sh
npm run scan:oxc -- path/to/src --out oxc.rofl
```

`domains/cs/software/code/js/scanner/oxc_scan` (its own cargo workspace, so the engine's build never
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
of `roles.rofl` is `domains/cs/software/code/js/oxc-roles.rofl` (`rofl load
@domains/cs/software/code/js/oxc.files oxc.rofl`), checked by the world `oxc_roles` over
`domains/cs/software/code/js/fixtures/all.ts`.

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
rofl ask 'leaks_at[lifecycle](Kind, How, File, Line)' @js domains/cs/software/code/js/lifecycle-host.rofl domains/cs/software/code/js/lifecycle.rofl code.rofl
```

`domains/cs/software/code/js/lifecycle.rofl` is the world `[lifecycle]` over the JS model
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
`domains/cs/software/code/js/fixtures/lifecycle/`.
`overwrites_at(Name, File, Line1, Line2)`: the write of a binding at Line1 is
overwritten at Line2 before anything reads it (both writes whole steps of one
sequence, the binding read by no other function); the world
`lifecycle_overwrites` checks it.

The words of behaviour the model derives live in their worlds (the doc «Словарь
ролей модели JS», «Миры поведения»): `suspends[execution](Seq, I)`,
`hidden_call[execution](N, How)`, `transfers[execution](X, Kind)`,
`fallback[execution](F, Name, Init)`, `coerces[execution](N, X)`,
`narrows[type](O)`; ask them with `@js` alone.

**Rust code, and a JS client of a Rust server.** A `world.rofl` of `uses(rust).` and `scan_root(rust, "src").` scans
the crate itself and is kept, an edited or added file taken by delta (*A world file*); `rs_tree` stands beside `rofl`, on
the PATH, or where cargo built it in this tree. A folder of several crates is one world: the scanner reads each
`Cargo.toml` for the name the others call its library by (`extern_crate(Name, File)`), so a call from one to another is
named. This tree's own is models/engine/code.world.rofl. By hand `rofl scan DIR --out F @rust` scans one tree, or `domains/cs/software/code/rust/scanner/rs_tree DIR PREFIX --columns > rs.rofl` scans a crate into `[ast_rs]`
in the column form (a quarter of the bytes, and a third less time to the first answer than the text it writes without
`--columns`), and domains/cs/software/code/rust/*.rofl read it into
the same roles and the same words as the JS model (`calls`, `may_be_lit[flow]`, `serves[flow]`, `requests[flow]`). So
one world may hold both: a JS client's `fetch` meets an axum route through @net and @web, and the edge
is in `calls[code]` from the JS function to the Rust handler. The files and the network of such a world are those of
`parity_polyglot` in facts/checks.rofl (examples/parity/polyglot: the scans, `net.rofl` saying which process runs
which directory, the check against what the programs answered).

## A world file

A file named `world.rofl` or `NAME.world.rofl` is the entry point of a world, written as facts:

```rofl
uses(js).                    -- the library js, as @js loads it
loads("rules/mine.rofl").    -- a file of rules, from the world file's folder
scan_root(js, "src/").       -- the facts of a folder, by the library's scanner
skip(js, "*.test.ts").       -- a path under it the scanner leaves out
```

`rofl ask L world.rofl` loads the libraries, then the files, then the world file itself, and asks the scanner of each
`scan_root` for its folder as a world asks for its own input (below): `scanner(NAME, Command)` from the library's
manifest, or the world file's own `scanner(NAME, Command)`, which wins. The scan requests are written beside the kept
worlds, so the world is kept and asked again like any other: an edit of a rule file goes by delta, and a source file
edited is scanned again and its facts taken by delta (hono's 189 files without tests: 15.7 s the first question, 0.23 s
the next, 4.6 s after one file was edited, of which the scan of the whole folder again is about 1 s). A scanner names
what it read (`-- reads: PATH`), or the world is not kept. `loads(DIR)`, a folder, loads every `.rofl` file and volume under it by path (*A world as a database*). `uses(NAME)` is `@NAME`, and `uses(NAME, "^1")` is
`@NAME@^1` (*Model libraries*). The folder is one scan request, so an
edit scans it whole again; a request a file is to come.

**The project's world, found by itself.** A question that names no library and no world file (`rofl ask L`, or
`rofl ask L mine.rofl` with rules of one's own) is asked of `.rofl/world.rofl` in the current folder or the nearest
above it, as git finds `.git`; with none and no file named it is refused (exit 1). `rofl scan DIR --out .rofl/F`
writes that world file (`uses(js).` and `uses(js_checks).`, or `uses(rust).` with `@rust`, and `loads("F").`), or adds `loads("F").` to it, and a
`.gitignore` that leaves the folder's facts out of git but world.rofl, so the lines an agent is given
name no path: a world in a dot-folder was hidden from an agent's file listing and three of eight agents said it did
not exist (held-out bench, 2026-12-19).

An edit needs no scan by hand. The scan writes at the head of its facts how it was run (`-- scan: {..}`), and a question
verb of the npm package first looks at the times of the files and folders it read (npm/fresh.ts): where one was edited,
came or went, those files alone are scanned and one line says so on stderr (`1 file moved since the scan
(src/a.ts): taken in, 0.1 s`; 1.1 s over 3000 files). JS, TypeScript and Rust alike. Facts written outside `.rofl/` are a
file of your own: that they are behind is said, with the command that scans them again.

**Fewer sources: `skip(NAME, GLOB)`.** Each `skip` hands the scanner of `scan_root(NAME, ..)` the words `--skip GLOB`,
and the scanner leaves out every path under the folder the glob names, as `.gitignore` reads one: `*` and `?` within a
name, `**` across folders; a glob without `/` is a name at any depth (`*.test.ts`, `fixtures`), one with `/` a path from
the folder (`vendor/**`); a folder skipped is not walked. `rofl scan` (oxc), `ts_tree` (@graph) and `rs_tree` (@rust) take `--skip GLOB`
on their own command line too. A glob is one word; a `skip` whose library the world scans nothing of is refused. What it
saves is the facts of the files left out and the work over them, which grows faster than they do: hono's `src` is 268
files and 1.68 M facts, its tests 111 files and 74 % of the facts; `calls[code]` over @js on 2 cores in a cgroup of 2 GB
has no answer after 2 minutes with the tests; with `skip(js, "*.test.ts")`, `skip(js, "*.test.tsx")` and
`sealed(provenance)` it answers in 14 s and 1.2 GB, `@cs/software/code/graph`'s `call_named` in 12 s and 1.4 GB
(`rust/rofl/tests/world_file.rs` holds the words a scanner is given).

**The packages a program uses.** `packages(npm, "package-lock.json", "enox://rofl.enox.dev/packages.rofl.enox.dev")`
in a world file reads the lockfile and loads, from that Enox node, the book of each package and version it holds
(the directory npm/debug/4.4.3 of Disentinel/rofl-packages is the book `npm.debug.4.4.3`): the `api_effect` /
`api_none` rows @js reads for calls into it, its advisories from OSV (`advisory`, `advisory_range`), and how far the
model read it (`pkg_derived`, `pkg_open`). The identity's chain is fetched and checked once for all its books
(*A book on an Enox node*), and `pkg_in_lock(npm, Name, Version)` says what the lockfile holds, so a package the node
has no book of is known as such. The books are written by `scanners/npm_kb.py` (`top`, `osv`, `derive`: the JS model
over each package's own code, `domains/cs/software/code/js/packages/derive.rofl`, dependencies first), and
`domains/cs/software/code/js/packages/work.rofl` over them says what to derive or which standard-library row to write
next (`derive_next`, `stdlib_next`, `blocker`).

`packages(pypi, "uv.lock", "enox://rofl.enox.dev/packages.rofl.enox.dev")` does the same for Python: a uv.lock,
poetry.lock, pylock.toml or a requirements file pinned `name==version`, each project named as PyPI normalizes it (the
directory pypi/typing-extensions/4.16.0 is the book `pypi.typing-extensions.4.16.0`), its rows the ones @python reads
(`api_effect(python, Module, Member, E)`, a module as an import names it, `yaml` or `dateutil/parser`; a class's
methods under the root `"Module.Class"`). They are written by `scanners/pypi_kb.py` (`top`: hugovk/top-pypi-packages'
30 days; `osv`; `derive`: each project's wheel, its sdist where it has none, read by @python with
`domains/cs/software/code/python/packages/derive.rofl`, requirements first; `work`), and
`domains/cs/software/code/python/packages/work.rofl` says what to do next from the reasons kb.rofl counts
(`pkg_open_at`, `pkg_unplaced_at`, `pkg_via`). Checked by `npm test` as `pypi_derive` over examples/python/package.

`packages(crates, "Cargo.lock", "enox://rofl.enox.dev/packages.rofl.enox.dev")` does the same for Rust: the crates a
Cargo.lock took from crates.io (the book `crates.memchr.2.8.4`), their rows the ones @rust_std reads (`api_effect(rust,
Root, Key, E)`, `api_none(rust, Root, Key)`), keyed as a program writes the path: the library's name and the public module
a function is reached by (`serde_json`, `from_str`), or a public type for its methods (`regex::Regex`, `new`). They are
written by `scanners/crates_kb.py` (`top`: crates.io's own downloads of its last 90 days; `osv`; `derive`: each crate's
.crate read by @rust with @rust_std and `domains/cs/software/code/rust/packages/derive.rofl`, dependencies first: a
`pub fn` of a public module, what `pub use` gives one by one or by `*`, every branch of a `cfg_if!`, a public type's
methods; a function of an `extern` block is `pkg_ffi`, said by the C beneath it; a procedural macro has no member; `work`),
and `domains/cs/software/code/rust/packages/work.rofl` says what to do next (`blocker` by kind: package, stdlib, untyped,
other, model, ffi, wall). Checked by `npm test` as `crates_derive` over examples/rust/package.

`packages(packagist, "composer.lock", "enox://rofl.enox.dev/packages.rofl.enox.dev")` does the same for PHP: Composer's
lock (`packages` and `packages-dev`), a version without its `v` (the directory packagist/symfony/console/8.2.1 is the
book `packagist.symfony.console.8.2.1`), its rows the ones @php reads (`api_effect(php, Namespace, Class, E)` for
`new Class`, a namespace as a path, `Monolog/Handler`; a class's public methods under the root `"Namespace.Class"`; a
global function as PHP's own are, `(f, "")` and `("\\f", "")`). They are written by `scanners/packagist_kb.py` (`top`:
packagist.org's popular list, 30 days; `osv`; `derive`: the PHP each package's composer.json autoloads, from its dist,
read by @php with `domains/cs/software/code/php/packages/derive.rofl`, requirements first; `work`), and
`domains/cs/software/code/php/packages/work.rofl` says what to do next. Checked by `npm test` as `packagist_derive`
over examples/php/package.

`packages(nuget, "packages.lock.json", "enox://rofl.enox.dev/packages.rofl.enox.dev")` does the same for .NET: NuGet's
lock, every package each target framework resolves, its id lowercased (the directory nuget/newtonsoft.json/13.0.4 is the
book `nuget.newtonsoft.json.13.0.4`), its rows the ones @csharp reads (`api_effect(csharp, Type, Method, E)`, the type's
name as a program writes it; `(Type, "")` its construction). They are written by `scanners/nuget_kb.py` (`top`: nuget.org's
search by total downloads, less the packages of .NET itself and those with no assembly under lib/; `osv`; `derive`: a
.nupkg holds IL, so the C# of the project that builds it is fetched from the repository and commit its nuspec names
(SourceLink), else a tag of the version, read by @csharp with `domains/cs/software/code/csharp/packages/derive.rofl`,
dependencies first; `work`), and `domains/cs/software/code/csharp/packages/work.rofl` says what to do next. Checked by
`npm test` as `nuget_derive` over examples/csharp/package.

## A world that asks for its own input

A world can ask for facts it does not have yet. It names a scanner for a kind
of input and asks for paths; each evaluation runs every new request at once,
loads what the scanner prints, and evaluates again, until nothing new is asked.

```
scanner(js, "node --experimental-strip-types domains/cs/software/code/js/scanner/cli.ts examples/scan/src").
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
a command that cannot be started or that exits non-zero, save 2 with what it
refused said, *The scanner's contract*) leaves out the facts
it would have brought, so a question verb answers partial: each failure said
on stderr, `[partial: a scan failed ...]` under the rows (`"partial":true` in
`--json`), exit 5. The world itself holds `scan_failed` to ask about.

**A scan is kept.** A scanner that names what it read, a `-- reads: PATH` line
for each file and directory (`domains/cs/software/code/js/scanner/cli.ts` names the file it parsed and
every directory it listed), has its output kept under
`$XDG_CACHE_HOME/rofl/scans` (else `~/.cache/rofl/scans`), each read stamped:
a file by its bytes, a directory by the names in it. The next run takes the
same command for the same path from there while every stamp holds, and runs
the scanner again when one does not. The world cannot tell the two apart. On
`examples/checks/scan-world.rofl` the second run is 2.4 -> 1.7 s, the rest
being the model's evaluation.

A scan run again for a kept world (`rofl ask` after an edit) is held in parts, a part a source file, in the folder
`KEY.parts/` beside its first answer, and what the scanner and the engine tell each other then is the change: the
scanner is handed in `ROFL_SCAN_PREVIOUS` the parts that are stale, each after a line `-- of: NAME`, and a line
`-- same: NAME` for each of the others, and in `ROFL_SCAN_STALE` what of the paths it read has changed, a line each; it
answers with the parts it scanned anew and `-- same: NAME` for each that stands as it was. A scanner that names no part
answers whole, as ever. `domains/cs/software/code/js/scanner/cli.ts` parses the stale files alone and gives a node it
matches in the part before its old id: a local renamed moves the facts that hold its name, not those of every statement
naming it. What is held so answers only such a rescan; a world evaluated from its files (`rofl load`, `npm test`) scans
from nothing and gets the same ids whatever ran before it. Over 3283 files of vscode (170 MB of facts) the scan after an
edit is 7 -> 1.5 s.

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
about a dropped relation is refused, naming why (exit 4), never answered empty; one let go because nothing above reads it is
answered, and `rofl load` prints it with the rest of the state. The answers are the whole world's. The JS model cuts oxc's raw tree,
`cut[fixpointplan](ast_oxc)` in domains/cs/software/code/js/oxc-roles.rofl: about 390 rules below (a relation is below or above
whole: every rule concluding one goes with the first taken), the roles and a few more above.
stderr says it: `diag: stage: N rules below, L lemmas, D facts of [B] cut, U nothing above reads; widest below: …`, the last naming the
rules whose own cone pulls most into the lower stage (a rule of the upper model that reads `[B]` drags its whole
cone down with it, and the cut comes late: read the raw tree through a lemma instead, as `in_place[flow]` does).

Every verb stages the world in place: the lower stage over every file, then `[B]` dropped.

`why` stops at a lemma: `mark[value](n…,class) [lemma roles/types.ts:6]`, the site read off the plan's
`site[fixpointplan](Rel, Book)` (`at[tree](N, File, Line)` for the JS model: the first fact whose first argument is
one of the lemma's; a world that asks has the site in its cone whatever it asks). What is a lemma is the whole program's
lower stage, not the asked cone's. `why --all` (`--why-all`) unfolds each lemma: mesh keeps the cut book, so the lemma's proof is in the world and
set in its place. **A kept world that cut a book takes an edited file by delta** as any kept world does: mesh holds
the cut book's facts, so they go out and in like the others (tests/kept.rs). The library's `Session::swap_delta`
evaluates whole where the world holds a lattice with a history, as the JS model does, and says so (tests/stages.rs). (The engine before mesh dropped the cut book and proved an edited file's lemmas again in a thawed fork,
`Session::as_staged`; deleted with it in 2.0, 2026-12-11.)
Stages are Rust only: the TypeScript engine evaluates the world whole, and the worlds of the JS model are checked
on Rust (`check_opt(W, one_engine, rust)`). The engine does not yet derive a stage from what is read and asked; a
stage is the plan's mark.

## A corpus larger than one heap

**One path: the whole world, on mesh.** `rofl ask`, `rofl why`, `rofl whynot`, `excise` and `rofl load` evaluate
every corpus whole, on mesh's workers (and on several engines with `ROFL_NODE`, below). The sources are mapped, not
read onto the heap. Past the memory this process may use, mesh spills to disk and goes on (above); the owner's
design (2026-10-25: a file a volume, cooled to disk) is built so far as the whole world spilled, not a volume a
file.
What crosses files is no book (owner, 2026-11-07, f_surface_is_replaced_by_lemmas_by_keys). The harnesses that
drive the other parts, each over `rofl serve`:

| what | how to run it | measured | status |
|---|---|---|---|
| a question added above an evaluated lower stage | `node --experimental-strip-types scripts/stage_by_asks.ts FACTS N LOWER,... [kept\|volume]` | 0.38 s against 5.2 s whole at 20 files | built |
| files added to an evaluated world one by one | `node --experimental-strip-types scripts/ingest_by_delta.ts FACTS N` | byte for byte the whole world; ~3x a file's share at 20 files | built |
| a corpus of files by place, an edit of them by delta | `rofl serve`: `{"op":"volumes","session":P,"path":F}` evaluates the corpus F whole over the program of session P (forked); `{"op":"volumes_edit","session":W,"files":[{"at":I,"rofl":TEXT}]}` takes the files at places I by delta | | built |

A scan already lies per file: a world that asks for its own input
(`scan_request`, above) keeps each file's scan under `~/.cache/rofl/scans`,
stamped by its bytes. `rofl scan DIR --out F` does not; it writes one file.

Before a run of more than a few hundred files: say which of these it uses, and
if it uses none, that its world is one heap and how large that heap will be:
the JS model over vscode is linear in the base facts, 0.92 GB at 250 files
without a question, so ~12 GB over the 4 308 files of subset S
(w_reference_scale_in_five_minutes in facts/findings.rofl).

## A world kept live: `rofl mesh --live`

`rofl ask` starts one by itself where the kept image is stale; questions asked at once of one world start one between
them and the rest wait for it.

`rofl mesh --live [-w N] --world FILES...` evaluates the world once on the mesh engine and stays: one JSON request a
line on stdin, one answer a line on stdout.

    {"op":"edit","path":F,"rofl":TEXT}   file F of the world now reads TEXT  -> {"ok":true,"out":N,"added":M,"ms":T,"read_ms":R}
    {"op":"rows","rel":"name"}           every row of the relation (`name` or `name[book]`), as `rofl load` prints it; of a world loaded and not evaluated yet, the rows given, and "evaluated":false says so (`state` too)
    {"op":"ask","q":L}                   one literal, as `rofl ask --json` answers it (vars, rows, keys)
    {"op":"census"}                      each relation's count and hash, as `rofl mesh` prints them
    {"op":"steps"}                       the steps every worker fired since the world began and the rows their joins read; an edit's and files' answer says its own as `steps` and `reads`
    {"op":"rules","top":N,"relations":M} since the last time this was asked: the N rules whose joins read the most rows, `rules`, each `[text, rows]`; the M (N) relations that gained most facts, `relations`, each `[name, facts, held]`; the N relations whose rows the joins read most, `read`, each `[name, rows]`
    any op with "ms":N                   a change it makes that takes longer than N ms is stopped, answers `"ok":false`, and the world ends
    {"op":"sync"}                        every file whose text on disk is not the one the world holds, taken as an edit
    {"op":"files","files":[..],"socket":S}  the world's files now: those come and gone taken by delta; found at S too

A live world counts its changes on a clock of 255: the 256th change answers `"ok":false` ("start it again") and the
world stays as it was, still answering; a client that walks further starts it again over the files it has then
(`rofl explain --scale` does so by itself).

An edit is evaluated by delta: what the file no longer gives is taken out by its grounds, what it gives anew is added,
and the census after it is the census of the world evaluated afresh with the new text (checked over vs_common with the
JS model: an edited source file and the edit undone, 4 workers). An edit that changes the rules, a relation that shapes
the program, or what a delta cannot change yet (a negation, an aggregate, a lattice over it) answers `"ok":false` and
the world stays as it was. Beside the first evaluation each file is read alone and the facts each states are counted:
an edit then reads only its file, takes out what no other file still states and adds what none stated yet (vs_common,
a source file added, changed or removed: 0.1 to 0.3 s against 7 s afresh). Where the files read alone are not the
world (a retraction, a file whose facts depend on another's declarations) or the edit changes what its file says beside
facts, the edit reads the whole world again, in proportion to it (1.6 s at vs_common). A world on several processes is
refused.

**`rofl ask` keeps its world live by itself.** Where the world a question verb kept (`~/.cache/rofl/worlds/H.mesh`) is
stale because a file changed, `rofl ask` starts `rofl mesh --live --socket H.mesh.live --resume H.mesh` in the background
(its stderr, `H.mesh.live.err`, says what raising it and the first change took), waits for it and asks it; the next `rofl ask` over the same files finds it
running, hands it the files edited since (`{"op":"sync"}`: each file whose text is not the one the world holds, taken
as an edit) and asks it. It stays until no question came for 10 minutes, or `rofl down` (`{"op":"close"}`), or an edit it cannot take by delta: it
ends then, and the question goes to the world as it was kept. Only questions that are all `ask` go so; `why`, `whynot` and `excise` are
evaluated as before. Measured over vs_common with the JS model, a question of 18 937 rows after a source file is
edited: 12.5 s evaluated anew, 1.1 s from the live world (the edit 0.25 s). A file is read again only where its length
or change time moved since the world last held its text.

**What each file states is kept with the world**, so the first edit after a keep reads the files that changed and no
other: a file of facts alone whose text is the one read then is taken from the kept file, unread, and the change is told
from the files read again (mesh/files.rs). The live world holds the same, so it takes the next edit at once and reads no
file alone to be ready for it. At vscode 250 (1.7 M base facts, `@js`, release, 4 cores): the question repeated 0.11 s,
the first edit 2.9 s, the next 0.5 s, where a run from the files takes 26 s; before, 13.4 s and 18.3 s. What is left of
the first edit is the raising: the model's rules read, the state placed, and the indexes the change looks through built.

**Files come and gone go to the live world too.** `{"op":"files","files":[...],"socket":S}` names the world's files
now, as its command line names them (libraries as `@NAME`): a file gone takes out what no other file states, a file
come gives what none stated, each read alone; a file that says more than facts, or more than eight files and an eighth
of the world away, answers `"ok":false` and the world stays. With `socket` the world is found at S too. A question
verb whose files are not those of any world kept finds the world kept beside it (the nearest, as above); where that
one is live, it hands it its files and asks it at its own slot, and every question verb names its files to the live
world it asks before it syncs. Measured at vscode 250 (`node --experimental-strip-types scripts/edit_cost.ts`):
a file of facts edited, then
a file of 402 facts added, one of 10 968 added and one of 8 019 taken out, each question 1.4-2.6 s where the world
evaluated anew takes 32-38 s (the live world's part 0.03-1.2 s); at vscode 500 (2.6 M base facts) 2.3-3.4 s against 51-60 s. Every answer the fresh world's.
The live world holds 3.1 GB at vscode 250 and 4.7 GB at 500, where a run that evaluates it peaks at 5.4 and 7.9 GB.

## `rofl serve`, the protocol

`rofl serve` reads one JSON request a line and answers one a line. The list of
operations and their fields is the header of
`rust/rofl/src/bin/rofl/serve.rs`; `runtime/port.ts` is the TypeScript client
every harness above uses. Besides the question verbs: `open` (a seed, a kept
image or a volume), `fresh`, `fork`, `load` (`paths` loads many files at once, the program prepared
once) and `assert` (by delta), `retract`, `edit` (below),
`evaluate` and `resume`, `keep` (an image or, with `volume`, a volume), `rows`, `fact`,
`firings`, `cell`, `books`, `holding` (the store read piece by piece),
`evaluate` with `"wait":false` and `inbox` (the answers of adapters as they come, docs/intents.md, D3), `dispatch`, `watch` and `unwatch`
(below), `tick`, `state`, `facts`,
`close`, and `spans` (no session: `{"op":"spans","text":MD}` answers `{"spans":[[a,b],...]}`,
the lines [a,b) of a `.rofl.md` the reader reads as sentences, and each prose
line that asks; the VS Code extension cuts its bare cells by it). Any request may carry `"limit":{"ms":n,"bytes":n}`.

**A world kept by name, like a database's.** `fresh` and `fork` take `"name":TEXT`: the session's world is then kept,
evaluated, among the kept worlds of the question verbs (`~/.cache/rofl/worlds`, under `ROFL_CACHE_GB`), by the name and
the walls, and each `evaluate` of it, in this process or a new one, is taken on by delta from what was last kept there:
mesh compares the facts and rules it is given with those it kept and evaluates only the change (or evaluates whole,
when the change is one a delta cannot take, and says why). `evaluate` answers `"by":"kept"|"delta"|"whole"` and
`"kept"`, the file. Given the same texts as the world last kept under its name, it is raised from the rows kept
beside it (`<slot>.rows.mesh`, without the workers' state) and nothing is evaluated (`"by":"kept"`): `ask` and an empty
`rows` answer from them, a relation no rule concludes from the facts given; anything else (`why`, `whynot`, a
question the rows do not answer) or a change evaluates the world then, by delta from what was kept
(rust/rofl/tests/named.rs). hono/src, 245 files, a new process: the notebook 15.1 -> 9.5 s, evaluate 0.6 s. So a world is raised and lowered as a database is: a process that ends loses nothing but its memory.
`rofl-nb` names its world by the notebook's absolute path, so after a kernel that stopped (idle, killed by its clock,
or `ROFL_NB_DAEMON=0`) the rules of the next run evaluate only the edit (`model: edited` in `--json`'s `ms`); reading
the texts and handing the world back to the session still cost what they cost (hono/src, 157 files, 2026-12-14: 22 s
whole and 22 s by delta, of which the rules 3 s). A world not named is kept, as before, only while its session lives.
An evaluated world's session is filled with every row and derivation only by the first read that needs them (`rows`
of a relation it holds rows of, `fact`, `cell`, a question its kept rows do not answer); `ask`, `why` and `whynot`
answer from the rows mesh kept, and a relation no rule concludes (`edb`) from the facts given: the same notebook,
evaluate 22 -> 11 s, the whole run 37-41 -> 27-29 s, answers byte for byte.
`rofl-nb` in node scans a notebook's code with the native oxc_scan, every file in one run on every core, in the column
form (the scanner's contract, above), and asserts that form: neither node nor the engine cuts the text of the facts.
A file's nodes are read off its block only when an answer or a proof names one. hono/src, 245 files, the whole
process 27-29 -> 16-20 s (scan 5 -> 0.8 s, assert and evaluate 14.7 -> 10.2 s), answers byte for byte; where no native
scanner is (a browser page), each file is scanned alone by the wasm build, as before.

**An edit in one request.** `{"op":"edit","session":S,"out":["q(a)","q(b)"],"rofl":"q(c).\n"}` takes the base
facts `out` names out in one pass by delta (what rests on them is overdeleted and what another firing still makes
is derived again, as a kept world takes a changed file) and then the facts of `rofl` in by delta: a file's old
facts swapped for its new ones costs the facts that moved, not a request each. It answers
`{"out":n,"added":n,"touched":k,"full":null|WHY}` (`touched`: overdeleted or derived again). It is refused whole,
the world untouched, when `out` names no fact or a derived one; where the engine refuses the delta (`full` says
why) the world is evaluated whole once, at the end of the request, and a watch is told the same net change
(`changes_by` `whole`). Rust only (rust/rofl/tests/edit.rs holds every edit to the world evaluated whole from
what remains, and its watch to the diff of `rows`).

**What an edit costs.** An evaluated world of a session given as texts and not named stays in memory with what its
workers held, and takes a change of its facts itself (rust/rofl/src/mesh/warm.rs): `edit`, `load`, `assert` and
`retract` cost what they move and not the world, and so do the first `ask`, `why` and `whynot` after it and the changes
a `watch` is told. Measured with scripts/serve_edit.ts, one fact in or out of a world, release build, 4 cores:

| | 10 000 facts | 200 000 facts | before, 200 000 |
|---|---|---|---|
| a fact in | 0.9 ms | 2 ms | 5900 ms |
| a fact out | 1.3 ms | 5 ms | 6300 ms |
| the first `ask`, `why`, `whynot` after it | 0.1, 0.1, 0.6 ms | 0.2, 0.2, 11 ms | 3, 15, 20 ms |
| a rule in, a rule out | 29, 23 ms | 102, 45 ms | 6400, 7300 ms |

The arrangements the changes are found by are made at the first edit and again every 250; a rule in or out makes the
program anew and evaluates what it reaches, and a watch is told what that moved. It costs some 20 ms whatever the world
holds (the kernel judges the program) and about 0.1-0.4 ms more for each 1 000 facts, the most where the new rule reads
them all. The first one after the world is evaluated costs more, for it makes the arrangements. A `fork` takes a copy of the
world held at its first change. What is still taken on whole or from a kept state, the reason in `full` where it
is evaluated whole: a world that is named (its file is written at each `evaluate`), says `sealed(provenance)`, holds an
unknown, was cut by a wall, has ticks, scans of the outside or a negation in a cycle; a change of more facts than the
world holds, or of a relation the kernel reads (`sealed`, `authority`, `asks`); a rule in or out, and a `fork`, of a world whose rules
read the cells of its aggregates. `rows` of a relation that holds some,
`fact`, `cell`, `holding` and `excise` still fill the session with the whole world at the first call after an edit: ask
by `ask`.

**What a served world holds in memory.** A world not named is held once, by the workers' sets and the session its facts
were told to; its texts are kept only for a world with a `name`, whose file on disk is told by them. What an evaluation
freed goes back to the system after it, and what requests freed once none comes for a second: 100 000 facts and the
rules of an FKTS node rest at 190 MB, of 280 at the peak (rust/rofl/tests/serve_limit.rs).

**A file edited, as one text for another.** `{"op":"edit","session":S,"was":OLD,"rofl":NEW}` swaps the facts of the
text `OLD` (a file as it was) for those of `NEW` by delta: what `OLD` gives and `NEW` does not goes in one pass, then
`NEW` comes in. In a world that cut a book below its stage (`cut[fixpointplan](ast_oxc)`, the JS model), the cut
lines of each file stand as the lemmas they proved: the world's lemmas of the files named go, and each file's lower
stage, evaluated alone over `NEW`, proves the ones that come, so the caller sends files whole and never thinks of the
cut. It answers `{"out":n,"added":n,"full":null|WHY,"partial":b}` and leaves the world evaluated. The notebook takes
an edited code file into its kept world so (playground/host.ts, `model: edited`). Rust only
(rust/rofl/tests/stages.rs).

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
(`sealed(provenance)`) or is refused an addition for any reason a load is; a rule lowered by a declaration. A rule
outside the cone of `asks` made nothing and goes with its rows; one the cone no longer reaches once a rule is out
goes with it. Rust only (rust/rofl/tests/rule_edit.rs, run by CI on every pull request, holds each rule out, and back, and
each refusal, to the world evaluated whole from the program without it, rows and `why`, and the watch to the diff of
`rows`).

**A watch: how a question's rows move.** `{"op":"watch","session":S,"rels":[{"rel":"red","book":"b1"},{"rel":"p"}]}`
answers `{"watching":n}`; a relation without `book` is watched in every book (`book` is what `rows` calls `persp`).
From then on every answer on the session (whatever the op: `assert`, `load`, `retract`, `edit`, `inbox`,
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
written position `At` (0 the firing over the whole store), as a `$cons` list of written positions, and whose it was,
`written_order[profile](R, Why)` why the planner kept the rule in written order (
`aggregate`, `closure`, `lattice`, `demand`, `negated_demand`, `threshold`, `next`, `one_premise`, `naive`); `lattice`
means the rule reads or concludes a lattice relation, so a rule beside a lattice that touches none is planned as it
would be without it. Per premise
`K` (its written position, from 1, as `premise_lit` counts it): `width[profile](R, K, N)` partial rows that reached it, `width_at[profile](R, At, K, N)` the same by the news position `At` the firing was solved from (0 the whole evaluation; an order is chosen per `At`),
`read[profile](R, K, N)` rows read from the store there, `yield[profile](R, K, N)` rows that left it,
`widest[profile](R, K, N)` its widest single read, `hot[profile](R, K, Asks, Rows, Key)` the key it read most rows at (`Key` a string of `column=value` pairs, columns from 0; the same on any number of workers; past 1024 keys at a premise the lighter half is counted anew, so there a near second may be named): a join's N x M, the key asked `Asks` times, `Rows` read there in all. Per relation of a user's book: `rows[profile](Rel, Book, N)` live rows
and `distinct[profile](Rel, Book, Pos, N)` the distinct values at argument `Pos` (from 1), the planner's own measure; a
relation a rule reads and nothing holds is censused with 0 rows and 0 distinct, so a plan knows it is empty; a constant a rule writes in a column is censused as `selects[profile](Rel, Book, Pos, Const, N)`, the rows that hold it, since the column's average misses the skew a constant picks. A premise writing constants in two columns or more is censused as `picks[profile](R, K, N)`, the rows that hold them all, since the fewest of its columns misses their conjunction.
**The heap** is the one part that is not: a world with a rule that reads `bytes`, `peak_bytes` or `peak_rule` there is
written `peak_bytes[profile](heap, B)`, the most the `rofl` binary's counting allocator held during the evaluation,
`peak_bytes[profile](resident, B)` the most of the process that was resident (`getrusage`), `peak_bytes[profile](Part, B)` what each part held at the last check where the heap had grown by a sixteenth (the store's
`recs`, `args`, `tup_*`, `by_tup`, `idx`, `wit`; the names `h_*`; `heights`), `peak_bytes[profile](unaccounted, B)` the
rest of the heap then (partial solutions, a walk's own tables), `peak_rule[profile](R)` the rule firing at the peak where
one was, and `bytes[profile](Part, B)` the parts at the end; models/engine/memory.rofl reads them as `mem_peak`,
`mem_end` and `mem_peak_rule` beside its forecast. A part is what was asked of the allocator, a vector's whole capacity with it; a capacity never written is not resident,
which is why the heap is above the resident peak (reserving the witnesses' vectors whole beforehand moved the resident
peak by nothing). They vary with the allocator: no golden reads them.

**What a run held and took, by phase: `peak:` on stderr** of `rofl load` and the question verbs, where any of it passed 512 MB
or the run took ten seconds:

    peak: 621 MB resident, 464 MB heap in evaluate. By phase: open 1.3 s, 112 MB resident, 8 MB heap; evaluate 3.3 s, 621 MB resident, 464 MB heap; answer 0.2 s, 503 MB resident, 344 MB heap; keep goes on behind the answer in process 14078, its time and peak a line of runs.jsonl

The phases are `scan` (the scanners the world asked for; a scanner that held more than the engine ever did is named beside it,
`its scanner 672 MB`, for it is another process), `open` (the files or the kept world read, the rules planned), `evaluate`,
`keep` (the rows written to be asked again) and `answer`; one gone through more than once, as a world that asks for scans
does, adds its times and says its most. **Resident** is what the machine gave the process, **heap** what the engine asked of
its allocator: a vector's room never written is in the heap alone, a kept file read in place and memory freed and held for
the next use are resident alone, so neither is the other, and a limit of 2 GB is met by the resident one. Set `keep` against the
limit too: a world kept by itself is written by a process left behind the answer, whose end is a line of
`~/.cache/rofl/runs/runs.jsonl` (`kept`, `pid`, `seconds`, `peak_rss_mb`, `peak_heap_mb`). A run ended at the memory's edge
says its phases so far. An edit a live world takes is said so too, whatever it cost:
`the live world took ["f.rofl"] by delta in 3093 ms: open 0.0 s, ...; evaluate 3.1 s, 624 MB resident, 479 MB heap, in process 14177`.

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
judges the world's; its text is built only when the profile is asked: mesh, which evaluates the policy as a world of its own when a world loads, evaluates it again profiled, so a world that asks no profile pays nothing for it. A question meant for the world's rules alone joins `concludes(R, _)`, as examples/profile/chain.rofl does. The plan pack plans none of the kernel's rules (`pl_own(R) :- program[profile](R, safety)`): the engine obeys no plan there, and planning its 213 rules cost a small world twice its time. That is how the kernel's quadratic was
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
step `step[delta](takes_out|takes_in, N)` and `moved[delta](Step, Facts)`.
models/engine/delta-model.rofl holds the hypotheses, each a forecast from the shape of the rules and a verdict against
these facts: loaded beside the rules of the world and the file, with no corpus (it reads the reflection), it answers in
seconds `whole_held[delta](Head, R, Rel, N)` (an aggregate whose key a change of `Rel` does not name was fired whole,
as forecast), `returns_held[delta](Rel, Out, Back)` (a relation recursive with itself went and was derived again),
their `_off` (the forecast was false) and `_unforeseen` (the delta did what no hypothesis says).

**What a world holds, forecast from its rules.** Two packs read the reflection of the rules, in a world of
their own beside models/engine/profile.rofl, the rule files and a measured world's profile, and have no command yet:
`models/engine/sols.rofl` (`sols_bytes(now|flat, T)`, `sols_blocks(now|flat, T)`, `sols_widest(R, At, K, W, B)`: the
partial solutions a join makes and the widest level it holds, from the variables each premise is reached with in the
order the profile names, times `width_at`) and `models/engine/memory.rofl` (`memory(K, T)`: the witnesses, their nodes
and premises, from `conc` less `again` and the premise count; and the pattern indexes, from the columns each premise is
reached with, the relation's `rows` and the partial rows that asked through them, `idle_*` those asked by one at most).
The profile to read is a world's own, dumped with a rule that asks for it (`refine_profile(Rel, A) :-
asserted_by($fact(Rel, profile, A), _, _).` beside one that reads a relation of the book). At vscode 250 files the witnesses were forecast 13.63M against 13.56M stored, and the pattern indexes matched the
engine's on 555 of its 622, 95% of their bytes (f_the_memory_of_a_world_is_forecast_from_its_rules). The agent's skill for an engine change priced this way first and measured after is
.claude/skills/forecast-engine-change/SKILL.md.
**`hot:` on stderr** is the engine naming a rule that reads far more rows than
it concludes, while it runs (`engine/cost.rs`): the rule, the premise it is
reading and the binding. A rule is hot when it has read more rows than the world
holds facts as it stands and the most of any rule, and again at each doubling;
no number is set. It is a diagnostic for the
rule's author, not an error; docs/optimising-a-world.md is what to do about it.
`evaluate` returns the same as `hot`.
