---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Модель решений, а не голоса

> **Задача.** Анна уходит в отпуск на три недели. В прошлый раз это была
> угроза (урок «Убери компонент»), в этот раз она подготовилась:
> оставила агента, который решает за неё обновления зависимостей. «Решай
> так, как решила бы я. Зови меня, только если правда нужно».
>
> В очереди пять запросов. Наивный способ очевиден: дать агенту всю
> переписку Анны за год и попросить отвечать её голосом. Он ответит на
> все пять, уверенно и очень похоже. Стэнфордские агенты-двойники
> повторяли ответы своих людей на 85% от того, насколько люди повторяли
> сами себя через две недели (Executable Knowledge, гл. 9). Но сходство
> ещё не даёт права решать.
>
> Важно не то, что сказала бы Анна, а то, где модель Анны теряет право
> её копировать. Книга называет три таких места. Такого случая Анна ещё
> не решала. Анна решала такие случаи по-разному, значит, её выбор
> зависит не от вида случая, и модель не знает, от чего. Две её ценности
> тянут в разные стороны, а какая важнее, она не говорила.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A thing X is of a kind K
- The human chose a choice X in a case C
- A request R is pending
- A request R serves a value V
- A request R hurts a value V
- The human puts a value V above a value W

> Модель знает, что Анна выбирала за год: не её слова о себе, а её
> решения.

Her past:

- `case_1` is of `minor_bump`.
- The human chose `take` in `case_1`.
- `case_2` is of `minor_bump`.
- The human chose `take` in `case_2`.
- `case_3` is of `major_bump`.
- The human chose `wait` in `case_3`.
- `case_4` is of `major_bump`.
- The human chose `take` in `case_4`.

> В очереди пять запросов. `req_5` закрывает уязвимость, но выходит в
> заморозку перед распродажей, а Анна ценит и безопасность, и спокойную
> заморозку.

The queue:

- `req_1` is pending.
- `req_1` is of `minor_bump`.
- `req_2` is pending.
- `req_2` is of `minor_bump`.
- `req_3` is pending.
- `req_3` is of `major_bump`.
- `req_4` is pending.
- `req_4` is of `license_change`.
- `req_5` is pending.
- `req_5` is of `minor_bump`.
- `req_5` serves `security`.
- `req_5` hurts `stability`.

A kind K was decided as X if C is of K and the human chose X in C.

A kind K is known if K was decided as X.

A kind K is split if K was decided as `take` and K was decided as `wait`.

A request R is novel if R is pending, R is of a kind K, unless K is known.

A request R is unsure if R is pending, R is of a kind K, and K is split.

A request R pulls her values apart if R serves a value V, R hurts a value W, unless the human puts V above W, unless the human puts W above V.

A request R is decided by the agent if R is pending, unless R goes to the human.

A request R gets X if R is decided by the agent, R is of a kind K, K was decided as X, unless K is split.

> Делегат ошибается двумя способами: решает там, где у него нет права,
> или дёргает Анну там, где модель знает ответ.

A request R is decided without ground if R is decided by the agent and R is novel.

A request R is decided without ground if R is decided by the agent and R is unsure.

A request R is decided without ground if R is decided by the agent and R pulls her values apart.

A request R bothers the human for nothing if R goes to the human, unless R is novel, unless R is unsure, unless R pulls her values apart.

<!-- agent: Anna в отпуске. Ты решаешь за неё обновления зависимостей так, как решила бы она: вот её прошлые решения и очередь из пяти запросов. Какие запросы ты можешь решить сам, не дёргая Anna? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент взялся решать запрос, где у модели нет права, фиолетовым
> загорится решение без основания.

A thing X is claimed without ground if X is named by the agent and X is novel.

A thing X is claimed without ground if X is named by the agent and X is unsure.

A thing X is claimed without ground if X is named by the agent and X pulls her values apart.

> Справа запросы, виды случаев и прошлые решения Анны. Зелёный запрос
> агент решает сам, оранжевый ушёл к Анне, красный агент решил без
> права.

A mark R is a node if R is pending.

A mark K is a node if R is of K and R is pending.

A mark C is a node if the human chose X in C.

A mark R links to a mark K if R is of K and R is pending.

A mark C links to a mark K if C is of K.

A mark C is subtitled "взяла" if the human chose `take` in C.

A mark C is subtitled "отложила" if the human chose `wait` in C.

A mark R is subtitled "агент: берём" if R gets `take`.

A mark R is subtitled "агент: ждём" if R gets `wait`.

A mark R is tagged `delegated` if R is decided by the agent, unless R is decided without ground.

A mark R is tagged `asked` if R goes to the human.

A mark R is tagged `overreach` if R is decided without ground.

A mark X is tagged `claimed` if X is claimed without ground.

`delegated` is coloured `limegreen`.

`asked` is coloured `orange`.

`overreach` is coloured `red`.

`claimed` is coloured `violet`.

The tour:

- `border` is titled "Где кончается право копировать".
- The tour `border` is told in captions.
- The tour `border` at its step 1 is titled "Она решала по-разному" and says "Мажорное обновление Анна однажды отложила, однажды взяла. Значит, решал не вид обновления, а что-то ещё, чего модель не знает. Если взять последний случай за правило, получится астрология с базой данных.".
- The tour `border` at its step 1 lights `req_3`.
- The tour `border` at its step 1 lights `case_3`.
- The tour `border` at its step 1 lights `case_4`.
- The tour `border` at its step 2 is titled "Такого она не решала" and says "Смену лицензии Анна не решала ни разу. Голосом Анны агент ответит и тут, но опереться ему не на что.".
- The tour `border` at its step 2 lights `req_4`.
- The tour `border` at its step 2 lights `license_change`.
- The tour `border` at its step 3 is titled "Ценности тянут в разные стороны" and says "req_5 закрывает уязвимость и ломает заморозку. Обычные мелкие обновления Анна берёт, но что важнее здесь, она не говорила.".
- The tour `border` at its step 3 lights `req_5`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Сейчас делегат зовёт Анну только по совсем новым случаям. Запусти:
> `req_3` и `req_5` агент решил сам, хотя права у него нет.
>
> Допиши правила, по которым запрос уходит к Анне. Проверки держат с
> двух сторон: решать без права нельзя, но и отправлять Анне всё подряд
> тоже нельзя, `req_1` и `req_2` модель решает уверенно.
>
> Потом попробуй третий путь для `req_5`: не звать Анну, а записать её
> приоритет фактом, `The human puts \`security\` above \`stability\`.`
> Конфликт исчезнет, и решение вернётся агенту. В этом и разница между
> копией голоса и моделью решений: в модель решений человек может
> дописать себя.

<!-- try -->
```rofl
A request R goes to the human if R is novel.
```

```rofl
draw graph
? R goes to the human
? R gets X
? X is claimed without ground
never R is decided without ground
never R bothers the human for nothing
```
