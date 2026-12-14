---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Знание, которое ничего не делает

> **Задача.** Первая неделя в Shopline. Тимлид кидает ссылку на wiki:
> «Тут правила компании и наши решения. Глянь, что у нас сейчас
> нарушено». Правил два. У каждого сервиса в проде должен быть владелец.
> Решение держится, пока верна его посылка: кэш для корзины держим,
> потому что на неё идёт больше тысячи запросов в секунду.
>
> Скорее всего, ты закинул бы вопрос агенту. Так и сделай: кнопка ниже
> отправит Claude вопрос тимлида и всё, что лежит в wiki и мониторинге.
> Больше агент ничего не получает, и от него ничего не спрятано.

Declared as facts:

- A service S runs in production
- A team T owns a service S
- A decision D rests on a premise P
- A service S takes N requests per second
- A premise P is measured on a service S above L
- A decision D is revisited
- A thing X is named by the agent
- A question Q was put to the agent

What runs in production:

- `billing` runs in production.
- `cart` runs in production.
- `search` runs in production.

The decisions:

- `keep_cache` rests on `high_load`.
- `high_load` is measured on `cart` above 1000.

A service S has an owner if a team T owns S.

A service S breaks the owner rule if S runs in production, unless S has an owner.

A premise P holds if P is measured on a service S above L and S takes N requests per second and N > L.

A decision D is stale if D rests on a premise P, unless P holds, unless D is revisited.

<!-- agent: Что у нас сейчас нарушает правила компании? Назови сервисы и решения. -->
```rofl
% the agent has not been asked yet
```

> Пример маленький, и агент, скорее всего, ответил верно. Беда в другом:
> его ответ снят в тот день, когда его спросили. Модель хранит само
> правило и пересчитывает его, как только меняются факты. Ниже ответ
> агента записан фактами, и модель сверяет его с миром.

A thing X is a finding if X breaks the owner rule.

A thing X is a finding if X is stale.

A thing X is missed by the agent if X is a finding and some question was put to the agent, unless X is named by the agent.

A thing X is an outdated claim if X is named by the agent, unless X is a finding.

> Справа сервисы, решение и его посылка. Красным отмечено то, что модель
> вывела сама. Подпись под узлом показывает, что сказал агент: «да»,
> «пропущено» или «устарело». Фиолетовым отмечен его ответ, который мир
> уже опроверг.

A mark S is a node if S runs in production.

A mark D is a node if D rests on a premise P.

A mark P is a node if a decision D rests on P.

A mark D links to a mark P if D rests on P.

A mark X is tagged `alarm` if X is a finding.

A mark X is subtitled "агент: да" if X is named by the agent and X is a finding.

A mark X is subtitled "устарело" if X is an outdated claim.

A mark X is tagged `outdated` if X is an outdated claim.

A mark X is subtitled "пропущено" if X is missed by the agent.

`alarm` is coloured `red`.

`outdated` is coloured `violet`.

The tour:

- `inert` is titled "Знание, которое поднимает руку".
- The tour `inert` is told in captions.
- The tour `inert` at its step 1 is titled "Правило" and says "У каждого сервиса в проде должен быть владелец. У billing его нет: модель сама выводит нарушение.".
- The tour `inert` at its step 1 lights `billing`.
- The tour `inert` at its step 2 is titled "Решение" and says "Кэш держим из-за высокой нагрузки. Нагрузка 200 запросов в секунду: решение держится на посылке, которой больше нет.".
- The tour `inert` at its step 2 lights `keep_cache`.
- The tour `inert` at its step 2 lights `high_load`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Ниже то, что сейчас лежит в реестре и мониторинге. Прошла неделя:
> billing передали команде `team_pay`, а решение про кэш пересмотрели.
> Запиши это. Модель пересчитается, и обе проверки загорятся зелёным.
> Ответ агента остался прежним, и справа видно, где он устарел. Чтобы
> агент узнал о переменах, его надо спросить снова, а для этого кто-то
> должен заметить, что пора.
>
> Записанное знание обычно ничего не делает: ADR молчит, когда его
> причина исчезла. Здесь устаревшее решение замечает модель, и не нужно,
> чтобы кто-то вовремя о нём вспомнил (Executable Knowledge, гл. 0).

<!-- try -->
```rofl
`team_cart` owns `cart`.
`team_search` owns `search`.
`cart` takes 200 requests per second.
```

```rofl
draw graph
? X is missed by the agent
? X is an outdated claim
never S breaks the owner rule
never D is stale
```
