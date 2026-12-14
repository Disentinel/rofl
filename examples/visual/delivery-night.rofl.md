---
reads:
  - "@graph"
  - "@tour"
---

# Tonight's deliveries

> One night of a courier service: the depot loads two trucks, each truck
> drives to a hub, and from the hubs vans, bikes and scooters take the
> parcels to the districts. Each part is drawn as what it is, by the
> icons the graph knows and one the notebook draws itself, a house for a
> district. A vehicle carrying more than its kind can is overloaded and
> red; a district that any overloaded vehicle on its way serves is amber,
> as late as the slowest link before it.

Declared as facts:

- <a id="drives"></a>A part A hands its parcels to a part B
- <a id="is_a"></a>A part P is a K
- <a id="carries"></a>A vehicle V carries N parcels
- <a id="holds"></a>A kind K holds N parcels
- <a id="overloaded"></a>A vehicle V is overloaded
- <a id="late"></a>A district D will be late
- <a id="unserved"></a>A district D is served by nothing

```datalog
is_a(depot, store). is_a(truck_a, truck). is_a(truck_b, truck). is_a(north_hub, gate). is_a(south_hub, gate).
is_a(van_1, van). is_a(van_2, van). is_a(bike_1, bike). is_a(bike_2, bike). is_a(scooter_1, scooter).
is_a(old_town, district). is_a(harbour, district). is_a(campus, district). is_a(hills, district). is_a(market, district). is_a(riverside, district).
drives(depot, truck_a). drives(depot, truck_b). drives(truck_a, north_hub). drives(truck_b, south_hub).
drives(north_hub, van_1). drives(north_hub, bike_1). drives(north_hub, scooter_1).
drives(south_hub, van_2). drives(south_hub, bike_2).
drives(van_1, harbour). drives(van_1, hills). drives(bike_1, old_town). drives(scooter_1, campus).
drives(van_2, market). drives(bike_2, riverside). drives(bike_2, market).
carries(truck_a, 180). carries(truck_b, 140). carries(van_1, 70). carries(van_2, 55).
carries(bike_1, 14). carries(bike_2, 26). carries(scooter_1, 9).
holds(truck, 200). holds(van, 60). holds(bike, 20). holds(scooter, 12).
```

```datalog
node(P) :- is_a(P, _).
link(A, B) :- drives(A, B).
vehicle(V) :- carries(V, _).
overloaded(V) :- carries(V, N), is_a(V, K), holds(K, C), N > C.
waits(D, V) :- drives(V, D), vehicle(V).
waits(D, V) :- drives(U, D), waits(U, V).
late(D) :- is_a(D, district), waits(D, V), overloaded(V).
served(D) :- drives(_, D).
unserved(D) :- is_a(D, district), not served(D).
icon(P, K) :- is_a(P, K), K != district.
icon(P, house) :- is_a(P, district).
icon_drawing(house, "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32' fill='currentColor' stroke='#2d3330' stroke-width='1.5' stroke-linejoin='round'><path d='M4 16 L16 5 L28 16 V28 H4 Z'/><rect x='13' y='19' width='6' height='9' fill='#fff' fill-opacity='.8'/><rect x='7' y='18' width='4' height='4' fill='#fff' fill-opacity='.8'/></svg>").
tagged(V, overloaded) :- overloaded(V).
tagged(D, late) :- late(D).
tag_colour(overloaded, "#e5484d").
tag_colour(late, "#f5a524").

tour(night, "Tonight, from the depot out").
tour_step(night, 1, "Loading", "The depot loads two trucks: 180 parcels north, 140 south, both within the 200 a truck holds.").
step_lights(night, 1, depot). step_lights(night, 1, truck_a). step_lights(night, 1, truck_b).
tour_step(night, 2, "Two too full", "van_1 took 70 parcels where a van holds 60, and bike_2 took 26 where a bike holds 20.").
step_lights(night, 2, van_1). step_lights(night, 2, bike_2).
step_note(night, 2, "overloaded", "A vehicle is overloaded when it carries more parcels than its kind holds.").
step_points(night, 2, "overloaded", van_1).
tour_step(night, 3, "Who waits", "Harbour and hills wait on van_1, riverside and market on bike_2: four districts late. Market is late though van_2 serves it too.").
step_lights(night, 3, harbour). step_lights(night, 3, hills). step_lights(night, 3, riverside). step_lights(night, 3, market).
tour_step(night, 4, "On time", "Old town and campus get theirs by bike and scooter, both under their load.").
step_lights(night, 4, old_town). step_lights(night, 4, campus). step_lights(night, 4, bike_1). step_lights(night, 4, scooter_1).
```

```rofl
? overloaded(V)
? late(D)
never D is served by nothing
draw graph
```
