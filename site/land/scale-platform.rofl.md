---
reads:
  - "@scene"
  - "@tour"
  - "@style"
---

# Two products on one platform

> A company in five layers: what a person touches, the business logic, the
> integration between systems, the data pipelines, the storage. Two
> products, a shop and an ads business, stand on shared ground. Each part
> has an owner product and a team that answers for it; on every layer the
> shop stands in the near column, the shared parts in the middle, the ads
> business in the far one. Rules say which
> links cross a product's border, and split the cost of every shared part
> between the products by how many of their parts use it, directly or
> through other shared parts; the bars at the
> side are the bill.

```datalog
part(shop_web, client, shop, storefront). part(shop_app, client, shop, storefront). part(ads_console, client, ads, growth).
part(catalog, logic, shop, storefront). part(checkout, logic, shop, storefront). part(pricing, logic, shop, storefront).
part(campaigns, logic, ads, growth). part(bidding, logic, ads, growth). part(identity, logic, shared, platform).
part(gateway, integration, shared, platform). part(event_bus, integration, shared, platform).
part(payments_adapter, integration, shop, storefront). part(partner_feed, integration, ads, growth).
part(clickstream, pipelines, shared, data). part(recommend_job, pipelines, shop, data). part(attribution_job, pipelines, ads, data).
part(orders_db, storage, shop, storefront). part(catalog_db, storage, shop, storefront). part(campaigns_db, storage, ads, growth).
part(warehouse, storage, shared, data). part(object_store, storage, shared, platform).
floor(client, logic). floor(logic, integration). floor(integration, pipelines). floor(pipelines, storage).
named(en, client, "client"). named(en, logic, "business logic"). named(en, integration, "integration"). named(en, pipelines, "data pipelines"). named(en, storage, "storage"). named(en, bill, "the bill").
named(ru, client, "клиент"). named(ru, logic, "бизнес-логика"). named(ru, integration, "интеграция"). named(ru, pipelines, "пайплайны данных"). named(ru, storage, "хранение"). named(ru, bill, "счёт").
uses(shop_web, gateway). uses(shop_app, gateway). uses(ads_console, gateway).
uses(gateway, catalog). uses(gateway, checkout). uses(gateway, campaigns). uses(gateway, identity).
uses(checkout, pricing). uses(checkout, payments_adapter). uses(checkout, orders_db). uses(checkout, event_bus).
uses(catalog, catalog_db). uses(pricing, catalog_db). uses(catalog, object_store).
uses(campaigns, campaigns_db). uses(campaigns, bidding). uses(bidding, event_bus). uses(bidding, partner_feed).
uses(event_bus, clickstream). uses(clickstream, warehouse).
uses(recommend_job, warehouse). uses(recommend_job, catalog_db).
uses(attribution_job, warehouse). uses(attribution_job, campaigns_db). uses(attribution_job, orders_db).
uses(partner_feed, object_store).
cost(gateway, 40). cost(identity, 20). cost(event_bus, 30). cost(clickstream, 60). cost(warehouse, 120). cost(object_store, 30).
cost(shop_web, 10). cost(shop_app, 10). cost(catalog, 20). cost(checkout, 30). cost(pricing, 10). cost(payments_adapter, 10).
cost(recommend_job, 40). cost(orders_db, 50). cost(catalog_db, 30).
cost(ads_console, 10). cost(campaigns, 20). cost(bidding, 60). cost(partner_feed, 10). cost(attribution_job, 50). cost(campaigns_db, 20).
looks(orders_db, cylinder). looks(catalog_db, cylinder). looks(campaigns_db, cylinder). looks(warehouse, cylinder). looks(object_store, cylinder).
looks(event_bus, torus). looks(gateway, cone). looks(shop_web, sphere). looks(shop_app, sphere). looks(ads_console, sphere).
product(shop). product(ads).
```

```datalog
owner(M, P) :- part(M, _, P, _).
reaches(M, S) :- uses(M, S), owner(S, shared).
reaches(M, S) :- uses(M, X), owner(X, shared), reaches(X, S).
user_of(S, P, M) :- reaches(M, S), owner(M, P), product(P).
users(S, P, N) :- owner(S, shared), product(P), N is count(M : user_of(S, P, M)).
all_users(S, N) :- owner(S, shared), N is count(M, P : user_of(S, P, M)).
share(S, P, V) :- cost(S, C), users(S, P, N), all_users(S, A), A > 0, V is C * N / A.
own(P, V) :- product(P), V is sum(C ; M : owner(M, P), cost(M, C)).
shared_part(P, V) :- product(P), V is sum(X ; S : share(S, P, X)).
bill(P, V) :- own(P, A), shared_part(P, B), V is A + B.
crosses(M, N) :- uses(M, N), owner(M, P), owner(N, Q), product(P), product(Q), P != Q.
unowned(S) :- owner(S, shared), all_users(S, 0).

node(M) :- part(M, _, _, _).
on_layer(M, L) :- part(M, L, _, _).
layer_above(L, K) :- floor(L, K).
labelled(K, S) :- named(L, K, S), shown_in(L).
shape(M, S) :- looks(M, S).
link(M, N) :- uses(M, N).
tagged(M, P) :- owner(M, P).
link_tagged(M, N, crossing) :- crosses(M, N).
tag_colour(shop, "#00e5ff"). tag_colour(ads, "#b14eff"). tag_colour(shared, "#6b8093"). tag_colour(crossing, "#ff2a6d").
node_height(M, H) :- cost(M, C), H is 1 + C / 80.
node(pays(P)) :- product(P).
on_layer(pays(P), bill) :- product(P).
layer_side(bill).
tagged(pays(P), P) :- product(P).
node_height(pays(P), H) :- bill(P, V), H is V / 100.
bill_name(en, shop, "the shop's bill"). bill_name(en, ads, "the ads bill").
bill_name(ru, shop, "счёт магазина"). bill_name(ru, ads, "счёт рекламы").
labelled(pays(P), S) :- bill_name(L, P, S), shown_in(L).
column(shop, 0). column(shared, 1). column(ads, 2).
stands_at(M, R) :- owner(M, P), column(P, R).
tour_title(ru, borders, "Границы и счёт").
tour_text(ru, borders, 1, "Магазин", "Всё, чем владеет продукт «магазин», от страниц до таблиц.").
tour_text(ru, borders, 2, "Реклама", "Второй продукт, в тех же пяти слоях.").
tour_text(ru, borders, 3, "Общая земля", "Шлюз, identity, шина событий, clickstream, хранилище и object store служат обоим.").
tour_text(ru, borders, 4, "Кто отвечает", "Ответственность команды режет продукты поперёк: команда данных ведёт пайплайны обоих и хранилище под ними.").
tour_text(ru, borders, 5, "Граница нарушена", "Одна связь идёт из части одного продукта прямо в хранилище другого. Её нашло правило, никто её не рисовал.").
tour_text(ru, borders, 6, "Счёт", "Стоимость каждой общей части делится по тому, сколько частей каждого продукта ей пользуются, напрямую или через другие общие части. Два столбика показывают, сколько платит каждый продукт.").
tour(T, S) :- tour_title(L, T, S), shown_in(L).
tour_step(T, N, A, B) :- tour_text(L, T, N, A, B), shown_in(L).
shown_in(en).
looks_like(all, grafema).
tour_title(en, borders, "Borders and the bill").
tour_text(en, borders, 1, "The shop", "Everything the shop product owns, from its pages down to its tables.").
step_lights(borders, 1, M) :- owner(M, shop).
tour_text(en, borders, 2, "The ads business", "The second product, in the same five layers.").
step_lights(borders, 2, M) :- owner(M, ads).
tour_text(en, borders, 3, "Shared ground", "The gateway, identity, the event bus, the clickstream, the warehouse and the object store serve both.").
step_lights(borders, 3, M) :- owner(M, shared).
tour_text(en, borders, 4, "Who answers for it", "A team's responsibility cuts across products: the data team runs the pipelines of both and the warehouse under them.").
step_lights(borders, 4, M) :- part(M, _, _, data).
tour_text(en, borders, 5, "A border crossed", "One link goes from a part of one product straight into the other's storage. The rule found it; nobody drew it.").
step_lights(borders, 5, M) :- crosses(M, _).
step_lights(borders, 5, N) :- crosses(_, N).
tour_text(en, borders, 6, "The bill", "Each shared part's cost is split by how many parts of each product use it, directly or through other shared parts. The two bars are what each product pays.").
step_lights(borders, 6, pays(P)) :- product(P).
```

```rofl
? bill(P, V)
? crosses(M, N)
never unowned(S)
never L lies above itself
never M is on no layer
draw scene
```
