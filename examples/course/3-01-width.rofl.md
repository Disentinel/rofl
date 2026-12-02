---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Ширина соединения: единственное, что взрывается

> Движок выполняет правило так: берёт строки первой посылки и для каждой
> ищет подходящие строки второй. Сколько пар он перебрал, столько и
> работы. Это число называется шириной соединения. Других способов
> взорваться у правила почти нет: число фактов растёт медленно, а ширина
> может вырасти в произведение.
>
> Ширину задаёт общая переменная. Если у двух посылок есть общая
> переменная, движок ищет только строки с тем же значением: для человека
> из команды `t7` он смотрит только сервисы команды `t7`. Если общей
> переменной нет, подходит любая пара, и работа становится произведением
> размеров.
>
> В компании 300 человек в 30 командах, у каждой команды 2 сервиса.
> Вопрос: кто может трогать какой сервис.

Declared as facts:

- A person P belongs to a team T
- A team T owns a service S

> Людей, команды и сервисы для урока сгенерировал код, чтобы их было
> много.

```datalog
person(1).
person(N) :- person(M), M < 300, N is M + 1.
belongs_to(P, T) :- person(P), T is P mod 30.
owns(T, S) :- person(P), P < 31, T is P - 1, S is T * 2.
owns(T, S) :- person(P), P < 31, T is P - 1, S is T * 2 + 1.
```

> Справа форма правила: посылки и переменные, которые они связывают.
> Если посылки соединены общей переменной, это одно соединение. Если
> граф распался на два острова, это произведение.

Declared as facts:

- A rule R reads the premise L
- The premise L binds the variable V

The shape of the two rules:

- `wide` reads the premise "belongs_to(P, T)".
- `wide` reads the premise "owns(T2, S)".
- `narrow` reads the premise "belongs_to(P, T)".
- `narrow` reads the premise "owns(T, S)".

What each premise binds:

- The premise "belongs_to(P, T)" binds the variable "P".
- The premise "belongs_to(P, T)" binds the variable "T".
- The premise "owns(T2, S)" binds the variable "T2".
- The premise "owns(T2, S)" binds the variable "S".
- The premise "owns(T, S)" binds the variable "T".
- The premise "owns(T, S)" binds the variable "S".

A mark R is a node if R reads the premise L.

A mark L is a node if a rule R reads the premise L.

A mark V is a node if the premise L binds the variable V.

A mark L is inside a mark R if R reads the premise L.

A mark L links to a mark V if the premise L binds the variable V.

The tour:

- `shape` is titled "Форма правила".
- The tour `shape` is told in captions.
- The tour `shape` at its step 1 is titled "Два острова" and says "У посылок wide нет общей переменной: T и T2 разные. Каждый из 300 человек встретится с каждым из 60 сервисов: 18 000 пар.".
- The tour `shape` at its step 1 lights `wide`.
- The tour `shape` at its step 2 is titled "Один мост" and says "В narrow обе посылки связывает T. Каждый человек встречает только 2 сервиса своей команды: 600 пар, в 30 раз меньше.".
- The tour `shape` at its step 2 lights `narrow`.
- The tour `shape` at its step 2 lights "T".

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
tagged(M, lit) :- at_step(T, N), step_lights(T, N, R), reads(R, M).
```

## Попробуй сам

> В ячейке правило `wide`: оно забыло связать команду. Ответ у него не
> только дорогой, но и неверный: любой человек может трогать любой
> сервис. Посмотри на счётчик работы, исправь правило одной буквой и
> запусти снова. Проверка требует, чтобы никто не трогал чужой сервис.

<!-- try -->
```rofl
A person P may touch a service S if P belongs to a team T and a team T2 owns S.
```

```rofl
draw graph
never P touches a foreign service S
never open(T)
```

A person P touches a foreign service S if P may touch S and P belongs to a team T, unless T owns S.

```datalog
open(touch) :- not may_touch(1, 2).
```
