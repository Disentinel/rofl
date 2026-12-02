---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Знание, которое ничего не делает

> Мы давно умеем записывать знание: wiki, схемы, ADR, runbook'и. Беда не
> в том, что записать нечего. Записанное знание обычно ничего не делает.
> Документ не замечает, что одно из его предположений перестало быть
> верным. Решение в ADR не поднимает руку, когда его причина исчезла.
>
> Если в одном документе написано «у сервиса в проде есть владелец», а в
> другом известно, что у billing владельца нет, вывод «billing нарушает
> правило» где-то должен случиться. Обычно он случается в голове
> человека, если повезёт. Здесь его делает модель (Executable Knowledge,
> гл. 0).

Declared as facts:

- A service S runs in production
- A team T owns a service S
- A decision D rests on a premise P
- A service S takes N requests per second
- A premise P is measured on a service S above L
- A decision D is revisited

What runs in production:

- `billing` runs in production.
- `cart` runs in production.
- `search` runs in production.

Who owns what:

- `team_cart` owns `cart`.
- `team_search` owns `search`.

The decisions:

- `keep_cache` rests on `high_load`.
- `high_load` is measured on `cart` above 1000.

What the monitoring shows:

- `cart` takes 200 requests per second.

> Правило из первого документа, записанное так, чтобы его можно было
> исполнить.

A service S has an owner if a team T owns S.

A service S breaks the owner rule if S runs in production, unless S has an owner.

> Решение держать кэш принималось, когда на корзину шло больше тысячи
> запросов в секунду. Теперь их 200. ADR об этом молчит, а модель
> выводит, что решение держится на посылке, которая больше не верна.

A premise P holds if P is measured on a service S above L and S takes N requests per second and N > L.

A decision D is stale if D rests on a premise P, unless P holds, unless D is revisited.

> Справа то же самое картинкой: сервисы, решение и его посылка. Красным
> отмечено то, что модель заметила сама.

A mark S is a node if S runs in production.

A mark D is a node if D rests on a premise P.

A mark P is a node if a decision D rests on P.

A mark D links to a mark P if D rests on P.

A mark S is tagged `alarm` if S breaks the owner rule.

A mark D is tagged `alarm` if D is stale.

`alarm` is coloured `red`.

The tour:

- `inert` is titled "Знание, которое поднимает руку".
- The tour `inert` is told in captions.
- The tour `inert` at its step 1 is titled "Правило" and says "У каждого сервиса в проде должен быть владелец. У billing его нет: модель сама выводит нарушение.".
- The tour `inert` at its step 1 lights `billing`.
- The tour `inert` at its step 2 is titled "Решение" and says "Кэш держим из-за высокой нагрузки. Нагрузка упала до 200 запросов в секунду: решение держится на посылке, которой больше нет.".
- The tour `inert` at its step 2 lights `keep_cache`.
- The tour `inert` at its step 2 lights `high_load`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Назначь billing владельца и отметь, что решение про кэш пересмотрено.
> Обе проверки загорятся зелёным. Это и есть знание, которое делает
> работу: ты меняешь факты, а следствия пересчитываются сами.

<!-- try -->
```rofl
`team_search` owns `search`.
```

```rofl
draw graph
? S breaks the owner rule
? D is stale
never S breaks the owner rule
never D is stale
```
