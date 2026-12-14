---
reads:
  - "@table"
  - "@style"
---

# Полунаивное вычисление: считать только новое

> **Задача.** У Анны есть ночной скрипт, который строит карту «какой
> файл до какого достаёт». Он простой и правильный: круг за кругом берёт
> всё, что уже знает, продлевает каждый известный путь на одну стрелку и
> останавливается, когда новое кончилось. На настоящем репозитории он не
> успевал за ночь, и Анна поставила предел: восемь кругов. Теперь он
> успевает, но пути длиннее восьми стрелок из карты пропали. Проверка
> справа это видит.
>
> Поднять предел нельзя, не успеет. Откуда вообще столько работы?
> Посмотри на картинку: это работа скрипта по кругам. В первом круге он
> продлевает 11 путей, в восьмом уже 60, и в каждом круге продлевает
> заново все известные пути. Но путь, который продлили в третьем круге,
> в четвёртом даст ровно то же, что уже дал. Новое в круге может дать
> только то, что было новым в прошлом круге.
>
> Агент, которого спрашивают про достижимость, работает как скрипт Анны,
> только хуже: каждый вопрос он проходит граф с нуля. А движок ROFL
> считает полунаивно: в каждом круге он соединяет с правилами только
> новости прошлого круга. Старое уже соединено, второй раз его не
> трогают. Работа тогда пропорциональна ответу, а не ответу, умноженному
> на число кругов. И предел кругов не нужен: движок сам остановится,
> когда новостей не будет.

Declared as facts:

- <a id="uses"></a>A file F uses a file G
- <a id="file_no"></a>A thing F is a file
- <a id="by_round"></a>The script knows a path from F to G in round N
- A file F reaches a file G

```datalog
uses(N, M) :- file_no(N), N < 12, M is N + 1.
file_no(1).
file_no(M) :- file_no(N), N < 12, M is N + 1.
```

> Должно получиться 66 путей: в цепочке каждый файл достаёт до всех, что
> стоят после него.

A file F should reach a file G if F is a file, G is a file and F < G.

A file F misses a file G if F should reach G, unless F reaches G.

> Справа работа скрипта по кругам: сколько путей он продлевает в каждом
> круге. Вся высота столбика показывает его работу, а по-настоящему
> новых путей в круге R всего 12 − R.

```datalog
round_name(1, r1). round_name(2, r2). round_name(3, r3). round_name(4, r4). round_name(5, r5). round_name(6, r6).
round_name(7, r7). round_name(8, r8). round_name(9, r9). round_name(10, r10). round_name(11, r11).
value(Name, paths, N) :- round_name(R, Name), by_round(_, _, R), N is count(F, G : by_round(F, G, R)).
```

The chart draws `bar`.

The channel `x` shows the column `row` as `ordinal`.

The channel `y` shows the column `paths` as `quantitative`.

## Попробуй сам

> В ячейке скрипт Анны. Номер круга стоит прямо в факте, поэтому для
> движка каждый круг новый, и он делает всю работу заново, как скрипт.
> Запусти и запомни счётчик работы: проверка покажет пропавшие пути.
>
> Теперь сотри всё и напиши два правила без кругов: `A file F reaches a
> file G if F uses G.` и `A file F reaches a file H if F reaches a file
> G and G uses H.` Круги движок сделает сам, по новостям. Мы мерили на
> этой странице: скрипт с пределом делает 1 675 шагов и находит 60 путей
> из 66, два правила без кругов делают 308 шагов и находят все 66.
> Впятеро дешевле и без предела. Картинка пропадёт вместе со скриптом:
> номеров кругов в ответе больше нет.

<!-- try -->
```rofl
The script knows a path from F to G in round N if F uses G and N is 1.
The script knows a path from F to G in round N if the script knows a path from F to G in round M, M < 8, and N is M + 1.
The script knows a path from F to H in round N if the script knows a path from F to G in round M, G uses H, M < 8, and N is M + 1.
A file F reaches a file G if the script knows a path from F to G in round R.
```

```rofl
draw chart
? F reaches G
never F misses G
```
