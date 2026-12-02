---
reads:
  - "@table"
  - "@style"
---

# Потоки: время — это самый медленный поток

> **Задача.** Расчёт модели идёт 10 минут на одном ядре. На машине
> четыре ядра. Скептик уверен: поставь четыре потока, будет две с
> половиной минуты. Или четыре агента вместо одного, каждому по четверти
> репозитория.
>
> Делим по модулям, это же естественно: каждому потоку свои модули. И
> получаем шесть минут вместо двух с половиной. Почему? Потому что
> модуль `core` один весит больше половины всей работы. Его поток
> работает, остальные три давно закончили и ждут. Время расчёта равно
> работе самого загруженного потока, а не сумме работы, делённой на
> число потоков.
>
> Движок ROFL многопоточный по замыслу: работа делится по ключу, и
> каждый ключ живёт у одного хозяина. Хороший ключ дробит работу мелко и
> ровно. Плохой ключ кладёт горячую точку в один поток, и сколько ядер
> ни добавь, быстрее не станет. С памятью то же самое: у потоков она
> общая, и если её не хватает, движок говорит об этом и останавливается
> на стене, а не падает (урок «Бюджеты»).

Declared as facts:

- A file F is numbered N
- A file F belongs to a module M
- <a id="takes"></a>A file F takes W units of work
- A module M is given to a thread T
- <a id="thread"></a>A thread T is a thread
- <a id="goes_to"></a>A file F goes to a thread T
- <a id="load"></a>A thread T carries N units

The project:

- `c1` is numbered 1.
- `c2` is numbered 2.
- `c3` is numbered 3.
- `c4` is numbered 4.
- `c5` is numbered 5.
- `c6` is numbered 6.
- `api1` is numbered 7.
- `api2` is numbered 8.
- `ui1` is numbered 9.
- `ui2` is numbered 10.
- `pay` is numbered 11.
- `cart` is numbered 12.
- `search` is numbered 13.
- `auth` is numbered 14.
- `admin` is numbered 15.
- `c1` belongs to `core`.
- `c2` belongs to `core`.
- `c3` belongs to `core`.
- `c4` belongs to `core`.
- `c5` belongs to `core`.
- `c6` belongs to `core`.
- `api1` belongs to `api`.
- `api2` belongs to `api`.
- `ui1` belongs to `ui`.
- `ui2` belongs to `ui`.
- `pay` belongs to `billing`.
- `cart` belongs to `shop`.
- `search` belongs to `shop`.
- `auth` belongs to `admin_tools`.
- `admin` belongs to `admin_tools`.
- `c1` takes 100 units of work.
- `c2` takes 100 units of work.
- `c3` takes 100 units of work.
- `c4` takes 100 units of work.
- `c5` takes 100 units of work.
- `c6` takes 100 units of work.
- `api1` takes 60 units of work.
- `api2` takes 60 units of work.
- `ui1` takes 50 units of work.
- `ui2` takes 50 units of work.
- `pay` takes 90 units of work.
- `cart` takes 40 units of work.
- `search` takes 30 units of work.
- `auth` takes 15 units of work.
- `admin` takes 5 units of work.

Four threads, and how the modules were split:

- 0 is a thread.
- 1 is a thread.
- 2 is a thread.
- 3 is a thread.
- `core` is given to 0.
- `api` is given to 1.
- `ui` is given to 2.
- `billing` is given to 3.
- `shop` is given to 1.
- `admin_tools` is given to 2.

> Нагрузка потока: сумма работы его файлов. Всего работы 1000, на четыре
> потока идеал 250. Расчёт считаем готовым, когда самый загруженный
> поток не больше 300.

```datalog
load(T, N) :- thread(T), N is sum(W ; F : goes_to(F, T), takes(F, W)).
```

A thread T is overloaded if T carries N units and N > 300.

A file F is placed if F goes to a thread T.

A file F is lost if F takes W units of work, unless F is placed.

A row T in `units` has the value N if T carries N units.

The chart draws `bar`.

The channel `x` shows the column `row` as `ordinal`.

The channel `y` shows the column `units` as `quantitative`.

## Попробуй сам

> Сейчас работа делится по модулям. Запусти: нулевой поток тащит 600
> единиц, остальные по сотне с небольшим. Попробуй сначала переложить
> модули между потоками (факты `is given to` выше): `core` всё равно
> целиком попадёт в один поток, и 600 никуда не денутся. Ключ слишком
> крупный.
>
> Замени ключ: дели не модули, а файлы, по номеру файла по модулю
> четыре: `A file F goes to a thread T if F is numbered N and T is N mod
> 4.` Самый загруженный поток станет 280 вместо 600: те же четыре ядра,
> в два с лишним раза быстрее.

<!-- try -->
```rofl
A file F goes to a thread T if F belongs to a module M and M is given to T.
```

```rofl
draw chart
? T carries N units
never T is overloaded
never F is lost
```
