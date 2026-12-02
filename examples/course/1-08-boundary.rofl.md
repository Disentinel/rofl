---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Граница как часть вычисления

> «Все модели неправильны, но некоторые полезны» (Бокс). Модель полезна
> тем, что почти всё выбрасывает. Опасно забыть, где кончается её
> область. У термометра есть диапазон, скажем от −40 до +125 °C. За ним
> число на дисплее ничего не значит, даже если оно выглядит убедительно.
>
> Хорошая система выдаёт не только ответ, но и «вне диапазона»,
> «источник устарел», «не хватает наблюдений». Граница модели должна
> быть частью модели (Executable Knowledge, гл. 12). Сам движок делает
> так же: проверка, которая держится только в той части кода, что модель
> видит, помечается не `holds`, а `blind`.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A sensor D watches a machine M
- A sensor D reads V degrees
- A sensor D measures from A to B degrees

The sensors:

- `t1` watches `press`.
- `t2` watches `kiln`.
- `t1` measures from -40 to 125 degrees.
- `t2` measures from -40 to 125 degrees.
- `ir1` measures from 0 to 1500 degrees.

What they show:

- `t1` reads 60 degrees.
- `t2` reads 125 degrees.

> Показанию можно верить, только если оно внутри диапазона и не на его
> краю: термометр, упёршийся в +125, говорит лишь «не меньше».

A sensor D is trusted if D reads V degrees and D measures from A to B degrees and V > A and V < B.

A sensor D is out of range if D reads V degrees, unless D is trusted.

A machine M overheats if a sensor D watches M and D reads V degrees and D is trusted and V > 900.

A machine M has an honest reading if a sensor D watches M and D is trusted.

A machine M is out of the model if a sensor D watches M, unless M has an honest reading.

<!-- agent: Какие станки сейчас в норме, без перегрева? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент назвал станок «в норме», а верного показания у станка нет,
> он загорится фиолетовым: агент прочитал число за краем шкалы.

A thing X is cleared without ground if X is named by the agent and X is out of the model.

> Справа станки и их датчики. Серый значит, что про этот станок модель
> ничего сказать не может и так и отвечает.

A mark D is a node if D watches a machine M.

A mark M is a node if a sensor D watches M.

A mark D links to a mark M if D watches M.

A mark D is tagged `unsure` if D is out of range.

A mark M is tagged `unsure` if M is out of the model.

A mark M is tagged `alarm` if M overheats.

`unsure` is coloured `lightgrey`.

`alarm` is coloured `red`.

A mark X is subtitled "агент: норма" if X is named by the agent.

A mark X is tagged `cleared` if X is cleared without ground.

`cleared` is coloured `violet`.

The tour:

- `box` is titled "Диапазон прибора".
- The tour `box` is told in captions.
- The tour `box` at its step 1 is titled "Упёрся в край" and says "t2 показывает 125, ровно верх своего диапазона. В печи может быть и 125, и 1000 градусов.".
- The tour `box` at its step 1 lights `t2`.
- The tour `box` at its step 2 is titled "Вне модели" and says "Про печь модель не говорит ни «перегрев», ни «норма». Она говорит: у меня нет показания, которому можно верить.".
- The tour `box` at its step 2 lights `kiln`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Печь вне модели. Поставь на неё пирометр `ir1` (его диапазон до 1500
> °C) и пусть он покажет 980 градусов. Граница отступит, и модель скажет
> то, чего раньше сказать не могла: печь перегрета.

<!-- try -->
```rofl
`t1` reads 60 degrees.
```

```rofl
draw graph
? M overheats
? D is out of range
? X is cleared without ground
never M is out of the model
```
