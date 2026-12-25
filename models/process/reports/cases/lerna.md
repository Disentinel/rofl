# Lerna: a listener taken off that was never put on

`never_taken_off` · branch `main`, 2026-12-24 · their `Logger`

Each time the progress bar is switched on and off a listener stays: 12 times, 12 listeners, and Node warns of a leak.

```ts
this.tracker.on("change", this.showProgress.bind(this));               // libs/core/src/lib/npmlog/index.ts
this.tracker.removeListener("change", this.showProgress.bind(this));   // another function: bind makes a new one
```

**The question**: what is taken off was made on the spot, for this very call.

**See it**: `node lerna.mjs`, [see/lerna.mjs](see/lerna.mjs).

**What the authors know**: nothing found.

**Who meets it**: nobody today. Only their tests call `disableProgress`; Lerna switches the bar on once a run.
No request is worth their time.

## Пост

Повесили слушателя, сняли слушателя. Слушатель на месте.

`bind` каждый раз делает новую функцию, так что снимают не ту, которую вешали. Двенадцать раз включил полосу загрузки,
двенадцать слушателей висит.
