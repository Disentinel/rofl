---
model: js
code:
  - code/5-03/routes.js
  - code/5-03/cart.js
  - code/5-03/receipt.js
  - code/5-03/price.js
reads:
  - "@table"
---

# Радиус правки: что задевает одна функция

> **Задача.** Бухгалтерия просит: цены в копейках больше не делить на
> сто в `formatPrice`, теперь туда приходят рубли. Правка в одну строку.
> Тесты всего API идут сорок минут, поэтому прогоняют только те
> обработчики, которые правка задевает. Какие?
>
> Агент ищет `formatPrice(` по репозиторию и находит один вызов, в
> `cartTotal`. Значит, тестируем `getCart`, и готово. Через час чеки
> клиентов печатают суммы в сто раз меньше: `receipt` тоже форматирует
> цены, но передаёт функцию в `map` (`.map(price.formatPrice)`), без
> скобок рядом с именем. Поиск по тексту такой вызов не видит.
>
> Модель JavaScript видит оба пути: прямой вызов (`F calls G`) и
> функцию, переданную как значение (`C passes the function G named N
> at I`). Радиус правки — это все функции, из которых изменённая
> достижима по любому из путей. Как в уроке про хранимый мир, только
> теперь граф не придуман, а прочитан из кода.

> Что задевает правка: сама функция, все, кто её вызывает, и все, кто
> передаёт её дальше как значение, и так далее вверх.

A function F is touched if F answers to "formatPrice" in the code.

A function F is touched if F calls G in the code and G is touched.

A function F is touched if F is the nearest function of a call C in the code, C passes the function G named N at I in the code, and G is touched.

Declared as facts:

- A name N is a handler
- A name N is tested

The handlers of the API:

- "getCart" is a handler.
- "getBadge" is a handler.
- "getReceipt" is a handler.
- "getHealth" is a handler.

A handler N needs a test if N is a handler, F answers to N in the code, and F is touched.

A handler N goes untested if N needs a test, unless N is tested.

A handler N is tested for nothing if N is tested, unless N needs a test.

> Справа функции и то, что о них знает модель.

A row N in `touched` has the value "да" if F answers to N in the code and F is touched.

A row N in `handler` has the value "да" if N is a handler.

A row N in `in_the_run` has the value "да" if N is tested.

## Попробуй сам

> В ячейке план агента: прогнать только `getCart`. Запусти, и проверка
> покажет обработчик, который правка задевает, а в прогон он не попал.
> Спроси модель `? N needs a test` и исправь план так, чтобы не было ни
> пропущенных обработчиков, ни лишних прогонов.

<!-- try -->
```rofl
"getCart" is tested.
```

```rofl
draw table
? F is touched
never N goes untested
never N is tested for nothing
```
