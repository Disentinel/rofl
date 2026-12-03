---
world: view-kind
---

# A kind of your own

> A picture kind that ROFL does not ship, declared where it is used: in a
> notebook, or in a vocabulary of your own that notebooks read
> (`reads: ["./funnel.rofl.md"]`). The kind names the relations it
> reads, with how many places each has, and the relations whose first
> place is a mark. `draw K` then collects those facts, with the words
> every picture reads (`tagged`, `labelled`, `tag_colour`, `frame`,
> `icon`, `style_of`), and their proofs.
>
> Who draws it: the page. A page that mounts the notebook registers a
> picture of the kind's name (`mount(el, text, { pictures })`, or
> `register` from the same module), and that picture gets the view: the
> facts, the marks with their labels and tags, the styles. Without one,
> the kind is drawn like the shipped kind it names (`drawn like`), with
> its own facts beside; drawn like none, each mark is a card with its
> facts. So a new kind needs no new ROFL: a vocabulary and a function.

Declared as facts:

- <a id="kind_reads"></a>A picture kind K reads R with N places
- <a id="kind_marks"></a>A picture kind K marks each R
- <a id="kind_like"></a>A picture kind K is drawn like the kind F
