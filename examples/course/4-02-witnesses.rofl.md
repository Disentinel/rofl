---
reads:
  - "@graph"
  - "@style"
---

# Свидетели: одна правда, два доказательства

> **Задача.** Половина девятого утра. Безопасность пишет: в релиз
> `rel_2` попала сборка с подменённой зависимостью, остановить его,
> пока он не уехал в прод. И ничего лишнего: `rel_1` должен выехать по
> расписанию. Удалить можно одну запись, любую. Какую?
>
> Агент открывает чат релиза и видит: «Anna одобрила rel_2». Ответ у
> него готов: отзовите одобрение Анны. Попробуй это сделать в ячейке
> ниже. Проверка останется красной: `rel_2` по-прежнему выезжает.
> А если отозвать у Анны вообще всё, встанет и `rel_1`.
>
> Агент рассказал правдоподобную историю, как `rel_2` получил «можно».
> У движка не история, а **свидетель**: для каждого вывода он помнит, по
> какому правилу и из каких фактов тот выведен. Справа два дерева,
> `why` для `rel_2` и для `rel_1`. Удали одобрение Анны, и дерево
> `rel_2` не рассыпется, а перестроится: движок найдёт второе
> доказательство, через Boris. Сравни два дерева `rel_2`, до и после.
> Что в них осталось тем же? Это и есть запись, которую надо удалить.
> (Все доказательства сразу показывает `rofl why --all`.)
>
> Свидетели стоят памяти. В больших прогонах их можно не хранить
> (`sealed(provenance)`), и тогда движок по-прежнему ответит «да», но
> на «почему» ответить не сможет. По умолчанию они хранятся.

Declared as facts:

- A release R is approved by a person P
- A release R ran its tests in a run N
- A run N happened on a runner M
- A runner M is trusted
- A release R must be stopped
- A release R is due today

What we know:

- `rel_2` must be stopped.
- `rel_1` is due today.

A release R passed its tests if R ran its tests in a run N, N happened on a runner M, and M is trusted.

A release R can ship if R passed its tests and R is approved by a person P.

A release R ships against orders if R can ship and R must be stopped.

A release R is held for nothing if R is due today, unless R can ship.

> Справа доказательства того, что релизы могут выехать. Каждое дерево
> сверху вниз: вывод и факты, на которых он стоит.

## Попробуй сам

> Это записи релизов. Удали одну строку так, чтобы обе проверки
> держались. Сначала сделай, как советует агент: удали одобрение Анны
> для `rel_2` и запусти. Дерево `rel_2` перестроится через Boris, а
> `rel_1` останется. Верни строку на место и найди запись, которая была
> в обоих деревьях `rel_2` и которой нет в дереве `rel_1`.

<!-- try -->
```rofl
`rel_1` is approved by `anna`.
`rel_2` is approved by `anna`.
`rel_2` is approved by `boris`.
`rel_1` ran its tests in `run_6`.
`rel_2` ran its tests in `run_7`.
`run_6` happened on `runner_a`.
`run_7` happened on `runner_a`.
`runner_a` is trusted.
```

```rofl
why `rel_2` can ship
why `rel_1` can ship
draw proof
never R ships against orders
never R is held for nothing
```
