---
reads:
  - "@table"
---

# Взгляд агента: модель как инструмент, а не как текст

> **Задача.** Ты всё-таки любишь агентов, и правильно. Вопрос в том, что
> агент делает с вопросом. За день он получил пять вопросов о кодовой
> базе в 11 100 файлов. Привычный путь: прочитать нужные файлы и
> ответить. Каждый вопрос стоит токенов на чтение, и ответ приходит без
> доказательства.
>
> Другой путь: модель служит агенту инструментом. Агент не читает код,
> он спрашивает движок: `rofl ask 'reaches(F, charge)' --json` из
> хранимого мира. Вот настоящий ответ движка на маленьком мире:
>
> `{"keys":["reaches[main](checkout,charge)", …], "ok":true,
> "partial":false,
> "rows":[["checkout"],["refund"],["settle"],["nightly"]], "shrugs":[],
> "vars":["F"]}`
>
> Ответ сам говорит, полон ли он (`partial: false`), а `rofl why
> 'reaches(nightly, charge)'` даёт цепочку: nightly вызывает settle,
> settle вызывает charge. Агенту не нужно верить себе: он цитирует
> доказательство.
>
> Но не всякий вопрос для движка. «Перескажи дизайн-док» спрашивает про
> текст, модели тут нечего сказать, и движок ответит «не знаю». Работа
> агента в том, чтобы выбрать путь для каждого вопроса.

Declared as facts:

- A question Q is about code structure
- A question Q is about prose
- A question Q needs N files read
- A question Q goes to the engine
- A question Q goes to reading

The day's questions:

- `who_calls_charge` is about code structure.
- `who_calls_charge` needs 340 files read.
- `dead_exports` is about code structure.
- `dead_exports` needs 11100 files read.
- `edit_radius` is about code structure.
- `edit_radius` needs 900 files read.
- `design_doc` is about prose.
- `design_doc` needs 1 files read.
- `owner_of_billing` is about code structure.
- `owner_of_billing` needs 12 files read.

> Цены в токенах такие. Чтение: около 2 000 токенов на файл. Движок:
> ответ из хранимого мира, около 300 токенов JSON, и для структурного
> вопроса он отвечает с доказательством.

A question Q costs N tokens if Q goes to reading, Q needs F files read, and N is F * 2000.

A question Q costs N tokens if Q goes to the engine and N is 300.

A question Q is answered without proof if Q goes to reading and Q is about code structure.

A question Q is asked where nothing knows if Q goes to the engine and Q is about prose.

A question Q is not routed if Q is about code structure, unless Q goes to the engine, unless Q goes to reading.

A question Q is not routed if Q is about prose, unless Q goes to the engine, unless Q goes to reading.

> Справа цена каждого вопроса в токенах, как его сейчас маршрутизирует
> агент.

A row Q in `tokens` has the value N if Q costs N tokens.

The chart draws `bar`.

The channel `x` shows the column `row` as `nominal`.

The channel `y` shows the column `tokens` as `quantitative`.

## Попробуй сам

> В ячейке привычка агента: всё читать. Запусти и посмотри на график:
> вопрос про мёртвые экспорты один стоит 22 миллиона токенов, то есть
> его просто нельзя задать. Отправь структурные вопросы в движок, а
> вопрос про дизайн-док оставь чтению. Подсказка: два правила, по одному
> на путь. После этого самым дорогим вопросом дня станет тот, где агент
> и правда нужен: прочитать один документ.

<!-- try -->
```rofl
A question Q goes to reading if Q needs N files read.
```

```rofl
draw chart
? Q costs N tokens
never Q is answered without proof
never Q is asked where nothing knows
never Q is not routed
```
