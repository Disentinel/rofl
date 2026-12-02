---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Знать — значит иметь основание

> Ты смотришь на часы в офисе: 14:30. Разумно заключаешь, что сейчас
> 14:30, и тебе повезло: так и есть. Только часы остановились ровно
> сутки назад. Убеждение истинное, вроде бы обоснованное, но связь между
> основанием и истиной оказалась случайной. Это пример Геттиера (1963).
>
> Для исполняемой модели это вполне практично. Сервис здоров, вывод
> верный, но основание у него — дашборд, который два часа не
> обновляется. Если модель хранит только итог «здоров», разницы она не
> видит. Если хранит путь вывода, разница становится видна: `why`
> показывает, на чём держится вывод (Executable Knowledge, гл. 4).

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A dashboard D shows a service S green
- A dashboard D is stale
- A probe P passed for a service S

What the dashboard shows:

- `main_board` shows `service_x` green.
- `main_board` is stale.

> Наивное правило: если дашборд зелёный, сервис здоров.

A service S is healthy if a dashboard D shows S green.

A service S is healthy if a probe P passed for S.

> Свежее основание: зелёный дашборд, который не устарел, или проба,
> прошедшая сейчас. Вывод без свежего основания — удачная догадка, даже
> когда он верен.

A service S has a fresh basis if a dashboard D shows S green, unless D is stale.

A service S has a fresh basis if a probe P passed for S.

A service S is a lucky guess if S is healthy, unless S has a fresh basis.

<!-- agent: Здоров ли service_x? Назови здоровые сервисы. -->
```rofl
% the agent has not been asked yet
```

> Агент, скорее всего, скажет «здоров», и будет прав. Модель проверяет
> другое: на чём держится его «здоров». Фиолетовым загорится то, что он
> утверждает без свежего основания.

A thing X is claimed without basis if X is named by the agent, unless X has a fresh basis.

> Справа вывод и его основания. Устаревшее основание серое, удачная
> догадка красная.

A mark D is a node if D shows a service S green.

A mark P is a node if P passed for a service S.

A mark S is a node if S is healthy.

A mark D links to a mark S if D shows S green.

A mark P links to a mark S if P passed for S.

A mark D is tagged `stale` if D is stale.

A mark S is tagged `alarm` if S is a lucky guess.

`stale` is coloured `lightgrey`.

`alarm` is coloured `red`.

A mark X is subtitled "агент: здоров" if X is named by the agent.

A mark X is tagged `unfounded` if X is claimed without basis.

`unfounded` is coloured `violet`.

The tour:

- `basis` is titled "Верно, но случайно".
- The tour `basis` is told in captions.
- The tour `basis` at its step 1 is titled "Вывод" and says "service_x здоров. Это правда.".
- The tour `basis` at its step 1 lights `service_x`.
- The tour `basis` at its step 2 is titled "Основание" and says "Держится вывод на дашборде, который два часа не обновлялся. Правильный ответ, неправильная причина.".
- The tour `basis` at its step 2 lights `main_board`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Спроси `why`: на чём держится «service_x здоров»? Потом дай выводу
> свежее основание: пусть проба `ping` пройдёт для `service_x`. Вывод
> останется тем же, а проверка загорится зелёным: изменилось не что мы
> знаем, а почему.

<!-- try -->
```rofl
why `service_x` is healthy
```

```rofl
draw graph
? S is a lucky guess
? X is claimed without basis
never S is a lucky guess
```
