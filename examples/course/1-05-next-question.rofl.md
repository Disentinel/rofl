---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Хороший следующий вопрос

> Знать всё невозможно и, вероятно, не нужно. Полезнее система, которая
> в момент неопределённости говорит: вот чего мы не знаем, вот почему это
> важно, вот самый дешёвый вопрос, после которого картина заметно
> изменится. Пирс называл это абдукцией: выдвинуть объяснения и искать
> наблюдение, которое их различит. Поппер добавил, что объяснение
> ценно тем, что может быть опровергнуто (Executable Knowledge, гл. 5).
>
> Пример: после релиза вырос процент ошибок. Причин-кандидатов две:
> сам релиз или перегруженная база. Каждая предсказывает свои
> наблюдения, и проверить их стоит по-разному.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A cause C predicts an observation O
- An observation O was seen
- An observation O was not seen
- An observation O takes N minutes to check

What each cause predicts:

- `bad_release` predicts `errors_after_deploy`.
- `bad_release` predicts `errors_only_on_new_version`.
- `slow_db` predicts `errors_after_deploy`.
- `slow_db` predicts `db_latency_high`.

What has been seen:

- `errors_after_deploy` was seen.

How long each check takes:

- `errors_only_on_new_version` takes 5 minutes to check.
- `db_latency_high` takes 2 minutes to check.
- `errors_after_deploy` takes 1 minutes to check.

A cause C is ruled out if C predicts an observation O and O was not seen.

A cause C is open if C predicts an observation O, unless C is ruled out.

An observation O is checked if O was seen.

An observation O is checked if O was not seen.

> Наблюдение различает причины, если одна открытая причина его
> предсказывает, а другая открытая нет. Уже проверенное ничего нового
> не скажет.

<a id="tells"></a>An observation O tells causes apart if a cause C predicts O and C is open and a cause D is open, unless D predicts O, unless O is checked.

> Самый дешёвый различающий вопрос — минимум по цене: решётка `min`,
> она держит наименьшее значение.

<a id="cheapest"></a>The cheapest check is N if an observation O tells causes apart and O takes N minutes to check.

`cheapest` keeps the least N.

An observation O is the next question if O tells causes apart and O takes N minutes to check and the cheapest check is N.

A mark O is tagged `next` if O is the next question.

<!-- agent: Какую одну проверку сделать первой, чтобы понять причину? Назови одно наблюдение. -->
```rofl
% the agent has not been asked yet
```

> Агент может выбрать и верно. Модель проверяет его выбор: фиолетовой
> рамкой загорится проверка, которая не различает открытые причины. Такая
> проверка тратит минуты и ничего не говорит.

A thing X is a useless check if X is named by the agent, unless X tells causes apart.

> Пока у открытой причины есть открытый соперник, который предсказывает
> что-то своё, вопрос не решён.

A cause C is rivalled if C is open and a cause D is open and D predicts an observation O, unless C predicts O.

> Справа причины и их предсказания. Оранжевым — что уже увидели,
> синим — следующий вопрос.

A mark C is a node if C predicts an observation O.

A mark O is a node if a cause C predicts O.

A mark C links to a mark O if C predicts O.

A mark O is tagged `seen` if O was seen.

`seen` is coloured `orange`.

`next` is coloured `dodgerblue`.

A mark X is subtitled "агент: проверить" if X is named by the agent.

A mark X is tagged `useless` if X is a useless check.

The tour:

- `ask` is titled "Какой вопрос задать".
- The tour `ask` is told in captions.
- The tour `ask` at its step 1 is titled "Две причины" and says "Ошибки после релиза объясняют обе: и релиз, и база. Это наблюдение их не различает.".
- The tour `ask` at its step 1 lights `bad_release`.
- The tour `ask` at its step 1 lights `slow_db`.
- The tour `ask` at its step 2 is titled "Различающие вопросы" and says "Ошибки только на новой версии предсказывает лишь релиз, высокую задержку базы лишь база. Вторая проверка дешевле.".
- The tour `ask` at its step 2 lights `errors_only_on_new_version`.
- The tour `ask` at its step 2 lights `db_latency_high`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "gold").
style(useless, edge, "violet").
```

## Попробуй сам

> Модель уже ответила, что проверить дальше (вопрос ниже). Ответь на её вопрос: задержка
> базы оказалась нормальной. Запиши это фактом. Одна причина отпадёт, и
> проверка загорится зелёным.

<!-- try -->
```rofl
`errors_after_deploy` was seen.
```

```rofl
draw graph
? O is the next question
? C is open
? X is a useless check
never C is rivalled
```
