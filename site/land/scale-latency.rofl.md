---
reads:
  - "@lesson"
  - "@tour"
  - "@style"
---

# Where the latency goes, across two datacentres

> A product spread over two datacentres, profiled from its traces: a
> hundred requests, each hop timed. A step of the tour is a kind of request
> and the hops it takes; the mean, the 99th percentile and the worst are
> computed by rules from the traces of those hops, so every number on the
> meters answers `why`. The users and the API are in Frankfurt, the primary
> database in Virginia.

```datalog
part(users, crowd, 1, 9, 1). part(edge, balancer, 6, 9, 1). part(api, server, 11, 9, 1).
part(cache, cache, 11, 3, 1). part(replica, database, 16, 5, 2).
part(primary, database, 23, 12, 3). part(queue, queue, 16, 15, 5).
name(en, queue, "write queue"). name(ru, queue, "очередь записи").
site(en, users, "EU"). site(en, api, "Frankfurt"). site(en, primary, "Virginia").
site(ru, users, "ЕС"). site(ru, api, "Франкфурт"). site(ru, primary, "Вирджиния").
hop(edge, users, edge). hop(api, edge, api). hop(cache, api, cache). hop(replica, api, replica). hop(ocean, api, primary). hop(queue, api, queue).
takes(1, edge). takes(1, api). takes(1, cache).
takes(2, edge). takes(2, api). takes(2, cache). takes(2, replica).
takes(3, edge). takes(3, api). takes(3, ocean).
takes(4, edge). takes(4, api). takes(4, cache). takes(4, ocean).
takes(5, edge). takes(5, api). takes(5, queue).
drains(queue, primary, 5).
```

> The traces. Each row is a request, a hop and the milliseconds it took.

```datalog
lat(1, edge, 7). lat(1, api, 13). lat(1, cache, 1). lat(1, replica, 12). lat(1, ocean, 95). lat(1, queue, 3).
lat(2, edge, 4). lat(2, api, 14). lat(2, cache, 1). lat(2, replica, 5). lat(2, ocean, 88). lat(2, queue, 2).
lat(3, edge, 8). lat(3, api, 13). lat(3, cache, 2). lat(3, replica, 19). lat(3, ocean, 82). lat(3, queue, 2).
lat(4, edge, 7). lat(4, api, 9). lat(4, cache, 1). lat(4, replica, 15). lat(4, ocean, 86). lat(4, queue, 4).
lat(5, edge, 7). lat(5, api, 9). lat(5, cache, 1). lat(5, replica, 18). lat(5, ocean, 98). lat(5, queue, 3).
lat(6, edge, 9). lat(6, api, 10). lat(6, cache, 1). lat(6, replica, 11). lat(6, ocean, 72). lat(6, queue, 3).
lat(7, edge, 4). lat(7, api, 4). lat(7, cache, 1). lat(7, replica, 18). lat(7, ocean, 88). lat(7, queue, 3).
lat(8, edge, 9). lat(8, api, 13). lat(8, cache, 2). lat(8, replica, 16). lat(8, ocean, 93). lat(8, queue, 1).
lat(9, edge, 5). lat(9, api, 16). lat(9, cache, 2). lat(9, replica, 17). lat(9, ocean, 236). lat(9, queue, 2).
lat(10, edge, 3). lat(10, api, 8). lat(10, cache, 1). lat(10, replica, 8). lat(10, ocean, 89). lat(10, queue, 1).
lat(11, edge, 7). lat(11, api, 12). lat(11, cache, 2). lat(11, replica, 15). lat(11, ocean, 86). lat(11, queue, 3).
lat(12, edge, 7). lat(12, api, 12). lat(12, cache, 2). lat(12, replica, 17). lat(12, ocean, 98). lat(12, queue, 4).
lat(13, edge, 7). lat(13, api, 12). lat(13, cache, 1). lat(13, replica, 110). lat(13, ocean, 81). lat(13, queue, 2).
lat(14, edge, 2). lat(14, api, 10). lat(14, cache, 1). lat(14, replica, 18). lat(14, ocean, 70). lat(14, queue, 2).
lat(15, edge, 10). lat(15, api, 3). lat(15, cache, 2). lat(15, replica, 6). lat(15, ocean, 220). lat(15, queue, 3).
lat(16, edge, 6). lat(16, api, 4). lat(16, cache, 4). lat(16, replica, 13). lat(16, ocean, 86). lat(16, queue, 3).
lat(17, edge, 11). lat(17, api, 8). lat(17, cache, 2). lat(17, replica, 11). lat(17, ocean, 89). lat(17, queue, 1).
lat(18, edge, 8). lat(18, api, 9). lat(18, cache, 1). lat(18, replica, 17). lat(18, ocean, 88). lat(18, queue, 3).
lat(19, edge, 8). lat(19, api, 10). lat(19, cache, 1). lat(19, replica, 10). lat(19, ocean, 109). lat(19, queue, 3).
lat(20, edge, 9). lat(20, api, 10). lat(20, cache, 2). lat(20, replica, 17). lat(20, ocean, 80). lat(20, queue, 2).
lat(21, edge, 9). lat(21, api, 10). lat(21, cache, 2). lat(21, replica, 11). lat(21, ocean, 234). lat(21, queue, 2).
lat(22, edge, 11). lat(22, api, 12). lat(22, cache, 1). lat(22, replica, 7). lat(22, ocean, 71). lat(22, queue, 2).
lat(23, edge, 8). lat(23, api, 14). lat(23, cache, 1). lat(23, replica, 10). lat(23, ocean, 77). lat(23, queue, 2).
lat(24, edge, 5). lat(24, api, 13). lat(24, cache, 1). lat(24, replica, 4). lat(24, ocean, 65). lat(24, queue, 2).
lat(25, edge, 9). lat(25, api, 14). lat(25, cache, 3). lat(25, replica, 17). lat(25, ocean, 94). lat(25, queue, 4).
lat(26, edge, 11). lat(26, api, 6). lat(26, cache, 1). lat(26, replica, 17). lat(26, ocean, 91). lat(26, queue, 3).
lat(27, edge, 8). lat(27, api, 57). lat(27, cache, 1). lat(27, replica, 14). lat(27, ocean, 82). lat(27, queue, 2).
lat(28, edge, 8). lat(28, api, 11). lat(28, cache, 2). lat(28, replica, 10). lat(28, ocean, 100). lat(28, queue, 2).
lat(29, edge, 10). lat(29, api, 10). lat(29, cache, 3). lat(29, replica, 16). lat(29, ocean, 97). lat(29, queue, 2).
lat(30, edge, 8). lat(30, api, 11). lat(30, cache, 1). lat(30, replica, 19). lat(30, ocean, 93). lat(30, queue, 3).
lat(31, edge, 8). lat(31, api, 12). lat(31, cache, 1). lat(31, replica, 21). lat(31, ocean, 221). lat(31, queue, 3).
lat(32, edge, 7). lat(32, api, 8). lat(32, cache, 2). lat(32, replica, 13). lat(32, ocean, 68). lat(32, queue, 3).
lat(33, edge, 5). lat(33, api, 4). lat(33, cache, 1). lat(33, replica, 7). lat(33, ocean, 90). lat(33, queue, 3).
lat(34, edge, 7). lat(34, api, 13). lat(34, cache, 3). lat(34, replica, 8). lat(34, ocean, 83). lat(34, queue, 4).
lat(35, edge, 7). lat(35, api, 19). lat(35, cache, 2). lat(35, replica, 26). lat(35, ocean, 94). lat(35, queue, 3).
lat(36, edge, 30). lat(36, api, 15). lat(36, cache, 1). lat(36, replica, 14). lat(36, ocean, 87). lat(36, queue, 4).
lat(37, edge, 6). lat(37, api, 8). lat(37, cache, 1). lat(37, replica, 26). lat(37, ocean, 84). lat(37, queue, 2).
lat(38, edge, 5). lat(38, api, 8). lat(38, cache, 1). lat(38, replica, 13). lat(38, ocean, 91). lat(38, queue, 1).
lat(39, edge, 7). lat(39, api, 9). lat(39, cache, 1). lat(39, replica, 15). lat(39, ocean, 77). lat(39, queue, 1).
lat(40, edge, 11). lat(40, api, 12). lat(40, cache, 1). lat(40, replica, 12). lat(40, ocean, 85). lat(40, queue, 3).
lat(41, edge, 8). lat(41, api, 16). lat(41, cache, 1). lat(41, replica, 17). lat(41, ocean, 76). lat(41, queue, 2).
lat(42, edge, 7). lat(42, api, 16). lat(42, cache, 2). lat(42, replica, 14). lat(42, ocean, 81). lat(42, queue, 1).
lat(43, edge, 5). lat(43, api, 12). lat(43, cache, 2). lat(43, replica, 87). lat(43, ocean, 96). lat(43, queue, 1).
lat(44, edge, 9). lat(44, api, 19). lat(44, cache, 2). lat(44, replica, 18). lat(44, ocean, 90). lat(44, queue, 1).
lat(45, edge, 8). lat(45, api, 42). lat(45, cache, 1). lat(45, replica, 14). lat(45, ocean, 81). lat(45, queue, 24).
lat(46, edge, 8). lat(46, api, 10). lat(46, cache, 2). lat(46, replica, 11). lat(46, ocean, 98). lat(46, queue, 2).
lat(47, edge, 7). lat(47, api, 12). lat(47, cache, 1). lat(47, replica, 25). lat(47, ocean, 80). lat(47, queue, 2).
lat(48, edge, 10). lat(48, api, 8). lat(48, cache, 3). lat(48, replica, 11). lat(48, ocean, 84). lat(48, queue, 1).
lat(49, edge, 7). lat(49, api, 12). lat(49, cache, 1). lat(49, replica, 14). lat(49, ocean, 92). lat(49, queue, 2).
lat(50, edge, 6). lat(50, api, 10). lat(50, cache, 2). lat(50, replica, 24). lat(50, ocean, 111). lat(50, queue, 1).
lat(51, edge, 8). lat(51, api, 13). lat(51, cache, 2). lat(51, replica, 17). lat(51, ocean, 85). lat(51, queue, 1).
lat(52, edge, 6). lat(52, api, 13). lat(52, cache, 2). lat(52, replica, 13). lat(52, ocean, 90). lat(52, queue, 2).
lat(53, edge, 6). lat(53, api, 13). lat(53, cache, 2). lat(53, replica, 13). lat(53, ocean, 94). lat(53, queue, 17).
lat(54, edge, 11). lat(54, api, 9). lat(54, cache, 2). lat(54, replica, 16). lat(54, ocean, 77). lat(54, queue, 1).
lat(55, edge, 8). lat(55, api, 8). lat(55, cache, 2). lat(55, replica, 10). lat(55, ocean, 84). lat(55, queue, 3).
lat(56, edge, 7). lat(56, api, 10). lat(56, cache, 1). lat(56, replica, 11). lat(56, ocean, 93). lat(56, queue, 3).
lat(57, edge, 5). lat(57, api, 7). lat(57, cache, 2). lat(57, replica, 26). lat(57, ocean, 96). lat(57, queue, 3).
lat(58, edge, 7). lat(58, api, 16). lat(58, cache, 2). lat(58, replica, 14). lat(58, ocean, 91). lat(58, queue, 4).
lat(59, edge, 9). lat(59, api, 19). lat(59, cache, 2). lat(59, replica, 17). lat(59, ocean, 96). lat(59, queue, 2).
lat(60, edge, 5). lat(60, api, 14). lat(60, cache, 1). lat(60, replica, 16). lat(60, ocean, 89). lat(60, queue, 3).
lat(61, edge, 10). lat(61, api, 8). lat(61, cache, 1). lat(61, replica, 16). lat(61, ocean, 99). lat(61, queue, 3).
lat(62, edge, 29). lat(62, api, 13). lat(62, cache, 2). lat(62, replica, 13). lat(62, ocean, 75). lat(62, queue, 4).
lat(63, edge, 10). lat(63, api, 13). lat(63, cache, 2). lat(63, replica, 76). lat(63, ocean, 192). lat(63, queue, 1).
lat(64, edge, 9). lat(64, api, 10). lat(64, cache, 1). lat(64, replica, 17). lat(64, ocean, 84). lat(64, queue, 4).
lat(65, edge, 11). lat(65, api, 12). lat(65, cache, 2). lat(65, replica, 13). lat(65, ocean, 107). lat(65, queue, 2).
lat(66, edge, 5). lat(66, api, 13). lat(66, cache, 2). lat(66, replica, 6). lat(66, ocean, 79). lat(66, queue, 2).
lat(67, edge, 8). lat(67, api, 10). lat(67, cache, 2). lat(67, replica, 15). lat(67, ocean, 74). lat(67, queue, 5).
lat(68, edge, 7). lat(68, api, 13). lat(68, cache, 1). lat(68, replica, 8). lat(68, ocean, 76). lat(68, queue, 1).
lat(69, edge, 7). lat(69, api, 10). lat(69, cache, 1). lat(69, replica, 12). lat(69, ocean, 86). lat(69, queue, 3).
lat(70, edge, 6). lat(70, api, 10). lat(70, cache, 1). lat(70, replica, 13). lat(70, ocean, 90). lat(70, queue, 2).
lat(71, edge, 10). lat(71, api, 6). lat(71, cache, 2). lat(71, replica, 16). lat(71, ocean, 93). lat(71, queue, 2).
lat(72, edge, 7). lat(72, api, 17). lat(72, cache, 1). lat(72, replica, 10). lat(72, ocean, 89). lat(72, queue, 3).
lat(73, edge, 30). lat(73, api, 10). lat(73, cache, 2). lat(73, replica, 17). lat(73, ocean, 82). lat(73, queue, 2).
lat(74, edge, 5). lat(74, api, 10). lat(74, cache, 1). lat(74, replica, 9). lat(74, ocean, 93). lat(74, queue, 2).
lat(75, edge, 4). lat(75, api, 15). lat(75, cache, 2). lat(75, replica, 105). lat(75, ocean, 71). lat(75, queue, 3).
lat(76, edge, 35). lat(76, api, 12). lat(76, cache, 2). lat(76, replica, 12). lat(76, ocean, 80). lat(76, queue, 2).
lat(77, edge, 8). lat(77, api, 11). lat(77, cache, 2). lat(77, replica, 13). lat(77, ocean, 96). lat(77, queue, 2).
lat(78, edge, 4). lat(78, api, 16). lat(78, cache, 2). lat(78, replica, 21). lat(78, ocean, 95). lat(78, queue, 1).
lat(79, edge, 6). lat(79, api, 14). lat(79, cache, 2). lat(79, replica, 22). lat(79, ocean, 287). lat(79, queue, 2).
lat(80, edge, 5). lat(80, api, 9). lat(80, cache, 1). lat(80, replica, 17). lat(80, ocean, 261). lat(80, queue, 3).
lat(81, edge, 8). lat(81, api, 17). lat(81, cache, 2). lat(81, replica, 19). lat(81, ocean, 82). lat(81, queue, 3).
lat(82, edge, 10). lat(82, api, 13). lat(82, cache, 2). lat(82, replica, 8). lat(82, ocean, 70). lat(82, queue, 4).
lat(83, edge, 11). lat(83, api, 11). lat(83, cache, 3). lat(83, replica, 13). lat(83, ocean, 94). lat(83, queue, 4).
lat(84, edge, 6). lat(84, api, 16). lat(84, cache, 1). lat(84, replica, 23). lat(84, ocean, 91). lat(84, queue, 2).
lat(85, edge, 7). lat(85, api, 12). lat(85, cache, 3). lat(85, replica, 11). lat(85, ocean, 86). lat(85, queue, 2).
lat(86, edge, 5). lat(86, api, 16). lat(86, cache, 2). lat(86, replica, 12). lat(86, ocean, 73). lat(86, queue, 4).
lat(87, edge, 6). lat(87, api, 10). lat(87, cache, 2). lat(87, replica, 21). lat(87, ocean, 85). lat(87, queue, 4).
lat(88, edge, 23). lat(88, api, 9). lat(88, cache, 1). lat(88, replica, 10). lat(88, ocean, 90). lat(88, queue, 3).
lat(89, edge, 9). lat(89, api, 12). lat(89, cache, 2). lat(89, replica, 20). lat(89, ocean, 78). lat(89, queue, 2).
lat(90, edge, 8). lat(90, api, 13). lat(90, cache, 3). lat(90, replica, 7). lat(90, ocean, 98). lat(90, queue, 3).
lat(91, edge, 6). lat(91, api, 9). lat(91, cache, 2). lat(91, replica, 24). lat(91, ocean, 80). lat(91, queue, 3).
lat(92, edge, 10). lat(92, api, 12). lat(92, cache, 2). lat(92, replica, 20). lat(92, ocean, 88). lat(92, queue, 2).
lat(93, edge, 12). lat(93, api, 13). lat(93, cache, 3). lat(93, replica, 14). lat(93, ocean, 85). lat(93, queue, 1).
lat(94, edge, 8). lat(94, api, 12). lat(94, cache, 1). lat(94, replica, 4). lat(94, ocean, 76). lat(94, queue, 2).
lat(95, edge, 7). lat(95, api, 16). lat(95, cache, 2). lat(95, replica, 13). lat(95, ocean, 85). lat(95, queue, 1).
lat(96, edge, 9). lat(96, api, 10). lat(96, cache, 1). lat(96, replica, 8). lat(96, ocean, 69). lat(96, queue, 3).
lat(97, edge, 5). lat(97, api, 13). lat(97, cache, 2). lat(97, replica, 20). lat(97, ocean, 87). lat(97, queue, 3).
lat(98, edge, 7). lat(98, api, 13). lat(98, cache, 1). lat(98, replica, 7). lat(98, ocean, 97). lat(98, queue, 3).
lat(99, edge, 9). lat(99, api, 6). lat(99, cache, 4). lat(99, replica, 7). lat(99, ocean, 87). lat(99, queue, 3).
lat(100, edge, 5). lat(100, api, 7). lat(100, cache, 2). lat(100, replica, 15). lat(100, ocean, 214). lat(100, queue, 3).
```

```datalog
step(S) :- takes(S, _).
total(S, T, V) :- step(S), lat(T, edge, _), V is sum(Ms ; H : takes(S, H), lat(T, H, Ms)).
all_ms(S, V) :- step(S), V is sum(X ; T : total(S, T, X)).
traces(S, N) :- step(S), N is count(T : total(S, T, _)).
meter_from(mean, S, V) :- all_ms(S, Sum), traces(S, N), V is Sum / N.
meter_from(p99, S, V) :- step(S), V is quantile(99, X ; T : total(S, T, X)).
meter_from(worst, S, V) :- step(S), V is max(X : total(S, _, X)).
meter_unit(K, "ms") :- meter_order(K, _).
meter_order(mean, 1). meter_order(p99, 2). meter_order(worst, 3).
name(en, mean, "mean"). name(en, p99, "p99"). name(en, worst, "worst of 100"). name(en, api, "API").
name(ru, mean, "среднее"). name(ru, p99, "p99"). name(ru, worst, "худший из 100"). name(ru, api, "API").
word(en, ocean, "the ocean"). word(en, later, "later, off the request").
word(ru, ocean, "океан"). word(ru, later, "позже, уже не в запросе").
labelled(K, S) :- name(L, K, S), shown_in(L).
thing(M, B) :- part(M, B, _, _, _).
placed(M, X, Y) :- part(M, _, X, Y, _).
appears_at(M, S) :- part(M, _, _, _, S).
link(A, B) :- hop(_, A, B).
first_at(H, S) :- takes(S, H), not earlier(H, S).
earlier(H, S) :- takes(S, H), takes(R, H), R < S.
link_appears_at(A, B, S) :- hop(H, A, B), first_at(H, S).
flows(A, B, request) :- hop(H, A, B), now(S), takes(S, H).
link(A, B) :- drains(A, B, _).
link_appears_at(A, B, S) :- drains(A, B, S).
flows(A, B, handshake) :- drains(A, B, F), now(S), S >= F.
link_says(api, primary, W) :- now(S), takes(S, ocean), word(L, ocean, W), shown_in(L).
link_says(queue, primary, W) :- now(S), S >= 5, word(L, later, W), shown_in(L).
badge(M, S) :- site(L, M, S), shown_in(L).
tagged(primary, slow) :- now(S), takes(S, ocean).
tag_colour(slow, "#ff2a6d").
tour_title(ru, profile, "Куда уходит время").
tour_text(ru, profile, 1, "Чтение из кэша", "Большинство чтений остаётся во Франкфурте и заканчивается в кэше.").
tour_text(ru, profile, 2, "Промах кэша", "Промах идёт дальше, в местную реплику. Среднее сдвигается чуть-чуть, хвост заметнее.").
tour_text(ru, profile, 3, "Запись", "Запись должна дойти до основной базы, а она за океаном.").
tour_text(ru, profile, 4, "Прочитать свою запись", "Чтение, которому нужна только что сделанная запись, тоже идёт в основную базу.").
tour_text(ru, profile, 5, "Запись через очередь", "Запрос заканчивается в очереди во Франкфурте, а океан пересекается уже после ответа пользователю.").
tour(T, S) :- tour_title(L, T, S), shown_in(L).
tour_step(T, N, A, B) :- tour_text(L, T, N, A, B), shown_in(L).
shown_in(en).
looks_like(all, grafema).
tour_title(en, profile, "Where the latency goes").
tour_text(en, profile, 1, "A read, cached", "Most reads stay in Frankfurt and end at the cache.").
step_lights(profile, 1, users). step_lights(profile, 1, edge). step_lights(profile, 1, api). step_lights(profile, 1, cache).
tour_text(en, profile, 2, "A cache miss", "A miss goes on to the local replica. The mean moves a little, the tail more.").
step_lights(profile, 2, cache). step_lights(profile, 2, replica).
tour_text(en, profile, 3, "A write", "A write must reach the primary, and the primary is across the ocean.").
step_lights(profile, 3, api). step_lights(profile, 3, primary).
tour_text(en, profile, 4, "Read your own write", "A read that must see the write just made goes to the primary too.").
step_lights(profile, 4, cache). step_lights(profile, 4, api). step_lights(profile, 4, primary).
tour_text(en, profile, 5, "Writes through a queue", "The request ends at a queue in Frankfurt; the ocean is crossed after the user has the answer.").
step_lights(profile, 5, queue). step_lights(profile, 5, primary).
```

```rofl
? meter(K, V)
never M is not placed
draw lesson
```
