---
world: view-style
---

# Style

> How a picture looks, said as CSS says it: properties on targets, the most
> particular target winning. A target is a mark, a tag a mark wears, or
> `all`, the whole picture; a mark is more particular than its tag and its
> tag than `all`, and of a mark's tags the first wins, as it does for
> `tag_colour`. Any picture reads them, whatever its kind.
>
> The properties are colours and type: `ground` (what the picture stands
> on), `ink` (text and lines), `mute` (what is said aside), `edge` (a
> mark's border), `face` (a mark's fill), `accent` (what is picked or
> lit), `font` and `size`. A value is a CSS value as a string, `"#1d4ed8"`
> or `"Georgia, serif"`. A set of properties under one name is a theme, as
> a class is in CSS (`theme`), and `looks_like` gives it to a target; a
> property said of the target itself wins over its theme's. Being facts,
> they can follow from the step shown. `style_of(T, P, V)` is what wins at
> a target, and the renderer reads only that.

Declared as facts:

- <a id="style"></a>A target T is styled with P set to V
- <a id="theme"></a>The theme N sets P to V
- <a id="looks_like"></a>A target T looks like the theme N
- <a id="style_of"></a>A target T looks with P as V now
- <a id="two_themes"></a>A target T looks like two themes at once

> Themes shipped: `paper` (warm paper, ink), `night` (dark ground, light
> ink), `blueprint` (white lines on blue), `print` (black on white, no
> colour but the accent), `grafema` (the dark screen of grafema.dev: cyan on
> near black, a monospace face). A target that looks like two themes at once
> takes half its colours from each, light ink on a light ground;
> `never T looks like two themes at once` names it.

```datalog
theme(paper, ground, "#f7f3ea"). theme(paper, ink, "#2b2b2b"). theme(paper, mute, "#8a8070"). theme(paper, edge, "#d9d0bf"). theme(paper, face, "#fffdf8"). theme(paper, accent, "#d98a3a").
theme(night, ground, "#16181d"). theme(night, ink, "#e8e6e1"). theme(night, mute, "#8b8f99"). theme(night, edge, "#3a3f4b"). theme(night, face, "#252a33"). theme(night, accent, "#ffb347").
theme(blueprint, ground, "#1f4e8c"). theme(blueprint, ink, "#f2f6ff"). theme(blueprint, mute, "#b8cbea"). theme(blueprint, edge, "#9fbbe6"). theme(blueprint, face, "#2a5ea3"). theme(blueprint, accent, "#ffe08a"). theme(blueprint, font, "'Courier New', monospace").
theme(grafema, ground, "#050a13"). theme(grafema, ink, "#e6f0fa"). theme(grafema, mute, "#6b8093"). theme(grafema, edge, "#1f6f78"). theme(grafema, face, "#07101a"). theme(grafema, accent, "#00e5ff"). theme(grafema, font, "'JetBrains Mono', ui-monospace, monospace").
theme(print, ground, "#ffffff"). theme(print, ink, "#000000"). theme(print, mute, "#555555"). theme(print, edge, "#000000"). theme(print, face, "#ffffff"). theme(print, accent, "#c8102e").
said_style(T, P) :- style(T, P, _).
style_of(T, P, V) :- style(T, P, V).
style_of(T, P, V) :- looks_like(T, N), theme(N, P, V), not said_style(T, P).
two_themes(T) :- looks_like(T, A), looks_like(T, B), A != B.
```
