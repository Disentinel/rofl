# Доказательство: why и whynot

> **Задача.** На ревью спрашивают: «Почему util.js оказался в бандле
> app.js? И почему log.js точно не тянет cart.js?» Агент ответит
> уверенно. Чтобы проверить его ответ, придётся пройти по импортам самому.
> А что, если ответ сам несёт свою проверку?
>
> Ответ ROFL можно проверить. Движок помнит, из каких фактов и по какому
> правилу выведен каждый вывод, и `why` показывает это дерево целиком:
> вывод наверху, под ним то, на чём он стоит, и так до фактов, которые
> никто не выводил, а просто дали. Справа дерево для «app.js достаёт до
> util.js». Каждую ветку можно сверить с кодом.
>
> На «нет» есть свой вопрос, `whynot`. Он не говорит просто «нет». Он
> показывает правило, которое могло бы дать «да», и ближайшее условие,
> на котором оно остановилось: факт, которого нет, и которого не выводит
> ни одно правило. Это место обрыва.
>
> Отсюда главное свойство ROFL: ему не надо верить на слово. Ответ «да»
> приходит с цепочкой, ответ «нет» с местом, где цепочка рвётся.

Declared as facts:

- A file F uses a file G

What uses what:

- "app.js" uses "cart.js".
- "app.js" uses "pay.js".
- "cart.js" uses "price.js".
- "pay.js" uses "price.js".
- "price.js" uses "util.js".
- "admin.js" uses "log.js".

A file F reaches a file G if F uses G.

A file F reaches a file H if F reaches a file G and G uses H.

```rofl
why "app.js" reaches "util.js"
draw proof
```

## Попробуй сам

> Сделай так, чтобы admin.js доставал до cart.js, добавив один факт.
> Прямой импорт `"admin.js" uses "cart.js".` не в счёт: путь должен идти
> через log.js, до которого admin.js уже достаёт. Спроси `whynot` про
> log.js: он покажет, какого факта не хватает. Затем допиши его в ячейку.

<!-- try -->
```rofl
"log.js" uses "format.js".
```

```rofl
whynot "log.js" reaches "cart.js"
never T is open
never T is a shortcut
```

Declared as facts:

- A task T is open
- A move T is a shortcut

`reach` is open unless "admin.js" reaches "cart.js".

`direct` is a shortcut if "admin.js" uses "cart.js".
