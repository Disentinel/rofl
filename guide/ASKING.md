# Asking about your code from the command line

[WHAT.md](WHAT.md) asked its question in a notebook, in sentences. The same
question can be asked from a shell, by you or by an agent, with the `rofl`
command: one question in, one answer out, `--json` when a program is
reading. The facts are the same, so the answer is the same. What changes is
the language: the command line speaks Datalog, the notebook's sentences with
the words taken out. `rofl-nb vocab` lists both forms side by side, the
Datalog name in parentheses after each sentence:

<!-- BEGIN run examples/start: rofl-nb vocab throw | head -4 -->
```
$ rofl-nb vocab throw | head -4
controlflow: a call is an exit
  a function F always throws   (always_throws)
  a call C is a throwing call   (throwing_call)
  a function F throws at the top   (top_throw)
```
<!-- END run -->

`a function F may throw` is `may_throw(F)`. The shop of WHAT.md,
`guide/examples/first`, serves here too.

## A world file

The command line reads a world: a file of facts and rules. This one names the
code to scan and defines the question:

<!-- BEGIN file guide/examples/first/shop.rofl -->
```rofl
-- The shop, for the command line. The scanner reads checkout.js and every file it imports.
scanner(js, "rofl scan .").
scan_request(js, "checkout.js").
scan_request(js, F) :- depends[code](_, F).

-- an exported function that may throw at its caller
risky(N) :- fn_name[code](F, N), exported_fn[code](F), may_throw[code](F).
```
<!-- END file -->

It begins with where the facts come from. `scanner` names the
command that turns a JavaScript file into facts, `rofl scan`, run in this
directory. `scan_request` asks for `checkout.js`, and then for every file a
scanned file depends on, so `pay.js` is scanned because `checkout.js` imports
it, and a file nothing imports is never read. The last line is the rule from
WHAT.md in Datalog: `[code]` after a name says which *book* the facts are in,
the one the JavaScript model writes to.

## Ask

<!-- BEGIN run guide/examples/first: rofl ask 'risky(N)' @js shop.rofl -->
```
$ rofl ask 'risky(N)' @js shop.rofl
N = "charge"
N = "checkout"
```
<!-- END run -->

One row a line, the variable and its value. `@js` is the
JavaScript model, the rule files that say what `may_throw` means;
the `rofl` command finds them in its own package, so the line works from any
directory. The world is the model plus `shop.rofl`, and `shop.rofl` fetches
the code.

For a program, `--json` prints the same answer as one object a line:

<!-- BEGIN run guide/examples/first: rofl ask 'risky(N)' --json @js shop.rofl -->
```
$ rofl ask 'risky(N)' --json @js shop.rofl
{"keys":["risky[main](\"charge\")","risky[main](\"checkout\")"],"ok":true,"partial":false,"places":{},"rows":[["\"charge\""],["\"checkout\""]],"shrugs":[],"vars":["N"]}
```
<!-- END run -->

`partial` is `false`: every row that follows from the facts is there
(*A partial answer*, below, is the other case). `places` is empty because
the values are names, strings; when a value is a piece of the code, the
answer says where it is.

<!-- BEGIN run guide/examples/first: rofl ask 'may_throw[code](F)' @js shop.rofl -->
```
$ rofl ask 'may_throw[code](F)' @js shop.rofl
F: checkout.js:4  export function checkout(cart) {
F: pay.js:1  export function charge(card, amount) {
```
<!-- END run -->

The values are pieces of the code, which the model names by ids. An answer
says each by its place instead: the file, the line and the text of that line.
`--json` carries the ids in its rows, which a next question can name, and
`places`, from each id to its `file`, `line` and `text`.

## What the code does outside

The question asked first of a code model has relations of its own, in the
book `[effect]` (their full list is the head of
`domains/cs/software/code/js/rules/js-api-effects.rofl` in this package):

    rofl ask 'call_effect[effect](C, E)' @js code.rofl   # each call and what it does: disk_write, disk_read,
                                                         # proc_spawn, net_listen, net_connect, net_request, os_info, ...
    rofl ask 'effect_of[effect](F, E)' @js code.rofl     # each function, by its own calls and its callees'
    rofl ask 'direct_effect[effect](F, E)' @js code.rofl       # by a call written in it; the rest is transitive_effect
    rofl ask 'area_of[effect](F, A)' @js code.rofl       # the same by area: net, disk, os, time, random, io
    rofl ask 'api_unknown[effect](javascript, R, K, N)' @js code.rofl   # outside calls no row says yet

A relation is always named with its book, `call_effect[effect]`; a name
without one is the book `[main]` of your own files, and a book nobody writes
answers nothing.

## Why

<!-- BEGIN run guide/examples/first: rofl why 'risky("checkout")' @js shop.rofl | head -23 -->
```
$ rofl why 'risky("checkout")' @js shop.rofl | head -23
risky[main]("checkout")  <= re667b5bf @tick 0
  fn_name[code](n017f49dbfbe9e0a8_en4a19n90pa5f,"checkout")  <= rb448fa01 @tick 0
    fn_node[code](n017f49dbfbe9e0a8_en4a19n90pa5f) [lemma checkout.js:4]
    target[value](n017f49dbfbe9e0a8_en4a19n90pa5f,n017f49dbfbe9e0a8_5dtpbvqf99hq1) [lemma checkout.js:4]
    binds[value](n017f49dbfbe9e0a8_5dtpbvqf99hq1,"checkout") [lemma checkout.js:4]
  exported_fn[code](n017f49dbfbe9e0a8_en4a19n90pa5f)  <= rd74f8890 @tick 0
    fn_node[code](n017f49dbfbe9e0a8_en4a19n90pa5f) [lemma checkout.js:4]
    not nearest_v[flow](?0,n017f49dbfbe9e0a8_en4a19n90pa5f) [finite failure]
    declares_export[code](n017f49dbfbe9e0a8_en4a19n90pa5f)  <= r7ff59e95 @tick 0
      target[value](n017f49dbfbe9e0a8_en4a19n90pa5f,n017f49dbfbe9e0a8_5dtpbvqf99hq1) [lemma checkout.js:4]
      has[value](n017f49dbfbe9e0a8_root,n017f49dbfbe9e0a8_5dtpbvqf99hq1) [lemma checkout.js:1]
  may_throw[code](n017f49dbfbe9e0a8_en4a19n90pa5f)  <= r159c813a @tick 0
    may_throw[code](na31b9c7ff583580b_dhkic1pficov8)  <= r8e0a1ee0 @tick 0
      throws_outright[code](na31b9c7ff583580b_dhkic1pficov8)  <= rde74ed90 @tick 0
        exits[value](na31b9c7ff583580b_a2a7u8cieruj4,throw) [lemma pay.js:2]
        nearest_v[flow](na31b9c7ff583580b_dhkic1pficov8,na31b9c7ff583580b_a2a7u8cieruj4) [lemma pay.js:1]
        not caught_here[code](na31b9c7ff583580b_a2a7u8cieruj4) [finite failure]
          whynot caught_here[code](na31b9c7ff583580b_a2a7u8cieruj4):
            rule r6b59516e: caught_here[code](?N)@now :- try_walk[code](?_$0,?N)@now
              failed premise: try_walk[code](?_$0#0,na31b9c7ff583580b_a2a7u8cieruj4)
    sync_body[code](na31b9c7ff583580b_dhkic1pficov8) [lemma pay.js:1]
    runs_here[code](n017f49dbfbe9e0a8_llehla2jem5te,na31b9c7ff583580b_dhkic1pficov8)  <= r2e3ce597 @tick 0
      runs[code](n017f49dbfbe9e0a8_llehla2jem5te,na31b9c7ff583580b_dhkic1pficov8) [lemma checkout.js:6]
```
<!-- END run -->

The same proof as the notebook's, in the engine's own form. Each line is a
fact; `<= re667b5bf @tick 0` names the rule that derived it; the lines
indented under it are the facts that rule used; `[axiom]` is a fact that was
given, by the scanner or by a rule file, and nothing is under an axiom. A node of the code is its id,
not a name: `n017f49dbfbe9e0a8_en4a19n90pa5f` is the function `checkout`, and
the `fn_name` line right under it is what ties the two together. The whole
proof runs to some 150 lines. The notebook's sentence form, with
`[function checkout() at checkout.js:4]` where the id is, is the one to
read; the command line's is the one to parse.

## Why not

<!-- BEGIN run guide/examples/first: rofl whynot 'risky("safeCheckout")' @js shop.rofl -->
```
$ rofl whynot 'risky("safeCheckout")' @js shop.rofl
whynot risky[main]("safeCheckout"):
  rule re667b5bf: risky[main](?N)@now :- fn_name[code](?F,?N)@now, exported_fn[code](?F)@now, may_throw[code](?F)@now
    failed premise: may_throw[code](n017f49dbfbe9e0a8_0o34j1j12he7d)
      rule r159c813a: may_throw[code](?F)@now :- may_throw[code](?G)@now, sync_body[code](?G)@now, runs_here[code](?C,?G)@now, nearest_fn[code](?F,?C)@now, not caught_here[code](?C)@now
        failed premise: not caught_here[code](n017f49dbfbe9e0a8_fr031il3tivb6) -- blocked: caught_here[code](n017f49dbfbe9e0a8_fr031il3tivb6) holds
  (every failure: --all)
```
<!-- END run -->

The one rule that could conclude `risky("safeCheckout")` and the premise that
fails in it: `may_throw` of the node that is `safeCheckout`. One rule further
down is why that fails. A function may throw when it calls one that may
throw, unless the call is caught, and here it is: `not caught_here(C)` is
blocked because `caught_here(C)` holds, the call to `checkout` being inside a
`try`.

`whynot` follows every way a rule could have held and prints the one that
came nearest, the one with the fewest conditions left unmet. The last line,
`(every failure: --all)`, says there were others; `rofl whynot --all` prints
every one. `--depth N` and `--nodes N` bound how far the walk goes.

Over a project of many files, a `whynot` whose
question has a variable and holds is not walked. `rofl whynot 'risky(N)'`
then answers with a table: how many answers the project holds and in how
many files, the files that hold the most, each with its count, and the
first files that hold none. A file is named by the start of its nodes'
names, such as `n017f49dbfbe9e0a8`. `--in n017f49dbfbe9e0a8` walks the
question in that file alone, the same walk as above, and ends with how many
answers that file holds.

## What it could not see

The notebook prints a note about `./log.js` before anything else. On the
command line the gap is a relation like any other, and you ask for it:

<!-- BEGIN run guide/examples/first: rofl ask 'unresolved_relative[code](F,L,S)' @js shop.rofl -->
```
$ rofl ask 'unresolved_relative[code](F,L,S)' @js shop.rofl
F = "checkout.js", L = 2, S = "./log.js"
```
<!-- END run -->

A relative import that names no file of the code, with its file and line.
An agent that asks a question about code should ask this one too: an answer
over a world with an unresolved import holds only as far as the model sees.

An import is not the only place the model can lose the thread, and each of
the others is a relation of its own, asked the same way:

| relation | holds for |
|---|---|
| `unresolved_call[code](C, Shape)` | a call the model could not tie to the function it runs, with the shape of its callee |
| `may_call[code](A, F)` | function `A` makes a call `o[k]()` whose key the model could not trace, and `F` is one of the functions `o` holds, so the call may run it; this is kept apart from `calls`, which holds only what is certain |
| `merged_param[audit](F, I, N)` | parameter `I` of function `F` is handed `N` different functions across its callers, so what it calls is their union, not the one each caller passed |

Code under `if (require.main === module)` runs only when its file is started
as a script. By default the model reads every file as a library, so that code
counts as never run. A world that means otherwise says so in a fact:
`runs_as_script("bin/cli.js")` reads that one file as node runs it, and
`reads_the_file_as(script)` reads every file so.

## How the program runs

Code often asks where it runs: `process.env.NODE_ENV`, a platform, a flag
another module exports. The model does not know the answer, so it keeps both
branches of every such test. A world that knows says so in a fact of the book
`[assume]`. This server dumps its state outside production:

<!-- BEGIN file guide/examples/assume/server.js -->
```js
export function start(state) {
  if (process.env.NODE_ENV !== 'production') dump(state);
  return serve(state);
}

function dump(state) {
  console.log(JSON.stringify(state));
}

function serve(state) {
  return { ok: true, state };
}
```
<!-- END file -->

`server.rofl` scans it, as `shop.rofl` scans the shop. `dead_fn` holds for a
function nothing calls, and over the server alone there is none, since
`dump` may be called:

<!-- BEGIN run guide/examples/assume: rofl ask 'dead_fn[code](F)' @js server.rofl -->
```
$ rofl ask 'dead_fn[code](F)' @js server.rofl
(empty)
```
<!-- END run -->

A second file says the server runs in production:

<!-- BEGIN file guide/examples/assume/prod.rofl -->
```rofl
-- It runs in production.
assumed_env[assume]("NODE_ENV", "production").
```
<!-- END file -->

Asked over both files, the test is decided, the call in the branch it does
not take is never made, and `dump` is dead:

<!-- BEGIN run guide/examples/assume: rofl ask 'dead_fn[code](F)' @js server.rofl prod.rofl -->
```
$ rofl ask 'dead_fn[code](F)' @js server.rofl prod.rofl
F: server.js:6  function dump(state) {
```
<!-- END run -->

The kept world takes the second file by delta: the question pays for what
the fact moves, not for a new evaluation. `rofl excise` of the fact, over the same two files, lists what
changes without it.

A test is decided when it reads the value alone, with `!`, `&&` or `||`, or
compares it with `===` or `!==` to a literal. `assumed_env[assume](Name,
Value)` gives a variable of `process.env`, and
`assumed_export[assume](File, Name, Value)` the value a file exports under a
name, such as `assumed_export[assume]("src/platform.ts", "isWindows", false)`.
A value with no fact keeps both branches.

## The second question costs nothing

The first `rofl ask` over the shop scanned two files, evaluated the model and
answered in about a second. It also kept the world it built, under
`~/.cache/rofl/worlds`, named by its files and the engine. The second
question over the same files, this one or another, is answered from the kept
world without evaluating: 0.03 s on the same machine. Change the `<=` in
`pay.js` to `<` and ask again: the run scans that one file again, takes the
change by delta instead of starting over, and says so on stderr:

```
the kept world took 1 file by delta: pay.js (scanned again) (1 facts out, 4 overdeleted or derived again; opened and taken in 285 ms, kept again in 0 ms, 220396 bytes written over the world it was kept from)
```

Nothing to turn on. The cache holds at most `ROFL_CACHE_GB` gigabytes (50 by
default) and drops the least recently used world first. A world too large for
it is answered and not kept, said on stderr. A world that outgrows the
memory the process may use (its container's limit, or what the machine has
free) goes on over files on disk, slower, and stderr says how much it wrote
there. Only when the disk is full too does it stop, answer what it has as
partial (exit 5) and say so.

A question evaluates only the part of the model it needs: `rofl ask`, `why`
and `whynot` run the rules their question can reach and no others, and a later
question about something else grows the kept world by what that one needs.

A question asked again reads only the part of the kept world it walks, and an
edit writes to disk only what it moved. How long each step takes on a small
machine, and what fits its memory, is printed by `rofl --help`.

## A partial answer

A world has two limits: a budget of steps, 200 million by default, and the
room there is, the memory and then the disk. There is no limit on the number
of rows. A world that reaches either stops there and answers what it has, and
the answer says it may be short, on its first line and its last. Here the shop
is given a budget far too small for it:

<!-- BEGIN run+exit guide/examples/first: rofl ask 'risky(N)' --budget 1000 @js shop.rofl -->
```
$ rofl ask 'risky(N)' --budget 1000 @js shop.rofl
[partial answer: the rows below may be short of the whole answer]
(empty)
[partial: the step budget of 1000 steps was spent; --budget sets it, a larger one goes further]
$ echo $?
5
```
<!-- END run+exit -->

The world stopped before it found a row, so `(empty)` between the two lines is
not a no. The last line names the limit that was met and what moves it. When
the room ran out, it says how much the process could use and advises to ask
over fewer files; beside it, stderr names the largest directories of the world by the
facts they hold, the ones to leave out first. `--json` says
`"partial":true`, and the exit code is 5.

A question that takes longer than 15 seconds prints a `progress:` line on
stderr every 15 seconds: the time so far, the steps taken, how many of them in
the last 15 seconds, and the memory in use against what the process may use.
Steps that still rise mean a slow run, not a stuck one.

## Exit codes

| code | meaning |
|---|---|
| 0 | answered, whole |
| 1 | the call is wrong: a flag, a value, a file that cannot be read |
| 2 | a file is refused: it does not parse or does not load; or a `--kept` world is stale |
| 3 | the world is refused when evaluated: a declared structure does not hold, or a negation runs through a cycle |
| 4 | the question is refused: `why` of a literal with a variable in it, `excise` of a fact that is not given, a question outside the world's declared cone |
| 5 | answered, but from a world cut short by its step budget, the memory the process may use, a row wall set with `--space`, or a failed scan; the rows may be short |
| 70 | a defect in the engine itself |

A refusal wins over a partial answer: a run with a refused question exits 4
whatever else happened.

## Checks

Some mistakes no compiler reports: a promise that fails after its `try` is
over, a listener that is never taken off, a file that did not read and is
written over as if it were empty. One question names them:

    rofl scan src --out code.rofl
    rofl ask 'check[check](What, At, With)' @js_checks code.rofl

`What` is the kind of mistake, `At` the place to look, `With` the other end of
it. For Rust, scan with `@rust` at the end and ask `@rust_checks`. Read each row
before you believe it: on projects the rules had never seen, 21 of 69 were real
mistakes and 9 were wrong, the others true and harmless. What is most often
harmless is asked apart, `aside[check](What, At, With, Why)`. No row is no proof
that the code is right. Every kind, with how often it was right, is in
[docs/cli.md](../docs/cli.md), *Checks of code*.

## The rest

`rofl excise F` answers what changes without the given fact F: the rows that
go and the rows that come. `rofl load --ask L --why L --whynot L --excise F`
asks several questions in one evaluation, the answers in that order with a
blank line after each. `--kept F` keeps the world at a path of your own, under
a stricter rule: computed once, asked any number of times, refused rather than
recomputed once a file it was built from changes. Every flag, the JSON shapes,
`rofl serve` for a long-running process and `rofl render` for the sentence
form are in [docs/cli.md](../docs/cli.md).

Next: [QUICKSTART.md](QUICKSTART.md) for the notebook, and
[CONCEPTS.md](CONCEPTS.md) for the sentence form it speaks.
