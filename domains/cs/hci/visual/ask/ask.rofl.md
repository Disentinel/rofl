---
world: view-ask
---

# Ask

> A question a person asks of a picture is a fact, as a pick is: the page
> brings back `asked(Q, M)` for the question Q about the mark M it was
> asked at (a place, a region, or `all` for the whole picture) and its
> text. Nothing here guesses what it means from its words: what it asks is
> for the one who answers to understand.
>
> A notebook says in rules which questions its own facts answer
> (`answered_here`); any other `needs_agent`, and the page hands it to an
> agent (Claude in an artifact, your own agent through the `ask` hook of
> `mount`) with what the page is, the talk so far and tools to read the
> notebook's facts (`query`, `why`) and whatever else the host offers (the
> atlas: every file of the tree). The agent answers in words first, as a
> colleague would to someone who may not yet know what they are looking
> at; it adds a diagram where a picture of the idea helps, drawn as a
> notebook of its own in the words of `@graph` and `@tour`, its steps
> walked like slides; and a tour named Q over the notebook's own marks
> only where the answer is about them. The notebook's `never` checks hold
> that tour as they hold one written by hand, and the diagram's own checks
> hold the diagram: what fails is sent back once with what failed, and
> what still fails is left out, not the answer.

Declared as facts:

- <a id="asked"></a>A question Q is asked about M
- <a id="asked_text"></a>The question Q reads S
- <a id="answered_here"></a>The question Q is answered by the notebook
- <a id="needs_agent"></a>The question Q needs an agent

```datalog
needs_agent(Q) :- asked(Q, _), not answered_here(Q).
```
