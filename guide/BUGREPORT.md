# Reporting a bug

Something answered wrong, refused, crashed, ran out of memory or was slower
than it should be. The engine can say what it did while it ran: every layer
and round, the rules that read the most, the memory at each step. One command
collects that, with your own names left out, ready to attach to an issue.

## The report

Put `rofl bugreport` before the command as you ran it:

```sh
rofl bugreport ask 'q(X)' @js code.rofl > report.md
rofl bugreport nb notebook.rofl.md > report.md        # a notebook the same way
rofl bugreport explain @js code.rofl > report.md      # slow: the profile as well
```

It runs the command again, fresh (no kept world is read, none is written) and
with the engine's trace on, and writes a Markdown report: the version, the
machine (system, cores, memory), the command, the `ROFL_*` variables you set,
how it ended (the exit code, Ctrl-C, or killed by the system for memory), the
time, the peak memory, and everything the engine said on stderr. The answers
are counted, not included.

A run that takes too long: press Ctrl-C when you have waited enough. The
command stops, the report does not, and it holds what the engine said until
then, which is usually what shows where the time goes.

## What leaves your machine

Nothing you wrote. Every word and path in the report is checked against the
tree `rofl` came with (its `.rofl` and `.md` files: the engine's words, the
relations of `@js` and the other libraries, the paths of their files):

| in the run | in the report |
|---|---|
| a word the tree already says (`layer`, `reads`, `calls`, `may_be`) | kept |
| your relation, identifier, a word of your string | `name7` |
| the engine's id of a rule (a hash of its text) | `rule3` |
| your path | `path2` |
| a path to a library file of the tree | `<rofl>/domains/...` |
| a count, a size, a time | kept |
| a number of more than 12 digits (a hash, a value's code) | `number1` |

The same word becomes the same pseudonym everywhere in the report, so a rule
of your model still shows its shape: `name4(X, Z) :- name9(Y, X), name4(Y,
Z).`, with how many rows each premise read. The rules of the libraries are
shown as they are written, which is what the people fixing the engine need.

The head of a report of a small world of three relations:

```
- rofl 2.0.1 (release build), linux x86_64, 4 cores, 16 GB of memory
- command: `rofl ask name1(X, Y) path1`
- exit 0 after 0.1 s, 49 MB at most resident
- stdout: 2 lines, not included (the answers are the world's)
- hidden: 5 words, 43 rule ids, 1 paths, 1 numbers of more than 12 digits; kept: the other numbers, and the words and files of the tree rofl came with
```

and a line of its trace, a rule of that world and what it read:

```
1 reads, plan 2 from Some("name4[main]"): rule41 name1[main](?X,?Z)@now :- name4[main](?Y,?X)@now, name1[main](?Y,?Z)@now
```

A word of yours that the tree happens to use too (`user`, `count`) is kept:
it says nothing about you. **Read the report before you send it**; it is
plain text and short enough to skim.

The rule that decides is itself a small ROFL world,
`rust/rofl/src/bin/rofl/redact.rofl`, which the engine evaluates over the
words of the run.

## Sending it

Open an issue at
[github.com/Disentinel/rofl/issues](https://github.com/Disentinel/rofl/issues/new?template=bug.yml),
say what happened and what you expected, and paste or attach the report. If
you can share a small world that shows the same thing, attach that too: a
report shows where the engine spent itself, a world lets someone run it.

Every flag of the command and of `rofl bugreport` is in
[docs/cli.md](../docs/cli.md), *A bug report*.
