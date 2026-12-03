---
reads:
  - "@style"
---

# Найди плохое правило

> **Задача.** Модель Shopline вдруг стала считаться медленно. Вчера всё
> летало, сегодня страница думает. За ночь в модель добавили четыре
> правила, все четыре выглядят невинно. Какое из них виновато?
>
> Агента можно спросить, «какое правило медленное». Он прочтёт четыре
> строчки и выберет самое длинное на вид. Длина ни при чём. Виновато
> правило, у посылок которого нет общей переменной: движок перебирает
> все пары строк (урок «Ширина соединения»).
>
> Гадать не нужно, можно измерить. Под ячейкой счётчик работы движка:
> шаги и строки в пике. Выключай правила по одному (убери строчку из
> ячейки) и смотри, после какого счётчик падает в разы. Оно и
> подозреваемый. Потом почини его так, чтобы ответы не изменились.

Declared as facts:

- <a id="belongs_to"></a>A person P belongs to a team T
- <a id="owns"></a>A team T owns a service S
- <a id="on_duty"></a>A team T is on duty this week

```datalog
person(1).
person(N) :- person(M), M < 300, N is M + 1.
belongs_to(P, T) :- person(P), T is P mod 30.
owns(T, S) :- person(P), P < 31, T is P - 1, S is T * 2.
owns(T, S) :- person(P), P < 31, T is P - 1, S is T * 2 + 1.
on_duty(T) :- person(P), P < 4, T is P - 1.
```

> Что должны отвечать правила, записано заранее: дежурят на этой неделе
> 30 человек из команд 0, 1 и 2.

A person P is wrongly paged if P is paged and P belongs to a team T, unless T is on duty this week.

## Попробуй сам

> Запусти как есть: счётчик покажет около 4 400 шагов и 6 250 строк в
> пике, а проверка «чужих» сервисов упадёт. Теперь убирай по одной
> строке. Мы мерили на этой странице: без первых трёх правил счётчик
> почти не меняется (страница ругается, что вопрос стало нечем читать,
> но работа та же), без четвёртого падает до 880 шагов. Одна строчка из
> четырёх делала почти всю работу.
>
> Посмотри на неё: `P is on call` и `a team T owns S` не делят ни одной
> переменной. Это 30 дежурных на 60 сервисов, 1 800 пар, и почти все они
> чепуха: дежурный «может чинить» чужой сервис. Медленное и неправильное
> здесь одно и то же правило.
>
> Почини: свяжи человека с командой, а команду с сервисом, через общее
> `T`. Подсказка: `P belongs to a team T and T is on duty this week and
> T owns S`. Получится 945 шагов, и обе проверки держатся.

<!-- try -->
```rofl
A person P is on call if P belongs to a team T and T is on duty this week.
A person P is paged if P is on call.
A service S is covered if a team T owns S and T is on duty this week.
A person P can fix a service S if P is on call and a team T owns S.
```

```rofl
? S is covered
never P is wrongly paged
never P is a stranger to S
```

A person P is a stranger to a service S if P can fix S and P belongs to a team T, unless T owns S.
