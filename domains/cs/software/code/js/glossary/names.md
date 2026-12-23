# Names and definitions

- `fn_label[flow](F, Name)`: function or method F is named Name (a method by its key; an arrow by the binding that
  holds it). F is placed at its declaration line.
- `fn_name[code](F, Name)`: the same, only for a function with a name of its own.
- `at[tree](N, File, Line)`: where any node is.
- A file's top level is `program[tree](P, File)`.

A name half remembered (`getNonDeltedElements`):

    like(F, Name) :- fn_label[flow](F, Name), N is str_segs(Name, "NonDel"), N > 1.

8 rows on excalidraw, among them `getNonDeletedElements` three times (element/src/sceneElements.ts:59, Scene.ts:54,
the method Scene.ts:163). The answer gives the place; read the body there when the signature matters.

- `near_name[code](Q, Name, D)`: Q misspelt, asked as `rofl ask 'near_name[code]("handelRequest", Name, D)'`: the
  function, class or type names that share most pairs of letters with it, each at its definition; none where Q is
  itself a name. A question by a name that finds nothing says these under `(empty)`.
