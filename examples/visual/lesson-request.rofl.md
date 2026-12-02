---
reads:
  - rofl:visual/lesson.rofl.md
  - rofl:visual/tour.rofl.md
---

# How a request travels

> A lesson in the manner of an interactive system-design course, said as
> facts: one page load followed hop by hop. Each step adds a part or
> changes a cost; the meters over the picture, the total and what changed
> since the step before are the rules' (visual/lesson.rofl.md), and so is
> what is drawn at each step. The tour is the lesson's steps.

```datalog
part(you, laptop, 1, 8, 1). part(dns, dns, 5, 2, 2). part(server, server, 8, 8, 3). part(database, database, 13, 4, 5).
call(you, dns, request, 2). call(you, server, handshake, 3). call(you, server, request, 4). call(server, database, request, 5). call(server, you, response, 4).
cost(dns_time, 20, 2). cost(connect, 60, 3). cost(server_time, 40, 4). cost(download, 20, 4). cost(server_time, 55, 5). cost(server_time, 455, 6).
cost(dns_time, 0, 1). cost(connect, 0, 1). cost(server_time, 0, 1). cost(download, 0, 1).
name(dns_time, "DNS lookup"). name(connect, "connect"). name(server_time, "request + server"). name(download, "download"). name(total, "total").
place_of(dns_time, 1). place_of(connect, 2). place_of(server_time, 3). place_of(download, 4). place_of(total, 5).
name(dns, "DNS resolver"). name(server, "Web Server").
scanning_from(6).
address(you, "https://shop.example").
```

```datalog
thing(M, B) :- part(M, B, _, _, _).
placed(M, X, Y) :- part(M, _, X, Y, _).
appears_at(M, S) :- part(M, _, _, _, S).
link(M, N) :- call(M, N, _, _).
link_appears_at(M, N, S) :- call(M, N, _, S).
flows(M, N, K) :- call(M, N, K, S), now(T), S <= T.
meter_from(K, S, V) :- cost(K, V, S).
sums(total, K) :- cost(K, _, _).
meter_unit(K, "ms") :- place_of(K, _).
meter_order(K, I) :- place_of(K, I).
labelled(K, S) :- name(K, S).
link_says(you, dns, "cached · 5 min") :- now(S), S >= 2.
link_says(server, database, "ORDER BY score · 400 ms") :- now(S), scanning_from(F), S >= F.
badge(database, "400 ms · scanning") :- now(S), scanning_from(F), S >= F.
tagged(database, slow) :- now(S), scanning_from(F), S >= F.
tag_colour(slow, "#e5484d").
badge(M, S) :- address(M, S).
tour(load, "One page load").
tour_step(load, 1, "Hit Enter", "You type shop.example and press Enter. A lot happens before the page appears.").
step_lights(load, 1, you).
tour_step(load, 2, "Find address", "The browser asks DNS where shop.example lives; the answer is cached for five minutes.").
step_lights(load, 2, dns). step_lights(load, 2, you).
tour_step(load, 3, "Connect", "A connection costs round trips before a single byte of the page moves.").
step_lights(load, 3, server). step_lights(load, 3, you).
tour_step(load, 4, "Request", "GET /products goes to the web server, and the page comes back.").
step_lights(load, 4, server). step_lights(load, 4, you).
tour_step(load, 5, "Fetch data", "The server asks the database for the products.").
step_lights(load, 5, server). step_lights(load, 5, database).
tour_step(load, 6, "Slow query", "A new query sorts every product by a score; the database now takes 400 ms.").
step_lights(load, 6, database). step_lights(load, 6, server).
step_note(load, 6, "measure first", "The network is fine; the fix is in the database (see the Indexes lesson).").
step_points(load, 6, "measure first", database).
```

```rofl
? meter(K, V)
never M is not placed
draw lesson
```
