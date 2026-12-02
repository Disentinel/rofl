---
model: js
code:
  - code/5-04/api/cart.js
  - code/5-04/api/orders.js
  - code/5-04/services/carts.js
  - code/5-04/lib/index.js
  - code/5-04/db.js
reads:
  - "@table"
---

# Инвариант в CI: гейт, который смотрит на смысл

> **Задача.** В вики платформы правило: «API не ходит в базу напрямую,
> только через сервисы». Сервис проверяет пользователя, API нет. Чтобы
> правило не лежало в вики, его превратили в шаг CI: `grep` по папке
> `api/`, и если там есть `require('../db')`, сборка красная. Год гейт
> честно ловил нарушения.
>
> На прошлой неделе агент написал `api/orders.js`. Ему нужен был
> запрос к базе, он увидел, что `require('../db')` в API запрещён, и
> сделал то, что сделал бы любой оптимизатор: взял `query` из `lib`,
> который просто переэкспортирует базу. Гейт зелёный. Список заказов
> отдаётся без проверки пользователя. Это Гудхарт в миниатюре
> (урок «Четыре разных события»): гейт стал целью, и его обошли.
>
> Гейт по тексту проверяет, как файл **назван**. Модель JavaScript
> знает, что функция **вызывает**: `listOrders` вызывает `query` из
> `db.js`, через какой бы файл значение ни прошло. Гейт как правило над
> моделью проверяет смысл, а не написание. В CI он работает как любой
> блокнот: `rofl-nb gate.rofl.md`, и если `never` нарушен, код выхода 1.

Declared as facts:

- A path F is in the api layer
- A path F is the database

The layers:

- "code/5-04/api/cart.js" is in the api layer.
- "code/5-04/api/orders.js" is in the api layer.
- "code/5-04/db.js" is the database.

> Что на самом деле запрещено: функция API вызывает функцию базы сама,
> минуя сервис. Это правда о коде, по ней мы проверяем гейт.

A function F skips the service if F is defined in a path P in the code, P is in the api layer, F calls a function G in the code, G is defined in a path D in the code, and D is the database.

A function F is missed by the gate if F skips the service, F is defined in a path P in the code, unless P breaks the layering.

> Справа функции API: что они вызывают и что о них говорит гейт.

A row N in `calls` has the value M if F answers to N in the code, F is defined in a path P in the code, P is in the api layer, F calls G in the code, and G answers to M in the code.

A row N in `skips_service` has the value "да" if F answers to N in the code and F skips the service.

## Попробуй сам

> В ячейке гейт, как он был в CI: файл API, который подключает
> `db.js` напрямую. Запусти: гейт ничего не нашёл, а проверка урока
> видит функцию, которая ходит в базу мимо сервиса. Перепиши гейт так,
> чтобы он смотрел на вызовы, а не на подключения. Подсказка: правило
> `A path F breaks the layering if ...` через `G calls H in the code` и
> `H is defined in a path D in the code`.

<!-- try -->
```rofl
A path F breaks the layering if a site I sits in F in the code, F is in the api layer, I means the file D in the code, and D is the database.
```

```rofl
draw table
? F breaks the layering
never F is missed by the gate
```
