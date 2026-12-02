---
reads:
  - "@style"
---

# Конус вопроса: считать только нужное

> **Задача.** В Shopline 300 человек в 30 командах. Год назад кто-то
> добавил в общую модель правило «кто с кем может пересечься на
> созвоне»: каждый с каждым из другой команды, почти 90 000 пар. Отчёт
> давно никто не открывает, а правило осталось. Теперь дежурный ночью
> спрашивает модель одну вещь: «кто дежурит по billing?»
>
> С агентом это знакомо: чтобы ответить на маленький вопрос, он читает
> весь репозиторий, потому что не знает заранее, что ему понадобится.
> Каждый вопрос стоит как весь мир.
>
> Модель знает больше агента: правила говорят, что из чего выводится.
> Если мир объявляет, о чём его спросят (`asks`), движок идёт от
> вопроса назад по правилам и считает только те, что до него
> дотягиваются. Это конус вопроса. Остальные правила лежат в модели, но
> не работают.

Declared as facts:

- <a id="belongs_to"></a>A person P belongs to a team T
- <a id="on_duty"></a>A team T is on duty for a service S
- <a id="cone_open"></a>The question about a relation R is not declared

```datalog
person(1).
person(N) :- person(M), M < 300, N is M + 1.
belongs_to(P, T) :- person(P), T is P mod 30.
```

The duty table:

- `0` is on duty for `billing`.

<a id="on_call"></a>A person P is on call for a service S if P belongs to a team T and T is on duty for S.

> То самое забытое правило.

A person P may meet a person Q if P belongs to a team T and Q belongs to a team T2 and T < T2.

```datalog
cone_open(on_call) :- not asks(on_call).
```

## Попробуй сам

> Объяви, о чём мир будут спрашивать: замени строчку в ячейке на
> `asks(on_call).` и запусти. Ответ про billing тот же, проверка
> станет зелёной.
>
> Сколько работы это экономит, видно в движке Rust. Мы прогнали этот же
> урок командой `rofl load`: без `asks` 44 109 шагов и 134 109 строк в
> пике, с `asks(on_call)` 609 шагов и 898 строк. В 72 раза меньше
> работы на тот же ответ. Счётчик под ячейкой в странице считает
> по-другому: блокнот в браузере пока считает мир целиком, с `asks` или
> без. Это пример для запуска у себя.

<!-- try -->
```datalog
note(cone).
```

```rofl
? P is on call for `billing`
never the question about R is not declared
```
