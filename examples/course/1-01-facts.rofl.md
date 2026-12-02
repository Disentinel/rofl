---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Факты: мир как таблица того, что известно

> **Задача.** Тебе дали фронт Shopline: шесть файлов. Какие файлы
> подключает `app.js` напрямую? Ответ очевиден, если файлы перед глазами.
> Вопрос в другом: где этот ответ лежит так, чтобы его мог прочитать не
> только ты, но и правило, и проверка, и через месяц снова ты?
>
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

- A file F uses a file G

What uses what:

- "app.js" uses "cart.js".
- "app.js" uses "pay.js".
- "cart.js" uses "price.js".
- "pay.js" uses "price.js".
- "price.js" uses "util.js".

> Справа те же факты нарисованы. Картинка — не отдельный рисунок, а те же
> факты, сказанные словами графа: каждый файл стал узлом, каждая связь uses —
> стрелкой. Пролистай тур: он показывает, откуда берётся каждая часть.

A mark F is a node if F uses some file.

A mark G is a node if some file uses G.

A mark F links to a mark G if F uses G.

The tour:

- `facts` is titled "Как факты становятся картинкой".
- The tour `facts` is told in captions.
- The tour `facts` at its step 1 is titled "Одна строчка" and says "app.js подключает cart.js. Это одна строка таблицы uses.".
- The tour `facts` at its step 1 lights "app.js".
- The tour `facts` at its step 1 lights "cart.js".
- The tour `facts` at its step 2 is titled "Вся таблица" and says "Пять строк uses. Других знаний о мире у движка нет.".
- The tour `facts` at its step 3 is titled "Тупик" and says "util.js никого не подключает: в таблице нет строки, где он стоит первым.".
- The tour `facts` at its step 3 lights "util.js".

The tour `facts` at its step 2 lights a mark M if M is a node.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Добавь в ячейку ниже факт о том, что `util.js` подключает `log.js`, и
> нажми «Запустить». На картинке появится новый узел. Проверка внизу
> загорится зелёным, когда факт будет на месте.

<!-- try -->
```rofl
"pay.js" uses "bank.js".
```

```rofl
draw graph
? F uses G
never T is open
```

Declared as facts:

- A task T is open

`add_log` is open unless "util.js" uses "log.js".
