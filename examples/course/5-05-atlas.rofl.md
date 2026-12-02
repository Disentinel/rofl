---
reads:
  - "@graph"
  - "@ask"
  - "@style"
---

# Карта, которая отвечает: вопрос — это факт

> **Задача.** У платформы есть атлас: карта всех сервисов, по которой
> новички ходят в первую неделю (`npm run atlas` строит такую карту
> по дереву самого ROFL). На карте можно щёлкнуть по сервису и задать
> вопрос. Самое простое — каждый вопрос отправлять агенту: он умный,
> разберётся.
>
> За месяц новички задали 1 200 вопросов. 900 из них — «кто владелец?»
> и «от чего зависит?». Ответ на них уже лежит в модели, но каждый раз
> агент читал карту заново: тысяча токенов на вопрос, ответы чуть-чуть
> разные, и дважды он перепутал владельца, потому что в вики висела
> старая таблица.
>
> В атласе вопрос — это факт, как щелчок: `Q is asked about M`. Модель
> сама говорит правилами, на какие вопросы она отвечает (`answered by
> the notebook`), и такие уходят в её же тур по карте: бесплатно, одним
> и тем же ответом, с доказательством. Агенту достаётся только то, чего
> в модели нет (`needs an agent`). Агент — для нового, модель — для
> известного.

Declared as facts:

- A team T owns a service S
- A service S calls a service D

The map:

- `team_pay` owns `billing`.
- `team_cart` owns `cart`.
- `team_search` owns `search`.
- `cart` calls `billing`.
- `cart` calls `search`.
- `gateway` calls `cart`.

A thing S is a service if a team T owns S.

A service S has an owner if a team T owns S.

A thing S is a service if S calls a service D.

A thing D is a service if a service S calls D.

> Вопросы за утро, как их принёс щелчок по карте: о чём спросили и что
> написали.

The questions:

- `q1` is asked about `billing`.
- The question `q1` reads "кто владелец?".
- `q2` is asked about `cart`.
- The question `q2` reads "от чего зависит?".
- `q3` is asked about `search`.
- The question `q3` reads "почему вчера росла задержка?".
- `q4` is asked about `gateway`.
- The question `q4` reads "кто владелец?".

> Вопрос, на который модель берётся ответить, но ответа у неё нет, хуже,
> чем вопрос агенту: это и есть «не нашёл значит нет».

A question Q is claimed without an answer if the question Q is answered by the notebook, Q is asked about S, the question Q reads "кто владелец?", unless S has an owner.

A question Q is paid for twice if the question Q needs an agent, Q is asked about S, the question Q reads "кто владелец?" and a team T owns S.

A question Q is paid for twice if the question Q needs an agent, Q is asked about S, the question Q reads "от чего зависит?" and S calls a service D.

> Справа карта. Вопрос подписан под сервисом: зелёный ответила модель,
> фиолетовый ушёл агенту.

A mark S is a node if S is a service.

A mark S links to a mark D if S calls D.

A mark S is subtitled T if Q is asked about S and the question Q reads T.

A mark S is tagged `model_answers` if Q is asked about S and the question Q is answered by the notebook.

A mark S is tagged `to_agent` if Q is asked about S and the question Q needs an agent.

`model_answers` is coloured `limegreen`.

`to_agent` is coloured `violet`.

## Попробуй сам

> Первая попытка в ячейке: модель берёт себе все вопросы про
> владельца. Запусти: вопрос про зависимости `cart` всё ещё оплачен
> агенту, а про `gateway` модель взялась отвечать, хотя владельца у
> него в модели нет. Это «не нашёл, значит нет» в новом костюме.
>
> Перепиши: про владельца модель отвечает, только если владелец
> известен (`S has an owner`), и отвечает про зависимости. Вопрос про
> `gateway` пусть уйдёт агенту, а лучше человеку, который заполнит
> пробел. Вопрос про задержку search честно новый: он и должен уйти
> агенту.

<!-- try -->
```rofl
The question Q is answered by the notebook if the question Q reads "кто владелец?".
```

```rofl
draw graph
? the question Q needs an agent
never Q is paid for twice
never Q is claimed without an answer
```
