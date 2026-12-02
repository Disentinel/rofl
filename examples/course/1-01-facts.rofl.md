---
reads:
  - "@graph"
  - "@tour"
---

# Факты: мир как таблица того, что известно

> Всё, что ROFL знает о мире, записано фактами. Факт — это строчка
> таблицы: имя таблицы (отношение) и значения в скобках. `imports("app.js",
> "cart.js")` значит: файл app.js подключает cart.js. Ничего больше движок не
> предполагает: чего нет в фактах, того для него нет.
>
> Справа эти же факты нарисованы. Картинка — не отдельный рисунок, а те же
> факты, переписанные в слова графа: каждый файл стал узлом, каждый import —
> стрелкой. Пролистай тур: он показывает, откуда берётся каждая часть.

```datalog
imports("app.js", "cart.js").
imports("app.js", "pay.js").
imports("cart.js", "price.js").
imports("pay.js", "price.js").
imports("price.js", "util.js").

file(F) :- imports(F, _).
file(G) :- imports(_, G).
node(F) :- file(F).
link(F, G) :- imports(F, G).

tour(facts, "Как факты становятся картинкой").
tour_captions(facts).
tour_step(facts, 1, "Одна строчка", "imports(\"app.js\", \"cart.js\"): app.js подключает cart.js. Это одна строка таблицы imports.").
step_lights(facts, 1, "app.js"). step_lights(facts, 1, "cart.js").
tour_step(facts, 2, "Вся таблица", "Пять строк imports. Других знаний о мире у движка нет.").
step_lights(facts, 2, F) :- imports(F, _).
step_lights(facts, 2, G) :- imports(_, G).
tour_step(facts, 3, "Тупик", "util.js никого не подключает: в таблице нет строки, где он стоит первым.").
step_lights(facts, 3, "util.js").
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
tag_colour(lit, orange).
```

## Попробуй сам

> Добавь в ячейку ниже факт о том, что `util.js` подключает `log.js`, и
> нажми «Запустить». На картинке появится новый узел. Проверка внизу
> загорится зелёным, когда факт будет на месте.

<!-- try -->
```datalog
imports("pay.js", "bank.js").
```

```rofl
draw graph
? imports(F, G)
never task_open(T)
```

```datalog
task_open(add_log) :- not imports("util.js", "log.js").
```
