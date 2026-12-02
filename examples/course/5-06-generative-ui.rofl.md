---
reads:
  - "@graph"
  - "@style"
---

# Страница из фактов: интерфейс, который не может соврать

> **Задача.** Дежурному нужна страница «как дела у сервисов». Агент
> сгенерировал её за минуту: красивая, с цветами, все пять сервисов
> зелёные. Это было вчера. Сегодня в 03:12 `billing` начал отвечать
> ошибками, а страница всё такая же зелёная. Она не сломалась, она
> просто никогда не была связана с данными: агент один раз прочитал
> мониторинг и нарисовал **снимок**.
>
> Можно попросить агента перерисовывать страницу каждую минуту. Тогда
> это снимок раз в минуту, и каждый раз немного другой: сегодня
> «degraded» жёлтый, завтра оранжевый, послезавтра агент решит, что
> `search` не так важен, и уберёт его со страницы.
>
> Картинки этого курса устроены иначе. Страница — это факты о
> картинке (`A mark S is tagged ...`), **выведенные правилами** из
> фактов о мире. Поменялся мир, поменялась страница: не потому что её
> перерисовали, а потому что правило другого ответа дать не может. И у
> страницы есть свои `never`: «красный сервис не нарисован зелёным»,
> «ни один сервис не пропал». Сгенерированный интерфейс проверяется
> так же, как код.

Declared as facts:

- A service S runs in production
- A service S answers with errors
- A service S answers slowly
- A service S sits behind the gateway
- A service S is on the page
- A service S is shown as healthy
- A service S is shown as degraded
- A service S is shown as down

What monitoring says this morning:

- `billing` runs in production.
- `cart` runs in production.
- `search` runs in production.
- `auth` runs in production.
- `gateway` runs in production.
- `billing` answers with errors.
- `search` answers slowly.
- `billing` sits behind the gateway.
- `cart` sits behind the gateway.
- `search` sits behind the gateway.
- `auth` sits behind the gateway.

A service S is down if S answers with errors.

A service S is degraded if S answers slowly, unless S is down.

A service S is healthy if S runs in production, unless S is down, unless S is degraded.

> Что страница обязана держать, как бы её ни нарисовали.

A service S is painted over if S is down, unless S is shown as down.

A service S is painted over if S is degraded, unless S is shown as degraded.

A service S is painted over if S is healthy, S is shown as down.

A service S is left off if S runs in production, unless S is on the page.

> Справа сама страница. Её рисует не агент, а правила ниже: узел есть,
> если сервис на странице; цвет — какой статус на странице показан.

A mark S is a node if S is on the page.

A mark S is tagged `ok` if S is shown as healthy.

A mark S is tagged `slow` if S is shown as degraded.

A mark S is tagged `down` if S is shown as down.

`ok` is coloured `limegreen`.

`slow` is coloured `gold`.

`down` is coloured `red`.

A mark `gateway` links to a mark S if S is on the page and S sits behind the gateway.

## Попробуй сам

> В ячейке страница агента, как он её сгенерировал вчера: пять сервисов,
> все зелёные, прибиты гвоздями. Запусти: проверки покажут, где
> страница врёт. Замени снимок правилами: на странице каждый сервис из
> прода, а показан он с тем статусом, который выводит модель. Подсказка:
> `A service S is on the page if S runs in production.` и три правила
> вида `A service S is shown as down if S is down.` После этого допиши
> в ячейку новый факт мониторинга, что cart отвечает медленно (имя
> сервиса в обратных кавычках, `answers slowly`), и посмотри, как
> страница сменит цвет без всякой перерисовки.

<!-- try -->
```rofl
`billing` is on the page.
`cart` is on the page.
`search` is on the page.
`auth` is on the page.
`gateway` is on the page.
`billing` is shown as healthy.
`cart` is shown as healthy.
`search` is shown as healthy.
`auth` is shown as healthy.
`gateway` is shown as healthy.
```

```rofl
draw graph
never S is painted over
never S is left off
```
