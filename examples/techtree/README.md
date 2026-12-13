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

    rofl ask 'weight(X, N)'           boot.rofl examples/techtree/*.rofl   # how many of the 12 modelled languages rest on X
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

## The person in Nebraska (`nebraska.rofl`, xkcd 2347)

One year of each piece's repository (`repo_stat`: commits, authors, how few authors wrote half of them, who pushed
them) and which piece each repository keeps. `nebraska(X, Who, W)`: most of the modelled languages rest on X, nobody can
swap X for another, and one person writes half of its commits or pushes all of them.

    rofl ask 'nebraska(X, Who, W)'    # tzdata, Paul Eggert (82% of 235 commits), all 12
    rofl ask 'thin(X, Who, W)'        # and musl (Rich Felker pushes every commit; glibc replaces it), Bash (Chet Ramey; only Shell rests on it)
    rofl whynot 'nebraska(musl, W, N)'
