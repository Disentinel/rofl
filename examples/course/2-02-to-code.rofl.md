---
reads:
  - "@graph"
  - "@style"
---

# От предложений к коду: одни и те же строчки

> **Задача.** Дима из platform предложения не любит: «английский для
> правил это баловство, дайте мне Datalog». Ольга не читает Datalog.
> Можно попросить агента переводить туда и обратно, но перевод агента
> остаётся пересказом: однажды он потеряет `unless`, и правило «будить,
> если упал, кроме плановых работ» станет «будить, если упал».
>
> В ROFL перевода нет. Предложение и строчка кода пишут в одну и ту же
> таблицу. «A service S handles money» и `handles_money(S)` означают
> одно отношение: у предложения есть имя, и Datalog пишет по этому
> имени. Имя задаёт метка перед объявлением. Правило Ольги и правило
> Димы пишут в одну таблицу, и проверка не знает, кто из них что писал.
>
> В конце любого урока под «Модель урока целиком» лежит тот же урок
> кодом. Сравни: строчка в строчку.

Declared as facts:

- <a id="handles_money"></a>A service S handles money
- <a id="down"></a>A service S is down
- <a id="maintenance"></a>A service S is under planned maintenance
- A service S is expected at night
- <a id="paged_at_night"></a>A service S is paged at night

What we know:

- `billing` handles money.
- `cart` handles money.
- `billing` is down.
- `cart` is down.
- `cart` is under planned maintenance.
- `billing` is expected at night.

> Правило Ольги записано предложением: критичен сервис, через который
> идут деньги.

<a id="critical"></a>A service S is critical if S handles money.

A service S is quiet at night if S is expected at night, unless S is paged at night.

A service S is woken for nothing if S is paged at night, unless S is expected at night.

## Попробуй сам

> Правило «будить ночью» Дима пишет кодом. Ниже его первая версия,
> дословный перевод агента. Запусти: разбудят и cart, хотя у него
> плановые работы. Агент потерял «кроме». Допиши в тело `not
> maintenance(S)`. Проверки написаны предложениями и читают таблицу,
> которую заполнил код.

<!-- try -->
```datalog
paged_at_night(S) :- critical(S), down(S).
```

```rofl
? S is paged at night
never S is quiet at night
never S is woken for nothing
```
