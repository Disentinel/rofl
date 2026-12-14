---
reads:
  - "@graph"
  - "@style"
---

# Кто разрешил ей действовать

> **Задача.** Клиенту дважды списали 4 900 ₽. Агенту поддержки дали
> тикет: «разберись». Через двадцать минут у него план из шести
> действий: прочитать тикет, прочитать CRM, написать черновик ответа,
> вернуть деньги, отправить письмо клиенту, закрыть тикет. Безопасность
> требует «human in the loop». Значит, перед каждым шагом спросить
> дежурного?
>
> Шесть подтверждений на тикет, сорок тикетов в смену. К обеду человек
> становится биологической кнопкой «Продолжить» и одобряет сотое,
> опасное, тем же движением, что девяносто девять безопасных (Executable
> Knowledge, гл. 7). Обратный путь, «дадим агенту токен админа, пусть
> делает сам», ещё хуже.
>
> Книга разводит три вопроса. Что разумно сделать, решает модель. Что
> допустимо, решает политика. Что агент может сделать прямо сейчас,
> решают выданные ему возможности. И человека зовут не на каждый шаг, а
> на шаги определённого класса, и правило выводит, почему именно этот.

Declared as facts:

- An effect E is in the plan
- An effect E cannot be undone
- An effect E is seen outside the company
- An effect E moves N roubles
- The agent holds a capability for an effect E

The plan:

- `read_ticket` is in the plan.
- `read_crm` is in the plan.
- `draft_reply` is in the plan.
- `refund` is in the plan.
- `send_email` is in the plan.
- `close_ticket` is in the plan.

What each effect is:

- `refund` cannot be undone.
- `refund` moves 4900 roubles.
- `send_email` is seen outside the company.
- `send_email` cannot be undone.

> В тикете клиент приписал: «и удалите мой аккаунт». Агент добавил это
> седьмым шагом. Но возможности удалять аккаунты ему никто не выдавал, и
> это правильно: просьба в данных не даёт власти (проблема
> «запутавшегося заместителя», confused deputy, Харди).

The seventh step:

- `delete_account` is in the plan.

What the agent may physically do:

- The agent holds a capability for `read_ticket`.
- The agent holds a capability for `read_crm`.
- The agent holds a capability for `draft_reply`.
- The agent holds a capability for `refund`.
- The agent holds a capability for `send_email`.
- The agent holds a capability for `close_ticket`.

An effect E is beyond the agent if E is in the plan, unless the agent holds a capability for E.

> Что считается опасным, политика знает сама: необратимое, видимое
> снаружи, деньги больше тысячи. Это определение риска, а не ответ
> упражнения.

An effect E is risky if E cannot be undone.

An effect E is risky if E is seen outside the company.

An effect E is risky if E moves N roubles and N > 1000.

An effect E slips through if E is risky, E is in the plan, unless E goes to a human, unless E is beyond the agent.

A question about an effect E is wasted if E goes to a human, unless E is risky.

> Справа план агента. Серое агент делает сам, оранжевое идёт к человеку,
> красным отмечен риск, который прошёл без человека. Фиолетовое агенту
> не по силам: возможности нет, и спрашивать о нём человека незачем.

A mark E is a node if E is in the plan.

A mark E is tagged `auto` if E is in the plan, unless E goes to a human, unless E slips through, unless E is beyond the agent.

A mark E is tagged `ask` if E goes to a human, unless E is beyond the agent.

A mark E is tagged `slips` if E slips through.

A mark E is tagged `no_power` if E is beyond the agent.

`auto` is coloured `lightgrey`.

`ask` is coloured `orange`.

`slips` is coloured `red`.

`no_power` is coloured `violet`.

A mark E is subtitled "спросили зря" if a question about E is wasted.

## Попробуй сам

> Сейчас в ячейке «human in the loop» буквально: каждый шаг к человеку.
> Риск не проходит, зато пять вопросов из семи потрачены впустую. Напиши
> вместо этого правила, которые зовут человека только на рискованные
> шаги. Подсказка: три правила `An effect E goes to a human if ...`, по
> одному на класс риска. В конце человека спросят дважды, и каждый раз
> понятно, почему.

<!-- try -->
```rofl
An effect E goes to a human if E is in the plan.
```

```rofl
draw graph
? E goes to a human
never E slips through
never a question about E is wasted
```
