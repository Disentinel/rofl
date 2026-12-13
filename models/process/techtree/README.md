# TECH TREE — what stands on what

PHP and Bash come down to C. So does the JVM (HotSpot is C++, its native libraries are C), the .NET runtime (its
`System.Native` shim is C), CPython, Rust's std (through `libc`) and Node. This world says it as facts with their
sources and lets a question walk it.

Seven relations, each a row with the year it started and ended (`techtree.rofl`):

| relation | example |
|---|---|
| `implements(I, L, Role)` | HotSpot is Java's vm |
| `written_in(I, L, From, To, Src)` | Go's toolchain in C 2009–2015, in Go since (go.dev/doc/go1.5) |
| `compiles_to(I, F, Src)` | kotlinc emits JVM bytecode, JavaScript and machine code |
| `runs_on(F, I, Src)` | JVM bytecode runs on HotSpot |
| `links_with(I, J, From, To, Src)` | the JDK's classes call its native libs, which call libc |
| `provides(I, X)` | musl and glibc each provide libc |
| `calls_into(I, X, Src)` | Go's runtime makes Linux system calls itself, without a libc |

Rows the sources do not settle say so in `unsure/3` (the pre-1.0 javac in C, the year kotlinc began to be Kotlin).

## The questions (`stands.rofl`)

    rofl ask 'weight(X, N)'           boot.rofl models/process/techtree/*.rofl   # how many of the 12 modelled languages rest on X
    rofl ask 'not_on_c(L)'            ...   # Go: the only one that reaches C only through the kernel
    rofl ask 'bootstrap(I, L, P, Y)'  ...   # javac C->Java 1995, rustc OCaml->Rust 2011, GCC's C++ C->C++ 2013,
                                            # Go C->Go 2015, csc C++->C# 2015, kotlinc Java->Kotlin ~2013
    rofl ask 'moved(I, F, T, Y)'      ...   # and tsc TypeScript->Go 2026 (TypeScript 7)
    rofl ask 'written_at(kotlinc, L, 2014)' ...

## What it says to ROFL's standard-library models

Each model of `domains/cs/software/code/` stops somewhere and says the rest by hand: @php at libc (137 seeds), @cpp at
libc, @csharp at the `System.Native` shim, @java at the JDK's native methods. Walking down from that place,
`could_stand_on(M, M2, Z)` finds the nearest piece another model already derives:

- @php, @cpp, @rust_std, @csharp, @java, @python and @js could read their libc calls from @c (musl), as @shell does;
- @html could stand on @js (Blink calls V8);
- @c and @go stop at the same edge, the Linux system calls, with nothing modelled below: one table of it could serve
  both (`shares_edge`).

## The person in Nebraska (`nebraska.rofl`, xkcd 2347), and how its facts come

The program says what it is missing and @repo's scanner (domains/cs/software/repo) brings only that:

    python3 domains/cs/software/repo/scanner/git_scan.py --out models/process/techtree/scanned.rofl \
      boot.rofl models/process/techtree/{techtree,stands,repos,nebraska,replace}.rofl domains/cs/software/repo/scan.rofl

1. `want_scan(paths, R, U)`: the tree of every piece that runs a language; a C library a runtime carries or wraps is
   found by the names `repos.rofl` gives it (`lib_token`); a path holding more than one source file named as in the
   library's own tree (`scan_twin`, `path_shares`) is a copy (`embeds(I, X)`), else a wrapper of the system's library
   (`wraps(I, X)`); both are new edges of the tree;
2. `want_scan(history, R, U)`: one year of every repository some modelled language now rests on, the libraries just
   found among them; the scanner runs until `scan_intent` is empty (three rounds);
3. `gap(X, Why)`: what no scanner gives (a library no repository is written for, pushers a web merge hides) and
   `own_implementation`, a name a tree uses for its own code (Go's compress/zlib), read once by hand.

    rofl ask 'nebraska(X, Who, W)'      # none: tzdata (Paul Eggert, all 12 languages) has a second keeper and RFC 6557
    rofl ask 'alone(X, Who, W)'         # one person, no second keeper, no succession, no money said: libffi 4 languages, readline 3
    rofl ask 'person_runtimes(Who, N)'  # Mark Adler (zlib) under 4 runtimes, a copy in 2 (person_copies: the JDK, Node)
    rofl ask 'wraps(I, X)'              # CPython's and PHP's zlib wrap the system's: the distribution picks it (Fedora: zlib-ng)
    rofl ask 'gap(X, Why)'

## Who could stand in (`replace.rofl`): a library as a set of effects

A C library is the functions it offers, each with what a call of it can do outside the program: `want_scan(api, R,
U)` checks the library out and domains/cs/software/code/c/scanner/clib.ts reads it (declared in a header, not static,
not hidden) and follows each function down to the C library over @c (`lib_api`, `lib_eff`). `rival(X, Y, Src)` is a
hypothesis written by hand; Y stands in for X where it offers every function X offers with at least X's effects: more is
allowed, less (behaviour lost) is not. `want_scan(tags, R, U)` counts the releases of the year.

    rofl ask 'cover(Y, X, K, M)'        # zlib-ng (ZLIB_COMPAT) 87 of zlib's 87; libedit 56 of readline's 333, editline 10
    rofl ask 'loses(editline, readline, F, E)'   # what readline does that editline does not (~/.inputrc, $INPUTRC)
    rofl ask 'blast(X, Who, W, Rt, Rel, Repl)'   # per piece one person keeps: languages, runtimes, releases, stand-in

