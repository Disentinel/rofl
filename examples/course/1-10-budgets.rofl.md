---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Бюджеты: честное «не успел»

> **Задача.** Пятница, 18:40. Тимлид: «Кто у нас вызывает `charge()`?
> Хочу поменять ей сигнатуру до выходных». Ты отдаёшь вопрос агенту.
> Агент двадцать минут читает репозиторий и отвечает уверенно: «два
> места, `checkout.js` и `refund.js`». Ты меняешь сигнатуру, CI зелёный,
> в субботу падает ночной биллинг. Третий вызов жил в `nightly.js`, до
> которого агент не дочитал: кончилось окно контекста.
>
> Ответ был не ложным. Он был **неполным** и не сказал об этом. Неполный
> ответ, который выглядит как полный, хуже, чем «не знаю».
>
> У движка ROFL тоже есть предел: бюджет шагов и память. Разница в том,
> что, упёршись в предел, он говорит об этом в самом ответе. Вот
> настоящий вывод `rofl ask` с бюджетом в 1000 шагов на модели магазина:
>
> `[partial answer: the rows below may be short of the whole answer]` …
> `[partial: the step budget of 1000 steps was spent; --budget sets it, a larger one goes further]`,
> и код выхода 5 вместо 0. Это пример для запуска у себя: в странице
> бюджет не задаётся.
>
> Здесь то же самое в малом. Модель знает, какие файлы прочитаны, и
> поэтому знает, где её ответ может быть короче правды.

Declared as facts:

- A file F is in the repository
- A file F was read
- A function G is called in a file F

The repository:

- "checkout.js" is in the repository.
- "refund.js" is in the repository.
- "nightly.js" is in the repository.
- "admin.js" is in the repository.

What was read before the budget ran out:

- "checkout.js" was read.
- "refund.js" was read.

> Вызов виден, только если файл прочитан. Это и есть ответ агента: всё,
> что нашлось в прочитанном.

A file F calls the charge if F was read and `charge` is called in F.

> А вот что модель добавляет к ответу: непрочитанный файл может
> скрывать вызов. Пока такие файлы есть, ответ «два места» помечен как
> возможно неполный.

A file F is unread if F is in the repository, unless F was read.

A file F might hide a call if F is unread.

> Справа файлы. Зелёные прочитаны, серые нет. Красный — найденный вызов.

A mark F is a node if F is in the repository.

A mark F is tagged `seen` if F was read, unless F calls the charge.

A mark F is tagged `blindspot` if F might hide a call.

A mark F is tagged `alarm` if F calls the charge.

`seen` is coloured `honeydew`.

`blindspot` is coloured `lightgrey`.

`alarm` is coloured `red`.

The tour:

- `budget` is titled "Ответ и его края".
- The tour `budget` is told in captions.
- The tour `budget` at its step 1 is titled "Что нашлось" and says "В прочитанном два вызова: checkout.js и refund.js. Агент на этом и остановился.".
- The tour `budget` at its step 1 lights "checkout.js".
- The tour `budget` at its step 1 lights "refund.js".
- The tour `budget` at its step 2 is titled "Чего не видно" and says "nightly.js и admin.js не прочитаны. Модель не говорит «там вызовов нет»: она говорит «туда я не смотрела».".
- The tour `budget` at its step 2 lights "nightly.js".
- The tour `budget` at its step 2 lights "admin.js".

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Ниже то, что нашлось в прочитанных файлах. Дочитай репозиторий:
> отметь, что `nightly.js` и `admin.js` прочитаны, и запиши, что нашлось
> внутри (`charge` вызывается в "nightly.js"). Серое исчезнет, ответ
> станет полным, и в нём окажется третий вызов, тот самый, субботний.

<!-- try -->
```rofl
`charge` is called in "checkout.js".
`charge` is called in "refund.js".
```

```rofl
draw graph
? F calls the charge
? F might hide a call
never F might hide a call
```
