# Calls

- `callers[code](Name, Site, Caller)`: every call of a function named Name, the call and the function it stands in
  (a file's program at its top level). A free function and a method of that name alike; `"StorageDriver.delete"`
  only the calls that may run the delete of that type or a class below it (`owner_call[typed](Site, "T.f")`).
- `uses[code](Name, Site, User)`: the calls of Name, and every place a function named Name is written as a value and
  not called: handed to a call (`retry(f)`), put in an object (`{ getUrl }`, `export default { f }`), a default
  (`o.x ?? f`). Ask it for impact and dead code: a function passed on is used.
- `callees[code](Name, Site, Callee)`: every call written in a function named Name, its callbacks too.
- `runs_now[code](Site, F)`: the call Site runs function F (resolved: a method through the receiver's type, a value
  through the flow). `resolves[code](Site, F)` is the same before callbacks are counted.
- `nearest_fn[code](F, Site)`: the function a node stands in; `inside[tree](Outer, Inner)` at any depth.
- `calls[code](A, B)`: the whole call graph, function to function.

Only functions of the program are callees: a call of `fetch` or `setTimeout` is in [outside.md](outside.md).

All the call chains above f, up to the functions nothing calls, are one question, `callers_all[code](Name, Fn, How, Site, Caller)`:
at Site, in Caller, Fn (f itself or a function that leads to f) is run (`How` = runs), handed on to be run later
(`setTimeout(Fn)`, `p.then(Fn)`: later) or to code that runs it (hands_over); `one_of_many` is a call of whatever was handed, not climbed. Name may be the place of one function, `at("src/a.ts", 12)`. In a rule, the files above f:

    above_in(File) :- callers_all[code]("insertElementsAtIndex", _, _, C, _), at[tree](C, File, _).

Impact of a change of f: the files of `uses[code]("arrayToMap", S, _)`, its calls and where it is handed on.
