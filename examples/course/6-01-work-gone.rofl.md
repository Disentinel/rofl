---
reads:
  - "@graph"
  - "@style"
---

# Сколько работы исчезло

> **Задача.** Конец квартала. Тимлид платформы пишет отчёт и задаёт тебе
> один вопрос: «Мы полгода строили модель. Сколько работы она забрала?
> Число, пожалуйста».
>
> Спроси агента, и он ответит красиво: «по оценкам, команда экономит
> 30–40% времени на рутинных вопросах». Откуда эти проценты, он не
> скажет, потому что их нет. А скептик ответит ещё проще: «модель
> отвечает на всё, значит, забрала всё».
>
> У книги есть критерий построже (Executable Knowledge, гл. 13).
> Исполняемое знание — не уровень мудрости, а свойство представления:
> часть операций над знанием делает машина. derive, why, whynot,
> excise, check, trace. Операция исчезла из рук людей, только если у
> модели есть для неё глагол **и** в мире есть факты, над которыми его
> исполнить. Нет каталога владельцев — вопрос «кто владеет» по-прежнему
> идёт к Anna, сколько бы глаголов ни умел движок. А выбор вендора не
> исчезнет никогда: это суждение, и модель честно оставляет его людям.
>
> Ниже вопросы, которые команда задавала за квартал: сколько раз и
> сколько минут каждый стоил вручную.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- An operation O is of a verb V
- An operation O needs a table F
- <a id="asked"></a>An operation O was asked K times
- <a id="costs"></a>An operation O costs N minutes by hand
- The model has a verb V
- The world holds a table F
- <a id="gone"></a>An operation O is gone
- <a id="stays"></a>An operation O stays by hand
- <a id="hand"></a>An operation O took M minutes this quarter
- <a id="left"></a>The quarter leaves N minutes by hand
- <a id="saved"></a>The model took away N minutes

The quarter:

- `who_owns` is of `derive`.
- `who_owns` needs `owners`.
- `who_owns` was asked 40 times.
- `who_owns` costs 15 minutes by hand.
- `why_blocked` is of `why`.
- `why_blocked` needs `releases`.
- `why_blocked` was asked 25 times.
- `why_blocked` costs 30 minutes by hand.
- `what_missing` is of `whynot`.
- `what_missing` needs `releases`.
- `what_missing` was asked 20 times.
- `what_missing` costs 40 minutes by hand.
- `without_lodash` is of `excise`.
- `without_lodash` needs `deps`.
- `without_lodash` was asked 6 times.
- `without_lodash` costs 120 minutes by hand.
- `no_runbook` is of `check`.
- `no_runbook` needs `catalogues`.
- `no_runbook` was asked 12 times.
- `no_runbook` costs 20 minutes by hand.
- `who_allowed` is of `trace`.
- `who_allowed` needs `policy_history`.
- `who_allowed` was asked 8 times.
- `who_allowed` costs 60 minutes by hand.
- `which_vendor` is of `choose`.
- `which_vendor` needs `offers`.
- `which_vendor` was asked 4 times.
- `which_vendor` costs 240 minutes by hand.

> Что умеет движок и что уже лежит в мире.

The model:

- The model has `derive`.
- The model has `why`.
- The model has `whynot`.
- The model has `excise`.
- The model has `check`.
- The model has `trace`.
- The world holds `releases`.
- The world holds `deps`.
- The world holds `offers`.

> Критерий книги одним правилом: глагол есть и факты есть.

An operation O is executable if O is of a verb V, the model has V, O needs a table F, and the world holds F.

An operation O stays by hand if O was asked K times, unless O is gone.

```datalog
hand(O, M) :- asked(O, K), costs(O, N), M is N * K.
left(T) :- T is sum(M ; O : stays(O), hand(O, M)).
saved(T) :- T is sum(M ; O : gone(O), hand(O, M)).
```

> Две ошибки отчёта: записать в исчезнувшее то, что люди всё ещё делают
> руками, и не засчитать то, что модель уже делает.

An operation O is counted as gone without ground if O is gone, unless O is executable.

An operation O is not counted though done if O is executable, unless O is gone.

<!-- agent: Вот вопросы команды за квартал и что умеет модель. Какие из этих операций модель теперь делает сама, без людей? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент назвал операцию, которую модель исполнить не может,
> загорится его обещание без основания.

A thing X is promised without ground if X is named by the agent, unless X is executable.

> Справа операции квартала. Зелёная исчезла из рук людей, серая всё
> ещё делается руками; под каждой её минуты за квартал. Оранжевым то,
> чего не хватает: таблица фактов, которой нет в мире, или глагол,
> которого нет у движка. Два счётчика сверху — итог отчёта.

A mark O is a node if O was asked K times.

A mark F is a node if O needs F.

A mark V is a node if O is of V, unless the model has V.

A mark O links to a mark F if O needs F.

A mark O links to a mark V if O is of V, unless the model has V.

A mark O is subtitled M if O took M minutes this quarter.

A mark O is tagged `vanished` if O is gone.

A mark O is tagged `manual` if O stays by hand.

A mark F is tagged `missing` if O needs F, unless the world holds F.

A mark V is tagged `missing` if O is of V, unless the model has V.

A mark X is tagged `promised` if X is promised without ground.

`vanished` is coloured `limegreen`.

`manual` is coloured `lightgrey`.

`missing` is coloured `orange`.

`promised` is coloured `violet`.

```datalog
node(by_hand) :- left(_).
labelled(by_hand, "руками, минут") :- left(_).
subtitled(by_hand, T) :- left(T).
node(taken) :- saved(_).
labelled(taken, "исчезло, минут") :- saved(_).
subtitled(taken, T) :- saved(T).
```

## Попробуй сам

> В ячейке отчёт скептика: «модель отвечает на всё». Запусти: проверки
> покажут четыре операции, которые записаны в исчезнувшие без основания.
> Перепиши правило по критерию книги. Руками останется 2 280 минут из
> 4 550: исчезла почти ровно половина.
>
> Теперь самое интересное. Посмотри на `who_owns`: 600 минут руками, а
> оранжевым горит не глагол, а таблица `owners`. Движку не нужен новый глагол, ему нужен
> один факт: `The world holds \`owners\`.` Добавь его и посмотри на
> счётчики. Потом добавь каталоги runbook'ов и историю политик.
> Что останется в конце и почему это правильно?

<!-- try -->
```rofl
An operation O is gone if O was asked K times.
```

```rofl
draw graph
never O is counted as gone without ground
never O is not counted though done
```
