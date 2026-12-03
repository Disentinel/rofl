---
reads:
  - "@style"
---

# Our corporate look

> One theme, read by every notebook that should look like the company's
> pages: a notebook reads this file and its pictures take these colours
> and this face. A page changes the rest (buttons, text around the
> pictures) with its own CSS tokens, `--fg`, `--mute`, `--line`,
> `--accent` (see `index.html`).

```datalog
theme(corp, ground, "#ffffff"). theme(corp, ink, "#1b1f3b"). theme(corp, mute, "#6e7191"). theme(corp, edge, "#d6d8e7").
theme(corp, face, "#f4f5fb"). theme(corp, accent, "#e4002b"). theme(corp, font, "'IBM Plex Sans', system-ui, sans-serif").
looks_like(all, corp).
```
