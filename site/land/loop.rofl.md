---
reads:
  - "@graph"
  - "@style"
---

# Reality, ontology, facts, logic

> What the letters of ROFL stand for, as a loop: each step is a mark, each
> arrow says what is done to get from one to the next, and the last arrow
> comes back to where the first began.

```datalog
step(reality, "Reality", "the system as it runs").
step(ontology, "Ontology", "the words you describe it in").
step(facts, "Facts", "what is so, said in those words").
step(logic, "Logic", "rules that conclude the rest").
then(reality, ontology, "name what matters").
then(ontology, facts, "scan the world").
then(facts, logic, "derive what follows").
then(logic, reality, "check against the world").

node(M) :- step(M, _, _).
labelled(M, S) :- step(M, S, _).
link(M, N) :- then(M, N, _).
link_tagged(M, N, S) :- then(M, N, S).
placed(reality, 230, 0). placed(ontology, 460, 120). placed(facts, 230, 240). placed(logic, 0, 120).
looks_like(all, grafema).
open_end(M) :- step(M, _, _), not leaves(M).
leaves(M) :- then(M, _, _).
```

```rofl
never open_end(M)
draw graph
```
