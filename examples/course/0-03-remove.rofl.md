---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Убери компонент

> Кто думает: человек, IDE, команда, карта на мостике? Спорить о глаголе
> бесполезно. Проверяемый вопрос другой: если убрать компонент, какие
> операции система потеряет или насколько они подорожают? Уберите Git
> из большой разработки, общий трекер задач, карту у штурмана, и ничего
> мистического не случится. Просто часть задач станет дорогой или
> невозможной (Executable Knowledge, гл. 1; Кларк, Хатчинс).
>
> Знание команды разложено по людям и инструментам. Ниже записано, кто
> что держит и какой работе что нужно. Убрать компонент — значит сказать
> одну строчку, а что потеряно, модель выведет сама.

Declared as facts:

- A component C holds a piece K
- An operation O needs a piece K
- A component C is removed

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

> Справа компоненты слева, работа справа. Стрелка — компонент держит
> что-то, без чего работа не идёт. Убранный компонент серый, потерянная
> работа красная.

A mark C is a node if C holds a piece K.

A mark O is a node if O needs a piece K.

A mark C links to a mark O if C holds a piece K and O needs K.

A mark C is tagged `gone` if C is removed.

A mark O is tagged `alarm` if O is lost.

`alarm` is coloured `red`.

The tour:

- `remove` is titled "Что держит каждый компонент".
- The tour `remove` is told in captions.
- The tour `remove` at its step 1 is titled "Anna" and says "Anna одна знает владельцев сервисов. Без неё встанут и онбординг, и разбор багов.".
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

> Wiki уже убрана, и онбординг потерян: историю решений больше никто не
> держит. Сделай так, чтобы система пережила потерю: пусть историю
> решений держит ещё кто-то, например `git`. Потом убери `anna` и
> посмотри, что станет красным, и почини это так же.

<!-- try -->
```rofl
`wiki` is removed.
```

```rofl
draw graph
? O is lost
never O is lost
```
