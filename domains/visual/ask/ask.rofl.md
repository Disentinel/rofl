---
world: view-ask
---

# Ask

> A question a person asks of a picture is a fact, as a pick is: the page
> brings back `asked(Q, M)` for the question Q about the mark M it was
> asked at (a place, a region, or `all` for the whole picture), its text,
> and its words one by one, in lower case and quoted (`asked_word`), as a scanner
> brings the words of a file.
>
> Its intent follows from its words by rules: a word that cues an intent
> (`intent_cue`) gives the question that intent, and a question no word
> cues is taken to ask how the thing works. A notebook says in rules which
> questions its own facts answer (`answered_here`), usually by a tour made
> of its facts; a question it does not answer `needs_agent`, and the page
> hands it, with its intent and the facts around its mark, to an agent
> (Claude in an artifact, your own agent through the `ask` hook of
> `mount`). The agent answers in words first, as a colleague would to
> someone who may not yet know what they are looking at; it adds a
> diagram where a picture of the idea helps, drawn as a notebook of its
> own in the words of `@graph` and `@tour`, its steps walked like slides;
> and a tour named Q over the notebook's own marks only where the answer
> is about them. The notebook's `never` checks hold that tour as they hold
> one written by hand, and the diagram's own checks hold the diagram: what
> fails is sent back once with what failed, and what still fails is left
> out, not the answer.

Declared as facts:

- <a id="asked"></a>A question Q is asked about M
- <a id="asked_text"></a>The question Q reads S
- <a id="asked_word"></a>The question Q has the word W
- <a id="intent_cue"></a>The word W cues the intent K
- <a id="intent_named"></a>The intent K is named S
- <a id="ask_intent"></a>The question Q has the intent K
- <a id="answered_here"></a>The question Q is answered by the notebook
- <a id="needs_agent"></a>The question Q needs an agent

> Intents shipped: `how` (how it works, the default), `breaks` (what a
> change of it touches), `users` (what uses it), `needs` (what it uses),
> `why` (why it is so), `start` (where to begin), `orient` (what this is at all: "what am I looking at"). The cues are English and
> Russian; a notebook adds its own.

```datalog
intent_named(how, "how it works"). intent_named(breaks, "what a change touches"). intent_named(users, "what uses it").
intent_named(needs, "what it uses"). intent_named(why, "why it is so"). intent_named(start, "where to begin").
intent_named(orient, "what this is at all, and why it matters").
intent_cue("how", how). intent_cue("works", how). intent_cue("explain", how). intent_cue("как", how). intent_cue("устроено", how). intent_cue("устроен", how). intent_cue("работает", how). intent_cue("объясни", how).
intent_cue("break", breaks). intent_cue("breaks", breaks). intent_cue("change", breaks). intent_cue("impact", breaks). intent_cue("affect", breaks). intent_cue("сломается", breaks). intent_cue("сломает", breaks). intent_cue("сломать", breaks). intent_cue("поменяю", breaks). intent_cue("изменю", breaks). intent_cue("изменить", breaks). intent_cue("затронет", breaks). intent_cue("заденет", breaks).
intent_cue("who", users). intent_cue("uses", users). intent_cue("callers", users). intent_cue("imports", users). intent_cue("кто", users). intent_cue("использует", users). intent_cue("вызывает", users). intent_cue("зависит", users).
intent_cue("depends", needs). intent_cue("needs", needs). intent_cue("dependencies", needs). intent_cue("зависимости", needs). intent_cue("нужно", needs).
intent_cue("why", why). intent_cue("почему", why). intent_cue("зачем", why).
intent_cue("looking", orient). intent_cue("overview", orient). intent_cue("point", orient). intent_cue("смотрю", orient). intent_cue("прикол", orient). intent_cue("понять", orient). intent_cue("обзор", orient). intent_cue("зачем", orient). intent_cue("вообще", orient).
intent_cue("start", start). intent_cue("begin", start). intent_cue("where", start). intent_cue("начать", start). intent_cue("где", start). intent_cue("начинать", start).
cued(Q) :- asked_word(Q, W), intent_cue(W, _).
ask_intent(Q, K) :- asked_word(Q, W), intent_cue(W, K).
ask_intent(Q, how) :- asked(Q, _), not cued(Q).
needs_agent(Q) :- asked(Q, _), not answered_here(Q).
```
