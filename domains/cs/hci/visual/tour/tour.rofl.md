---
world: view-tour
---

# The tour view

> The words a tour is said with, over any picture: a map of the atlas
> (domains/cs/hci/visual/atlas/atlas.rofl.md), a graph or a flowchart (domains/cs/hci/visual/graph/graph.rofl.md),
> or code. A tour is steps a page walks with Previous and Next, in the
> order of N; while a step is shown its title and text are the narrative,
> the marks it lights are lit and in focus, and each piece of code it
> shows opens in a pane of its own, the lines it names marked.
>
> A pane is a window over the picture, as many at once as the step names,
> each moved by its header and closed by its ✕ (workbench/kit.ts). A pane
> of code is named by its file, a note by its title; it stands in the
> corner `top-right` unless `pane_at` puts it at `top-left`, `bottom-left`
> or `bottom-right`, and a dashed line runs from it to the mark it points
> at: the file's own mark for code where the picture has one, any mark
> where the step says so.
>
> A mark is anything a picture draws and names: a place of the atlas, a
> node or an edge of a graph, a row of a panel. Whatever has a mark can be
> lit, picked and shown by a tour; the page decides only how a lit mark
> looks in its picture.
>
> The page brings one fact back: `at_step(T, N)`, the step N of the tour T
> being shown (one at a time). The code a step shows starts at the first
> line that begins with the text A, spaces before it aside, and runs L
> lines: named by its text, not by a number, so that the step follows the
> code when lines move; the page that builds the tour refuses a text it
> cannot find.
>
> A tour told in captions (`tour_captions(T)`) shows a step's title and
> text over the bottom of the first picture, as subtitles over a film,
> instead of above it; the arrow keys walk its steps.

Declared as facts:

- <a id="tour"></a>A tour T is titled S
- <a id="tour_step"></a>The tour T at its step N is titled S and says X
- <a id="step_lights"></a>The tour T at its step N lights a mark M
- <a id="step_code"></a>The tour T at its step N shows the file F at the text A for L lines
- <a id="step_note"></a>The tour T at its step N notes in a pane titled S the text X
- <a id="step_points"></a>The tour T at its step N points the pane S at a mark M
- <a id="pane_at"></a>A pane P stands at the corner Z
- <a id="tour_captions"></a>The tour T is told in captions
- <a id="at_step"></a>The tour T is shown at its step N
