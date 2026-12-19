# Effects: what a function does outside the program

- `effect_of[effect](F, E)`: function F does E itself or through its calls (F placed at its declaration).
- `call_effect[effect](Site, E)`: the call that does it.
- `area_of[effect](F, A)`: the same by area: `disk`, `net`, `os`, `time`, `random`, `io`.

The words E (domains/cs/software/code/graph/effects/vocabulary.rofl): `disk_read`, `disk_write` (a file and
`localStorage` alike), `disk_delete`, `net_request`, `net_connect`, `navigate`, `proc_spawn`, `env_read`, `clock`,
`sleep` (timers), `random`, `stdout`, ...

Who writes to `localStorage`, through calls too: `effect_of[effect](F, disk_write)` (18 functions). A function with no
row does nothing outside as far as the model sees. A wide answer through a dispatcher (`executeAction`, a promise
helper) is the model being sure of no less, not of more: check one row with `rofl why`.
