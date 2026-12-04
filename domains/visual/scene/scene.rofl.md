---
world: view-scene
---

# The scene view

> The words a notebook draws a flowchart in three dimensions with: nodes on
> layers stacked one above the other, a layer a lit plane, the links that
> cross layers drawn as arcs between them, and a layer said to stand at the
> side drawn upright beside the stack. The picture turns and tilts under the
> mouse. Where a node stands follows from the rules below, not from the
> renderer: its layer's height (a `max` lattice over the layers under it)
> and its rank along the links inside its layer (another, each node one past
> the longest chain of links before it). Each node is a mark: tagged, coloured by its tag, lit and picked
> like any mark, and a tour walks it; a layer is a mark too.

Declared as facts:

- <a id="node"></a>A mark M is a node
- <a id="link"></a>A mark M links to a mark N
- <a id="on_layer"></a>A mark M is on the layer L
- <a id="layer_above"></a>The layer L lies above the layer K
- <a id="layer_side"></a>The layer L stands at the side
- <a id="tagged"></a>A mark M is tagged a tag K
- <a id="link_tagged"></a>The link from a mark M to a mark N is tagged a tag K
- <a id="labelled"></a>A mark M is labelled S
- <a id="tag_colour"></a>A tag K is coloured C
- <a id="frame"></a>A mark M is in the frame F
- <a id="shape"></a>A mark M is drawn as the shape S
- <a id="node_height"></a>A node M is H high
- <a id="stands_at"></a>A node M stands at the rank R
- <a id="odd_shape"></a>A mark M has a shape the scene cannot draw
- <a id="over_itself"></a>A layer L lies above itself
- <a id="off_layers"></a>A node M is on no layer
- <a id="scene_layer"></a>The layer L is drawn at the height Z as S
- <a id="scene_node"></a>A node M is drawn on the layer L at the rank R

> `scene_layer(L, Z, S)`: S is `flat` or `side`. `scene_node(M, L, R)`:
> R counts from 0 along the flow; the nodes of one rank stand side by side
> across it in the order of their names. A stack of layers
> that comes back to its start could not stand, and `never L lies above
> itself` says where; `never M is on no layer` names a node the picture
> could not place. A cycle of links inside a layer is drawn, its links
> that close it left out of the ranks. `stands_at(M, R)` puts a node at
> least R along the flow, whatever its links: a way to stand the nodes of
> a layer in columns by what they belong to.
>
> A node is a box unless `shape` says it is a `cylinder` (a store), a
> `sphere`, a `cone`, a `pyramid` or a `torus` (a queue, a ring), and one
> unit high unless `node_height` says how many: the height carries a
> number, as a bar does. `never M has a shape the scene cannot draw` names
> a shape outside these six.

```datalog
layer(L) :- on_layer(_, L).
layer(L) :- layer_above(L, _).
layer(K) :- layer_above(_, K).
layer(L) :- layer_side(L).
over(L, K) :- layer_above(L, K).
over(L, K) :- layer_above(L, J), over(J, K).
over_itself(L) :- over(L, L).
lattice layer_z(L, max Z).
layer_z(L, 0) :- layer(L).
layer_z(L, Z) :- layer_above(L, K), layer_z(K, Z0), Z is Z0 + 1, not over_itself(L).
scene_layer(L, Z, flat) :- layer_z(L, Z), not layer_side(L).
scene_layer(L, Z, side) :- layer_z(L, Z), layer_side(L).
placed_node(M) :- node(M), on_layer(M, _).
off_layers(M) :- node(M), not placed_node(M).
flows(M, N) :- link(M, N), on_layer(M, L), on_layer(N, L), node(M), node(N).
flows_to(M, N) :- flows(M, N).
flows_to(M, N) :- flows(M, K), flows_to(K, N).
lattice node_rank(M, max R).
node_rank(M, 0) :- placed_node(M).
node_rank(N, R) :- flows(M, N), node_rank(M, R0), R is R0 + 1, not flows_to(N, M).
node_rank(M, R) :- stands_at(M, R), placed_node(M).
scene_node(M, L, R) :- on_layer(M, L), node_rank(M, R), placed_node(M).
scene_shape(box). scene_shape(cylinder). scene_shape(sphere). scene_shape(cone). scene_shape(pyramid). scene_shape(torus).
odd_shape(M) :- shape(M, S), not scene_shape(S).
```
