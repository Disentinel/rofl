---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Рекурсия: линейная и композиционная

> **Задача.** Угадай до чтения: какое правило найдёт все пути на
> цепочке из 16 файлов дешевле, то, что растёт на стрелку за круг, или
> то, что удваивает длину за круг? Кругов у второго вчетверо меньше.
> Ответ даст счётчик шагов, а не интуиция.
>
> Один и тот же ответ, «кто до кого достаёт», можно получить двумя
> правилами.
>
> **Линейное** продлевает найденный путь на одну стрелку: `F reaches H if
> F reaches G and G uses H`. За круг путь растёт на 1.
>
> **Композиционное** склеивает два найденных пути: `F reaches H if F
> reaches G and G reaches H`. За круг длина удваивается: 1, 2, 4, 8, 16.
>
> Справа цепочка файлов и два тура. Пять кругов линейного правила
> доходят до файла 5, пять кругов композиционного — до файла 16. Кругов
> меньше, но каждый круг дороже. Линейное соединяет найденные пути с
> одной стрелкой, а композиционное соединяет найденные пути со всеми
> найденными путями. Ширина соединения (урок 3-01) растёт вместе с
> найденным.

Declared as facts:

- A file F uses a file G

> Цепочка из 100 файлов, каждый подключает следующий, сгенерирована кодом:

```datalog
chain(0, 1).
chain(M, N) :- chain(_, M), M < 99, N is M + 1.
uses(F, G) :- chain(F, G).
```

```datalog
node(N) :- chain(_, N), N < 17.
node(0) :- chain(0, _).
link(F, G) :- chain(F, G), G < 17.
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
step_lights(linear, K, N) :- tour_step(linear, K, _, _), node(N), K >= N.
step_lights(doubling, K, N) :- tour_step(doubling, K, _, _), reach_at(K, R), node(N), R >= N.
reach_at(1, 1).
reach_at(K, R) :- reach_at(J, Q), J < 5, K is J + 1, R is Q * 2.
```

The tours:

- `linear` is titled "Линейное: +1 за круг".
- The tour `linear` is told in captions.
- The tour `linear` at its step 1 is titled "Круг 1" and says "Прямые импорты: 0 достаёт до 1.".
- The tour `linear` at its step 2 is titled "Круг 2" and says "Путь продлён на одну стрелку: до 2.".
- The tour `linear` at its step 3 is titled "Круг 3" and says "До 3.".
- The tour `linear` at its step 4 is titled "Круг 4" and says "До 4.".
- The tour `linear` at its step 5 is titled "Круг 5" and says "До 5. До конца цепочки из 100 файлов — 99 кругов.".
- `doubling` is titled "Композиционное: ×2 за круг".
- The tour `doubling` is told in captions.
- The tour `doubling` at its step 1 is titled "Круг 1" and says "Прямые импорты: пути длины 1.".
- The tour `doubling` at its step 2 is titled "Круг 2" and says "Путь 1 + путь 1: длина 2.".
- The tour `doubling` at its step 3 is titled "Круг 3" and says "2 + 2: длина 4.".
- The tour `doubling` at its step 4 is titled "Круг 4" and says "4 + 4: длина 8.".
- The tour `doubling` at its step 5 is titled "Круг 5" and says "8 + 8: длина 16. До конца цепочки из 100 файлов — 8 кругов, но каждый соединяет все найденные пути со всеми.".

## Попробуй сам

> В ячейке линейное правило. Запусти, запомни счётчик работы. Затем замени
> `G uses H` на `G reaches H` и запусти снова. Ответ тот же (проверка
> держится в обоих случаях), а работы больше. Во сколько раз?

<!-- try -->
```rofl
A file F reaches a file G if F uses G.

A file F reaches a file H if F reaches a file G and G uses H.
```

```rofl
draw graph
never open(T)
```

```datalog
open(whole) :- not reaches(0, 99).
```
