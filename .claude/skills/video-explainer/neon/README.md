# The look of a video explainer

A quiet dark stage, thin lines, small hexagons, one bright colour (owner, 2026-12-24, after trying six looks). Two things
are drawn richly, and each means something: **what flows is threads of light, what piles up is a field of dots**. Copy
`example.html`, keep its form, write your own scenes.

    node film.cjs scenes.html lines.txt look.jpg 3,12.5,40    stills at those seconds on one sheet: look before filming
    node film.cjs scenes.html lines.txt silent.mp4            the video without sound, about as long to film as to watch

`lines.txt` is the voice's file, `SECONDS | text`. A page says scenes by the number of a line, never by seconds, so a new
voice moves the picture with it (`END=132.7` before `node` when the last line runs longer than seven seconds):

    scene(0, 2, () => {                                       // from line 0 until line 2 starts
      title('Что заденет одна правка');
      node(400, 500, { says: 'save', p: on(0, .5), hot: on(1) });   // comes in half a second after line 0, lit at line 1
      threads([420, 500], [1200, 400], on(1, .5, 1.5));             // flows there as line 1 is spoken
      dots(1210, 370, 300, 70, on(1, 1.5, 3), { c: PINK });         // and piles up
    });
    start();                                                  // once, last

The stage is 1920 x 1080. The words:

- a graph: `node`, `line` and `spark` along a way (`straight`, `bend`, `round`), `threads` to a point or over an area, `woven`
  for a ring;
- amounts: `dots`, `bar`, `big` for the one number of the scene, `number`;
- text: `title`, `text`, `rich` (`*горит*`), `note` for a small word, `name` for a name from code, `code`, `remark`, `mark`;
- time: `on`, `off`, `fade`. `paint(glow, draw)` draws anything else and lets it shine.

Keep it quiet:

- One thing shines at a time, the one the voice speaks of. The rest is thin and gray, or dimmed with `fade`.
- CYAN is what we look at, PINK what is wrong, GREEN what is right, VIOLET the second of two. No other colours, no frames,
  no panels, no filled shapes larger than a node.
- One big number a scene. Half of the stage stays empty.
- Nothing under 24 units: it is unreadable on a phone.
- What is drawn for show and not measured says so in a `note` (`схема`).

Inter and JetBrains Mono come from the machine.
