---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Решётки и агрегаты

> Иногда вывод — не «да или нет», а число: сколько, самое малое, самое
> большое. Агрегат считает по готовому набору: число вызывающих у
> сервиса. Решётка держит лучшее значение и улучшает его, пока есть куда:
> самая быстрая дорога по вызовам. Новый путь, который не быстрее
> известного, ничего не меняет, поэтому рекурсия по решётке кончается
> даже на графе с циклами.

Declared as facts:

- A service S calls a service T in N ms

The calls and their latency:

- `gateway` calls `api` in 20 ms.
- `api` calls `auth` in 15 ms.
- `api` calls `orders` in 40 ms.
- `orders` calls `db` in 70 ms.
- `auth` calls `db` in 80 ms.
- `orders` calls `api` in 40 ms.

> Самая быстрая дорога от gateway: решётка `min`. Она хранит для
> каждого сервиса наименьшее N.

<a id="fastest"></a>The fastest way to a service S is N if `gateway` calls S in N ms.

The fastest way to T is N if the fastest way to S is N1, S calls T in N2 ms, and N is N1 + N2.

`fastest` keeps the least N for each S.

> Агрегат: сколько сервисов зовут данный.

<a id="callers"></a>A service T has N callers if some service calls T in some number of ms and N is the number of S such that (S calls T in some number of ms).

A service S is slow if the fastest way to S is N and N > 100.

> Справа вызовы. Красный — до сервиса от входа дольше 100 мс.

A mark S is a node if S calls a service T in N ms.

A mark T is a node if a service S calls T in N ms.

A mark S links to a mark T if S calls T in N ms.

A mark S is tagged `alarm` if S is slow.

`alarm` is coloured `red`.

The tour:

- `fast` is titled "Лучшее значение".
- The tour `fast` is told in captions.
- The tour `fast` at its step 1 is titled "Два пути к базе" and says "Через orders 20+40+70 = 130 мс, через auth 20+15+80 = 115 мс. Решётка держит 115.".
- The tour `fast` at its step 1 lights `auth`.
- The tour `fast` at its step 1 lights `orders`.
- The tour `fast` at its step 2 is titled "Цикл не страшен" and says "orders зовёт api обратно. Путь по кругу всегда дольше, решётка его отбрасывает, и счёт кончается.".
- The tour `fast` at its step 2 lights `orders`.
- The tour `fast` at its step 2 lights `api`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> База отвечает за 115 мс, а бюджет 100. Добавь кэш: пусть `api`
> зовёт `db` через короткий путь за 30 мс. Решётка найдёт новую дорогу,
> и красный погаснет.

<!-- try -->
```rofl
`gateway` calls `api` in 20 ms.
```

```rofl
draw graph
? the fastest way to S is N
? T has N callers
never S is slow
```
