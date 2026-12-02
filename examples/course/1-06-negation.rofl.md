---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Отрицание и страты

> **Задача.** Вчера релиз-менеджер спросил агента: «Что можно
> выкатывать?» Ответ «rel_1» до сих пор висит в чате. Сегодня в rel_1
> подтянули одну новую зависимость, и выкатывать его нельзя. Добавили
> один факт, а вывод исчез. Обычные правила так не умеют: чем больше
> фактов, тем больше выводов. Отнимать выводы умеет только `unless`.
>
> `unless` читает отсутствие: «нет такого факта». Отсутствие нельзя
> увидеть, пока не досчитан слой, из которого факт мог бы прийти.
> Поэтому движок считает правила слоями (стратами): сначала то, что
> читают под `unless`, потом то, что от этого зависит.

Declared as facts:

- A release R bundles a library L
- A library L is approved
- A release R passed tests

What each release bundles:

- `rel_1` bundles `lodash`.
- `rel_2` bundles `lodash`.
- `rel_2` bundles `leftpad`.

What passed tests:

- `rel_1` passed tests.
- `rel_2` passed tests.

> Слой 1: релиз заблокирован, если в нём есть неодобренная библиотека.
> Чтобы сказать «не одобрена», список одобренных должен быть полным.

A release R is blocked if R bundles a library L, unless L is approved.

> Слой 2: выкатить можно то, что прошло тесты и не заблокировано. Это
> правило ждёт, пока слой 1 досчитан целиком.

A release R can ship if R passed tests, unless R is blocked.

A release R is held if R passed tests, unless R can ship.

> А вот правила, которые отрицают друг друга по кругу, движок не
> примет: «p, если не q» и «q, если не p». Ни одно нельзя досчитать
> первым, и мир отвергается с сообщением `nothing on the cycle p -/-> q
> -/-> p can be settled first`. Это не каприз: у такого круга либо два
> разных ответа, либо ни одного.

> Справа библиотеки и релизы. Неодобренная библиотека серая,
> заблокированный релиз красный, готовый к выкатке зелёный.

A mark L is a node if a release R bundles L.

A mark R is a node if R bundles a library L.

A mark L links to a mark R if R bundles L.

A mark L is tagged `unapproved` if a release R bundles L, unless L is approved.

A mark R is tagged `alarm` if R is blocked.

A mark R is tagged `ok` if R can ship.

`unapproved` is coloured `lightgrey`.

`alarm` is coloured `red`.

`ok` is coloured `limegreen`.

The tour:

- `strata` is titled "Слой за слоем".
- The tour `strata` is told in captions.
- The tour `strata` at its step 1 is titled "Слой 0: факты" and says "Одобрен только lodash. leftpad никто не одобрял.".
- The tour `strata` at its step 1 lights `leftpad`.
- The tour `strata` at its step 2 is titled "Слой 1: блокировка" and says "rel_2 тянет leftpad, поэтому заблокирован. Сказать это можно, только когда список одобренных полон.".
- The tour `strata` at its step 2 lights `rel_2`.
- The tour `strata` at its step 3 is titled "Слой 2: выкатка" and says "rel_1 прошёл тесты и не заблокирован: его можно выкатывать.".
- The tour `strata` at its step 3 lights `rel_1`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> rel_2 прошёл тесты, но держится: в нём неодобренный leftpad. Одобри
> leftpad, и релиз станет зелёным. Потом нажми «Сначала» и повтори
> историю из задачи: допиши, что `rel_1` тоже тянет `leftpad`. Один новый
> факт, и rel_1, который можно было выкатывать, покраснеет.

<!-- try -->
```rofl
`lodash` is approved.
```

```rofl
draw graph
? R can ship
? R is blocked
never R is held
```
