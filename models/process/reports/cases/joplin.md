# Joplin: three tries that are one

`past_the_handler` · branch `dev`, 2026-12-24 · their code against a server that drops two connections

`fetchWithRetry` promises three tries. The server drops two and would answer the third: one request is made. The queue of
the transcriber, `SqliteQueue.send`, does the same with a busy base: one try of three, and the job is lost.

```ts
while (retry > 0) {
  try {
    return fetch(url, opts);      // packages/utils/net.ts:17: the promise leaves before it fails
  } catch (e) {                   // never comes here
```

**The question**: a `return` of something that fails later, inside a `try` whose `catch` was meant for it.

**See it**: `node joplin.mjs`, [see/joplin.mjs](see/joplin.mjs).

**What the authors know**: the first was told in [#16392](https://github.com/laurent22/joplin/issues/16392) and closed; the
code is unchanged. **Not to be sent**: the project takes requests from approved contributors only, and no issues found by
asking an AI for bugs (their AGENTS.md).

## Пост

«Не вышло, попробую ещё два раза», обещает код. И не пробует. Никогда.

Слово `await` потерялось после `return`: обещание ушло наружу раньше, чем сломалось, и `catch` его уже не видит. Цикл на
три попытки делает одну. Снаружи выглядит как «сеть моргнула».
