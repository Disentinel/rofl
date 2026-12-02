---
reads:
  - "@graph"
  - "@tour"
---

# Факты: мир как таблица того, что известно

> Всё, что ROFL знает о мире, записано фактами. Факт — одна строчка
> таблицы. Сначала говорим, какие строчки бывают: «файл F подключает файл
> G». Потом перечисляем сами строчки. Ничего больше движок не
> предполагает: чего нет в фактах, того для него нет.
>
> Модель пишется предложениями (по-английски: это словарь движка). Блоки
> с полосой слева — это и есть модель, движок читает их как есть. Обычный
> текст — пояснения для тебя. Под предложениями можно развернуть «Как это
> выглядит в коде» и увидеть те же строчки в виде, который движок хранит.

Declared as facts:

- A file F imports a file G

The imports:

- "app.js" imports "cart.js".
- "app.js" imports "pay.js".
- "cart.js" imports "price.js".
- "pay.js" imports "price.js".
- "price.js" imports "util.js".

> Справа те же факты нарисованы. Картинка — не отдельный рисунок, а те же
> факты, сказанные словами графа: каждый файл стал узлом, каждый import —
> стрелкой. Пролистай тур: он показывает, откуда берётся каждая часть.

A mark F is a node if F imports some file.

A mark G is a node if some file imports G.

A mark F links to a mark G if F imports G.

The tour:

- `facts` is titled "Как факты становятся картинкой".
- The tour `facts` is told in captions.
- The tour `facts` at its step 1 is titled "Одна строчка" and says "app.js подключает cart.js. Это одна строка таблицы imports.".
- The tour `facts` at its step 1 lights "app.js".
- The tour `facts` at its step 1 lights "cart.js".
- The tour `facts` at its step 2 is titled "Вся таблица" and says "Пять строк imports. Других знаний о мире у движка нет.".
- The tour `facts` at its step 3 is titled "Тупик" and says "util.js никого не подключает: в таблице нет строки, где он стоит первым.".
- The tour `facts` at its step 3 lights "util.js".

The tour `facts` at its step 2 lights a mark M if M is a node.

`lit` is coloured `orange`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
```

## Попробуй сам

> Добавь в ячейку ниже факт о том, что `util.js` подключает `log.js`, и
> нажми «Запустить». На картинке появится новый узел. Проверка внизу
> загорится зелёным, когда факт будет на месте.

<!-- try -->
```rofl
"pay.js" imports "bank.js".
```

```rofl
draw graph
? F imports G
never T is open
```

Declared as facts:

- A task T is open

`add_log` is open unless "util.js" imports "log.js".
