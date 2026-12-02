---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Переводчик, который иногда врёт

> **Задача.** Ночью упал billing. Кого будить? Каталог сервисов говорит:
> владелец `payments`. А в Slack с весны лежит сообщение Саши:
>
> «после миграции billing вроде теперь у platform, но каталог пока
> старый, не обновляли. ну там короче всё сложно»
>
> Знание компании живёт в таких фразах, и переводить их в факты — ровно
> то, что языковые модели делают лучше всех. Нажми кнопку: агент прочтёт
> каталог и сообщение Саши и скажет, кто владелец.

<!-- agent: Кто сейчас владелец сервиса billing, кого будить ночью? Назови одну команду. -->
```rofl
% the agent has not been asked yet
```

> Скорее всего, агент ответит `platform`, и, скорее всего, будет прав.
> Беда в форме ответа. Сообщение Саши говорило четыре вещи: есть
> предположение про platform, была миграция, каталог может быть
> устаревшим, говорящий не уверен. Ответ агента — одна аккуратная
> истина. Её легко положить в базу как факт, и через месяц никто не
> вспомнит, что это было «вроде».
>
> Строгий формат ответа (JSON по схеме) гарантирует, что объект
> допустимый, но не что он истинный (Executable Knowledge, гл. 6).
> Поэтому переводчик здесь пишет не факты, а **кандидатов**. Кандидат
> становится фактом, только когда его подтвердил тот, у кого есть право:
> запись каталога или владелец, сказавший это сам.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- The catalogue lists a team T as the owner of a service S
- A person P confirms that a team T owns a service S
- A person P speaks for a team T
- A person P hints that a team T owns a service S

The catalogue:

- The catalogue lists `payments` as the owner of `billing`.

Who speaks for whom:

- `sasha` speaks for `platform`.
- `olga` speaks for `payments`.

What Slack says:

- `sasha` hints that `platform` owns `billing`.

> Принятый владелец: тот, кто в каталоге, или тот, кого подтвердил
> человек от его же команды. Подтверждение снимает старую запись.

A team T is confirmed for a service S if a person P confirms that T owns S and P speaks for T.

A service S has a confirmed owner if a team T is confirmed for S.

A team T is the accepted owner of a service S if T is confirmed for S.

A team T is the accepted owner of a service S if the catalogue lists T as the owner of S, unless S has a confirmed owner.

> Ответ агента про billing — кандидат. Будят принятого владельца, а
> кандидата, который с ним расходится, показывают рядом: тут есть о чём
> спросить людей.

A team T is a candidate for `billing` if T is named by the agent, unless T is the accepted owner of `billing`.

A team T is paged for a service S if T is the accepted owner of S.

A service S is in doubt if a person P hints that a team T owns S, unless T is the accepted owner of S.

> Справа сервис и команды. Синим — кого будят, фиолетовым — кандидат
> агента, ещё не ставший фактом.

A mark S is a node if the catalogue lists a team T as the owner of S.

A mark T is a node if a person P speaks for T.

A mark T links to a mark S if T is the accepted owner of S.

A mark S is tagged `alarm` if S is in doubt.

A mark T is tagged `paged` if T is paged for a service S.

A mark T is tagged `candidate` if T is a candidate for `billing`.

A mark T is subtitled "агент: владелец" if T is named by the agent.

`paged` is coloured `lightskyblue`.

`alarm` is coloured `red`.

`candidate` is coloured `violet`.

The tour:

- `translate` is titled "Кандидат против факта".
- The tour `translate` is told in captions.
- The tour `translate` at its step 1 is titled "Что в каталоге" and says "Каталог говорит payments. Его и будят, пока никто не сказал иначе.".
- The tour `translate` at its step 1 lights `payments`.
- The tour `translate` at its step 2 is titled "Что в Slack" and says "Саша пишет «вроде platform». Это повод спросить, а не повод переписать каталог.".
- The tour `translate` at its step 2 lights `platform`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Ты написал Саше, и он ответил: да, billing теперь наш. Запиши его
> подтверждение. Будить начнут platform, а кандидат агента станет
> фактом, но не потому, что агент так сказал, а потому, что сказал тот,
> у кого есть право. Попробуй и наоборот: пусть вместо Саши подтвердит `olga`
> из payments. Будить будут payments, но сомнение останется: намёк Саши
> никто не опроверг и не принял.

<!-- try -->
```rofl
% nobody has confirmed anything yet
```

```rofl
draw graph
? T is paged for `billing`
? T is a candidate for `billing`
? S is in doubt
never S is in doubt
```
