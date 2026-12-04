# Your own look and your own pictures

ROFL ships its picture kinds and its look, but a page that shows notebooks
can change both without a new release of ROFL: the colours and fonts, a
theme for every picture, and kinds of picture ROFL does not have at all.
This chapter goes through all three on one example, a sales funnel in a
company's colours, which lives in
[`examples/own-kind/`](../examples/own-kind/).

![A sales funnel drawn by a picture of the page's own, in the page's colours](pictures/own-kind-funnel.png)

The folder holds four files:

| file | what it is |
|---|---|
| `funnel.rofl.md` | the vocabulary of the new kind: its sentences and what the kind reads |
| `corp.rofl.md` | the company's theme, for every notebook that reads it |
| `sales.rofl.md` | the notebook: the numbers, a rule, a check and `draw funnel` |
| `funnel.js` and `index.html` | the page and the picture it brings |

## A notebook in a page

A page draws a notebook with `mount` from the package
`@grafema/rofl-visual`, loaded from a CDN, nothing to install:

```html
<div id="funnel"></div>
<script type="module">
  import { mount } from 'https://cdn.jsdelivr.net/npm/@grafema/rofl-visual@1.9.0/lib/embed.js';
  const text = await (await fetch('sales.rofl.md')).text();
  await mount(document.getElementById('funnel'), text);
</script>
```

The notebook runs in the browser. It reads the vocabularies ROFL ships as
`"@graph"`, `"@style"` and so on, and files of your own by a path:
`reads: ["./corp.rofl.md"]` is fetched beside the page.

## The colours of the page

The pictures and the notebook around them (its notes, errors and checks)
take their colours from CSS variables of the page. Set them once and every
notebook on the page follows:

```css
:root {
  --fg: #1b1f3b;      /* text and lines */
  --mute: #6e7191;    /* secondary text */
  --line: #d6d8e7;    /* borders */
  --accent: #e4002b;  /* marks, links, what is picked */
  --pass: #00875a;    /* a check that holds */
  --fail: #e4002b;    /* a check that fails */
  --warn: #c08a00;
  --code-bg: #ffffff; /* a picture's ground */
  --panel: #f4f5fb;   /* buttons and panels */
  --mono: 'IBM Plex Sans', system-ui, sans-serif;  /* the font in pictures */
}
```

No colour of ROFL is fixed past these: what the page does not set falls
back to ROFL's own.

## A theme for the pictures

A page's variables reach only that page. A look that should follow the
notebooks wherever they are drawn, in VS Code too, is a theme: a small
vocabulary that reads `"@style"`.

~~~markdown
---
reads:
  - "@style"
---

# Our corporate look

```datalog
theme(corp, ground, "#ffffff"). theme(corp, ink, "#1b1f3b"). theme(corp, mute, "#6e7191").
theme(corp, edge, "#d6d8e7"). theme(corp, face, "#f4f5fb"). theme(corp, accent, "#e4002b").
theme(corp, font, "'IBM Plex Sans', system-ui, sans-serif").
looks_like(all, corp).
```
~~~

Every notebook that reads `./corp.rofl.md` is drawn in it. `looks_like`
can also give a theme to one tag or one mark instead of `all`, and
`style_of(Target, Property, Value)` sets one CSS property; the words are in
[DRAWING.md](DRAWING.md).

## A kind of picture of your own

ROFL has no funnel. A kind is declared in a vocabulary that reads `"@kind"`:
which relations the kind reads, with how many places, and which of them
give a mark (the thing a click picks and a tag colours) by their first
place.

~~~markdown
---
reads:
  - "@kind"
---

Declared as facts:

- <a id="stage"></a>A stage S lets N through
- <a id="stage_order"></a>A stage S comes I in the funnel

```rofl
`funnel` reads `stage` with 2 places.
`funnel` reads `stage_order` with 2 places.
`funnel` marks each `stage`.
```
~~~

A notebook that reads this file can now say `draw funnel`:

~~~markdown
```rofl
`visit` lets 12000 through.
`visit` comes 1 in the funnel.
`signup` lets 3100 through.
`signup` comes 2 in the funnel.
...
```

```datalog
loses_half(S) :- stage(S, N), stage_order(S, I), stage_order(P, J), J is I - 1, stage(P, M), N * 2 < M.
tagged(S, leak) :- loses_half(S).
tag_colour(leak, "#e4002b").
```

```rofl
never loses_half(trial)
draw funnel
```
~~~

`draw funnel` collects the facts of `stage` and `stage_order`, makes a
mark of each stage with its label and its tags, and keeps the proof of
every fact. In the terminal (`rofl-nb sales.rofl.md`) the picture is its
text: each mark with its facts. The `never` line is checked as in any
notebook.

## The picture itself

What draws a funnel is a function the page brings. It gets the element to
draw in and the view `draw funnel` collected:

```js
export const funnel = {
  kind: 'funnel',
  mount(el, view, hooks, detail) {
    // view.facts:   [{ rel: 'stage', args: ['visit', '12000'], from: [...] }, ...]
    // view.marks:   { visit: { label: 'visit', tags: [], from: [...] }, signup: { label: 'signup', tags: ['leak'] }, ... }
    // view.colours: { leak: '#e4002b' }, each coloured tag's colour
    // view.styles:  [{ target: 'all', prop: 'accent', value: '#e4002b' }, ...], what @style said
    // detail(id):   opens the mark's facts and proofs under the picture
    el.innerHTML = '...';
  },
};
```

and gives it to `mount`:

```js
import { funnel } from './funnel.js';
await mount(document.getElementById('funnel'), text, { pictures: [funnel] });
```

`funnel.js` in the example draws each stage as a band as wide as what got
through, colours a band by its tag, and writes the share of the stage
before. An element with `data-mark="visit"` is that mark: a click on it
opens its facts and proofs, and a tour step lights it. Colours written as
`var(--p-fg)`, `var(--p-mute)`, `var(--p-accent)`, `var(--p-line)` follow
the page's variables and the theme.

`register(funnel)`, from the same module as `mount`, does the same once
for every notebook of the page. A picture registered under the name of a
kind ROFL ships (`chart`, `graph`, ...) draws that kind instead of ROFL's
own.

## Where there is no picture for the kind

A page that brings no picture for the kind, and VS Code, draw each mark as
a card with its facts. A vocabulary can name a shipped kind to fall back on
instead:

```rofl
`funnel` is drawn like the kind `chart`.
```

Then the kind's own facts are collected beside what that kind reads.

## What needs a release and what does not

| change | where | release of ROFL |
|---|---|---|
| colours and fonts of a page | the page's CSS | no |
| a theme for every picture | a vocabulary that reads `"@style"` | no |
| a new kind of picture | a vocabulary that reads `"@kind"` and a function in the page | no |
| a shipped kind drawn differently | `register` a picture under its name | no |
| a new kind drawn in VS Code by its own picture | the extension | yes |
