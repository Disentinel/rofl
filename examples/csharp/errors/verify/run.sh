#!/bin/sh
# .NET runs every case of the fixture in a process of its own, its handlers instrumented (instrument.py), and writes
# what it saw to ../expected.rofl, beside what is read off the code (swallowed). Needs a .NET 10 SDK.
set -e
cd "$(dirname "$0")"
rm -rf /tmp/cs-errors-src && python3 instrument.py ../src /tmp/cs-errors-src
dotnet build -c Release -o /tmp/cs-errors-bin -p:SrcDir=/tmp/cs-errors-src App.csproj > /tmp/cs-errors-build.log
export ERR_OUT=/tmp/cs-errors.out
rm -f $ERR_OUT
for c in $(dotnet /tmp/cs-errors-bin/App.dll); do dotnet /tmp/cs-errors-bin/App.dll $c > /dev/null 2>&1 || true; done
cat > ../expected.rofl <<'HEAD'
-- expected.rofl — WHAT FAILS IN src/ AND WHERE IT IS CAUGHT, WRITTEN BY verify/run.sh before the rules of
-- domains/cs/software/code/csharp/errors.rofl. Every public static method of App with no parameter is a case, and
-- Tool's Main (run with no argument) is the case "main". .NET ran each in a process of its own:
--   escaped(Case, Class)     the exception that left the case is of Class (its class and each base, to Exception)
--   rethrown(Case, How)      it left from a handler of the case: the exception the handler took, its trace kept by
--                            `throw;` (same) or started again by `throw e;` (reset), a new one with it inside (wrapped),
--                            a new one that drops it (hidden)
--   handled(File, Line)      the `catch` at Line of File took an exception: its body ran
--   unhandled(Case, Way)     an exception ended the process from a thread the case started (thread), from an `async
--                            void` method it called (async_void), from Main (main)
--   lost(Case)               a task the case started failed and nobody looked: .NET said it unobserved
-- Read off the code, not the run:
--   swallowed(Case)          a handler of the case does nothing (an empty body, a comment alone)
edb(ran). edb(escaped). edb(rethrown). edb(handled). edb(unhandled). edb(lost). edb(swallowed).
swallowed("OkSwallowed"). swallowed("OkIgnored").
HEAD
sort -u $ERR_OUT >> ../expected.rofl
rm -rf obj bin
