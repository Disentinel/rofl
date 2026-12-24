---
world: forms-notebook
books: main
default: main
model: js
code:
  - forms/forms.js
  - forms/tables.js
---

# Every form that hands a function on, and whether the model sees it run

> Each `ran_` function of forms/forms.js is handed on by one form of the
> language (a tag, a default, a setter, an iterator, `throw`, `reject`,
> `flat`, `__proto__`) and run where it arrives; those of forms/tables.js are
> kept in a table, in a list grown by hand or in a promise settled elsewhere.
> An `idle_` function stands beside one and is never run. `npm run test:nb`
> runs both files in V8 and holds the model to what ran there. Run it with
> `npm run nb -- examples/notebook/forms.rofl.md`.

```datalog
probe(F, Name) :- fn_name[code](F, Name), string is type_of(Name), W is str_seg(Name, "_", 0), kept_name(W).
kept_name("ran"). kept_name("idle").
seen_run(Name) :- probe(F, Name), runs_now[code](_, F).
seen_run(Name) :- probe(F, Name), calls_back[code](_, F, later).
unseen(Name) :- probe(_, Name), not seen_run(Name).

? seen_run(Name)
? unseen(Name)
```
