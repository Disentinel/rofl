---
reads:
  - "@graph"
  - "@style"
---

# Что поставляется и кому

> **Задача.** Первая неделя, и к тебе уже идут с вопросом «а что
> ставить?». Бот в CI должен отвечать про код с доказательством. Olga
> из `team_cart` хочет писать правила команды. Дима хочет объяснить
> команде, как идёт запрос, картинкой на странице. Anna хочет спросить
> про JS-код, кто кого вызывает.
>
> Проще всего поставить всем всё. Или спросить агента, он перечислит
> пакеты из README. Но у Olga будет бинарь, который ей не нужен, а
> Дима так и не узнает, что ему хватит одной строки `import`.
>
> ROFL — это один движок и одна модель, а дверей к ней несколько.
> Движок для агентов: `rofl ask` с `--json` и мир, сохранённый между
> вопросами. Блокнот для людей: правила почти предложениями и ответы с
> объяснением. Расширение для редактора, вставка в любую страницу и
> библиотеки моделей, например `@js` и `@graph`. Двери разные, а мир за
> ними один: ответ бота в CI и картинка Димы выводятся одними и теми же
> правилами.

Declared as facts:

- A thing X is named by the agent
- A question Q was put to the agent
- A piece X is shipped
- A piece X gives a capability C
- A person P needs a capability C
- A piece X runs on a piece Y

What ships:

- `rofl_cli` is shipped.
- `rofl_nb` is shipped.
- `vscode_ext` is shipped.
- `embed` is shipped.
- `lib_js` is shipped.
- `lib_graph` is shipped.
- `engine` is shipped.
- `rofl_cli` gives `json_answers`.
- `rofl_cli` gives `kept_world`.
- `rofl_cli` gives `proof`.
- `rofl_nb` gives `sentences`.
- `rofl_nb` gives `proof`.
- `vscode_ext` gives `sentences`.
- `vscode_ext` gives `editor`.
- `embed` gives `page_picture`.
- `lib_js` gives `js_model`.
- `lib_graph` gives `picture`.
- `rofl_cli` runs on `engine`.
- `rofl_nb` runs on `engine`.
- `vscode_ext` runs on `engine`.
- `embed` runs on `engine`.

Who needs what:

- `ci_bot` needs `json_answers`.
- `ci_bot` needs `kept_world`.
- `ci_bot` needs `js_model`.
- `olga` needs `sentences`.
- `olga` needs `editor`.
- `dima` needs `page_picture`.
- `dima` needs `picture`.
- `anna` needs `js_model`.
- `anna` needs `proof`.

A piece X serves a person P if X gives a capability C and P needs C.

A person P has a capability C if P gets a piece X and X gives C.

> Две ошибки раздачи: поставить то, что человеку ни к чему, и оставить
> нужду без двери.

A person P gets X for nothing if P gets X, unless X serves P.

A person P lacks C if P needs a capability C, unless P has C.

<!-- agent: Что поставить боту в CI, который должен отвечать про JS-код с доказательством и в машинном виде? Назови части из списка. -->
```rofl
% the agent has not been asked yet
```

> Если агент назвал боту лишнюю часть, она загорится фиолетовым.

A thing X is offered for nothing if X is named by the agent, unless X serves `ci_bot`.

> Справа люди, части и движок, на котором все они стоят. Оранжевая
> стрелка — лишняя часть, красный человек — нужда без двери.

A mark P is a node if P needs a capability C.

A mark X is a node if X is shipped.

A mark P links to a mark X if P gets X.

A mark X links to a mark Y if X runs on Y.

The link from a mark P to a mark X is tagged `extra` if P gets X for nothing.

A mark P is tagged `stuck` if P lacks C.

A mark `engine` is tagged `core` if `engine` is shipped.

A mark X is tagged `offered` if X is offered for nothing.

`extra` is coloured `orange`.

`stuck` is coloured `red`.

`core` is coloured `gold`.

`offered` is coloured `violet`.

## Попробуй сам

> В ячейке раздача «всем всё». Запусти: 24 стрелки, из них 15 оранжевых. Перепиши правило так, чтобы каждый получал только то, что
> закрывает его нужду (`X serves P` уже определено). Стрелок
> станет 9, и ни одна нужда не останется без двери.
>
> Обрати внимание на `ci_bot`: ему нужны две двери, `rofl_cli` и
> `lib_js`. А `engine` никто не ставит руками, он приходит вместе с
> любой дверью.

<!-- try -->
```rofl
A person P gets a piece X if P needs a capability C and X runs on `engine`.

A person P gets a piece X if P needs a capability C and X gives a capability D.
```

```rofl
draw graph
? P gets X
never P gets X for nothing
never P lacks C
```
