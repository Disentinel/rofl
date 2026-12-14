# Archify's renderers

The workflow (flowchart) and architecture renderers of [Archify](https://github.com/tt-a1i/archify) at commit
3383334ae2d443457af080e4f611e94c26cf12a6, with every file they import (renderers/shared, the explainer pieces, the
HTML parser of story/vendor, the locales and the page template). Unchanged; Apache-2.0 (LICENSE, NOTICE), with the
historical MIT grant (LICENSE-MIT) and the third-party notices (THIRD_PARTY_NOTICES.md) as Archify ships them.

ROFL drives them by `npm run archify` (scripts/archify.ts): a world says a flowchart or an architecture in the words of
`@archify` (domains/cs/hci/archify), the engine answers, the script writes Archify's JSON and runs the renderer.
To update: copy the same paths from a newer Archify and change the commit above.
