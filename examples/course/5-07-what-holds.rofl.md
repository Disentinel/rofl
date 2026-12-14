---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Что держит доступ

> **Задача.** Борис перешёл из `team_pay` в `team_web`. Безопасность
> ставит тикет: «у Бориса больше не должно быть записи в
> `payments_db`». Дежурства у него остаются, и деплоить сайт ему нужно.
>
> Агент спрашивает движок `why`: почему у Бориса есть запись? Ответ
> честный и полный: Борис в `team_pay`, у `team_pay` роль `pay_writer`,
> а `pay_writer` пишет в базу. Агент убирает Бориса из `team_pay` и
> закрывает тикет. Через неделю аудит находит запись Бориса в
> `payments_db`.
>
> `why` показывает одно доказательство, а у вывода их может быть
> несколько. Здесь три. Кроме команды, Борис остался в группе ревьюеров
> платёжного кода, а у этой группы по ошибке та же роль. А ещё в 2024
> году при миграции ему выдали `pay_writer` напрямую, и все про это
> забыли. Каждый набор фактов, из которого вывод следует, называется
> его опорой. Убрать один факт из одной опоры мало: доступ держится,
> пока цела хоть одна.
>
> Модель находит две вещи. Минимальную опору, самую короткую цепочку
> фактов: это тот самый забытый прямой грант, всего два факта. И факты,
> которые стоят в каждой опоре: убери такой, и вывод падает сразу.
> Здесь он один, `pay_writer` пишет в `payments_db`. Только он держит
> запись всей команды платежей, и Анна тоже её потеряет.

Declared as facts:

- <a id="opens"></a>A holder X opens a holder Y
- <a id="revoked"></a>The step from a holder X to a holder Y is revoked
- A person P needs a holder R
- <a id="must_lose"></a>A person P must lose a holder R

Who is where:

- `borya` opens `team_pay`.
- `borya` opens `team_web`.
- `borya` opens `oncall`.
- `borya` opens `pay_reviewers`.
- `borya` opens `pay_writer`.
- `anna` opens `team_pay`.
- `anna` opens `pay_reviewers`.
- `anna` opens `oncall`.
- `kostya` opens `team_web`.
- `kostya` opens `oncall`.

What each group gives:

- `team_pay` opens `pay_writer`.
- `pay_reviewers` opens `pay_writer`.
- `pay_writer` opens `payments_db`.
- `team_web` opens `web_deployer`.
- `web_deployer` opens `web_prod`.
- `oncall` opens `pager`.

What people need:

- `borya` needs `web_prod`.
- `borya` needs `pager`.
- `borya` must lose `payments_db`.
- `anna` needs `payments_db`.
- `anna` needs `pager`.
- `kostya` needs `web_prod`.
- `kostya` needs `pager`.

<a id="now"></a>A holder X opens Y now if X opens Y, unless the step from X to Y is revoked.

<a id="reaches"></a>A holder X reaches Y if X opens Y now.

A holder X reaches Z if X opens Y now and Y reaches Z.

A person P keeps a lost access R if P must lose R and P reaches R.

A person P loses a need R if P needs R, unless P reaches R.

> Минимальную опору считает решётка: для каждого места, куда Борис
> может дойти, она держит наименьшее число фактов на пути.

<a id="fewest"></a>The fewest facts from a person P to a holder Y is N if P must lose a holder R, P opens Y now, and N is 1.

The fewest facts from P to Z is N if the fewest facts from P to Y is N1, Y opens Z now, and N is N1 + 1.

`fewest` keeps the least N for each P and Y.

> Факт стоит в каждой опоре, если без него пути нет. Модель проверяет
> это для каждого шага: ищет путь, который этот шаг обходит.

```datalog
skips(X, Y, A, B) :- now(X, Y), now(A, B), X != A.
skips(X, Y, A, B) :- now(X, Y), now(A, B), Y != B.
around(X, Y, A, B) :- skips(X, Y, A, B).
around(X, Z, A, B) :- skips(X, Y, A, B), around(Y, Z, A, B).
holds_up(A, B) :- must_lose(P, R), reaches(P, R), now(A, B), not around(P, R, A, B).
```

> Справа группы и роли. Красные стрелки ведут от Бориса к базе по всем
> трём опорам, золотая держит все опоры сразу. Под базой число фактов
> в самой короткой опоре.

A mark X is a node if X opens a holder Y.

A mark Y is a node if a holder X opens Y.

A mark X links to a mark Y if X opens Y.

A holder X is behind P if P must lose a holder R and P reaches X.

A holder P is behind P if P must lose a holder R.

A holder X is ahead of R if a person P must lose R and X reaches R.

A holder R is ahead of R if a person P must lose R.

The link from a mark X to a mark Y is tagged `route` if X opens Y now, X is behind a person P, P must lose a holder R, and Y is ahead of R.

The link from a mark X to a mark Y is tagged `cut` if the step from X to Y is revoked.

A mark P is tagged `hurt` if P loses a need R.

A mark R is tagged `kept` if a person P keeps a lost access R.

`route` is coloured `red`.

`cut` is coloured `lightgrey`.

`hurt` is coloured `orange`.

`kept` is coloured `red`.

`pillar` is coloured `gold`.

```datalog
link_tagged(A, B, pillar) :- holds_up(A, B).
subtitled(R, N) :- must_lose(P, R), fewest(P, R, N).
```

The tour:

- `hold` is titled "Три опоры одного вывода".
- The tour `hold` at its step 1 is titled "Опора, которую показал why" and says "borya, team_pay, pay_writer, payments_db. Три факта. Агент убрал первый.".
- The tour `hold` at its step 1 lights `team_pay`.
- The tour `hold` at its step 2 is titled "Ещё две" and says "Группа ревьюеров с той же ролью и прямой грант 2024 года. Прямой грант и есть минимальная опора: два факта.".
- The tour `hold` at its step 2 lights `pay_reviewers`.
- The tour `hold` at its step 2 lights `pay_writer`.
- The tour `hold` at its step 3 is titled "Факт во всех опорах" and says "pay_writer пишет в payments_db: без него нет ни одной опоры. Но на нём же стоит доступ Анны.".
- The tour `hold` at its step 3 lights `payments_db`.
- The tour `hold` at its step 3 lights `anna`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> В ячейке правка агента: Бориса убрали из `team_pay`. Запусти: база
> по-прежнему красная, Борис до неё достаёт. Под базой число 2: самая
> короткая опора цела.
>
> Отзови столько шагов, сколько нужно, и ни одним больше. Если отозвать
> золотой шаг, база погаснет, но оранжевой станет Анна: она потеряет
> нужный ей доступ. Если вычеркнуть Бориса из `oncall`, он потеряет
> пейджер. Правильный ответ: по одному шагу из каждой опоры, три
> строки.

<!-- try -->
```rofl
The step from `borya` to `team_pay` is revoked.
```

```rofl
draw graph
? P keeps a lost access R
never P keeps a lost access R
never P loses a need R
```
