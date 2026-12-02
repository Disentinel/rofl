---
reads:
  - "@graph"
  - "@tour"
---

# Правила и неподвижная точка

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

- A file F imports a file G

The imports:

- "app.js" imports "cart.js".
- "app.js" imports "pay.js".
- "cart.js" imports "price.js".
- "pay.js" imports "price.js".
- "price.js" imports "util.js".
- "util.js" imports "cart.js".
- "admin.js" imports "log.js".

A mark F is a node if F imports a file G.

A mark G is a node if a file F imports G.

A mark F links to a mark G if F imports G.

The tour:

- `rounds` is titled "Круги от app.js".
- The tour `rounds` is told in captions.
- The tour `rounds` at its step 1 is titled "Круг 1" and says "Тело правила — прямые импорты app.js. Найдены cart.js и pay.js.".
- The tour `rounds` at its step 2 is titled "Круг 2" and says "Из найденного на круге 1 по одной стрелке дальше: price.js.".
- The tour `rounds` at its step 3 is titled "Круг 3" and says "util.js. Его импорт cart.js уже известен, нового он не даёт.".
- The tour `rounds` at its step 4 is titled "Неподвижная точка" and says "Круг 4 не нашёл ничего нового: ответ полный. admin.js и log.js не достижимы, и это тоже точный ответ.".

`lit` is coloured `orange`.

> Номер круга тоже вычислен правилами: `round` хранит наименьший круг, на
> котором файл найден. Это решётка с минимумом и арифметика, их язык
> предложений пока не говорит, поэтому они записаны кодом. Код разберём в
> части 2.

```datalog
lattice round(G, min R).
round(G, 1) :- imports("app.js", G).
round(H, R) :- round(G, R0), imports(G, H), R is R0 + 1.
step_lights(rounds, N, G) :- tour_step(rounds, N, _, _), round(G, R), N >= R.
step_lights(rounds, N, "app.js") :- tour_step(rounds, N, _, _).
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
```

## Попробуй сам

> В ячейке ниже только одно правило: прямые импорты. Допиши второе,
> рекурсивное, чтобы правило находило файлы на любой глубине, и нажми
> «Запустить». Проверка внизу требует, чтобы app.js доставал до util.js,
> а admin.js не доставал до cart.js.

<!-- try -->
```rofl
A file F reaches a file G if F imports G.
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

## Два вида рекурсии

> В ячейке выше подойдут два разных правила, и оба рекурсивные.
>
> **Линейное:** `A file F reaches a file H if F reaches a file G and G imports H.`
> В теле один `reaches`: путь растёт на одну стрелку за круг, глубина 4 —
> это 4 круга.
>
> **Композиционное (нелинейное):** `A file F reaches a file H if F reaches a file G and G reaches H.`
> В теле два `reaches`: правило склеивает два уже найденных пути, длина
> пути за круг удваивается (1, 2, 4, 8). Глубина 1000 — около 10 кругов.
>
> Ответ у них один и тот же. Но каждый круг композиционного правила
> соединяет всё найденное со всем найденным, и на длинной цепочке это
> заметно больше работы. Поэтому в моделях обычно пишут линейное. Попробуй
> оба в ячейке и сравни: проверка проходит с любым.
