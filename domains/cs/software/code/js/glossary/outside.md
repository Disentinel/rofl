# Calls of what is not the program: globals, the platform, libraries

- `api_at[effect](Site, Root, Key)`: the call Site calls Key of Root, Root a global (`fetch`, `setTimeout`,
  `localStorage`, `window` members read as the global itself) or a module (`"react"`, `"node:fs"`); Key is `""` for
  Root itself. A chain on the result names the result's method: `fetch(u).then(...)` is a row with Key `"then"`.
- `member_call[flow](Site, Receiver, Method)`: any call `x.Method(...)`, whatever x is (`charCodeAt`, `append`).
- `call_effect[effect](Site, E)`: what the call does outside ([effects.md](effects.md)).

Every `fetch(` (9 sites): `api_at[effect](C, "fetch", "")`. Every timer: `api_at[effect](C, "setTimeout", _)`,
or by what it does, `call_effect[effect](C, sleep)`.
