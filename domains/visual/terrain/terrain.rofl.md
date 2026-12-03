---
world: view-terrain
---

# The terrain view

> The words a notebook draws a land in three dimensions with: a grid of
> cells, mountains raised on it, the sea where the ground falls under
> zero, rivers running down from their springs, places on the ground and
> routes between them. The relief is not given cell by cell: each peak
> raises a dome around it, and a cell is as high as the highest dome over
> it, a `max` lattice. A river goes from each cell to its lowest
> neighbour, a `min` lattice, until it reaches the sea, or ends in a lake
> where every neighbour is higher. The picture is lit from the side, tinted
> by height from the sea floor to the snow, and turned by the mouse. Each
> place, peak and route is a mark: tagged, coloured by its tag, lit and
> picked like any mark, and a tour walks it.

Declared as facts:

- <a id="land"></a>The land is W cells wide and D cells deep
- <a id="peak"></a>A peak P rises at X Y to H metres over R cells
- <a id="spring"></a>A spring S rises at X Y
- <a id="place_at"></a>A place M lies at X Y
- <a id="route_stop"></a>A route R at the stop N goes through a place M
- <a id="tagged"></a>A mark M is tagged a tag K
- <a id="labelled"></a>A mark M is labelled S
- <a id="tag_colour"></a>A tag K is coloured C
- <a id="frame"></a>A mark M is in the frame F
- <a id="terrain_land"></a>The land drawn is W by D
- <a id="terrain_height"></a>The ground at X Y is H metres high
- <a id="terrain_low"></a>The lowest neighbour of X Y is H metres high
- <a id="terrain_flow"></a>Water at X Y runs to X2 Y2
- <a id="terrain_river"></a>The river from S runs through X Y
- <a id="terrain_lake"></a>The river from S pools at X Y
- <a id="terrain_site"></a>A place M stands at X Y H metres high
- <a id="terrain_summit"></a>A peak P is drawn at X Y H metres high
- <a id="terrain_leg"></a>A route R at the stop N goes from A to B
- <a id="terrain_climb"></a>A route R at the stop N climbs C metres
- <a id="drowned"></a>A place M lies under the sea
- <a id="off_land"></a>A place M lies off the land

> The sea floor is 100 metres under the sea; a peak's dome falls from H
> at its top to the sea floor R cells away, so its coast lies where the
> dome crosses zero. Rivers run over the eight neighbours of a cell. `never
> M lies under the sea` names a place set in the water, `never M lies off
> the land` one outside the grid; `terrain_climb` is how much a route
> rises from one stop to the next, for a rule to call a leg steep.

```datalog
terrain_land(W, D) :- land(W, D).
terrain_col(0) :- land(_, _).
terrain_col(X) :- terrain_col(X0), land(W, _), X is X0 + 1, X < W.
terrain_row(0) :- land(_, _).
terrain_row(Y) :- terrain_row(Y0), land(_, D), Y is Y0 + 1, Y < D.
terrain_cell(X, Y) :- terrain_col(X), terrain_row(Y).
lattice terrain_height(X, Y, max H).
terrain_height(X, Y, -100) :- terrain_cell(X, Y).
terrain_height(X, Y, H) :- terrain_cell(X, Y), peak(_, PX, PY, PH, R), D2 is (X - PX) * (X - PX) + (Y - PY) * (Y - PY), RR is R * R, D2 < RR, H is PH - D2 * (PH + 100) / RR.
terrain_step(-1, -1). terrain_step(0, -1). terrain_step(1, -1). terrain_step(-1, 0). terrain_step(1, 0). terrain_step(-1, 1). terrain_step(0, 1). terrain_step(1, 1).
terrain_next(X, Y, X2, Y2) :- terrain_cell(X, Y), terrain_step(DX, DY), X2 is X + DX, Y2 is Y + DY, terrain_cell(X2, Y2).
lattice terrain_low(X, Y, min H).
terrain_low(X, Y, H) :- terrain_next(X, Y, X2, Y2), terrain_height(X2, Y2, H).
terrain_flow(X, Y, X2, Y2) :- terrain_low(X, Y, L), terrain_height(X, Y, H), L < H, terrain_next(X, Y, X2, Y2), terrain_height(X2, Y2, L).
terrain_river(S, X, Y) :- spring(S, X, Y).
terrain_river(S, X2, Y2) :- terrain_river(S, X, Y), terrain_height(X, Y, H), H > 0, terrain_flow(X, Y, X2, Y2).
terrain_drains(X, Y) :- terrain_flow(X, Y, _, _).
terrain_lake(S, X, Y) :- terrain_river(S, X, Y), terrain_height(X, Y, H), H > 0, not terrain_drains(X, Y).
terrain_site(M, X, Y, H) :- place_at(M, X, Y), terrain_height(X, Y, H).
terrain_summit(P, X, Y, H) :- peak(P, X, Y, H, _).
terrain_leg(R, N, A, B) :- route_stop(R, N, A), route_stop(R, N1, B), N1 is N + 1.
terrain_climb(R, N, C) :- terrain_leg(R, N, A, B), terrain_site(A, _, _, HA), terrain_site(B, _, _, HB), C is HB - HA.
drowned(M) :- terrain_site(M, _, _, H), H < 0.
on_land(M) :- terrain_site(M, _, _, _).
off_land(M) :- place_at(M, _, _), not on_land(M).
```
