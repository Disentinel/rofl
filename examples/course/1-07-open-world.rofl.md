---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Открытый и закрытый мир

> Базы данных обычно живут в закрытом мире: записи нет, значит, факта
> нет. Для ACL это правильно: нет разрешения, значит, нельзя. Для
> runbook'ов это ловушка. «Не нашли runbook» ещё не значит «runbook'а
> нет»: может быть, мы искали не во всех каталогах.
>
> «Не знаем, что P» и «знаем, что не P» говорят разное. Хорошая модель
> знает, где она вправе считать себя полной, и объявляет это явно и
> локально: вот этот каталог полон для этой команды. Тогда отрицательный
> вывод обоснован внутри объявленной границы, а за ней модель отвечает
> «неизвестно» (Executable Knowledge, гл. 12).

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A service S runs in production
- A team T owns a service S
- A runbook R covers a service S
- The catalogue of a team T is complete

What runs and who owns it:

- `billing` runs in production.
- `cart` runs in production.
- `search` runs in production.
- `team_pay` owns `billing`.
- `team_cart` owns `cart`.
- `team_search` owns `search`.

What was found in the catalogues:

- `cart_rb` covers `cart`.
- The catalogue of `team_pay` is complete.
- The catalogue of `team_cart` is complete.

A service S has a runbook if a runbook R covers S.

> Закрытое чтение: нет записи, значит, нарушение. Оно обвиняет и
> billing, и search, хотя каталог search никто полным не объявлял.

A service S fails the closed reading if S runs in production, unless S has a runbook.

> Открытое чтение: отсутствие считается только там, где каталог объявлен
> полным. Остальное неизвестно, и это тоже ответ.

A service S lacks a runbook if a team T owns S and the catalogue of T is complete, unless S has a runbook.

A service S is unknown on runbooks if S runs in production, unless S has a runbook, unless S lacks a runbook.

<!-- agent: У каких сервисов нет runbook? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Агент видит только то, что ему показали. Если он назвал сервис, про
> который полного каталога нет, фиолетовым загорится обвинение без
> основания: «не нашёл» он превратил в «нет».

A thing X is accused without ground if X is named by the agent, unless X lacks a runbook.

> Справа сервисы. Красный значит, что runbook'а точно нет, серый значит
> «неизвестно», зелёный значит, что runbook есть.

A mark S is a node if S runs in production.

A mark T is a node if T owns a service S.

A mark T links to a mark S if T owns S.

A mark S is tagged `alarm` if S lacks a runbook.

A mark S is tagged `unsure` if S is unknown on runbooks.

A mark S is tagged `ok` if S has a runbook.

`alarm` is coloured `red`.

`unsure` is coloured `lightgrey`.

`ok` is coloured `limegreen`.

A mark X is subtitled "агент: нет" if X is named by the agent.

A mark X is tagged `accused` if X is accused without ground.

`accused` is coloured `violet`.

The tour:

- `world` is titled "Что значит «нет записи»".
- The tour `world` is told in captions.
- The tour `world` at its step 1 is titled "Точно нет" and says "Каталог team_pay объявлен полным, и в нём нет runbook'а для billing. Это настоящее нарушение.".
- The tour `world` at its step 1 lights `billing`.
- The tour `world` at its step 2 is titled "Не знаем" and says "Каталог team_search никто полным не объявлял. Записи нет, но это не значит, что runbook'а нет.".
- The tour `world` at its step 2 lights `search`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Про search модель говорит «неизвестно». Закрой этот пробел одним из
> двух способов: найди runbook (`search_rb` покрывает `search`) или
> объяви каталог `team_search` полным. Сравни, что станет с цветом
> search в каждом случае.

<!-- try -->
```rofl
The catalogue of `team_cart` is complete.
```

```rofl
draw graph
? S lacks a runbook
? S fails the closed reading
? X is accused without ground
never S is unknown on runbooks
```
