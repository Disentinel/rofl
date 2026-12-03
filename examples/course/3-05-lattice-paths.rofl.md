---
reads:
  - "@graph"
  - "@style"
---

# Решётка вместо всех путей

> **Задача.** Дежурный спрашивает: укладывается ли путь от `gateway` до
> `db` в 100 мс? Между ними сеть сервисов, у каждого вызова своя
> задержка, есть кольца. Наивный способ знает любой программист:
> перечислить все пути, сложить задержки, взять минимум. Чтобы обход не
> ходил по кольцам вечно, ставят предел: не больше трёх переходов.
>
> Предел выглядит безобидно. Но самый быстрый путь здесь в четыре
> перехода. Обход с пределом его не видит, и модель говорит «медленно»,
> хотя Ольга вчера мерила: 60 мс. А поднимешь предел, и число путей
> растёт как степень: кольца дают всё новые и новые пути.
>
> Решётка `min` не перечисляет пути. Она держит для каждого сервиса
> лучшее известное время и улучшает его, пока есть куда. Путь, который
> не быстрее известного, отбрасывается сразу, поэтому кольца ничего не
> стоят, а предел не нужен.

Declared as facts:

- A service S calls a service T in N ms
- A service S was measured fast

The calls:

- `gateway` calls `edge` in 10 ms.
- `edge` calls `api` in 10 ms.
- `api` calls `cache` in 10 ms.
- `cache` calls `db` in 30 ms.
- `gateway` calls `legacy` in 40 ms.
- `legacy` calls `db` in 90 ms.
- `api` calls `edge` in 10 ms.
- `cache` calls `api` in 10 ms.
- `legacy` calls `gateway` in 40 ms.

What was measured:

- `db` was measured fast.

A service S is slow if the best time to S is N and N > 100.

A service S is falsely slow if S is slow and S was measured fast.

A mark S is a node if S calls a service T in N ms.

A mark T is a node if a service S calls T in N ms.

A mark S links to a mark T if S calls T in N ms.

A mark S is tagged `alarm` if S is falsely slow.

`alarm` is coloured `red`.

## Попробуй сам

> Ниже наивный обход: все пути до трёх переходов, потом минимум.
> Запусти: db окажется «медленной», 130 мс через legacy, а быстрый путь
> через cache (60 мс) в предел не влез.
>
> Первая мысль: поднять предел. Поменяй `H1 < 3` на 4, потом на 8, на 12
> и смотри на счётчик. Мы мерили на этой странице: 236 шагов при пределе
> 3 (и неверный ответ), 249 при 4, 344 при 8, 491 при 12. Ответ верен с
> четырёх, а работа растёт с каждым кольцом, которое обход проходит
> заново. На настоящей сети из сотен сервисов это степень.
>
> Теперь замени всё в ячейке решёткой из урока 1-09:
>
> `<a id="best"></a>The best time to a service T is N if` `` `gateway`
> `` `calls T in N ms.`, `The best time to T is N if the best time to S
> is N1, S calls T in N2 ms, and N is N1 + N2.` и `` `best` keeps the
> least N for each T. ``
>
> Метка `<a id="best"></a>` даёт отношению имя `best`, по нему его и
> объявляют решёткой. Без объявления правило ходило бы по кольцам вечно.
> С ним: 209 шагов, ответ верный, и предела нет вовсе.

<!-- try -->
```rofl
A service T is reached in N ms after H hops if `gateway` calls T in N ms and H is 1.
A service T is reached in N ms after H hops if a service S is reached in N1 ms after H1 hops, S calls T in N2 ms, H1 < 3, N is N1 + N2, and H is H1 + 1.
The best time to a service T is N if T is reached in some number of ms after some number of hops and N is the least M such that (T is reached in M ms after some number of hops).
```

```rofl
draw graph
? the best time to S is N
never S is falsely slow
```
