---
model: js
code:
  - code/5-02/cron.js
  - code/5-02/jobs.js
  - code/5-02/db.js
reads:
  - "@table"
---

# Модель JavaScript: кого на самом деле вызывают

> **Задача.** Пятничная уборка. Агента попросили убрать мёртвый код из
> трёх файлов ночных задач: `cron.js`, `jobs.js`, `db.js`. Агент честно
> поискал по репозиторию вызовы `deleteOldCarts(`, `rebuildIndex(` и
> `sendDigest(` и не нашёл ни одного. Вывод: все три функции мёртвые,
> удаляем. Пулл-реквест на минус тридцать строк, CI зелёный (тестов на
> ночные задачи нет). В субботу корзины перестают чиститься, а поиск —
> переиндексироваться.
>
> Поиск по тексту ищет, где функцию назвали, а не где её вызвали.
> `jobs.js` кладёт две функции в массив `nightly`, а `cron.js` вызывает
> каждую из массива как `job(30)`. Имени функции рядом со скобками нет
> нигде. Зато `db.read` выглядит живой: её вызов есть в тексте, внутри
> `sendDigest`, которую не вызывает никто.
>
> Модель JavaScript (`model: js`) читает не текст, а дерево разбора и
> путь значений: какая функция попала в какой массив, какой элемент
> массива вызвали. Отношение `calls` у неё означает вызов, а не
> упоминание. Остальное дописываем сами, предложениями, как в любом
> уроке.

> Живой считается функция, до которой программа доходит: её вызывает код
> верхнего уровня файла или другая живая функция.

A thing X is a named function if X answers to some name in the code.

A function F is live if a node X calls F in the code, unless X is a named function.

A function F is live if a function G calls F in the code and G is live.

A function F is dead if F answers to some name in the code, unless F is live.

Declared as facts:

- A name N is deleted

A function F is removed if F answers to N in the code and N is deleted.

A function F is removed though live if F is removed and F is live.

A function F is dead but kept if F is dead, unless F is removed.

> Справа таблица функций, как их видит модель: кто вызывает, жива ли
> функция и что с ней делает пулл-реквест.

A row N in `called_by` has the value M if F answers to N in the code, a named function G calls F in the code, and G answers to M in the code.

A row N in `called_by` has the value "код файла" if F answers to N in the code, a node X calls F in the code, unless X is a named function.

A row N in `status` has the value "живая" if F answers to N in the code and F is live.

A row N in `status` has the value "мёртвая" if F answers to N in the code and F is dead.

A row N in `pull_request` has the value "удаляет" if N is deleted.

## Попробуй сам

> В ячейке пулл-реквест агента: три удалённые функции. Запусти, и
> проверка покажет две живые среди них. Спроси модель, что мертво на
> самом деле (`? F is dead`), и исправь список так, чтобы удалялось всё
> мёртвое и ничего живого. Подсказка: мёртвых тоже две, и одну из них
> поиск по тексту считал живой.

<!-- try -->
```rofl
"deleteOldCarts" is deleted.
"rebuildIndex" is deleted.
"sendDigest" is deleted.
```

```rofl
draw table
? F is dead
never F is removed though live
never F is dead but kept
```
