---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Много перспектив, одна задача

> **Задача.** Инцидент ночью. Дежурный спрашивает: «Откатываем?»
> Команда говорит, что откат безопасен. Политика велит откатывать первым
> делом. Агент, которому выгрузили всё сразу, ответит что-то одно и не
> скажет, чья это правда. Кому верить, и где противоречие?
>
> Организация помнит свою историю и плохо помнит повторяющуюся форму
> своей ошибки. Команда считает, что откат безопасен. Политика велит
> откатывать первым делом. А в журнале инцидентов четыре отката из пяти
> потом чинили руками. Каждый прав в своей книге, и никто не видит
> противоречия целиком.
>
> ROFL не сводит это в одну корпоративную истину. Каждое утверждение
> лежит в своей книге, у книги есть хозяин, и одна книга видит другую,
> только если её импортирует. Так противоречие не теряется между двумя
> совещаниями: его выводит правило, которое читает обе книги
> (Executable Knowledge, гл. 2).

Declared as facts:

- A way W is safe
- A way W is the first remedy
- A rollback R used a way W
- A rollback R needed a manual repair

What the team believes:

- "rollback" is safe in the team.

What the policy says:

- "rollback" is the first remedy in the policy.

What the incidents show:

- `r1` used "rollback" in the incidents.
- `r2` used "rollback" in the incidents.
- `r3` used "rollback" in the incidents.
- `r4` used "rollback" in the incidents.
- `r5` used "rollback" in the incidents.
- `r1` needed a manual repair in the incidents.
- `r2` needed a manual repair in the incidents.
- `r3` needed a manual repair in the incidents.
- `r4` needed a manual repair in the incidents.

> Разбор (книга `review`) сводит две чужие книги: то, во что верит
> команда, и то, что видно по инцидентам. Ни одна из них от этого не
> меняется: команда по-прежнему считает откат безопасным, просто теперь
> рядом лежит основание в этом усомниться.

A way W is doubted in the review if W is safe in the team and a rollback R used W in the incidents and R needed a manual repair in the incidents.

> Политика велит начинать с отката. Если разбор этот способ не
> проверил, это пропуск.

Declared as facts:

- A way W is missed

A way W is missed if W is the first remedy in the policy, unless W is doubted in the review.

> Справа книги нарисованы узлами. Серая стрелка — разрешённое чтение:
> книга импортирует другую. Красная — утечка: правило разбора читает
> книгу, которую разбор не импортировал. Ядро находит такие места само
> и пишет их в книгу `audit`.

Declared as facts:

- A book B is drawn

The books on the picture:

- `team` is drawn.
- `policy` is drawn.
- `incidents` is drawn.
- `review` is drawn.

A mark B is a node if B is drawn.

A mark A links to a mark B if A is drawn and B is drawn and the book B imports the book A.

A mark A links to a mark B if A is drawn and B is drawn and the book A leaks into the book B in the audit.

The link from a mark A to a mark B is tagged `leak` if A is drawn and B is drawn and the book A leaks into the book B in the audit.

`leak` is coloured `red`.

The tour:

- `books` is titled "Книги и противоречие".
- The tour `books` is told in captions.
- The tour `books` at its step 1 is titled "Три книги" and says "У команды, политики и журнала инцидентов своя правда. Друг другу они не противоречат: каждая говорит только о своём.".
- The tour `books` at its step 1 lights `team`.
- The tour `books` at its step 1 lights `policy`.
- The tour `books` at its step 1 lights `incidents`.
- The tour `books` at its step 2 is titled "Разбор" and says "Правило разбора читает книгу команды и журнал инцидентов. Вывод: в откате есть основание усомниться.".
- The tour `books` at its step 2 lights `review`.
- The tour `books` at its step 3 is titled "Утечка" and says "Разбор читает чужие книги без импорта. Ядро помечает эти чтения красным: откуда пришло знание, не сказано.".
- The tour `books` at its step 3 lights `team`.
- The tour `books` at its step 3 lights `incidents`.
- The tour `books` at its step 3 lights `review`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Разбор уже импортирует книгу команды. Допиши, что он импортирует и
> журнал инцидентов, и запусти. Красная стрелка станет серой, и обе
> проверки загорятся зелёным. Вторая проверка держится с самого начала:
> противоречие найдено, хотя ни одна книга не изменилась.

<!-- try -->
```rofl
the book `review` imports the book `team`.
```

```rofl
draw graph
? W is doubted in the review
never the book A leaks into the book `review` in the audit
never W is missed
```
