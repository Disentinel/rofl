---
world: view-blocks
---

# The blocks view

> The words a notebook draws blocks with: boxes in three dimensions, drawn
> as a stack of cubes in isometric view, turned a quarter at a time by the
> buttons over the picture. A block stands on the floor at X Y, or on
> another block, which puts it on that block's top at that block's X Y
> unless it says its own. A block is one by one by one unless its size is
> said: W along x, D along y, H up. Each block is a mark: tagged, coloured
> by its tag, lit and picked like any mark, and a tour walks it.

Declared as facts:

- <a id="block"></a>A mark M is a block
- <a id="block_at"></a>A block M stands at X Y
- <a id="block_size"></a>A block M is W wide, D deep and H high
- <a id="stands_on"></a>A block M stands on a block N
- <a id="tagged"></a>A mark M is tagged a tag K
- <a id="labelled"></a>A mark M is labelled S
- <a id="tag_colour"></a>A tag K is coloured C
- <a id="frame"></a>A mark M is in the frame F
- <a id="rests_on_itself"></a>A block M rests on itself
- <a id="block_xyz"></a>A block M is drawn at X Y Z
- <a id="block_whd"></a>A block M is drawn W by D by H

> Where a block is drawn follows from those by the rules below:
> `block_xyz(M, X, Y, Z)`, its corner nearest the floor's origin, and
> `block_whd(M, W, D, H)`, its size. A stack that comes back to its start
> could not stand, and `never M rests on itself` says where.

```datalog
block_whd(M, W, D, H) :- block(M), block_size(M, W, D, H).
block_whd(M, 1, 1, 1) :- block(M), not sized(M).
sized(M) :- block_size(M, _, _, _).
lattice block_z(M, max Z).
block_z(M, 0) :- block(M), not stands_on(M, _).
block_z(M, Z) :- stands_on(M, N), block_z(N, Z0), block_whd(N, _, _, H), Z is Z0 + H, not rests_on_itself(M).
block_xy(M, X, Y) :- block_at(M, X, Y).
block_xy(M, X, Y) :- stands_on(M, N), not placed_block(M), block_xy(N, X, Y), not rests_on_itself(M).
placed_block(M) :- block_at(M, _, _).
block_xyz(M, X, Y, Z) :- block_xy(M, X, Y), block_z(M, Z).
rests_on(M, N) :- stands_on(M, N).
rests_on(M, N) :- stands_on(M, K), rests_on(K, N).
rests_on_itself(M) :- rests_on(M, M).
```
