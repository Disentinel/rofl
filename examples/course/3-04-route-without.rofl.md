---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Есть ли путь мимо аудита

> **Задача.** Аудитор платёжной системы приходит раз в год с одним
> требованием: каждое списание с карты записано в журнал аудита. Борис
> из `team_pay` спрашивает тебя накануне: «`POST /checkout` ведь пишет
> аудит?»
>
> Агент открывает обработчик, видит вызов `pay`, а в `pay` первой
> строкой `audit.write(...)`. Ответ: да, пишет. Ответ верный, только
> вопрос аудитора другой. Его интересует не то, есть ли путь к аудиту, а
> то, есть ли путь к списанию мимо аудита. Это разные вопросы:
> «существует путь» и «каждый путь». На первый хватает одной найденной
> строки, на второй нужно перебрать все маршруты, включая тот, что
> срабатывает раз в сто запросов.
>
> В checkout такой маршрут есть. Если банк не ответил за пять секунд,
> срабатывает `on_timeout`, он зовёт `retry_payment`, а тот списывает
> напрямую. В прошлом месяце так прошло 1 840 списаний, и ни одного нет
> в журнале.
>
> Модель отвечает на оба вопроса сразу. `post_checkout` достаёт до
> аудита, и у него же есть маршрут к списанию, на котором аудита нет.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A function F is an entry
- A function F calls a function G

The entries:

- `post_checkout` is an entry.
- `post_refund` is an entry.
- `nightly_settle` is an entry.
- `post_cart` is an entry.

The calls:

- `post_checkout` calls `validate_cart`.
- `post_checkout` calls `pay`.
- `post_checkout` calls `on_timeout`.
- `on_timeout` calls `retry_payment`.
- `pay` calls `audit`.
- `pay` calls `charge`.
- `post_refund` calls `refund`.
- `refund` calls `audit`.
- `refund` calls `refund_card`.
- `nightly_settle` calls `settle_batch`.
- `settle_batch` calls `audit`.
- `settle_batch` calls `charge_each`.
- `charge_each` calls `charge`.
- `post_cart` calls `validate_cart`.

A function F reaches G if F calls G.

A function F reaches G if F calls H and H reaches G.

> Маршрут к списанию голый, если ни одна функция на нём не пишет аудит.
> Отрицание стоит в обоих правилах: функция, которая сама зовёт `audit`,
> прикрывает всё, что ниже неё.

A function F reaches the charge bare if F calls `charge`, unless F calls `audit`.

A function F reaches the charge bare if F calls G and G reaches the charge bare, unless F calls `audit`.

An entry E charges without audit if E is an entry and E reaches the charge bare.

> Второй способ ошибиться: писать аудит дважды. Тогда в журнале два
> списания вместо одного, и сверка с банком не сходится.

A function F audits twice if F calls `audit`, F reaches G, and G calls `audit`.

<!-- agent: Аудитор требует, чтобы каждое списание с карты (charge) было записано в журнал аудита (audit). Вот граф вызовов сервиса. Какие входные точки могут списать деньги мимо аудита? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент назовёт вход, у которого голого маршрута нет, тот загорится
> фиолетовым. Если пропустит настоящий, вход останется красным без
> фиолетового.

A thing X is flagged for nothing if X is named by the agent, unless X charges without audit.

> Справа граф вызовов. Красные стрелки ведут по голому маршруту от входа
> к списанию, золотом отмечен аудит.

A mark F is a node if F calls G.

A mark G is a node if a function F calls G.

A mark F links to a mark G if F calls G.

A function F lies on a leak if F charges without audit.

A function G lies on a leak if a function F lies on a leak, F calls G, and G reaches the charge bare.

The link from a mark F to a mark G is tagged `bare` if F lies on a leak and G lies on a leak.

The link from a mark F to a mark `charge` is tagged `bare` if F lies on a leak and F calls `charge`.

A mark E is tagged `leak` if E charges without audit.

A mark F is tagged `twice` if F audits twice.

A mark `audit` is tagged `log` if `pay` calls `audit`.

A mark X is tagged `offered` if X is flagged for nothing.

`bare` is coloured `red`.

`leak` is coloured `red`.

`twice` is coloured `orange`.

`log` is coloured `gold`.

`offered` is coloured `violet`.

The tour:

- `route` is titled "Есть путь и каждый путь".
- The tour `route` at its step 1 is titled "Путь к аудиту есть" and says "post_checkout зовёт pay, pay пишет аудит. На вопрос «есть ли путь к аудиту» ответ да.".
- The tour `route` at its step 1 lights `pay`.
- The tour `route` at its step 1 lights `audit`.
- The tour `route` at its step 2 is titled "И путь мимо него тоже" and says "Таймаут банка: on_timeout, retry_payment, charge. Ни одна функция на этом маршруте аудит не пишет.".
- The tour `route` at its step 2 lights `on_timeout`.
- The tour `route` at its step 2 lights `retry_payment`.
- The tour `route` at its step 2 lights `charge`.
- The tour `route` at its step 3 is titled "Аудит выше прикрывает ниже" and says "settle_batch пишет аудит и только потом зовёт charge_each. Ночной расчёт чист, хотя charge_each сам аудит не пишет.".
- The tour `route` at its step 3 lights `settle_batch`.
- The tour `route` at its step 3 lights `charge_each`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> В ячейке код `retry_payment`: он списывает напрямую. Запусти: вход
> `post_checkout` красный.
>
> Почини код так, чтобы ни один вход не списывал мимо аудита. Самая
> быстрая правка, `post_checkout` зовёт `audit` сам, не пройдёт: на пути
> через `pay` аудит запишется дважды, и вторая проверка покраснеет.
> Правильных правок две, подойдёт любая.

<!-- try -->
```rofl
`retry_payment` calls `charge`.
```

```rofl
draw graph
? E charges without audit
never E charges without audit
never F audits twice
```
