---
reads:
  - "@lesson"
  - "@tour"
---

# How ROFL finds that line 4 changes cart

> ROFL's own method as a lesson: five lines of JavaScript become facts,
> rules join them round by round, and the engine stops when a round finds
> nothing new. The rounds are not typed here: the second cell computes
> them by the same kind of rules, a `min` lattice over the derivations, so
> the step at which each fact appears, every meter and the chain lit by
> `why` follow from the facts. The tour is the lesson's steps; two of them
> open the real files of the tree that do the same at scale.

## The code and its facts

```datalog
given(l1, new, cart, o1, "new(cart, o1)").
given(l2, assign, order, cart, "assign(order, cart)").
given(l3, assign, draft, order, "assign(draft, order)").
given(l4, write, draft, total, "write(draft, total)").
given(l5, assign, order, draft, "assign(order, draft)").
fact_text(cart, "points_to(cart, o1)"). fact_text(order, "points_to(order, o1)"). fact_text(draft, "points_to(draft, o1)").
fact_text(o1, "changes(o1)").
part_name(code, "shop.js"). part_name(scanner, "oxc scanner"). part_name(rules, "rules").
question("does line 4 change cart?").
rule_text(1, "points_to(X, O) :- new(X, O).").
rule_text(2, "points_to(Y, O) :- assign(Y, X), points_to(X, O).").
rule_text(3, "changes(O) :- write(X, _), points_to(X, O).").
```

## The rounds

> A fact is found in the round after the last of its premises. A fact found
> again later is not new, and is not joined again: that is why the cycle
> between line 3 and line 5 ends.

```datalog
lattice round(X, min R).
round(X, 1) :- given(_, new, X, _, _).
round(Y, R) :- given(_, assign, Y, X, _), round(X, R0), R is R0 + 1.
round(O, R) :- given(_, write, X, _, _), given(_, new, _, O, _), round(X, R0), R is R0 + 1.
fired(L, X, 1) :- given(L, new, X, _, _).
fired(L, Y, R) :- given(L, assign, Y, X, _), round(X, R0), R is R0 + 1.
fired(X, Y, R) :- given(_, assign, Y, X, _), round(X, R0), R is R0 + 1.
fired(L, O, R) :- given(L, write, X, _, _), given(_, new, _, O, _), round(X, R0), R is R0 + 1.
fired(X, O, R) :- given(_, write, X, _, _), given(_, new, _, O, _), round(X, R0), R is R0 + 1.
again(Y, R) :- fired(_, Y, R), round(Y, R1), R > R1.
lattice last_round(K, max R).
last_round(yes, R) :- round(_, R0), R is R0 + 1.
proof(O) :- given(_, write, _, _, _), given(_, new, _, O, _).
proof(P) :- proof(M), fired(P, M, R), round(M, R).
```

## The lesson

```datalog
step_of(R, S) :- round(_, R), S is R + 3.
step_of(R, S) :- last_round(yes, R), S is R + 3.
thing(code, file). thing(scanner, server). thing(rules, rules).
thing(L, fact) :- given(L, _, _, _, _).
thing(M, derived) :- round(M, _).
placed(code, 0, 8). placed(scanner, 5, 8). placed(rules, 14, -4).
placed(l1, 10, 0). placed(l2, 10, 4). placed(l3, 10, 8). placed(l4, 10, 12). placed(l5, 10, 16).
placed(cart, 17, 0). placed(order, 17, 4). placed(draft, 17, 8). placed(o1, 22, 13).
appears_at(L, 2) :- given(L, _, _, _, _).
appears_at(rules, 3).
appears_at(M, S) :- round(M, R), step_of(R, S).
link(code, scanner).
link(scanner, L) :- given(L, _, _, _, _).
link(P, M) :- fired(P, M, _).
link_appears_at(scanner, L, 2) :- given(L, _, _, _, _).
link_appears_at(P, M, S) :- fired(P, M, R), step_of(R, S).
flows(code, scanner, request) :- now(2).
flows(scanner, L, request) :- now(2), given(L, _, _, _, _).
flows(P, M, request) :- now(S), step_of(R, S), fired(P, M, R).
labelled(M, T) :- part_name(M, T).
labelled(L, T) :- given(L, _, _, _, T).
labelled(M, T) :- fact_text(M, T).
badge(code, Q) :- question(Q).
badge(rules, "3 rules") :- now(S), S >= 3, not fixed(S).
fixed(S) :- now(S), last_round(yes, R), step_of(R, F), S >= F.
badge(rules, "nothing new: fixpoint") :- now(S), fixed(S).
badge(Y, "found again, not new") :- now(S), step_of(R, S), again(Y, R).
badge(o1, "yes, through draft") :- now(S), round(o1, R), step_of(R, F), S >= F.
tagged(o1, answer) :- now(S), round(o1, R), step_of(R, F), S >= F.
tag_colour(answer, "#e5484d").
meter_from(given_n, 1, 0). meter_from(given_n, 2, N) :- N is count(L : given(L, _, _, _, _)).
meter_from(rule_n, 1, 0). meter_from(rule_n, 3, N) :- N is count(I : rule_text(I, _)).
meter_from(found_n, 1, 0). meter_from(new_n, 1, 0). meter_from(round_n, 1, 0).
meter_from(found_n, S, N) :- step_of(_, S), N is count(M : round(M, R), step_of(R, F), F <= S).
meter_from(new_n, S, N) :- step_of(R, S), N is count(M : round(M, R)).
meter_from(round_n, S, R) :- step_of(R, S).
name(given_n, "given facts"). name(rule_n, "rules"). name(found_n, "derived facts"). name(new_n, "new this round"). name(round_n, "round").
place_of(given_n, 1). place_of(rule_n, 2). place_of(round_n, 3). place_of(new_n, 4). place_of(found_n, 5).
labelled(K, S) :- name(K, S).
meter_order(K, I) :- place_of(K, I).
```

## The tour

```datalog
tour(rofl, "From code to an answer").
tour_step(rofl, 1, "The question", "Five lines of JavaScript. Line 4 writes draft.total. Does it change the object made on line 1, the one cart holds? A reader follows the names by eye; ROFL turns the code into facts and lets rules follow them.").
step_lights(rofl, 1, code).
step_note(rofl, 1, "shop.js", "1  let cart = {};\n2  let order = cart;\n3  let draft = order;\n4  draft.total = 0;\n5  order = draft;").
step_points(rofl, 1, "shop.js", code).
tour_step(rofl, 2, "Code becomes facts", "The scanner reads each line into a fact: what the line does, with nothing guessed. These five are the given facts; all that follows is derived from them. In the real JS model a declaration becomes assign(D, T, V) the same way.").
step_lights(rofl, 2, scanner). step_lights(rofl, 2, L) :- given(L, _, _, _, _).
step_code(rofl, 2, "domains/cs/software/code/lang/js/oxc-roles.rofl", "assign[value](D, T, V) :- oxc_k[ast_oxc](D, variable_declarator)", 1).
tour_step(rofl, 3, "Rules", "Three rules say how an object travels: a new object is where its variable points; an assignment makes the left side point where the right side points; a write through a variable changes what it points to. Rules are sentences over facts, not code that walks the program.").
step_lights(rofl, 3, rules).
step_note(rofl, 3, "the three rules", "points_to(X, O) :- new(X, O).\npoints_to(Y, O) :- assign(Y, X), points_to(X, O).\nchanges(O) :- write(X, _), points_to(X, O).").
step_points(rofl, 3, "the three rules", rules).
tour_step(rofl, 4, "Round 1", "The engine applies every rule to the facts it has. Only the first rule can fire: cart points to o1.").
tour_step(rofl, 5, "Round 2", "Only the fact that is new is joined again. points_to(cart, o1) meets assign(order, cart): order points to o1 too.").
tour_step(rofl, 6, "Round 3", "The new fact about order meets assign(draft, order): draft points to o1.").
tour_step(rofl, 7, "Round 4", "Two joins fire. The write through draft gives changes(o1): the answer. Line 5 sends draft back to order, but order already points to o1, so that fact is not new and goes no further.").
tour_step(rofl, 8, "Fixpoint", "Round 5 has nothing new to join, so the engine stops. That is the fixpoint: no rule can add a fact. The cycle between order and draft did not loop forever, because a fact is added once.").
tour_step(rofl, 9, "Why", "Ask why changes(o1) holds, and the answer is the chain that made it: lines 1 to 4 and the three facts between them. Line 5 is not in it: it fired, but it added nothing.").
step_lights(rofl, S, M) :- step_of(R, S), fired(_, M, R).
step_lights(rofl, S, P) :- step_of(R, S), fired(P, _, R).
step_lights(rofl, 8, rules).
step_lights(rofl, 9, M) :- proof(M).
step_note(rofl, 8, "the same at scale", "The engine does this over millions of facts: each round joins only what the round before found new (semi-naive), and the rounds end when one finds nothing.").
step_points(rofl, 8, "the same at scale", rules).
step_code(rofl, 3, "domains/cs/software/code/lang/js/rules/js-dataflow.rofl", "may_be[flow](E, node, E) :- value_expr", 2).
```

```rofl
? meter(K, V)
never M is not placed
draw lesson
```
