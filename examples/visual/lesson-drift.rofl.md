---
reads:
  - "@lesson"
  - "@tour"
---

# How a decision drifts from the code, and who notices

> A lesson whose parts move by what they do. A person writes a decision, an
> agent changes the code, the team's map of the project still tells the old
> story, and rules over all three find the gap; the person, not the rules,
> says what it is. Each part is drawn as what it is (a person, an agent, a
> decision, a branch of commits, a board of notes, the rules) and does its
> act at its step: `writes` puts a pen to work over it, `reads` sweeps a
> beam over it, `checks` circles a lens, `thinks` raises dots, `alarms`
> shakes it. What travels a link is carried as its sign: an edit ✎, a
> commit ●, a finding !, an answer ✓ (domains/cs/hci/visual/lesson/lesson.rofl.md).

```datalog
part(author, person, 1, 4, 1). part(decision, doc, 6, -2, 1). part(agent, agent, 1, 11, 2).
part(code, branch, 7, 11, 2). part(map, board, 12, 3, 1). part(audit, rules, 13, 11, 4).
name(author, "author"). name(decision, "decision"). name(agent, "agent").
name(code, "code"). name(map, "the team's map"). name(audit, "rules").
call(author, decision, edit, 1). call(author, map, edit, 1). call(agent, code, commit, 2).
call(code, audit, commit, 4). call(map, audit, question, 4). call(decision, audit, question, 4).
call(audit, author, finding, 5). call(author, map, answer, 6).
act(author, writes, 1). act(agent, thinks, 2). act(agent, writes, 2). act(map, waits, 3).
act(audit, reads, 4). act(audit, checks, 4). act(decision, alarms, 5). act(author, thinks, 5). act(author, writes, 6).
seen(commits_after, 0, 1). seen(commits_after, 3, 2). seen(findings, 0, 1). seen(findings, 2, 5). seen(findings, 0, 6).
seen(open, 0, 1). seen(open, 2, 5). seen(open, 0, 6).
name(commits_after, "commits since the map"). name(findings, "findings"). name(open, "for the author").
order(commits_after, 1). order(findings, 2). order(open, 3).
```

```datalog
thing(M, B) :- part(M, B, _, _, _).
placed(M, X, Y) :- part(M, _, X, Y, _).
appears_at(M, S) :- part(M, _, _, _, S).
link(M, N) :- call(M, N, _, _).
link_appears_at(M, N, S) :- call(M, N, _, S).
flows(M, N, K) :- call(M, N, K, S), now(S).
does_at(M, A, S) :- act(M, A, S).
meter_from(K, S, V) :- seen(K, V, S).
meter_order(K, I) :- order(K, I).
labelled(K, S) :- name(K, S).
badge(code, "skills now add what you approve") :- now(S), S >= 2.
badge(map, "last saved before the change") :- now(S), S >= 3.
badge(decision, "skills never write the map") :- now(S), S < 5.
badge(decision, "drift?") :- now(5).
badge(decision, "superseded, said so") :- now(S), S >= 6.
tagged(decision, drift) :- now(5).
tag_colour(drift, "#e5484d").
link_says(audit, author, "the decision and the code disagree") :- now(5).

tour(drift, "A decision drifts").
tour_step(drift, 1, "Decide", "The author writes a decision down and puts it on the team's map: skills never write to the map.").
step_lights(drift, 1, author). step_lights(drift, 1, decision). step_lights(drift, 1, map).
tour_step(drift, 2, "Change", "An agent changes the code: the skills now add what the author approves. Three commits.").
step_lights(drift, 2, agent). step_lights(drift, 2, code).
tour_step(drift, 3, "Nobody looks", "The map still tells the old story. Nothing is wrong yet that anyone can see.").
step_lights(drift, 3, map).
tour_step(drift, 4, "Rules read all three", "Rules read the commits, the map and the decision, and look for a change under a stated intent.").
step_lights(drift, 4, audit). step_lights(drift, 4, code). step_lights(drift, 4, map). step_lights(drift, 4, decision).
tour_step(drift, 5, "A question, not a verdict", "The rules can say that the two disagree, and why; they cannot say which one is wrong.").
step_lights(drift, 5, audit). step_lights(drift, 5, decision). step_lights(drift, 5, author).
step_note(drift, 5, "the rules know", "the decision is linked to the code; the code changed after the map was saved").
step_points(drift, 5, "the rules know", audit).
tour_step(drift, 6, "The author answers", "The change was meant: the author marks the decision superseded on the map. The gap is closed by a person.").
step_lights(drift, 6, author). step_lights(drift, 6, map).

acted_nowhere(M) :- act(M, _, _), not thing(M, _).
```

```rofl
? doing(M, A)
never M is not placed
never acted_nowhere(M)
draw lesson
```
