---
reads:
  - "@graph"
  - "@style"
---

# Обещания структуры: «ровно один» как проверка

> **Задача.** Правило Shopline номер один: у каждого сервиса в проде
> один владелец. Не «хотя бы один», а ровно один: если владельцев два,
> ночью каждый думает, что встанет другой.
>
> После миграции в реестре появилась вторая запись: billing теперь
> «принадлежит» и payments, и platform. Агент, которого спросят «кто
> владелец billing», выберет одну строчку, скорее всего первую, и
> ответит уверенно. Противоречие растворится в ответе.
>
> В ROFL «ровно один» можно не проверять правилом, а **пообещать**:
> «`owned_by` has one T for each S». Обещание — это объявление
> структуры. Пока данные его держат, движок хранит отношение как
> функцию, компактнее и быстрее. Как только встречается второй
> владелец, мир **отказывается считаться** и называет обе строчки.
> Это громко, и так задумано: тихий неверный ответ хуже отказа.

Declared as facts:

- <a id="owned_by"></a>A service S is owned by a team T
- A service S runs in production

`owned_by` has one T for each S.

What runs:

- `billing` runs in production.
- `cart` runs in production.

The registry:

- `billing` is owned by `payments`.

A service S has an owner if S is owned by a team T.

A service S breaks the owner rule if S runs in production, unless S has an owner.

## Попробуй сам

> Ниже записи после миграции. Запусти: мир откажется и назовёт обе
> строчки про billing. Реши, кто владелец на самом деле, и оставь одну.
> Потом заметь вторую проблему: у cart владельца нет вовсе. Её ловит уже
> не обещание, а проверка.

<!-- try -->
```rofl
`billing` is owned by `platform`.
```

```rofl
? S is owned by T
never S breaks the owner rule
```
