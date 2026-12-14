---
reads:
  - "@blocks"
  - "@tour"
---

# A cloud bill, month by month

> Six months of a cloud bill in two regions, as stacked bars in three
> dimensions: a column for each month and region, a block for each
> service in it, as tall as the thousands of dollars it cost. The stack
> is the blocks' own `stands on`: the database at the bottom, search on
> it, the API on search, the CDN on top. A column whose total is over
> its region's budget is drawn red whole; the rest are coloured by
> service. Turn it with the buttons to see the back row.

Declared as facts:

- <a id="cost"></a>In the region R in the month M the service S cost K thousand
- <a id="month_no"></a>The month M is number N
- <a id="region_row"></a>The region R stands in the row Y
- <a id="under"></a>The service S stands under the service T
- <a id="budget"></a>The region R may spend B thousand a month
- <a id="spent"></a>In the region R in the month M the total was T thousand
- <a id="over"></a>The region R went over budget in the month M

```datalog
cost(eu, jan, db, 3). cost(eu, jan, search, 1). cost(eu, jan, api, 2). cost(eu, jan, cdn, 1).
cost(eu, feb, db, 3). cost(eu, feb, search, 1). cost(eu, feb, api, 2). cost(eu, feb, cdn, 1).
cost(eu, mar, db, 3). cost(eu, mar, search, 2). cost(eu, mar, api, 2). cost(eu, mar, cdn, 1).
cost(eu, apr, db, 4). cost(eu, apr, search, 3). cost(eu, apr, api, 2). cost(eu, apr, cdn, 1).
cost(eu, may, db, 4). cost(eu, may, search, 1). cost(eu, may, api, 3). cost(eu, may, cdn, 1).
cost(eu, jun, db, 4). cost(eu, jun, search, 1). cost(eu, jun, api, 3). cost(eu, jun, cdn, 2).
cost(us, jan, db, 2). cost(us, jan, search, 1). cost(us, jan, api, 1). cost(us, jan, cdn, 1).
cost(us, feb, db, 2). cost(us, feb, search, 1). cost(us, feb, api, 2). cost(us, feb, cdn, 1).
cost(us, mar, db, 2). cost(us, mar, search, 1). cost(us, mar, api, 2). cost(us, mar, cdn, 2).
cost(us, apr, db, 3). cost(us, apr, search, 1). cost(us, apr, api, 2). cost(us, apr, cdn, 2).
cost(us, may, db, 3). cost(us, may, search, 1). cost(us, may, api, 2). cost(us, may, cdn, 1).
cost(us, jun, db, 3). cost(us, jun, search, 2). cost(us, jun, api, 2). cost(us, jun, cdn, 1).
month_no(jan, 0). month_no(feb, 1). month_no(mar, 2). month_no(apr, 3). month_no(may, 4). month_no(jun, 5).
region_row(eu, 0). region_row(us, 1).
under(db, search). under(search, api). under(api, cdn).
budget(eu, 9). budget(us, 8).
```

```datalog
spent(R, M, T) :- cost(R, M, db, A), cost(R, M, search, B), cost(R, M, api, C), cost(R, M, cdn, D), T is A + B + C + D.
over(R, M) :- spent(R, M, T), budget(R, B), T > B.
bar(R, M, S, K) :- cost(R, M, S, K).
block(b(R, M, S)) :- bar(R, M, S, _).
block_size(b(R, M, S), 2, 2, K) :- bar(R, M, S, K).
block_at(b(R, M, db), X, Y) :- bar(R, M, db, _), month_no(M, N), region_row(R, W), X is N * 3, Y is W * 4.
stands_on(b(R, M, T), b(R, M, S)) :- under(S, T), bar(R, M, S, _), bar(R, M, T, _).
labelled(b(R, M, S), "db") :- bar(R, M, S, _), S = db.
labelled(b(R, M, S), "search") :- bar(R, M, S, _), S = search.
labelled(b(R, M, S), "api") :- bar(R, M, S, _), S = api.
labelled(b(R, M, S), "cdn") :- bar(R, M, S, _), S = cdn.
tagged(b(R, M, S), over) :- bar(R, M, S, _), over(R, M).
tagged(b(R, M, S), S) :- bar(R, M, S, _), not over(R, M).
tag_colour(over, "#e5484d").
tag_colour(db, "#3E7BFA"). tag_colour(search, "#19A979"). tag_colour(api, "#945ECF"). tag_colour(cdn, "#D6BB2E").

tour(bill, "Where the money went").
tour_step(bill, 1, "January", "Both regions start under budget: seven thousand in the EU, five in the US.").
step_lights(bill, 1, b(eu, jan, db)). step_lights(bill, 1, b(eu, jan, search)). step_lights(bill, 1, b(eu, jan, api)). step_lights(bill, 1, b(eu, jan, cdn)).
tour_step(bill, 2, "The April spike", "Search tripled in the EU in April: a re-index ran all month, and the column went over nine.").
step_lights(bill, 2, b(eu, apr, search)). step_lights(bill, 2, b(eu, apr, db)).
step_note(bill, 2, "why red", "A column is red when its four services together cost more than the region's monthly budget.").
step_points(bill, 2, "why red", b(eu, apr, search)).
tour_step(bill, 3, "Creeping", "From May the EU database stays at four and the API grows: June is over again, with nothing spiking.").
step_lights(bill, 3, b(eu, may, db)). step_lights(bill, 3, b(eu, jun, db)). step_lights(bill, 3, b(eu, jun, api)). step_lights(bill, 3, b(eu, jun, cdn)).
```

```rofl
? over(R, M)
? spent(eu, M, T)
never M rests on itself
draw blocks
```
