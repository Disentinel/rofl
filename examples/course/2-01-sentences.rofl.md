---
reads:
  - "@graph"
  - "@style"
---

# Предложения: язык, который отказывается гадать

> **Задача.** Ольга, лид payments, пишет правило дежурств прямо в
> чат: «Сервис критичный, если через него идут деньги. Критичный
> сервис будят ночью, если он упал». Ты просишь агента «сделать из
> этого проверку». Агент сделает, всегда. Даже из фразы «ну там короче
> всё сложно» он сделает что-нибудь правдоподобное. Он не умеет
> отказаться.
>
> Предложения ROFL устроены наоборот. Это английский, но узкий: у
> каждого предложения одна форма, и движок либо читает его ровно так,
> либо отказывается и показывает ближайшие предложения, которые умеет.
> Три вида предложений:
>
> - **объявление**: какие строчки бывают, «A service S handles money»;
> - **факт**: одна строчка, «`billing` handles money.»;
> - **правило**: что из чего следует, «A service S is critical if S
>   handles money.»
>
> Большая буква — переменная: S значит «любой сервис». Слово в обратных
> кавычках — имя. Точка в конце — факт или правило, без точки —
> объявление.

Declared as facts:

- A service S handles money
- A service S is down

What we know:

- `billing` handles money.
- `cart` handles money.
- `search` is down.
- `billing` is down.

## Попробуй сам

> Ниже правила Ольги, переписанные почти дословно. Запусти. Первое
> движок не прочтёт: «money goes through S» он не знает и не станет
> угадывать, что это значит. Он покажет ближайшие предложения, которые
> знает. Выбери подходящее и перепиши правило. Проверка ждёт, что ночью
> разбудят billing и только его.

<!-- try -->
```rofl
A service S is critical if money goes through S.
A service S is paged at night if S is critical and S is down.
```

```rofl
? S is critical
never S is quiet at night
never S is woken for nothing
```

Declared as facts:

- A service S is expected at night

The answer Olga expects:

- `billing` is expected at night.

A service S is quiet at night if S is expected at night, unless S is paged at night.

A service S is woken for nothing if S is paged at night, unless S is expected at night.
