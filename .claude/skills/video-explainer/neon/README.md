# The neon look of a video explainer

The look of grafema.dev and the ROFL site (owner, 2026-12-23): near-black ground, neon light, graphs of hexagons. Copy
`example.html`, keep its form, write your own scenes.

    node film.cjs scenes.html lines.txt look.jpg 3,12.5,40    stills at those seconds on one sheet: look before filming
    node film.cjs scenes.html lines.txt silent.mp4            the video without sound; a minute and a half for two minutes

`lines.txt` is the voice's file, `SECONDS | text`. A page says scenes by the number of a line, never by seconds, so a new
voice moves the picture with it:

    scene(0, 2, () => {                      // from line 0 until line 2 starts
      title('01 · вопрос', 'Что заденет *одна правка*?');      // the starred words shine
      hex(300, 400, 80, { s: 'save', grow: on(0, .5) });       // comes in half a second after line 0 starts
      wire(route([370, 400], [830, 250]), on(1), { run: 2 });  // drawn as line 1 starts, two sparks along it
    });
    start();                                 // once, last

The stage is 1280 x 720. The words: `hex`, `comb` and `cell` (a honeycomb), `wire` and `route` (an edge at sixty degrees),
`panel`, `code`, `bar`, `mark` (right or wrong), `text`, `rich`, `label`, `fade`, `on`, `off`, `pulse`. `paint(glow, draw)`
draws anything else and lets it shine.

- A colour means one thing through the whole video: CYAN what we look at, PINK what is wrong, GREEN what is right,
  VIOLET the second of two, TEAL and MINT structure.
- What shines is what the voice speaks of. Dim the rest with `fade`.
- Code names in a hexagon: up to 12 letters at `r` 80. Nothing under 14 units: it is unreadable on a phone.
- What is drawn for show and not measured says so in a `label` (`карта условная`).

The heading font is Exo 2 (`exo2.ttf`, licence in OFL.txt); Inter and JetBrains Mono come from the machine.
