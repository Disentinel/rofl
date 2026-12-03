---
reads:
  - "@kind"
---

# A funnel

> A picture kind of our own: a funnel, each stage as wide as what got
> through to it. ROFL ships no funnel; this vocabulary declares one, and
> the page that shows it brings the picture (`funnel.js` beside it).

Declared as facts:

- <a id="stage"></a>A stage S lets N through
- <a id="stage_order"></a>A stage S comes I in the funnel

```rofl
`funnel` reads `stage` with 2 places.
`funnel` reads `stage_order` with 2 places.
`funnel` marks each `stage`.
```
