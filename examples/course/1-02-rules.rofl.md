---
reads:
  - "@graph"
  - "@tour"
---

# Правила и неподвижная точка

> Факты говорят, что есть. Правило говорит, что из этого следует:
> `reaches(F, H) :- reaches(F, G), imports(G, H).` читается «F достаёт до H,
> если F достаёт до G, а G подключает H». Левая часть (голова) верна, когда
> верна вся правая (тело).
>
> Правило может ссылаться на само себя. Тогда движок применяет правила
> кругами: каждый круг берёт всё, что уже известно, и выводит новое. Когда
> очередной круг не нашёл ничего нового, работа закончена. Это и есть
> неподвижная точка: дальше применять правила бесполезно, ответ полный.
>
> Обрати внимание на цикл util.js → cart.js. Цикл не зацикливает движок:
> cart.js уже найден в первом круге, найти его снова не значит узнать новое.
>
> Тур справа показывает круги от app.js. Номер круга здесь тоже вычислен
> правилами: `round` хранит наименьший круг, на котором файл найден.

```datalog
imports("app.js", "cart.js").
imports("app.js", "pay.js").
imports("cart.js", "price.js").
imports("pay.js", "price.js").
imports("price.js", "util.js").
imports("util.js", "cart.js").
imports("admin.js", "log.js").

lattice round(G, min R).
round(G, 1) :- imports("app.js", G).
round(H, R) :- round(G, R0), imports(G, H), R is R0 + 1.

node(F) :- imports(F, _).
node(G) :- imports(_, G).
link(F, G) :- imports(F, G).

tour(rounds, "Круги от app.js").
tour_captions(rounds).
tour_step(rounds, 1, "Круг 1", "Тело правила — прямые импорты app.js. Найдены cart.js и pay.js.").
tour_step(rounds, 2, "Круг 2", "Из найденного на круге 1 по одной стрелке дальше: price.js.").
tour_step(rounds, 3, "Круг 3", "util.js. Его импорт cart.js уже известен, нового он не даёт.").
tour_step(rounds, 4, "Неподвижная точка", "Круг 4 не нашёл ничего нового: ответ полный. admin.js и log.js не достижимы, и это тоже точный ответ.").
step_lights(rounds, N, G) :- tour_step(rounds, N, _, _), round(G, R), N >= R.
step_lights(rounds, N, "app.js") :- tour_step(rounds, N, _, _).
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
tag_colour(lit, orange).
```

## Попробуй сам

> В ячейке ниже только одно правило: прямые импорты. Допиши второе,
> рекурсивное, чтобы `reaches` находил файлы на любой глубине, и нажми
> «Запустить». Проверка внизу требует, чтобы app.js доставал до util.js,
> а admin.js не доставал до cart.js.

<!-- try -->
```datalog
reaches(F, G) :- imports(F, G).
```

```rofl
draw graph
? reaches("app.js", G)
never task_open(T)
never too_far(F, G)
```

```datalog
task_open(deep) :- not reaches("app.js", "util.js").
too_far("admin.js", "cart.js") :- reaches("admin.js", "cart.js").
```
