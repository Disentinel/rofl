---
reads:
  - "@graph"
  - "@style"
---

# Хранимый мир и правка

> **Задача.** Агент правит один файл из 11 100 и сразу спрашивает
> модель ещё раз: «ничего не сломал?». Первый полный расчёт такой
> модели идёт минуты. Если каждая правка стоит столько же, агент
> будет ждать дольше, чем писал код. А если спросить другого агента,
> тот прочтёт весь репозиторий заново: каждый вопрос стоит как весь мир.
>
> У движка есть хранимый мир. После первого расчёта ответ лежит на
> диске вместе со свидетелями, и тот же вопрос по тем же файлам
> отвечается без расчёта. А правка одного файла пересчитывает не всё,
> а только то, что из этого файла выводилось: его конус. Остальное
> лежит нетронутым.
>
> Мы померили это у себя, на дереве импортов из 100 000 файлов в 400
> томах (это тяжёлый пример, его запускают локально, `rofl ask`, Rust,
> release):
>
> | что | время |
> |---|---|
> | первый расчёт | 3,4 с |
> | тот же вопрос ещё раз | 0,29 с |
> | правка одного файла | 1,4–1,6 с |
>
> Правка вышла не в 12 раз дешевле, а только в два с лишним. Куда ушло
> время? Движок честно пишет на stderr: из 1,5 с на открытие
> хранимого мира ушло 1,2 с, а выводов пересчитано ноль. Цена правки
> сейчас — чтение мира с диска, а не счёт. Это и есть следующий рычаг.
>
> Здесь, на странице, посчитаем сам конус: что нужно пересчитать после
> правки файла, а что можно не трогать.

Declared as facts:

- A file F uses a file G
- A file F is edited

The imports:

- "app.js" uses "cart.js".
- "app.js" uses "pay.js".
- "cart.js" uses "price.js".
- "price.js" uses "util.js".
- "pay.js" uses "bank.js".
- "pay.js" uses "util.js".
- "admin.js" uses "log.js".
- "log.js" uses "fmt.js".

A file F reaches a file G if F uses G.

A file F reaches a file H if F reaches a file G and G uses H.

A file F is listed if F uses a file G.

A file G is listed if a file F uses G.

> Что выводится из файла: всё, что достаёт до него, и он сам. Ответы
> про остальные файлы из его фактов не выводились, правка их не
> касается.

A file F depends on the edit if a file X is edited and F reaches X.

A file F depends on the edit if F is edited.

A file F is recomputed for nothing if F is recomputed, unless F depends on the edit.

A file F is left stale if F depends on the edit, unless F is recomputed.

> Справа файлы. Оранжевые пересчитываются, серые лежат как были.
> Красные пересчитаны зря.

A mark F is a node if F is listed.

A mark F links to a mark G if F uses G.

A mark F is tagged `redo` if F is recomputed, unless F is recomputed for nothing.

A mark F is tagged `kept` if F is listed, unless F is recomputed.

A mark F is tagged `wasted` if F is recomputed for nothing.

A mark F is subtitled "правка" if F is edited.

`redo` is coloured `orange`.

`kept` is coloured `lightgrey`.

`wasted` is coloured `red`.

## Попробуй сам

> Агент поправил `util.js`. Сейчас в ячейке наивный ответ: пересчитать
> всё. Это честно, но дорого, и проверка покажет четыре файла,
> пересчитанных зря. Замени правило так, чтобы пересчитывалось только
> то, что зависит от правки (`F depends on the edit`). Потом поправь
> вместо `util.js` файл `app.js` или `fmt.js` и посмотри, как меняется
> конус. Файл, который подключают все, тянет за собой пол-проекта;
> файл, который не подключает никто, пересчитывает только себя.

<!-- try -->
```rofl
"util.js" is edited.
A file F is recomputed if F is listed.
```

```rofl
draw graph
? F is recomputed
never F is recomputed for nothing
never F is left stale
```
