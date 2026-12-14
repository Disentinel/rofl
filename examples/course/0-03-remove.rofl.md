---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Убери компонент

> **Задача.** Тимлид пишет в чат: «Анна со следующей недели в отпуске на
> месяц, а wiki мы как раз отключаем. Что у нас встанет?» Работу команды
> держат люди и инструменты: Анна знает владельцев сервисов, трекер
> хранит баги, git хранит историю изменений. Ниже записано, кто что
> держит и какой работе что нужно.
>
> Первая мысль: спросить агента. Спроси.

Declared as facts:

- A component C holds a piece K
- An operation O needs a piece K
- A component C is removed
- A thing X is named by the agent
- A question Q was put to the agent

Who holds what:

- `anna` holds `service_owners`.
- `wiki` holds `decision_history`.
- `tracker` holds `open_bugs`.
- `git` holds `change_history`.

What the work needs:

- `onboarding` needs `decision_history`.
- `onboarding` needs `service_owners`.
- `triage` needs `open_bugs`.
- `triage` needs `service_owners`.
- `release` needs `open_bugs`.
- `release` needs `change_history`.

A piece K is kept if a component C holds K, unless C is removed.

An operation O is lost if O needs a piece K, unless K is kept.

<!-- agent: Anna уходит в отпуск на месяц, а wiki мы отключаем. Какая работа встанет? Назови операции. -->
```rofl
% the agent has not been asked yet
```

> Спорить о том, кто думает, человек, IDE или команда, бесполезно.
> Проверить можно другое: какие операции система потеряет, если убрать
> компонент (Executable Knowledge, гл. 1; Кларк, Хатчинс). Агент
> отвечает на тот вопрос, который ему задали, и про тот день, когда
> задали. Модель отвечает на него при любом составе компонентов.

A thing X is missed by the agent if X is lost and some question was put to the agent, unless X is named by the agent.

A thing X is an outdated claim if X is named by the agent, unless X is lost.

> На картинке справа компоненты слева, работа справа. Стрелка значит,
> что компонент держит то, без чего работа не идёт. Убранный компонент
> серый, потерянная работа красная. Подпись под узлом показывает, что
> сказал агент.

A mark C is a node if C holds a piece K.

A mark O is a node if O needs a piece K.

A mark C links to a mark O if C holds a piece K and O needs K.

A mark C is tagged `off` if C is removed.

A mark O is tagged `alarm` if O is lost.

A mark X is subtitled "агент: да" if X is named by the agent and X is lost.

A mark X is subtitled "пропущено" if X is missed by the agent.

A mark X is subtitled "устарело" if X is an outdated claim.

A mark X is tagged `outdated` if X is an outdated claim.

`alarm` is coloured `red`.

`off` is coloured `lightgrey`.

`outdated` is coloured `violet`.

The tour:

- `remove` is titled "Что держит каждый компонент".
- The tour `remove` is told in captions.
- The tour `remove` at its step 1 is titled "Anna" and says "Анна одна знает владельцев сервисов. Без неё встанут и онбординг, и разбор багов.".
- The tour `remove` at its step 1 lights `anna`.
- The tour `remove` at its step 1 lights `onboarding`.
- The tour `remove` at its step 1 lights `triage`.
- The tour `remove` at its step 2 is titled "Трекер" and says "Трекер держит открытые баги: на нём стоят разбор и релиз.".
- The tour `remove` at its step 2 lights `tracker`.
- The tour `remove` at its step 2 lights `triage`.
- The tour `remove` at its step 2 lights `release`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Сейчас убраны и wiki, и Анна, как в вопросе тимлида. Сделай так, чтобы
> система пережила месяц: пусть историю решений держит ещё кто-то,
> например `git`, а список владельцев сервисов, например `tracker`.
> Красное погаснет. Ответ агента останется прежним: он говорил про мир,
> которого уже нет.

<!-- try -->
```rofl
`wiki` is removed.
`anna` is removed.
```

```rofl
draw graph
? O is lost
? X is missed by the agent
? X is an outdated claim
never O is lost
```
