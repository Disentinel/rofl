---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Картинки и туры: объяснение, которое не врёт

> **Задача.** Новичок в Shopline спрашивает: «Как запрос доходит до
> оплаты?» Анна рисует на доске, говорит пять минут, и всё понятно. Через
> полгода путь меняется, а запись того объяснения (схема в Confluence с
> подписями) остаётся. Подписи указывают на сервисы, которых уже нет.
>
> Тур в ROFL — это объяснение по шагам поверх картинки: на каждом шаге
> подсвечены узлы и сказана фраза. Он записан фактами, поэтому его можно
> проверить, как любые факты. Например, так: шаг тура не должен
> подсвечивать то, чего нет на картинке. Объяснение, которое показывает
> на пустое место, — это объяснение, которое врёт.

Declared as facts:

- A service S calls a service T

The calls today:

- `gateway` calls `api`.
- `api` calls `checkout`.
- `checkout` calls `payments_v2`.

A mark S is a node if S calls a service T.

A mark T is a node if a service S calls T.

A mark S links to a mark T if S calls T.

> Тур, записанный полгода назад, когда оплату делал `payments`.

The tour:

- `pay` is titled "Как запрос доходит до оплаты".
- The tour `pay` is told in captions.
- The tour `pay` at its step 1 is titled "Вход" and says "Запрос приходит в gateway и уходит в api.".
- The tour `pay` at its step 1 lights `gateway`.
- The tour `pay` at its step 1 lights `api`.
- The tour `pay` at its step 2 is titled "Оплата" and says "checkout передаёт деньги в payments.".
- The tour `pay` at its step 2 lights `checkout`.

> Проверка тура: шаг, который подсвечивает несуществующий узел, сломан.

A tour T points at nothing at its step N if the tour T at its step N lights a mark M, unless M is a node.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Ниже вторая половина шага «Оплата», как её написали тогда. Запусти:
> проверка найдёт, что шаг указывает на `payments`, которого больше нет.
> Почини тур: пусть шаг подсвечивает `payments_v2`, и поправь фразу
> шага, если хочешь, чтобы и слова не врали.

<!-- try -->
```rofl
The tour `pay` at its step 2 lights `payments`.
```

```rofl
draw graph
never T points at nothing at its step N
```
