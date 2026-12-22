# Writing a world as Markdown

ROFL 1.05: a world is a Markdown file of sentences, named `X.rofl.md`, and it
loads wherever a `.rofl` file loads. The extension is the distinction: a
`.rofl.md` is executable Markdown, a plain `.md` is a document and no world.
The JS model rendered under `domains/cs/software/code/js/docs/` is `.rofl.md` for the same reason. This page is the writer's side; `sentence-form.md` is
where the form was measured and `roadmap.md` is what 1.05 ships and defers.

## The whole of the form

- **A relation is a sentence with typed holes, declared once**, where its
  anchor is: `<a id="owns"></a>A team T owns a module M`. The typed holes
  (`a team T`, `a module M`) are the arguments, in order. Once declared, the
  sentence is used with the holes filled: `T owns M`, `` `platform` owns `auth` ``.
- **A rule is `HEAD if CONDITION, CONDITION, unless CONDITION.`** Several
  bodies are a numbered list under `either:`, each item starting with `if`
  or `unless`. That is the only nesting there is.
- **Data is a list of ground sentences** under any paragraph that ends in a
  colon, or a `` `rel` lists: `` line followed by a Markdown table. A
  relation that only ever holds data is declared under `Declared as facts:`.
- **A term** is a variable (`T`), an atom in backticks (`` `platform` ``), a
  string in quotes, a number, `something` or `some team` for a hole that does
  not matter, and `it` for the subject of the sentence before.
- **Prose is a quote block** (`>`). A paragraph that ends in a full stop is a
  sentence of the language, so an essay goes in quotes. Headings are free.
- **A line that ends in a full stop ends its sentence** when the next line
  starts one (a capital or a backtick), so rules one to a line need no blank
  line between them. A sentence wrapped over lines breaks anywhere else.
- **A book is a block**: `In the audit:` opens the rules that write there.
- **Say a sentence the same way everywhere.** The head declares `guards the
  variable V`; a body that says `guards V` is a different sentence and is
  reported. A variable named `A` is written typed (`an arity A`), because a
  bare `A` at the start of a sentence is an article.

## A world, whole

`examples/review.rofl.md`, which the goldens load like any world:

```markdown
---
world: review
books: main
default: main
---

# review

> Who has to approve a change before it merges: every team that owns a
> module the change touches, unless someone on that team wrote it or has
> approved it.

## What the repository knows

Declared as facts:

- <a id="owns"></a>A team T owns a module M
- <a id="member"></a>A person P is on a team T
- <a id="touches"></a>A change C touches a module M
- <a id="author"></a>A change C is written by a person P
- <a id="approved"></a>A change C is approved by a person P

The repository today:

- `platform` owns `auth`.
- `platform` owns `storage`.
- `payments` owns `billing`.
- `ana` is on `platform`.
- `ben` is on `payments`.
- `c1` touches `billing`.
- `c1` touches `auth`.
- `c1` is written by `ana`.
- `c1` is approved by `ben`.
- `c2` touches `storage`.
- `c2` is written by `ben`.

## The rules

<a id="needs"></a>A change C needs a team T if C touches a module M and T owns M.

<a id="covered"></a>A change C is covered for a team T either:

1. if C is approved by a person P and P is on T;
2. if C is written by a person P and P is on T.

<a id="blocked"></a>A change C is blocked by a team T if C needs T, unless C is covered for T.

<a id="mergeable"></a>A change C is mergeable if C is written by some person, unless C is blocked by some team.
```

What the reader makes of it, one rule per sentence:

    needs(C, T) :- touches(C, M), owns(T, M).
    covered(C, T) :- approved(C, P), member(P, T).
    covered(C, T) :- author(C, P), member(P, T).
    blocked(C, T) :- needs(C, T), not covered(C, T).
    mergeable(C) :- author(C, _), not blocked(C, _).

## Showing it

    npm run view -- examples/review.rofl.md

writes `examples/view.html`, one page with the sentences colored and every
link live; a directory gives one tab per `.rofl.md` in it. The page parses the
file with the reader's own Markdown parser, so what it shows as a list or a
table is what the reader reads as one.

## Trying it on code

`npm run playground` builds a page where the cells of a notebook are written in
this form and run over a JavaScript file with the JS model. A head no sentence
reads yet gets its anchor from its own words, so a cell needs none:

    A call C is unawaited if C resolves to a function F and the attribute `async` of F is `true`, unless some await awaits C.

    never C is unawaited

## Asking it

    npm run repl -- examples/review.rofl.md

A question is a sentence of the document with a variable where the answer
goes; `why` and `whynot` take a ground one.

    rofl> ? C is blocked by T
    `c2` is blocked by `platform`  [C = c2, T = platform]
    rofl> ? `c1` needs T
    `c1` needs `payments`  [T = payments]
    `c1` needs `platform`  [T = platform]
    rofl> why `c2` is blocked by `platform`
    `c2` is blocked by `platform`  <= r754007c9 @tick 0
      `c2` needs `platform`  <= r25f18f99 @tick 0
        `c2` touches `storage` [axiom]
        `platform` owns `storage` [axiom]
      not `c2` is covered for `platform` [finite failure]
        whynot `c2` is covered for `platform`:
          rule rb96244a3: ?C is covered for ?T @now :- ?C is approved by ?P @now, ?P is on ?T @now
            failed premise: `c2` is approved by ?P#0
          rule r4c36db17: ?C is covered for ?T @now :- ?C is written by ?P @now, ?P is on ?T @now
            failed premise: `ben` is on `platform`
    rofl> whynot `c2` is mergeable
    whynot `c2` is mergeable:
      rule rb0580d29: ?C is mergeable @now :- ?C is written by something @now, not ?C is blocked by something @now
        failed premise: not `c2` is blocked by ?_$1#0 -- blocked: `c2` is blocked by `platform` holds

A question no sentence of the document reads is refused by name:
`error: no sentence in the vocabulary reads: C is owned by T`. The
positional form still works everywhere: `? blocked(C, T)`.

**Sentences for what a notebook reads.** A plain `.rofl` world a notebook
`reads:` brings relations with no sentence. A `Reads:` list gives them one,
an anchored sentence per relation, the anchor its name; cells then ask in it
and answers print in it (`examples/notebook/spat.rofl.md`):

    Reads:

    - from spat:
      - <a id="uncovered"></a>A child Ch is alone on a day D at a minute S

In a notebook (`npm run nb`), `why` and `whynot` print without the engine's
bookkeeping (`--json` keeps it as `whyRaw`), and `excise F` in a cell takes
the fact F out of the world every line was asked over and lists the lines
whose answers move, before and after, leaving their own answers as they are.

A `whynot` over more than one code file is a table of the files: a row a
file, how many answers it holds, and where each rule stopped in it, files that
stopped alike in one row; `--all` (and in VS Code, opening a row) prints a
row's demonstration. The walk is parted by file at the first premise whose
candidates name one, so every file is read and not only the first few
(`f_whynot_by_file_parts_the_walk_where_a_candidate_first_names_a_file`).

A `why` of a value (`side_effect_value(S, F, V)`, `E may be the literal V`,
any answer whose last argument a premise relates to something) prints first
the steps the value took, origin first, one line each: the file and line, the
code, and what the step is (the literal, reads `x`, the parameter `p`,
argument 0 of `f()`, exported, imported from a file); a line whose file is
not the one above it begins `across files:`. A step through a relation
by which a value crosses a function or a file (js-surface.rofl: `handed_lit`, `ret_own`, `export_lit` and the rest; `HOP` in playground/chain.ts) is written as the hop it stands for. Under the steps is the
proof, with node ids written as the code and its place, and the premises that
hold because nothing says otherwise (`not ... (nothing says so)`) counted on
one line per step, `+ N side conditions hold`, and a last line says
`(the whole proof: --all)`. `--all` prints every answer of a line (by default
the first 12) and every proof whole, line for line as before, without the
steps; `--json` has the three:
`chain`, `brief` and `why` (playground/chain.ts reads the engine's text, so
both engines give one chain). A `why` of no value prints its proof whole.

    examples/vscode/side-effects.rofl.md:52: why side_effect_value(nd100d8f9c1968a85_vrukhc1b4n1, fs_mutation, "/tmp/settings.json")
      the value's steps, from where it is written:
        mini/node/main.ts:14  "/tmp/settings.json"  the literal
        mini/node/main.ts:14  writeAtomic()         argument 0 of function writeAtomic() at mini/node/pfs.ts:4
        mini/node/pfs.ts:5    path                  across files: the parameter path
        mini/node/pfs.ts:5    fs.writeFileSync()    argument 0 at the answer
      the proof:
      side_effect_value([fs.writeFileSync() at mini/node/pfs.ts:5],fs_mutation,"/tmp/settings.json"), because
      ...
A cell whose rule concludes one of the model's own sentences must say
`extends <relation>`. `code:` and `reads:` paths are relative to the
notebook, absolute, or from `~`. A code file the scanner could not parse is
a row of `ast_parse_error[code](File, Message)`, which has no sentence: ask
`? ast_parse_error[code](F, M)`.

## What the reader reports

Loading a `.md` world prints, on stderr, everything it could not read,
because a sentence that vanishes silently is the one failure a writer
cannot debug:

    examples/x.rofl.md: not everything was read
      unparsed (3)
      FACT `a` is near `b`
      T is huge
      TABLE x | y
      dropped: A team T is big: a condition was not read

- **unparsed**: a sentence no declared sentence matches. `T is huge` is not
  `T = huge`: a bare word is not a term.
- **FACT**, **LIST**, **TABLE**: a list item or a table nothing above it
  claimed.
- **dropped**: a rule with a condition that was not read is not loaded at
  all, so the world never answers more than its sentences say.
- **used with nowhere to link**: a sentence used as a condition that is
  neither declared in the file nor listed under `Reads:`.
- **alternatives not starting with if or unless**, and **ambiguities**: a
  sentence that matches two declared sentences at once.

`npm run read -- X.md --out X.rofl` prints the same report in full and
writes the rules, so the desugared world can be read beside the sentences.

## Where it stops today

- Vocabulary is per file: a file declares every sentence it uses, or lists
  what it reads from another under `Reads:`. The JS model's vocabulary comes
  in only with a file rendered from it (`domains/cs/software/code/js/docs/`); `--vocab FILE` adds one.
- A string with a space in it, and a term built by a destructor, work in
  rules but not in a question at the REPL.
- Tables are Markdown tables; the map form the design asks for is an open
  decision (`sentence-form.md`).
