# @js for an agent: the words, by topic

Read only the chunk a question needs. Each names the relations to ask or to write a rule over, what a row means, and
one rule checked on excalidraw's packages (549 files). Every node in an answer is printed at `File:Line` with its line.

| chunk | for a question like |
|---|---|
| [names.md](names.md) | where is f defined; a name half remembered or misspelt |
| [search.md](search.md) | where is X done, when the name is not known ("where is a string hashed") |
| [calls.md](calls.md) | who calls f, what f calls, what a change of f touches |
| [outside.md](outside.md) | every `fetch`, `setTimeout`, `localStorage` call: a global or a library API |
| [values.md](values.md) | the arguments of a call, the fields of an object passed, a literal's value |
| [writes.md](writes.md) | where a field is set to a value |
| [modules.md](modules.md) | what a file exports, who imports it, exports nobody uses |
| [errors.md](errors.md) | what throws, where it is caught, what escapes |
| [effects.md](effects.md) | what a function does outside the program, itself or through its calls |

**A question the model has no relation for is a rule of yours.** Write it in a file of your own, named apart from the
model's relations, and ask it with the world: `rofl ask 'q(X)' @js code.rofl mine.rofl`. A join is a rule too (`ask`
takes one literal). The first ask with a new or edited rule file takes it by delta (about 25 s on 549 files); asks
after that about 0.1 s, so put the rules of several questions in one file. Check a surprising row with
`rofl why 'q(x)' @js code.rofl mine.rofl` before you rely on it.

Strings: `N is str_segs(S, "part"), N > 1` holds when S contains `part`; `P is str_sub(S, 0, 3)` is a prefix;
`str_len`, `str_pre(S, Sep)`, `str_seg(S, Sep, I)`, `concat(A, B)` (docs/language.md).
