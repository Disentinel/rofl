# Свой стиль и свои картинки

ROFL поставляет свои виды картинок и свой внешний вид, но страница, которая
показывает блокноты, может поменять и то и другое без нового релиза ROFL:
цвета и шрифты, тему для всех картинок и виды картинок, которых в ROFL нет
вовсе. Глава проходит все три на одном примере, воронке продаж в цветах
компании; он лежит в [`examples/own-kind/`](../../examples/own-kind/).

![Воронка продаж, нарисованная картинкой самой страницы в её цветах](../pictures/own-kind-funnel.png)

В папке четыре файла:

| файл | что это |
|---|---|
| `funnel.rofl.md` | словарь нового вида: его предложения и что вид читает |
| `corp.rofl.md` | тема компании, для каждого блокнота, который её читает |
| `sales.rofl.md` | блокнот: числа, правило, проверка и `draw funnel` |
| `funnel.js` и `index.html` | страница и картинка, которую она приносит |

## Блокнот на странице

Страница рисует блокнот функцией `mount` из пакета `@grafema/rofl-visual`,
загруженного с CDN, ставить ничего не нужно:

```html
<div id="funnel"></div>
<script type="module">
  import { mount } from 'https://cdn.jsdelivr.net/npm/@grafema/rofl-visual@1.9.0/lib/embed.js';
  const text = await (await fetch('sales.rofl.md')).text();
  await mount(document.getElementById('funnel'), text);
</script>
```

Блокнот выполняется в браузере. Словари ROFL он читает как `"@graph"`,
`"@style"` и так далее, а свои файлы по пути: `reads: ["./corp.rofl.md"]`
берётся рядом со страницей.

## Цвета страницы

Картинки и блокнот вокруг них (заметки, ошибки, проверки) берут цвета из
CSS-переменных страницы. Задайте их один раз, и все блокноты на странице
последуют:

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

Кроме этих переменных, ни один цвет ROFL не зашит: чего страница не задала,
то берётся у ROFL.

## Тема для картинок

Переменные страницы действуют только на ней. Внешний вид, который должен
ехать за блокнотами всюду, где их рисуют, и в VS Code тоже, это тема:
маленький словарь, который читает `"@style"`.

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

Каждый блокнот, который читает `./corp.rofl.md`, рисуется в ней. `looks_like`
может дать тему и одному тегу или одной метке вместо `all`, а
`style_of(Target, Property, Value)` задаёт одно CSS-свойство; слова описаны в
[DRAWING.md](DRAWING.md).

## Свой вид картинки

Воронки в ROFL нет. Вид объявляется в словаре, который читает `"@kind"`:
какие отношения вид читает и сколько у них мест, и какие из них дают метку
(то, что выбирает клик и красит тег) по первому месту.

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

Блокнот, который читает этот файл, теперь может сказать `draw funnel`:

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

`draw funnel` собирает факты `stage` и `stage_order`, делает метку из
каждой стадии с её подписью и тегами и хранит доказательство каждого факта.
В терминале (`rofl-nb sales.rofl.md`) картинка выводится текстом: каждая
метка со своими фактами. Строка `never` проверяется как в любом блокноте.

## Сама картинка

Воронку рисует функция, которую приносит страница. Она получает элемент,
в котором рисовать, и вид, который собрал `draw funnel`:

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

и отдаётся в `mount`:

```js
import { funnel } from './funnel.js';
await mount(document.getElementById('funnel'), text, { pictures: [funnel] });
```

`funnel.js` в примере рисует каждую стадию полосой шириной в то, что до неё
дошло, красит полосу по её тегу и пишет долю от предыдущей стадии. Элемент
с `data-mark="visit"` и есть эта метка: клик по нему открывает её факты и
доказательства, шаг тура её подсвечивает. Цвета, записанные как
`var(--p-fg)`, `var(--p-mute)`, `var(--p-accent)`, `var(--p-line)`, следуют
за переменными страницы и темой.

`register(funnel)` из того же модуля, что и `mount`, делает то же один раз
для всех блокнотов страницы. Картинка, зарегистрированная под именем вида,
который есть в ROFL (`chart`, `graph`, ...), рисует этот вид вместо
картинки ROFL.

## Когда картинки для вида нет

Страница, которая не принесла картинку для вида, и VS Code рисуют каждую
метку карточкой с её фактами. Словарь может вместо этого назвать вид ROFL,
на который откатиться:

```rofl
`funnel` is drawn like the kind `chart`.
```

Тогда факты самого вида собираются рядом с тем, что читает этот вид.

## Что требует релиза, а что нет

| изменение | где | релиз ROFL |
|---|---|---|
| цвета и шрифты страницы | CSS страницы | нет |
| тема для всех картинок | словарь, который читает `"@style"` | нет |
| новый вид картинки | словарь, который читает `"@kind"`, и функция на странице | нет |
| вид ROFL нарисован по-своему | `register` картинки под его именем | нет |
| новый вид со своей картинкой в VS Code | расширение | да |
