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
