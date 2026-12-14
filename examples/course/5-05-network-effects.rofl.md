---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Эффект за сетью

> **Задача.** В пятницу с 22:00 до 23:00 SMS-провайдер переезжает в
> другой дата-центр, и SMS не уходят. Дима из `team_web` должен повесить
> баннер на те кнопки сайта, которые в этот час сломаются. «Какие
> публичные эндпоинты шлют SMS?»
>
> Агенту дают репозиторий `web`. Он честно ищет `sms` и не находит
> ничего: `web` сам SMS не шлёт. Ответ: ни одна кнопка не пострадает.
> Ответ верный для одного репозитория и неверный для компании. `web`
> зовёт `auth` по HTTP, `orders` кладёт событие в очередь, а `notify`
> его читает и шлёт SMS. Каждый такой шаг в коде выглядит как строка:
> путь запроса или имя топика. Вызова функции нет, и поиск по вызовам
> через него не проходит.
>
> Модель соединяет сервисы так же, как их соединяет сеть. HTTP-запрос
> ведёт к тому обработчику, который объявил этот маршрут. Публикация
> ведёт к тем, кто подписан на этот топик. Дальше это обычная
> достижимость, только граница сервиса для неё больше не стена.
>
> Трассировка за неделю видела SMS после двух кнопок: вход и отгрузка.
> Модель находит третью, и её ни в каком логе нет.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- <a id="lives"></a>A function F lives in a service S
- A function F calls a function G
- A function F requests a route R
- A route R is handled by a function H
- A function F publishes to a topic T
- A function H listens to a topic T
- A function F does an effect X
- A route R is public
- A route R was seen doing an effect X

The services:

- `web_login` lives in `web`.
- `web_checkout` lives in `web`.
- `web_cancel` lives in `web`.
- `web_ship` lives in `web`.
- `web_cart` lives in `web`.
- `send_otp` lives in `auth`.
- `create_order` lives in `orders`.
- `save_order` lives in `orders`.
- `cancel_order` lives in `orders`.
- `ship_order` lives in `orders`.
- `charge_card` lives in `payments`.
- `refund_card` lives in `payments`.
- `on_created` lives in `notify`.
- `on_cancelled` lives in `notify`.
- `on_shipped` lives in `notify`.
- `send_email` lives in `notify`.
- `send_sms` lives in `notify`.

The public routes:

- `post_login` is public.
- `post_checkout` is public.
- `post_cancel` is public.
- `post_ship` is public.
- `get_cart` is public.
- `post_login` is handled by `web_login`.
- `post_checkout` is handled by `web_checkout`.
- `post_cancel` is handled by `web_cancel`.
- `post_ship` is handled by `web_ship`.
- `get_cart` is handled by `web_cart`.

The internal routes:

- `auth_otp` is handled by `send_otp`.
- `orders_create` is handled by `create_order`.
- `orders_cancel` is handled by `cancel_order`.
- `orders_ship` is handled by `ship_order`.
- `payments_charge` is handled by `charge_card`.
- `payments_refund` is handled by `refund_card`.

What the code does:

- `web_login` requests `auth_otp`.
- `web_checkout` requests `orders_create`.
- `web_cancel` requests `orders_cancel`.
- `web_ship` requests `orders_ship`.
- `create_order` calls `save_order`.
- `create_order` requests `payments_charge`.
- `create_order` publishes to `order_created`.
- `cancel_order` requests `payments_refund`.
- `cancel_order` publishes to `order_cancelled`.
- `ship_order` publishes to `order_shipped`.
- `on_created` listens to `order_created`.
- `on_cancelled` listens to `order_cancelled`.
- `on_shipped` listens to `order_shipped`.
- `on_created` calls `send_email`.
- `on_cancelled` calls `send_email`.
- `on_cancelled` calls `send_sms`.
- `on_shipped` calls `send_sms`.
- `send_otp` does `sms`.
- `send_sms` does `sms`.
- `send_email` does `email`.
- `charge_card` does `card`.
- `refund_card` does `card`.
- `save_order` does `orders_db`.

What the traces saw in a week:

- `post_login` was seen doing `sms`.
- `post_ship` was seen doing `sms`.
- `post_checkout` was seen doing `email`.

A function F reaches G if F leads to G.

A function F reaches G if F leads to H and H reaches G.

A route R can do an effect X if R is public, R is handled by H, and H does X.

A route R can do an effect X if R is public, R is handled by H, H reaches G, and G does X.

> Модель должна объяснить всё, что видела трассировка. Наблюдение,
> которого модель не выводит, значит, что в ней нет какой-то дороги.

A route R is unexplained if R was seen doing an effect X, unless R can do X.

A route R goes dark if R can do `sms`.

<!-- agent: В пятницу на час отключают SMS-провайдера. Вот сервисы Shopline, их HTTP-маршруты, очереди и вызовы. Какие публичные маршруты (post_login, post_checkout, post_cancel, post_ship, get_cart) в этот час не смогут отработать, потому что где-то по цепочке шлют SMS? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент назовёт маршрут, который SMS не шлёт, тот загорится
> фиолетовым.

A thing X is bannered for nothing if X is named by the agent, unless X goes dark.

> Справа функции, под каждой имя её сервиса (обработчики сайта живут в `web`). Синие стрелки идут по
> HTTP, зелёные через очередь. Красным отмечены входы, которые в пятницу
> останутся без SMS.

A mark F is a node if F lives in a service S.

A mark F links to a mark G if F leads to G.

The link from a mark F to a mark H is tagged `http` if F requests a route R and R is handled by H.

The link from a mark F to a mark H is tagged `queue` if F publishes to a topic T and H listens to T.

A mark H is tagged `dark` if a route R is handled by H and R goes dark.

A mark F is tagged `sms` if F does `sms`.

A mark X is tagged `offered` if X is bannered for nothing.

A mark H is subtitled "нет в логах" if a route R is handled by H, R goes dark, unless R was seen doing `sms`.

`http` is coloured `royalblue`.

`queue` is coloured `seagreen`.

`dark` is coloured `red`.

`sms` is coloured `gold`.

`offered` is coloured `violet`.

The tour:

- `net` is titled "Три дороги к SMS".
- The tour `net` at its step 1 is titled "Вход: один шаг по HTTP" and says "web_login запрашивает auth_otp, маршрут обрабатывает send_otp, и тот шлёт SMS. В репозитории web этого не видно.".
- The tour `net` at its step 1 lights `web_login`.
- The tour `net` at its step 1 lights `send_otp`.
- The tour `net` at its step 2 is titled "Отгрузка: HTTP и очередь" and says "ship_order кладёт событие в order_shipped, on_shipped его читает и шлёт SMS.".
- The tour `net` at its step 2 lights `web_ship`.
- The tour `net` at its step 2 lights `ship_order`.
- The tour `net` at its step 2 lights `on_shipped`.
- The tour `net` at its step 3 is titled "Отмена: дорога, которой нет в логах" and says "Отмену за неделю трассировки никто не делал, поэтому SMS после неё в логах нет. Модель находит дорогу по коду, а не по тому, что случилось.".
- The tour `net` at its step 3 lights `web_cancel`.
- The tour `net` at its step 3 lights `cancel_order`.
- The tour `net` at its step 3 lights `on_cancelled`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
subtitled(F, S) :- lives(F, S), S != web.
```

## Попробуй сам

> В ячейке модель видит только вызовы функций, как агент, который читал
> один репозиторий. Запусти: ни один вход не горит красным, а все три
> наблюдения трассировки модель объяснить не может.
>
> Добавь два правила: запрос ведёт к обработчику своего маршрута, а
> публикация к подписчикам своего топика. После первого правила
> останутся необъяснёнными отгрузка и письмо после оформления заказа:
> обе дороги идут через очередь. После второго красными станут три
> входа, и на одном из них появится «нет в логах».

<!-- try -->
```rofl
A function F leads to G if F calls G.
```

```rofl
draw graph
? R goes dark
never R is unexplained
```
