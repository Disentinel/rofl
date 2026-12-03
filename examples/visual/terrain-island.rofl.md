---
reads:
  - "@terrain"
  - "@tour"
---

# An island, and a walk over it

> An island drawn from five peaks and nothing else: each peak raises a
> dome, a cell is as high as the highest dome over it, and the coast is
> where the ground falls under the sea. Three springs run down to their
> lowest neighbour cell by cell until they reach the sea or end in a lake.
> A walk goes from the harbour to the summit and down the other side; a
> leg that climbs more than 500 metres is steep and drawn red, and a camp
> may stand only where its night is no colder than the hut's.

Declared as facts:

- <a id="night_below"></a>A place M is too high for a night out
- <a id="steep"></a>A leg of R at the stop N is steep

```datalog
land(48, 34).
peak(monte_alto, 20, 14, 1950, 15).
peak(cresta, 29, 11, 1600, 12).
peak(pizzo, 34, 19, 1250, 11).
peak(colle, 11, 23, 700, 10).
peak(punta, 25, 26, 900, 9).
spring(north_spring, 23, 9).
spring(east_spring, 31, 16).
spring(west_spring, 15, 17).
place_at(harbour, 3, 27).
place_at(village, 5, 24).
place_at(hut, 14, 19).
place_at(cairn, 20, 14).
place_at(saddle, 25, 12).
place_at(camp, 29, 19).
place_at(beach, 37, 29).
route_stop(walk, 1, harbour). route_stop(walk, 2, village). route_stop(walk, 3, hut). route_stop(walk, 4, cairn).
route_stop(walk, 5, saddle). route_stop(walk, 6, camp). route_stop(walk, 7, beach).
called(monte_alto, "Monte Alto"). called(cresta, "Cresta"). called(pizzo, "Pizzo"). called(colle, "Colle"). called(punta, "Punta"). called(walk, "the walk").
```

```datalog
labelled(M, S) :- called(M, S).
steep(R, N) :- terrain_climb(R, N, C), C > 500.
tagged(B, steep) :- steep(R, N), terrain_leg(R, N, _, B).
night_below(M) :- place_at(M, _, _), M = camp, terrain_site(M, _, _, H), terrain_site(hut, _, _, HH), H > HH.
tag_colour(steep, "#e5484d").

tour(walk, "Over the top").
tour_step(walk, 1, "Off the boat", "The walk starts at the harbour on the west coast, sixty metres over the sea, and climbs to the village.").
step_lights(walk, 1, harbour). step_lights(walk, 1, village).
tour_step(walk, 2, "The hard part", "Two legs climb more than 500 metres: up to the hut, and from the hut to the cairn on Monte Alto.").
step_lights(walk, 2, village). step_lights(walk, 2, hut). step_lights(walk, 2, cairn). step_lights(walk, 2, monte_alto).
step_note(walk, 2, "steep", "A leg is steep when its end stands more than 500 metres higher than its start; the heights come from the domes, not from a map.").
step_points(walk, 2, "steep", cairn).
tour_step(walk, 3, "Along the ridge", "Down to the saddle under Cresta, where the north spring starts its way to the sea.").
step_lights(walk, 3, saddle). step_lights(walk, 3, cresta).
tour_step(walk, 4, "To the beach", "A night at the camp under Pizzo, by the pool where the east spring stops: every cell around it is higher. Then down to the beach.").
step_lights(walk, 4, camp). step_lights(walk, 4, beach). step_lights(walk, 4, pizzo).
```

```rofl
? terrain_site(M, X, Y, H)
? terrain_climb(walk, N, C)
? terrain_lake(S, X, Y)
never M lies under the sea
never M lies off the land
never M is too high for a night out
draw terrain
```
