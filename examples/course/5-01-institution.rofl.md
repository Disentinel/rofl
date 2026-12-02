---
reads:
  - "@graph"
  - "@style"
---

# Маленький институт: кто вправе менять правило

> **Задача.** Релиз `cart` стоит: правило компании требует двух
> ревьюеров, а второй в отпуске. Тимлид cart Дима открывает пулл-реквест
> в репозиторий политик: «для правок меньше 50 строк достаточно одного
> ревьюера». Правка разумная. Дима админ репозитория политик и сам же
> её одобряет. Через минуту политика действует, и его релиз уехал.
>
> Спроси агента «нормальная ли это правка?», и он оценит содержание:
> маленькие правки и правда менее рискованны. Он ответит на вопрос «что
> написано», а не «кто имел право это решить». Содержание тут ни при
> чём: такую же правку от независимого человека можно было бы принять.
>
> Институт — это не здание, а правила о правилах: кто участвует, кто
> какую роль играет, кто вправе менять процедуру (Острем; Executable
> Knowledge, гл. 8). Книга не предлагает объявлять Диму злодеем. Она
> предлагает нейтральное правило: изменение, которое выгодно своему
> автору, требует независимого одобрения. Не потому что все злодеи, а
> потому что система устойчивее, когда ей не нужен идеальный человек.

Declared as facts:

- A change C is written by a person P
- A change C is approved by a person P
- A change C relaxes a rule R
- A rule R blocks a release X
- A release X belongs to a person P

The week:

- `pr_17` is written by `dima`.
- `pr_17` is approved by `dima`.
- `pr_17` relaxes `two_reviewers`.
- `two_reviewers` blocks `cart_release`.
- `cart_release` belongs to `dima`.
- `pr_18` is written by `olga`.
- `pr_18` is approved by `ivan`.
- `pr_18` relaxes `night_freeze`.
- `night_freeze` blocks `search_release`.
- `search_release` belongs to `ivan`.

> Кому выгодна правка: тому, чей заблокированный релиз она отпускает.

A change C benefits a person P if C relaxes a rule R, R blocks a release X, and X belongs to P.

A person A approves C independently if C is approved by A, unless C benefits A, unless C is written by A.

A change C has an independent approval if a person A approves C independently.

A change C took effect for nothing if C takes effect, C benefits a person P, unless C has an independent approval.

A release X is let through by C if C takes effect, C relaxes a rule R, and R blocks X.

> Справа правки политик, их одобрения и релизы, которые они отпускают.
> Красная правка вступила в силу без независимого одобрения.

A mark C is a node if C is written by a person P.

A mark P is a node if C is approved by P.

A mark X is a node if X is let through by C.

A mark P links to a mark C if C is approved by P.

A mark C links to a mark X if X is let through by C.

A mark C is tagged `in_force` if C takes effect, unless C took effect for nothing.

A mark C is tagged `captured` if C took effect for nothing.

`in_force` is coloured `limegreen`.

`captured` is coloured `red`.

A mark C is subtitled "выгодна автору" if C benefits a person P and C is written by P.

A mark C is subtitled "выгодна одобрившему" if C benefits a person P and C is approved by P, unless C is written by P.

## Попробуй сам

> Сейчас правило вступления в силу такое, как было у Димы: достаточно
> любого одобрения. Запусти: `pr_17` вступила в силу на одном
> самоодобрении. Обрати внимание и на `pr_18`: её написала Ольга, а
> одобрил Иван, чей релиз она отпускает. Это тоже не независимо.
>
> Перепиши правило так, чтобы правка вступала в силу только с одобрением
> того, кто не пишет её и не выигрывает от неё
> (`A person A approves C independently` уже определено выше).
> Обе правки повиснут, пока их не одобрит кто-то третий. Добавь
> одобрение `anna` для одной из них и посмотри, что поедет.

<!-- try -->
```rofl
A change C takes effect if C is approved by a person A.
```

```rofl
draw graph
? C takes effect
never C took effect for nothing
```
