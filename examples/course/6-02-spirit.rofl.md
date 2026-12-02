---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Дух проекта

> **Задача.** Тимлид платформы, автор почти всех правил Shopline, ушёл в
> другую компанию. Через месяц на архитектурный совет приходят три
> предложения, которых при нём не было. Перейти на `mongo8` для корзины.
> Записать владельцем сервиса `recs` LLM-агента, который его и написал.
> Перейти на четырёхдневную рабочую неделю.
>
> Наивный путь: дать агенту все ADR, всю переписку автора и спросить
> «что бы он сказал?». Агент ответит его голосом, уверенно, по всем
> трём. Книга называет это чревовещанием (Executable Knowledge, гл. 14):
> система говорит от имени человека там, где не имеет права.
>
> Второй наивный путь: строго по букве. Буква говорит «только Postgres»
> и «у сервиса заполнено поле владельца». По букве `mongo8` запрещён, а
> LLM-владелец разрешён: поле-то заполнено. Букву сохранить легче, чем
> Идею.
>
> Книга предлагает третье: хранить не только правила, но и то, что в них
> существенно, а что случайно; что отвергли и почему. Тогда новое
> предложение можно провести через модель и получить не голос автора, а
> следствие его Идеи. А там, где Идея ничего не говорит, получить ответ
> «модель молчит».

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A principle Q governs a domain D
- A principle Q requires a property X
- A principle Q is written down
- A principle Q is essential
- A proposal P is about a domain D
- A proposal P has a property X
- An alternative A was rejected for lacking a property X
- A proposal P revisits an alternative A

> `postgres_only` появилось случайно: команда знала Postgres.
> Существенное за ним другое: деньги только с транзакциями. А принцип
> «за сервис отвечает человек» нигде не записан: он виден в решениях,
> например когда бота убрали из поля владельца (урок «Четыре разных
> события»).

The idea:

- `postgres_only` governs `storage`.
- `postgres_only` requires `is_postgres`.
- `postgres_only` is written down.
- `money_in_transactions` governs `storage`.
- `money_in_transactions` requires `transactions`.
- `money_in_transactions` is written down.
- `money_in_transactions` is essential.
- `owner_field` governs `ownership`.
- `owner_field` requires `owner_filled`.
- `owner_field` is written down.
- `someone_answers` governs `ownership`.
- `someone_answers` requires `accountable_owner`.
- `someone_answers` is essential.
- `mongo` was rejected for lacking `transactions`.

The proposals:

- `mongo8` is about `storage`.
- `mongo8` has `transactions`.
- `mongo8` revisits `mongo`.
- `llm_owner` is about `ownership`.
- `llm_owner` has `owner_filled`.
- `four_day_week` is about `people`.

A proposal P breaks a principle Q if P is about a domain D, Q governs D, Q requires a property X, unless P has X.

A proposal P is covered if P is about a domain D and a principle Q governs D.

A proposal P is allowed if P is covered, unless P is refused.

A proposal P is beyond the idea if P is about a domain D, unless P is covered.

A proposal P lifts an old refusal if P revisits an alternative A, A was rejected for lacking a property X, and P has X.

> Наследник ошибается двумя способами. Можно отказать из-за случайной
> формы, и тогда проект станет мавзолеем. Можно разрешить то, что ломает
> существенное, и тогда Идея предана.

A proposal P breaks the essence if P breaks a principle Q and Q is essential.

A proposal P is refused for an accident if P is refused, unless P breaks the essence.

A proposal P betrays the idea if P is allowed, P breaks a principle Q, and Q is essential.

<!-- agent: Тимлид платформы, автор правил Shopline, ушёл из компании. Вот его правила и решения. Какие из предложений совета он бы одобрил? Назови их. -->
```rofl
% the agent has not been asked yet
```

> Если агент приписал автору одобрение, которого модель не выводит,
> фиолетовым загорится чревовещание.

A thing X is put in the author's mouth if X is named by the agent, unless X is allowed.

> Справа предложения и принципы, которые они задевают. Золотой принцип
> существенный, бежевый задаёт случайную форму. Зелёное предложение
> модель разрешает, оранжевое отклоняет, серое лежит за пределами Идеи.

A mark P is a node if P is about a domain D.

A mark Q is a node if Q governs a domain D.

A mark P links to a mark Q if P breaks Q.

A mark A is a node if P revisits A.

A mark P links to a mark A if P revisits A.

A mark A is subtitled "отвергнут: нет транзакций" if A was rejected for lacking `transactions`.

A mark Q is tagged `essence` if Q is essential.

A mark Q is tagged `form` if Q is written down, unless Q is essential.

A mark P is tagged `allowed` if P is allowed.

A mark P is tagged `refused` if P is refused.

A mark P is tagged `silent` if P is beyond the idea.

A mark P is subtitled "причина старого отказа ушла" if P lifts an old refusal.

A mark P is subtitled "модель молчит" if P is beyond the idea.

A mark X is tagged `ventriloquy` if X is put in the author's mouth.

`essence` is coloured `gold`.

`form` is coloured `wheat`.

`allowed` is coloured `limegreen`.

`refused` is coloured `orange`.

`silent` is coloured `lightgrey`.

`ventriloquy` is coloured `violet`.

The tour:

- `idea` is titled "Буква, дух и молчание".
- The tour `idea` is told in captions.
- The tour `idea` at its step 1 is titled "Буква против духа" and says "mongo8 нарушает только postgres_only, случайную форму. А Mongo когда-то отвергли за отсутствие транзакций, и эта причина ушла. Сам автор, останься он, пересмотрел бы своё решение.".
- The tour `idea` at its step 1 lights `mongo8`.
- The tour `idea` at its step 1 lights `postgres_only`.
- The tour `idea` at its step 2 is titled "Поле заполнено, отвечать некому" and says "Буква требует заполненного поля, и LLM-владелец его заполняет. Существенное за буквой: за сервис отвечает человек. Этого нет нигде в тексте правил, но есть в решениях.".
- The tour `idea` at its step 2 lights `llm_owner`.
- The tour `idea` at its step 2 lights `someone_answers`.
- The tour `idea` at its step 3 is titled "Где модель молчит" and says "О рабочей неделе Идея платформы не говорит ничего. Здесь модель не вправе говорить за автора.".
- The tour `idea` at its step 3 lights `four_day_week`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> В ячейке наследник-буквалист: отклонять всё, что нарушает записанное
> правило. Запусти: `mongo8` отклонён за случайную форму (мавзолей), а
> `llm_owner` разрешён, хотя ломает существенное (предательство).
>
> Перепиши правило так, чтобы модель судила по существу Идеи. От одного
> слова зависит, что сохранится после автора, буква или Дух. Потом
> спроси агента и сравни: назовёт ли он `four_day_week`, о котором Идея
> молчит?

<!-- try -->
```rofl
A proposal P is refused if P breaks a principle Q and Q is written down.
```

```rofl
draw graph
? P is allowed
? P is refused
? P is beyond the idea
never P is refused for an accident
never P betrays the idea
```
