---
reads:
  - "@graph"
  - "@tour"
  - "@style"
---

# Четыре разных события

> **Задача.** Пятница, недельный отчёт. В понедельник на дашборде
> правила «у каждого сервиса в проде есть владелец» горели четыре
> красные клетки: `billing`, `cart`, `search`, `service_x`. В пятницу
> ноль. Минус сто процентов за неделю. Тимлид платформы спрашивает
> тебя: кого хвалить?
>
> Ответ, кажется, очевиден: команды починили. Можно даже не думать, а
> спросить агента, он прочтёт отчёт и скажет то же самое. Но зелёная
> клетка говорит только, что правило больше не срабатывает. Почему оно
> перестало, она не говорит.
>
> А причин бывает ровно четыре (Executable Knowledge, гл. 3): мир
> изменился; наше знание о мире изменилось; изменилось правило
> толкования; мир изменился в ответ на саму модель. Дашборд рисует все
> четыре одной зелёной стрелкой вверх. Модель может их развести,
> если помнит не только сегодняшний ответ, а и то, из чего он сделан.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A service S runs in production
- A day D is a report day
- A person P owns a service S on a day D
- The catalogue names a person P as the owner of a service S on a day D
- A service S is internal
- The policy exempts internal services on a day D
- A release of a service S was due on a day D
- A service S was fixed
- A service S was learned
- A service S was excused
- A service S answered the model

> Что было на самом деле за неделю. Модель этого не пересказывает,
> это её факты: кто чем владел в каждый из дней, что в эти дни знал
> каталог, какая политика действовала и какой релиз стоял в плане.

The week:

- `monday` is a report day.
- `friday` is a report day.
- `billing` runs in production.
- `cart` runs in production.
- `search` runs in production.
- `service_x` runs in production.

> `billing`: во вторник команда нашла настоящего владельца.

Billing:

- `boris` owns `billing` on `friday`.
- The catalogue names `boris` as the owner of `billing` on `friday`.

> `search`: владелица была всегда, в каталог её внёс импорт из HR в
> четверг.

Search:

- `vera` owns `search` on `monday`.
- `vera` owns `search` on `friday`.
- The catalogue names `vera` as the owner of `search` on `friday`.

> `service_x`: внутренний сервис, а в среду политику поменяли.

Service x:

- `service_x` is internal.
- The policy exempts internal services on `friday`.

> `cart`: в понедельник релиз заблокировало само правило, во вторник в
> поле «владелец» вписали бота.

Cart:

- A release of `cart` was due on `monday`.
- `deploy_bot` owns `cart` on `friday`.
- The catalogue names `deploy_bot` as the owner of `cart` on `friday`.

> Правило компании, как его считает дашборд: нет записи о владельце в
> каталоге, и сервис не освобождён политикой, значит, красная клетка.

A service S is exempt on a day D if S is internal and the policy exempts internal services on D.

A service S is listed with an owner on a day D if the catalogue names a person P as the owner of S on D.

A service S lacks an owner on a day D if S runs in production and D is a report day, unless S is listed with an owner on D, unless S is exempt on D.

> Модель не только смотрит, она действует: красная клетка блокирует
> релиз. Это тоже вывод, и он тоже остаётся в мире.

A release of a service S is blocked if a release of S was due on a day D and S lacks an owner on D.

A service S is closed this week if S lacks an owner on `monday`, unless S lacks an owner on `friday`.

A service S was owned before the week if a person P owns S on `monday`.

<!-- agent: За неделю правило «у каждого сервиса есть владелец» ушло с четырёх нарушений (billing, cart, search, service_x) до нуля. Какие команды починили свои сервисы? Назови сервисы, которые починили. -->
```rofl
% the agent has not been asked yet
```

> Если агент похвалил команду за сервис, где мир не менялся, фиолетовым
> загорится незаслуженная похвала.

A thing X is praised for nothing if X is named by the agent, unless X was fixed.

> Справа четыре сервиса и то, что закрыло каждый. Зелёный: мир
> изменился. Синий: изменилось наше знание. Оранжевый: изменилось
> правило. Красный: мир ответил на модель. Серый: закрыт, а почему,
> модель не знает.

A mark S is a node if S runs in production.

A mark P is a node if P owns a service S on `friday`, unless P owns S on `monday`.

A mark P links to a mark S if P owns S on `friday`, unless P owns S on `monday`.

A mark `hr_import` is a node if S was learned.

A mark `hr_import` links to a mark S if S was learned.

A mark `policy_v2` is a node if S was excused.

A mark `policy_v2` links to a mark S if S was excused.

A mark `blocked_release` is a node if a release of S is blocked.

A mark `blocked_release` links to a mark S if a release of S is blocked.

A mark S is tagged `world` if S was fixed.

A mark S is tagged `knowledge` if S was learned.

A mark S is tagged `rule` if S was excused.

A mark S is tagged `answered` if S answered the model.

A mark S is tagged `unsorted` if S is closed for no reason.

`world` is coloured `limegreen`.

`knowledge` is coloured `steelblue`.

`rule` is coloured `orange`.

`answered` is coloured `red`.

`unsorted` is coloured `lightgrey`.

A mark X is subtitled "агент: починили" if X is named by the agent.

A mark X is tagged `praised` if X is praised for nothing.

`praised` is coloured `violet`.

The tour:

- `week` is titled "Одна зелёная стрелка, четыре события".
- The tour `week` is told in captions.
- The tour `week` at its step 1 is titled "Мир изменился" and says "У billing появился владелец, которого в понедельник не было. Вот это и есть починка.".
- The tour `week` at its step 1 lights `billing`.
- The tour `week` at its step 2 is titled "Изменилось знание" and says "Vera владела search и в понедельник. Мир тот же, просто каталог узнал о ней в четверг.".
- The tour `week` at its step 2 lights `search`.
- The tour `week` at its step 3 is titled "Изменилось правило" and says "service_x никто не трогал. Политика стала освобождать внутренние сервисы, и нарушение исчезло вместе с правилом.".
- The tour `week` at its step 3 lights `service_x`.
- The tour `week` at its step 4 is titled "Мир ответил на модель" and says "Правило заблокировало релиз cart, и в поле владельца вписали бота. Клетка зелёная, владельца нет. Это Гудхарт.".
- The tour `week` at its step 4 lights `cart`.

```datalog
tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).
style(lit, edge, "orange").
```

## Попробуй сам

> Сейчас в ячейке логика дашборда: всё, что закрылось, записано в
> «мир изменился». Запусти, и проверки урока покажут три сервиса,
> которые так подписывать нельзя.
>
> Проверки ниже и есть четыре слова главы, записанные нейтрально, как
> советует книга: не «саботаж», а «нарушение исчезло, хотя у объекта
> тот же владелец». Допиши ещё три правила (`S was learned`, `S was excused`, `S answered the model`) и сузь
> первое так, чтобы каждый закрытый сервис получил ровно одно событие.
>
> Обрати внимание на cart. Его закрыла не команда и не правило, а сама
> модель: она заблокировала релиз, и люди нашли самый дешёвый путь к
> зелёной клетке. Пока модель не помнит своих же действий, этот случай
> неотличим от настоящей починки.

<!-- try -->
```rofl
A service S was fixed if S is closed this week.
```

> Что каждое слово не может значить. Это условия, а не ответ: правило
> для каждого слова пишешь ты.

A service S is sorted wrongly if S was fixed and S was owned before the week.

A service S is sorted wrongly if S was fixed and S is exempt on `friday`.

A service S is sorted wrongly if S was fixed and a release of S is blocked.

A service S is sorted wrongly if S was learned, unless S was owned before the week.

A service S is sorted wrongly if S was excused, unless S is exempt on `friday`.

A service S is sorted wrongly if S answered the model, unless a release of S is blocked.

A service S is closed for no reason if S is closed this week, unless S was fixed, unless S was learned, unless S was excused, unless S answered the model.

```rofl
draw graph
? S is closed this week
? S is sorted wrongly
never S is sorted wrongly
never S is closed for no reason
```
