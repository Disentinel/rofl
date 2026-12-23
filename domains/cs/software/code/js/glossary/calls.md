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

The callers of what a call of f leads to, upwards (all the call chains above f):

    up(C) :- callers[code]("insertElementsAtIndex", C, _).
    up(C2) :- up(C), nearest_fn[code](F, C), runs_now[code](C2, F).

Impact of a change of f: the files of `uses[code]("arrayToMap", S, _)`, its calls and where it is handed on.
