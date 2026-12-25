# Hoppscotch: the tooltip that comes every second time

`pattern_remembers` · branch `next`, 2026-12-25 · hoppscotch.io in Chromium

You hover `<<$guid>>` and a tooltip says what it is. You hover again: nothing. Ten hovers: `1 0 1 0 1 0 1 0 1 0`.

```ts
const HOPP_PREDEFINED_VARIABLES_REGEX = /(<<\$[a-zA-Z0-9-_]+>>)/g   // HoppPredefinedVariables.ts:18
...
!HOPP_PREDEFINED_VARIABLES_REGEX.test(text.slice(...))               // :68, inside the hover
```

A pattern with `g` keeps the place its last match ended, and the next `.test()` looks from there. The code carries a hack
against it (`hoverTime: 1`) with the note *"Still doesn't fix the not showing up some of the time issue"*.

**The question**: a pattern with `g`, kept outside every function, asked by `.test()` inside one, and nothing in the file
sets it back. It names line 68 and nothing else in the folder; with the fix it names nothing.

**The fix**: a second pattern without `g` for the check: [hoppscotch.patch](hoppscotch.patch), with a test that is red
without it. Ten hovers then give `1 1 1 1 1 1 1 1 1 1`.

**What the authors know**: the same mistake for environment variables (`<<host>>`: the tooltip, a pasted cURL, the
inspector) was found by another person and merged on 2026-12-14,
[#6563](https://github.com/hoppscotch/hoppscotch/pull/6563). This is its twin, left behind. Told on 2026-12-25:
[#6956](https://github.com/hoppscotch/hoppscotch/issues/6956), the fix in
[#6957](https://github.com/hoppscotch/hoppscotch/pull/6957).

## Пост

Наводишь мышку на переменную в Hoppscotch: подсказка. Наводишь ещё раз: пусто. И так через раз. Авторы это видели и
оставили в коде записку: «хак, всё равно не помогает».

Виновата одна буква. Шаблон с флагом `g` помнит, где кончилось прошлое совпадение, и в следующий раз ищет оттуда.

Этот код никто не читал. ROFL разобрал проект на факты и ответил на один вопрос: какой шаблон с `g` живёт дольше функции,
которая его спрашивает? Одна строка. Ровно та самая.
