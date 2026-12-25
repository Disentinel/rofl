# firebase-tools: a function that does the opposite of its comment

`past_the_handler` · branch `main`, 2026-12-24 · their function over an empty folder

`readOrNull`, *"Convert ENOENT errors into null"*, throws ENOENT.

```ts
export async function readOrNull(fs: FileSystem, path: string): Promise<string | null> {
  try {
    return fs.read(path);          // src/frameworks/compose/discover/filesystem.ts:47
  } catch (err: any) {             // never comes here
```

**The question**: as in [joplin.md](joplin.md).

**See it**: `node firebase.mjs`, [see/firebase.mjs](see/firebase.mjs).

**What the authors know**: nothing found. A signed contributor agreement is asked first.

**Who meets it**: nobody today. The one caller asks after `package.json` was seen to exist, in a command under
`internaltesting`. No request is worth their time.

## Пост

Функция называется «прочитай или верни null». Комментарий: «превращает "нет файла" в null». Файла нет, и она падает с
ошибкой «нет файла».
