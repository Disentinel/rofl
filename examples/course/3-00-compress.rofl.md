---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Понять — значит сжать

> **Задача.** За месяц три ночных инцидента. В billing запросы к банку
> повисли, ретраи без паузы положили банк окончательно. В cart ретраи к
> складу без паузы выели пул соединений. В search ретраи к индексу без
> паузы устроили шторм. Три постмортема, три рецепта: «billing: добавить
> паузу», «cart: увеличить пул», «search: кэш».
>
> Агент, которого спросят про каждый инцидент отдельно, выдаст три
> разумных рецепта. Ни один из них не скажет, что это **одна и та же
> болезнь** и что четвёртый сервис уже болен.
>
> Понимание — это не больше фактов. Это новая форма связи между теми же
> фактами (Executable Knowledge, гл. 11). Те же три истории сжимаются в
> одно правило: сервис в опасности, если он ретраит без паузы в
> зависимость, у которой есть таймаут. Одно правило вместо трёх
> рецептов, и оно видит то, о чём никто не спрашивал.

Declared as facts:

- A service S retries a service T without backoff
- A service T has a timeout
- A service S had an incident
- A service S backs off

The services:

- `billing` retries `bank` without backoff.
- `cart` retries `warehouse` without backoff.
- `search` retries `index` without backoff.
- `notify` retries `mailer` without backoff.
- `bank` has a timeout.
- `warehouse` has a timeout.
- `index` has a timeout.
- `mailer` has a timeout.

The incidents:

- `billing` had an incident.
- `cart` had an incident.
- `search` had an incident.

> Форма болезни — одно правило, оно в ячейке «Попробуй сам».

A service S is at risk next if S is at risk, unless S had an incident.

> Справа сервисы и их зависимости. Красным — форма болезни. Три из них
> уже болели. Четвёртый ещё нет.

A mark S is a node if S retries a service T without backoff.

A mark T is a node if a service S retries T without backoff.

A mark S links to a mark T if S retries T without backoff.

A mark S is tagged `alarm` if S is at risk.

`alarm` is coloured `red`.

The tour:

- `same` is titled "Одна болезнь".
- The tour `same` is told in captions.
- The tour `same` at its step 1 is titled "Три истории" and says "Три инцидента, три постмортема, три разных рецепта.".
- The tour `same` at its step 1 lights `billing`.
- The tour `same` at its step 1 lights `cart`.
- The tour `same` at its step 1 lights `search`.
- The tour `same` at its step 2 is titled "Четвёртый" and says "notify ретраит mailer без паузы. Инцидента ещё не было. Правило видит его без единого вопроса.".
- The tour `same` at its step 2 lights `notify`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Лечи болезнь, а не симптомы: добавь паузу между ретраями всем, кто в
> опасности. Убирать факты из модели нельзя, они описывают код. Но можно
> переписать правило так, чтобы пауза его гасила: допиши факт вида
> «`notify` backs off» и условие `unless S backs off` в правило ниже.
> Проверка ждёт, что следующего инцидента не будет.

<!-- try -->
```rofl
A service S is at risk if S retries a service T without backoff and T has a timeout.
```

```rofl
draw graph
? S is at risk next
never S is at risk next
```
