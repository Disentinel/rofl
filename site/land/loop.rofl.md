---
reads:
  - "@graph"
  - "@style"
---

# Reality, ontology, facts, logic

> What the letters of ROFL stand for, as a loop: each step is a mark, each
> arrow says what is done to get from one to the next, and the last arrow
> comes back to where the first began. The arrows are said in two
> languages, and `shown_in` picks the one drawn.

```datalog
step(reality, "Reality", "the system as it runs").
step(ontology, "Ontology", "the words you describe it in").
step(facts, "Facts", "what is so, said in those words").
step(logic, "Logic", "rules that conclude the rest").
then(reality, ontology). then(ontology, facts). then(facts, logic). then(logic, reality).
does(en, reality, "name what matters"). does(en, ontology, "scan the world"). does(en, facts, "derive what follows"). does(en, logic, "check against the world").
does(ru, reality, "Какие штуки важны?"). does(ru, ontology, "Что нам известно о них?"). does(ru, facts, "Что из этого следует?"). does(ru, logic, "Бьётся ли с реальностью?").
shown_in(en).

node(M) :- step(M, _, _).
labelled(M, S) :- step(M, S, _).
link(M, N) :- then(M, N).
link_tagged(M, N, S) :- then(M, N), does(L, M, S), shown_in(L).
placed(reality, 230, 0). placed(ontology, 460, 120). placed(facts, 230, 240). placed(logic, 0, 120).
looks_like(all, grafema).
open_end(M) :- step(M, _, _), not leaves(M).
leaves(M) :- then(M, _).
```

```rofl
never open_end(M)
draw graph
```
