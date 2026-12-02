---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Правила и неподвижная точка

> **Задача.** Сборщик спрашивает: какие файлы попадут в бандл `app.js`?
> Это всё, до чего app.js дотягивается по импортам, на любую глубину.
> Первая мысль — обход: импорты, потом импорты импортов. Сколько уровней
> взять? Возьми один, как в «Попробуй сам» ниже, и util.js в бандл не
> попадёт: проверка красная. Возьми цикл без `visited`, и на util.js →
> cart.js он не кончится. Правилу не нужно ни число уровней, ни `visited`.
>
> Факты говорят, что есть. Правило говорит, что из этого следует:
> «файл F достаёт до H, если F достаёт до какого-то G, а G подключает H».
> Часть до `if` (голова) верна, когда верно всё после `if` (тело).
>
> Правило может ссылаться на само себя. Тогда движок применяет правила
> кругами: каждый круг берёт всё, что уже известно, и выводит новое. Когда
> очередной круг не нашёл ничего нового, работа закончена. Это и есть
> неподвижная точка: дальше применять правила бесполезно, ответ полный.
>
> Обрати внимание на цикл util.js → cart.js. Цикл не зацикливает движок:
> cart.js уже найден в первом круге, найти его снова не значит узнать новое.

Declared as facts:

- A file F uses a file G

What uses what:

- "app.js" uses "cart.js".
- "app.js" uses "pay.js".
- "cart.js" uses "price.js".
- "pay.js" uses "price.js".
- "price.js" uses "util.js".
- "util.js" uses "cart.js".
- "admin.js" uses "log.js".

A mark F is a node if F uses a file G.

A mark G is a node if a file F uses G.

A mark F links to a mark G if F uses G.

The tour:

- `rounds` is titled "Круги от app.js".
- The tour `rounds` is told in captions.
- The tour `rounds` at its step 1 is titled "Круг 1" and says "Тело правила — прямые импорты app.js. Найдены cart.js и pay.js.".
- The tour `rounds` at its step 2 is titled "Круг 2" and says "Из найденного на круге 1 по одной стрелке дальше: price.js.".
- The tour `rounds` at its step 3 is titled "Круг 3" and says "util.js. Его импорт cart.js уже известен, нового он не даёт.".
- The tour `rounds` at its step 4 is titled "Неподвижная точка" and says "Круг 4 не нашёл ничего нового: ответ полный. admin.js и log.js не достижимы, и это тоже точный ответ.".

> Номер круга тоже вычислен правилами: `round` хранит наименьший круг, на
> котором файл найден (решётка с минимумом, глава 1-09). Здесь он служит
> туру и записан кодом.

```datalog
lattice round(G, min R).
round(G, 1) :- uses("app.js", G).
round(H, R) :- round(G, R0), uses(G, H), R is R0 + 1.
step_lights(rounds, N, G) :- tour_step(rounds, N, _, _), round(G, R), N >= R.
step_lights(rounds, N, "app.js") :- tour_step(rounds, N, _, _).
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> В ячейке ниже только одно правило: прямые импорты, один уровень обхода.
> Запусти как есть и посмотри, где оно ломается. Потом допиши второе,
> рекурсивное, чтобы правило находило файлы на любой глубине, и нажми
> «Запустить». Проверка внизу требует, чтобы app.js доставал до util.js,
> а admin.js не доставал до cart.js.

<!-- try -->
```rofl
A file F reaches a file G if F uses G.
```

```rofl
draw graph
? "app.js" reaches G
never T is open
never F goes too far
```

Declared as facts:

- A task T is open
- A file F goes too far

`deep` is open unless "app.js" reaches "util.js".

"admin.js" goes too far if "admin.js" reaches "cart.js".
