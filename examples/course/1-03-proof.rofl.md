# Доказательство: why и whynot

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

```datalog
imports("app.js", "cart.js").
imports("app.js", "pay.js").
imports("cart.js", "price.js").
imports("pay.js", "price.js").
imports("price.js", "util.js").
imports("admin.js", "log.js").

reaches(F, G) :- imports(F, G).
reaches(F, H) :- reaches(F, G), imports(G, H).
```

```rofl
why reaches("app.js", "util.js")
draw proof
```

## Попробуй сам

> Сделай так, чтобы admin.js доставал до cart.js, добавив один факт.
> Прямой импорт `imports("admin.js", "cart.js")` не в счёт: путь должен идти
> через log.js, до которого admin.js уже достаёт. Спроси `whynot` про
> log.js: он покажет, какого факта не хватает. Затем допиши его в ячейку.

<!-- try -->
```datalog
imports("log.js", "log-format.js").
```

```rofl
whynot reaches("log.js", "cart.js")
never task_open(T)
never shortcut(T)
```

```datalog
task_open(reach) :- not reaches("admin.js", "cart.js").
shortcut(direct) :- imports("admin.js", "cart.js").
```
