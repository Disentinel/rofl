---
reads:
  - "@graph"
  - "@style"
---

# Вопросы: та же фраза с дыркой

> **Задача.** Три часа ночи, лежит search. Дежурного никто не разбудил,
> его разбудили пользователи. Утром Ольга спрашивает: «Почему система
> промолчала?»
>
> У агента на этот вопрос будет связный рассказ. Возможно, верный.
> У модели ответ другого вида: правило, которое могло разбудить, и
> условие, на котором оно остановилось.
>
> Вопрос в ROFL — то же предложение, что в модели, только с дыркой:
>
> - `? S is paged at night` — «кого будят?», дырка S;
> - `why `billing` is paged at night` — «почему будят billing?»: цепочка
>   до фактов;
> - `whynot `search` is paged at night` — «почему не будят search?»:
>   место, где цепочка рвётся.
>
> Словарь вопросов — это словарь модели. Новых слов учить не нужно.

Declared as facts:

- A service S handles money
- A service S faces customers
- A service S is down
- A service S is expected at night

What we know:

- `billing` handles money.
- `billing` is down.
- `search` is down.
- `billing` is expected at night.
- `search` is expected at night.

A service S is critical if S handles money.

A service S is critical if S faces customers.

A service S is paged at night if S is critical and S is down.

A service S is quiet at night if S is expected at night, unless S is paged at night.

## Попробуй сам

> Запусти вопрос ниже. `whynot` покажет, на каком условии остановились
> оба правила «критичный» для search. Через search не идут деньги, это
> правда. А вот второй путь оборвался на факте, который просто никто не
> записал. Допиши его в ячейку, после вопроса, и запусти снова.

<!-- try -->
```rofl
whynot `search` is paged at night
```

```rofl
? S is paged at night
never S is quiet at night
```
