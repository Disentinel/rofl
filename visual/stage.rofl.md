---
world: view-stage
reads:
  - rofl:visual/tour.rofl.md
  - rofl:visual/motion.rofl.md
---

# The stage view

> One thing shown in several views, and the move from one to the next. A
> piece of text (a name in the code, a value) is a mark; a view says where
> each piece stands: on a line of text at its place among the line's cells,
> or, in a scheme, lifted into a block on a floor in three dimensions, all
> the pieces that stand for one thing meeting in one block, with arrows
> between the things. The view shown is the one a step of the tour names
> (`view_from(S, V)`: from the step S, until another), so a tour walks the
> same pieces from code to facts to a scheme and back, and the page moves
> each piece from where it stood to where it stands now. Text between the
> pieces that no piece is (`let`, `=`) is a cell of one view only, and
> fades as the view changes.

Declared as facts:

- <a id="view_kind"></a>A view V is drawn as K
- <a id="view_from"></a>The view V is shown from the step S
- <a id="view_gap"></a>A view V leaves a gap of N between cells
- <a id="piece_text"></a>A piece M reads S
- <a id="piece_at"></a>A piece M stands in the view V on the line L at the place N
- <a id="cell_at"></a>In the view V the line L has at the place N the text S
- <a id="stands_for"></a>A piece M stands for a thing E
- <a id="block_at"></a>A thing E stands in the scheme at the column X and the row Y
- <a id="arrow"></a>An arrow of the kind K runs from a thing E to a thing F
- <a id="boxed"></a>A mark M is boxed
- <a id="says"></a>A mark M says S
- <a id="tagged"></a>A mark M is tagged a tag K
- <a id="tag_colour"></a>A tag K is coloured C
- <a id="labelled"></a>A mark M is labelled S
- <a id="stage_now"></a>The step now is S
- <a id="stage_view"></a>The view V is shown now
- <a id="placeless"></a>A piece M stands nowhere

> `view_kind(V, K)`: K is `text` (lines of cells, read flat) or `scheme`
> (blocks on a floor, turned to be seen from above). A text view's cells on
> a line are laid left to right in the order of their places, each as wide
> as its text, `view_gap` more between them. A piece absent from the view
> shown fades where it stood. An arrow is drawn in a scheme only; a kind is
> any word, coloured by `tag_colour` of that word when there is one.
> `never M stands nowhere` names a piece that no view places.
>
> How a piece moves to its new place is said in the words of
> visual/motion.rofl.md, as CSS says it: here a piece is a moving mark,
> and `cells` (the text between pieces; `cells_in`, when said, for the
> text that comes in), `arrows`, `says` and `camera` are the other parts.

```datalog
stage_now(S) :- at_step(_, S).
stage_now(1) :- not some_stage_step(yes).
some_stage_step(yes) :- at_step(_, _).
view_overset(V, S0) :- stage_now(S), view_from(V, S0), view_from(_, S1), S0 < S1, S1 <= S.
stage_view(V) :- stage_now(S), view_from(V, S0), S0 <= S, not view_overset(V, S0).
placed_piece(M) :- piece_at(M, _, _, _).
placed_piece(M) :- stands_for(M, E), block_at(E, _, _).
placeless(M) :- piece_text(M, _), not placed_piece(M).
moving(M) :- piece_text(M, _).
moving_part(cells). moving_part(cells_in). moving_part(arrows). moving_part(says). moving_part(camera).
```
