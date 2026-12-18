# @grafema/rofl-visual

A ROFL notebook drawn in a web page: the rules run in the browser, the
pictures are drawn from what they conclude, and the checks say what holds.
Nothing to install; a page loads it in one line.

    <div id="pic"></div>
    <script type="module">
      import { mount } from 'https://cdn.jsdelivr.net/npm/@grafema/rofl-visual@1.9.0/lib/embed.js';
      const text = await (await fetch('my.rofl.md')).text();
      await mount(document.getElementById('pic'), text);
    </script>

`mount` returns a handle: `update(text)` runs an edited notebook,
`give(facts)` adds the page's own facts, `go([tour, step])` opens a tour
step, `why(literal)` is a fact's proof.

A notebook reads the picture vocabularies as `reads: ["@graph"]` (and
`@time`, `@table`, `@space`, `@scene`, `@terrain`, `@lesson`, `@stage`, `@flowchart`,
`@style`, `@motion`, `@tour`, `@kind`, ...) and its own files beside the
page as `reads: ["./corp.rofl.md"]`.

## Your own look

The pictures and the notebook around them take the page's CSS tokens:

    :root { --fg: #1b1f3b; --mute: #6e7191; --line: #d6d8e7; --accent: #e4002b;
            --fail: #e4002b; --pass: #00875a; --code-bg: #fff; --mono: 'IBM Plex Sans', sans-serif; }

A theme for the pictures alone is a vocabulary of your own that reads
`"@style"`, and every notebook that reads it is drawn so:

    theme(corp, ink, "#1b1f3b"). theme(corp, accent, "#e4002b"). looks_like(all, corp).

## Your own kind of picture

A kind ROFL does not ship is declared in a vocabulary that reads `"@kind"`:

    `funnel` reads `stage` with 2 places.
    `funnel` marks each `stage`.

and drawn by a function the page brings:

    const funnel = { kind: 'funnel', mount(el, view) { /* view.facts, view.marks, view.colours */ } };
    await mount(element, text, { pictures: [funnel] });

`draw funnel` in a notebook then collects those facts and their proofs and
hands them to it. A page without the function draws each mark as a card
with its facts, or like the shipped kind the vocabulary names
(`` `funnel` is drawn like the kind `chart` ``). A picture registered under a
shipped kind's name (`graph`, `chart`, ...) draws that kind instead.

The whole of it, on a sales funnel in a corporate look: CUSTOMIZING.md in
this package, https://disentinel.github.io/rofl/guide/CUSTOMIZING.html.

The engine, the command line and the notebook for VS Code are
[@grafema/rofl](https://www.npmjs.com/package/@grafema/rofl).
