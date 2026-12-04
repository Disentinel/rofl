---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Граница как часть вычисления

> **Задача.** Ночью поиск Shopline тормозил, и утром Дима из `team_web`
> спрашивает, укладываются ли сервисы в свои цели по задержке. У поиска
> цель 1 500 мс. Пробы мониторинга раз в минуту дёргают каждый сервис и
> пишут, сколько ждали ответа. Проба поиска ночью писала 1 000 мс.
>
> Агент сравнивает числа: 1 000 меньше 1 500, поиск в норме. Но у пробы
> таймаут ровно секунда. Она ждёт тысячу миллисекунд, бросает трубку и
> записывает 1 000. Значит, «1 000» значит «не меньше секунды», а
> настоящая задержка могла быть и пять секунд, и тридцать. Число на
> графике выглядит как измерение, а это край шкалы прибора.
>
> «Все модели неправильны, но некоторые полезны» (Бокс). Модель полезна
> тем, что почти всё выбрасывает, и опасна, когда забывает, где
> кончается её область. Хорошая система выдаёт не только ответ, но и
> «вне диапазона», «источник устарел», «не хватает наблюдений». Граница
> модели должна быть частью модели (Executable Knowledge, гл. 12). Сам
> движок делает так же: проверка, которая держится только в той части
> кода, что модель видит, помечается не `holds`, а `blind`.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A probe D watches a service S
- A probe D waited V ms
- A probe D gives up after T ms
- A service S aims at N ms

The probes:

- `probe_cart` watches `cart`.
- `probe_search` watches `search`.
- `probe_cart` gives up after 1000 ms.
- `probe_search` gives up after 1000 ms.
- `probe_slow` gives up after 30000 ms.

The targets:

- `cart` aims at 500 ms.
- `search` aims at 1500 ms.

What the probes wrote last night:

- `probe_search` waited 1000 ms.

> Показанию можно верить, только если проба дождалась ответа: число
> меньше её таймаута. Ровно таймаут значит лишь «не меньше».

A probe D is trusted if D waited V ms, D gives up after T ms, and V < T.

A probe D hit its wall if D waited V ms, unless D is trusted.

A service S misses its target if a probe D watches S, D waited V ms, D is trusted, S aims at N ms, and V > N.

A service S has an honest reading if a probe D watches S and D is trusted.

A service S is out of the model if a probe D watches S, unless S has an honest reading.

<!-- agent: Вот пробы мониторинга Shopline, их таймауты, цели сервисов по задержке и что пробы записали ночью. Какие сервисы укладываются в свою цель? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент назвал сервис «в норме», а верного показания у него нет,
> сервис загорится фиолетовым: агент прочитал число на краю шкалы.

A thing X is cleared without ground if X is named by the agent and X is out of the model.

> Справа сервисы и их пробы. Серый значит, что про этот сервис модель
> ничего сказать не может и так и отвечает.

A mark D is a node if D watches a service S.

A mark S is a node if a probe D watches S.

A mark D links to a mark S if D watches S.

A mark D is tagged `unsure` if D hit its wall.

A mark S is tagged `unsure` if S is out of the model.

A mark S is tagged `alarm` if S misses its target.

`unsure` is coloured `lightgrey`.

`alarm` is coloured `red`.

A mark X is subtitled "агент: норма" if X is named by the agent.

A mark X is tagged `cleared` if X is cleared without ground.

`cleared` is coloured `violet`.

The tour:

- `box` is titled "Диапазон прибора".
- The tour `box` is told in captions.
- The tour `box` at its step 1 is titled "Упёрлась в край" and says "probe_search записала 1000 мс, ровно свой таймаут. Поиск мог отвечать и секунду, и тридцать.".
- The tour `box` at its step 1 lights `probe_search`.
- The tour `box` at its step 2 is titled "Вне модели" and says "Про поиск модель не говорит ни «медленно», ни «в норме». Она говорит: у меня нет показания, которому можно верить.".
- The tour `box` at its step 2 lights `search`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Корзина в норме: её проба ночью дождалась ответа за 240 мс. Поиск вне
> модели. Направь на него пробу `probe_slow` с таймаутом 30 секунд и
> пусть она запишет 4 200 мс, как было ночью на самом деле. Граница
> отступит, и модель скажет то, чего раньше сказать не могла: поиск в
> цель не уложился, и сильно.

<!-- try -->
```rofl
`probe_cart` waited 240 ms.
```

```rofl
draw graph
? S misses its target
? D hit its wall
? X is cleared without ground
never S is out of the model
```
