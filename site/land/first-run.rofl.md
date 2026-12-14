---
reads:
  - "@lesson"
  - "@tour"
  - "@style"
---

# A first run

> You say how you think the system works. The model is written down in
> sentences the engine reads as they stand; the same model in the datalog
> form stands beside them on the page. The scan says what the code does.
> Where the two disagree, the check is red.

<!-- said -->

> The web and mobile apps talk to the gateway. The gateway hands orders to
> the orders service, which charges through billing and queues the
> notifications. Orders keeps its own table. Only billing may write to the
> payments table. Reports are behind the gateway too, and they only read.

<!-- /said -->

<!-- said-ru -->

> Веб и мобильное приложение ходят в gateway. Gateway передаёт заказы
> сервису orders, тот списывает деньги через billing и ставит уведомления
> в очередь. У orders своя таблица. В таблицу payments может писать только
> billing. Reports тоже стоит за gateway и только читает.

<!-- /said-ru -->

<!-- model -->

Declared as facts:

- <a id="calls"></a>A service A calls a service B
- <a id="may_write"></a>A service A may write to a table T
- <a id="writes"></a>The code of a service A writes to a table T

What you said:

- `web` calls `gateway`.
- `mobile` calls `gateway`.
- `gateway` calls `orders`.
- `gateway` calls `reports`.
- `orders` calls `billing`.
- `orders` calls `queue`.
- `queue` calls `notifications`.
- `orders` may write to `orders_table`.
- `billing` may write to `payments`.

What the scan of the code found:

- The code of `orders` writes to `orders_table`.
- The code of `billing` writes to `payments`.
- The code of `reports` writes to `payments`.
- The code of `nightly_fixup` writes to `payments`.

The rule, one sentence:

<a id="oversteps"></a>A service A oversteps on a table T if the code of A writes to T, unless A may write to T.

<!-- /model -->

<!-- datalog -->

```text
calls(web, gateway).
calls(mobile, gateway).
calls(gateway, orders).
calls(gateway, reports).
calls(orders, billing).
calls(orders, queue).
calls(queue, notifications).
may_write(orders, orders_table).
may_write(billing, payments).

writes(orders, orders_table).
writes(billing, payments).
writes(reports, payments).
writes(nightly_fixup, payments).

oversteps(A, T) :- writes(A, T), not may_write(A, T).
```

<!-- /datalog -->

```datalog
part(web, laptop, 1, 4, 1). part(mobile, phone, 1, 9, 1). part(gateway, balancer, 5, 6, 1).
part(reports, server, 9, 2, 1). part(billing, server, 13, 6, 1). part(orders, server, 9, 10, 1).
part(queue, queue, 13, 13, 1). part(notifications, server, 17, 13, 1).
part(payments, database, 17, 3, 1). part(orders_table, database, 13, 17, 1).
part(nightly_fixup, file, 22, 2, 2).
thing(M, B) :- part(M, B, _, _, _).
placed(M, X, Y) :- part(M, _, X, Y, _).
appears_at(M, S) :- part(M, _, _, _, S).
link(A, B) :- calls(A, B).
link_appears_at(A, B, 1) :- calls(A, B).
link(A, T) :- writes(A, T).
link_appears_at(A, T, 1) :- writes(A, T), may_write(A, T).
link_appears_at(A, T, 2) :- oversteps(A, T).
flows(A, B, request) :- calls(A, B).
flows(A, T, request) :- writes(A, T), may_write(A, T).
flows(A, T, leak) :- oversteps(A, T), now(S), S >= 2.
link_says(A, T, S) :- may_write(A, T), writes(A, T), word(L, may, S), shown_in(L).
link_says(A, T, W) :- oversteps(A, T), now(S), S >= 2, word(L, too, W), shown_in(L).
badge(A, W) :- oversteps(A, _), now(S), S >= 3, word(L, over, W), shown_in(L).
tagged(A, red) :- oversteps(A, _), now(S), S >= 3.
tag_colour(red, "#ff2a6d").
meter_from(said, 1, N) :- N is count(A, T : may_write(A, T)).
meter_from(found, 1, 0).
meter_from(found, 2, N) :- N is count(A, T : writes(A, T)).
meter_from(broken, 1, 0).
meter_from(broken, 3, N) :- N is count(A, T : oversteps(A, T)).
name(en, said, "writers you named"). name(en, found, "writers in the code"). name(en, broken, "rules broken"). name(en, orders_table, "orders table"). name(en, nightly_fixup, "nightly_fixup.sh").
name(ru, said, "кому ты разрешил писать"). name(ru, found, "кто пишет в коде"). name(ru, broken, "нарушено правил"). name(ru, orders_table, "таблица orders"). name(ru, nightly_fixup, "nightly_fixup.sh").
word(en, may, "may write"). word(en, too, "writes too"). word(en, over, "oversteps").
word(ru, may, "может писать"). word(ru, too, "тоже пишет"). word(ru, over, "нарушает").
labelled(K, S) :- name(L, K, S), shown_in(L).
meter_order(said, 1). meter_order(found, 2). meter_order(broken, 3).
tour_title(ru, run, "Первый запуск").
tour_text(ru, run, 1, "Что ты сказал", "Это твоя картина системы: кто кого вызывает и кто куда может писать. Писать могут два сервиса, каждый в свою таблицу.").
tour_text(ru, run, 2, "Что делает код", "Сканер читает код в факты теми же словами. Пишут четверо, а не двое: reports пишет в payments, и ещё ночной скрипт, о котором никто не говорил.").
tour_text(ru, run, 3, "Хм", "Твоё правило и код расходятся, и проверка показывает, где именно. Неправа либо модель, либо система.").
tour(T, S) :- tour_title(L, T, S), shown_in(L).
tour_step(T, N, A, B) :- tour_text(L, T, N, A, B), shown_in(L).
shown_in(en).
looks_like(all, grafema).
tour_title(en, run, "A first run").
tour_text(en, run, 1, "What you said", "This is your picture of the system: who calls whom, and who may write where. Two services may write, each to its own table.").
step_lights(run, 1, billing). step_lights(run, 1, payments). step_lights(run, 1, orders). step_lights(run, 1, orders_table).
tour_text(en, run, 2, "What the code does", "The scan reads the code into facts of the same words. Four things write, not two: reports writes to payments, and so does a nightly script nobody mentioned.").
step_lights(run, 2, reports). step_lights(run, 2, nightly_fixup). step_lights(run, 2, payments).
tour_text(en, run, 3, "Hmm", "Your rule and the code disagree, and the check says exactly where. Either the model is wrong or the system is.").
step_lights(run, 3, reports). step_lights(run, 3, nightly_fixup). step_lights(run, 3, payments).
```

```rofl
never A oversteps on T
never M is not placed
draw lesson
```
