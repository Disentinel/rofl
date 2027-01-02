# Effects: what a function does outside the program

- `effect_of[effect](F, E)`: function F does E itself or through its calls (F placed at its declaration).
- `effect_under[effect](F, E, When)`: what each of these hangs on, one row each: `"always"`, `"under a test"` (of what F keeps or
  finds out, a loop among them), `"only if"` (a test of what a function on the way was handed), `"in a catch"`. F is as sure as its surest way.
- `effect_under_at[effect]("f", Site, When, E)`: the same of each call written in f.
- `call_effect[effect](Site, E)`: the call that does it.
- `area_of[effect](F, A)`: the same by area: `disk`, `net`, `os`, `time`, `random`, `io`.

The words E (domains/cs/software/code/graph/effects/vocabulary.rofl): `disk_read`, `disk_write` (a file and
`localStorage` alike), `disk_delete`, `net_request`, `net_connect`, `navigate`, `proc_spawn`, `env_read`, `clock`,
`sleep` (timers), `random`, `stdout`, ...

Who writes to `localStorage`, through calls too: `effect_of[effect](F, disk_write)` (18 functions). A function with no
row does nothing outside as far as the model sees. A wide answer through a dispatcher (`executeAction`, a promise
helper) is the model being sure of no less, not of more: check one row with `rofl why`.

What really happens when f runs, and not only where something fails: `effect_under[effect](F, E, W), W != "in a catch"`.
