# Insomnia: "Restored backup", and it did not

`waits_for_nothing` · branch `develop`, 2026-12-24 · their `restoreBackup` in a real Electron

A copy of the base is restored: the log says *Restored backup* and the program starts again. Of 25 files of 8 MB, three
runs brought back 17, 1 and 1; the rest stayed as they were. Small files usually make it in time.

```ts
files.forEach(async (file) => {                       // packages/insomnia/src/main/backup.ts
  await copyFile(path.join(versionPath, file), path.join(dataPath, file));
});
console.log('[main] Restored backup from:', versionPath);
...
electron.app.exit();                                  // the copies are still under way
```

**The question**: `forEach` over an async function that fails or finishes later, in a function that itself could wait.

**See it**: `node insomnia.mjs`, [see/insomnia.mjs](see/insomnia.mjs).

**What the authors know**: [#10575](https://github.com/Kong/insomnia/pull/10575), open since October, by another person.

## Пост

Insomnia восстанавливает базу из копии и пишет: готово. Из 25 файлов вернулся один.

`forEach` запустил копирование и никого не подождал, а следом программа закрылась. Файлы ещё ехали. На маленькой базе это
не видно, поэтому и живёт.

ROFL программу не запускал. Он разобрал её на факты и спросил: где запустили работу и не дождались?
