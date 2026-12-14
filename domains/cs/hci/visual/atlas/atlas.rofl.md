---
world: view-atlas
reads:
  - "@tour"
---

# The atlas view

> The words an atlas page is drawn with (atlas/page.ts): a map of places in
> regions, what is lit on it, panels beside it, a narrative under it and
> tours through it. A notebook `reads:` this file and says in rules which of
> its own things are places, what a pick lights and what each tour shows;
> the page draws whatever the run concluded, so a number on a panel and a
> lit place have a `why`, as any fact has.
>
> The page brings two facts back each time a person acts, and the notebook
> runs again: `picked(M)` for a place picked on the map or in a panel's
> list (one at a time, domains/cs/hci/visual/graph/graph.rofl.md), and `at_step(T, N)` for the
> step N of the tour T being shown (one at a time; the words of tours are
> domains/cs/hci/visual/tour/tour.rofl.md). Nothing else is state: what is lit, focused, said
> and listed follows from those two by rules.

Declared as facts:

- <a id="place"></a>A mark M is a place in a region R
- <a id="district"></a>A mark M is in a district D
- <a id="labelled"></a>A mark M is labelled S
- <a id="lit"></a>A mark M is lit
- <a id="focus"></a>A mark M is in focus
- <a id="route"></a>A mark A is routed to a mark B as K
- <a id="route_verb"></a>A mark A is routed to a mark B with the verb S
- <a id="route_kind"></a>A route of the kind K stands for S
- <a id="panel"></a>A panel P stands in the zone Z titled S
- <a id="panel_row"></a>The panel P shows at I the row S as V
- <a id="panel_item"></a>The panel P lists at I the mark M as S
- <a id="narrative"></a>The narrative is titled T and says S
- <a id="picked"></a>A mark M is picked

> A place is a hexagon, drawn in its region's colour beside the others of
> its region; a district groups a region's places further, and a region or
> a district is labelled on the map at its middle. When anything is lit,
> what is not lit is dimmed. The places in focus are what the map flies to;
> with none in focus it shows them all. A route is an arrow from A to B, its
> kind K a colour: `uses` grey-blue, `impact` red, `mentions` sea-green,
> `tour` the accent; its verb is what a pointer over it reads, "A imports
> B", and each kind that stands for something is a line of the legend.
>
> A panel stands in the zone `left`, `right` or `bottom`; its rows are
> label and value, in the order of I, and its list is marks, each picked
> by a click. The narrative is the line under the map.

## The layout

> Where the regions lie is said in words too, and laid out once when the
> page is built (atlas/layout.rofl reads exactly these relations): a
> region leans toward the axes its places pull it to, each place by its
> language; the axes stand around the map in the order of their numbers,
> two said opposite across from each other. `above` and `left of` are
> hard: the builder refuses a layout where one does not hold. A pinned
> region keeps its place, in thousandths of the map's width and height, so
> the next build is this map with what is new added around it.

Declared as facts:

- <a id="axis"></a>An axis A is numbered I
- <a id="lang_axis"></a>A language L leans to the axis A
- <a id="axis_opposite"></a>An axis A is opposite an axis B
- <a id="above"></a>A region R stands above a region S
- <a id="left_of"></a>A region R stands left of a region S
- <a id="pinned_at"></a>A region R is pinned at X Y

## The checks any atlas can use

> Each is a sentence a notebook puts under `never`.

<a id="on_map"></a>A mark M is on the map if M is a place in some region.

<a id="on_map"></a>A mark M is on the map if a mark P is a place in a region M.

<a id="lights_nowhere"></a>The tour T at its step N lights M off the map if the tour T at its step N lights a mark M, unless M is on the map.

<a id="lists_nowhere"></a>The panel P lists nowhere if the panel P lists at I the mark M as S, unless M is a place in some region.

