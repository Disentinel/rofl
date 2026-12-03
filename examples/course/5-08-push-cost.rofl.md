---
reads:
  - "@table"
  - "@style"
---

# Сколько стоит один пуш

> **Задача.** Счёт за CI в прошлом месяце: 3 700 долларов. Финансы
> спрашивают тимлида платформы, откуда столько, если у команды всего
> четыре джобы. Тимлид спрашивает агента: «Сколько стоит один пуш в
> ветку с открытым PR?»
>
> Агент открывает workflow и складывает минуты джоб: `lint` 3, `test`
> 12, `build` 6, `e2e` 20. Итого 41 минута, около 33 центов за пуш. При
> шестидесяти пушах в день это меньше 450 долларов в месяц. До счёта не
> хватает в восемь раз, и агент советует проверить, не майнит ли кто-то
> на раннерах.
>
> Агент сложил то, что написано в файлах, а платят за то, что
> запускается. Пуш в ветку с открытым PR рождает два события, `push` и
> `pull_request`, и `ci` подписан на оба: каждая его джоба идёт дважды.
> `test` гоняется по матрице на трёх системах, а минута на macOS стоит
> как десять минут на Linux, на Windows как две. Стоимость складывается
> из запусков, и модель выводит каждый запуск из того, что лежит в
> workflow.

Declared as facts:

- <a id="fires"></a>A push P fires an event E
- <a id="on"></a>A workflow W runs on an event E
- <a id="has"></a>A workflow W has a job J
- <a id="takes"></a>A job J takes M minutes
- <a id="runner"></a>A job J uses a system X
- <a id="weight"></a>A minute on a system X counts as K minutes
- <a id="job_cost"></a>A push P spends T minutes on a job J
- <a id="paid"></a>A push P costs N minutes in total
- <a id="twice"></a>A push P runs a job J twice

The pushes:

- `p_feature` fires `push_branch`.
- `p_feature` fires `pull_request`.
- `p_main` fires `push_main`.

The workflows:

- `ci` runs on `push_main`.
- `ci` has `lint`.
- `ci` has `test`.
- `ci` has `build`.
- `e2e` runs on `pull_request`.
- `e2e` has `e2e_suite`.

The jobs:

- `lint` takes 3 minutes.
- `test` takes 12 minutes.
- `build` takes 6 minutes.
- `e2e_suite` takes 20 minutes.
- `lint` uses `linux`.
- `test` uses `linux`.
- `test` uses `windows`.
- `test` uses `macos`.
- `build` uses `linux`.
- `e2e_suite` uses `linux`.

The price (GitHub counts every minute in Linux minutes):

- A minute on `linux` counts as 1 minutes.
- A minute on `windows` counts as 2 minutes.
- A minute on `macos` counts as 10 minutes.

<a id="run"></a>A push P runs J on X for E costing N if P fires E, a workflow W runs on E, W has J, J uses X, J takes M minutes, a minute on X counts as K minutes, and N is M * K.

> Сумма идёт по запускам, а не по джобам: событие и система входят в
> ключ, поэтому `test` на macOS по двум событиям даёт две строки.

```datalog
job_cost(P, T, J) :- run(P, J, _, _, _), T is sum(N ; E, X : run(P, J, X, E, N)).
paid(P, T) :- run(P, _, _, _, _), T is sum(N ; J, E, X : run(P, J, X, E, N)).
twice(P, J) :- run(P, J, X, E, _), run(P, J, X, D, _), E != D.
```

A push P tests if P runs `test` on X for E costing N.

A push P is unchecked if P fires an event E, unless P tests.

> Справа минуты одного пуша в ветку с PR по джобам, в Linux-минутах.
> Linux-минута стоит 0,8 цента.

A row J in `minutes` has the value T if `p_feature` spends T minutes on J.

The chart draws `bar` if a push P costs N minutes in total.

The channel `x` shows the column `row` as `nominal` if a push P costs N minutes in total.

The channel `y` shows the column `minutes` as `quantitative` if a push P costs N minutes in total.

## Попробуй сам

> В ячейке подписки `ci`. Запусти: пуш в ветку с PR стоит 350
> Linux-минут, 2,80 доллара. Это 41 минута агента, умноженная на матрицу
> и на два события. 60 пушей в день по 22 рабочих дня дают те самые 3
> 700 долларов.
>
> Убери двойной запуск, но так, чтобы каждый пуш хоть раз прогнал тесты:
> пуш в `main` PR не открывает. Пуш в ветку подешевеет до 185 минут,
> счёт упадёт почти вдвое. А самая дорогая полоса так и останется
> `test`: три четверти её цены даёт macOS. Это уже следующий разговор, и
> модель его тоже посчитает.

<!-- try -->
```rofl
`ci` runs on `push_branch`.
`ci` runs on `pull_request`.
```

```rofl
draw chart
? P costs N minutes in total
never P runs J twice
never P is unchecked
```
