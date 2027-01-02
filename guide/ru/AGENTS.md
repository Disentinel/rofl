# Для агента

## Вставьте это в CLAUDE.md или AGENTS.md проекта

Агент, которому сказали только, что rofl установлен, ищет grep'ом и ни разу его не спрашивает (проверено: 1 задача
из 6). До первого поиска он читает одно: `CLAUDE.md` проекта. `rofl scan` печатает эти строки сам, с именем своего
файла внутри; вставьте их туда.

    ## Code questions: ask rofl before grep
    Where an error is caught, where a value goes, who calls: grep can't follow a promise, an alias or a value through
    calls. `rofl ask` can, from a model of this code (name no file; ~1 s after the first), each row at File:Line with
    its line. A call over several lines is said `whole`, with what it stands
    `under` in its function (`if`, `case`, a callback, `try` and what its `catch` does): do not open the file for that.
    `callers` and `uses` close with `text:`, git grep of the whole repository for that name less the rows: every
    other line that writes it (imports, strings, docs, files not scanned). So send no grep of the name, with it or after it. An edited file is taken in by itself.
    - a throw in f, each `try` that catches it with what its `catch` does / what it gets out of: rofl ask 'throw_caught[error]("f", Throw, Try)' / 'throw_out[error]("f", Throw, Out)'; the catch itself and whether it throws on: 'caught_by[error]("f", Throw, Catch, Then)'
    - if f began to throw, who would catch it, call by call: rofl ask 'would_catch[error]("f", Call, Catch, Then)'
    - what each call hands f: rofl ask 'passes[field]("f", Param, Call, Value)'; a request sends: 'sends[field]("fetch", Call, Path, Value)'
    - where a field is set: rofl ask 'writes_field[field]("x", Value, Site)'; where a setting goes: 'config_use[taint]("STORAGE_PATH", Read, Use)'
    - what f does outside: rofl ask 'effect_why[effect]("f", Site, Says, What)'; who reaches the network: 'effect_of[effect](F, net_request)'; always, only under a condition, or only in a `catch`: 'effect_under_at[effect]("f", Site, When, E)'
    - who calls f (or "setTimeout", "IFoo.f"): rofl ask 'callers[code]("f", Site, Caller)'; `uses` also `retry(f)`, `{ f }`;
      `callers_unsure` the calls no object came to, by the type alone
    - everybody above f, all the way up, one question and not a level at a time: rofl ask 'callers_all[code]("f", Fn, How, Site, Caller)',
      a tree by place; where it says CUT, go on from a function by its place: 'callers_all[code](at("src/a.ts", 12), Fn, How, Site, Caller)'
    - what f calls 'callees[code]("f", Site, Callee)'; where it is 'defined[code]("f", D)'; a misspelt name gets the nearest
    - dead code: rofl ask 'unused_export[code](Name, File, At, How)', each with the lines that still write the name
    - anything else: a rule of your own, `rofl ask 'mine(X)' mine.rofl` (`rofl --help`, the glossary of @js).

## То же для проекта на Rust

Их тоже печатает `rofl scan DIR --out .rofl/code.rofl @rust`.

    ## Code questions: ask rofl before grep
    `rofl ask` answers from a model of this code (name no file; ~1 s after the first), each row at File:Line with its
    line. A call over several lines is said `whole`, with what it stands
    `under` in its function (`if`, `case`, a callback, `try` and what its `catch` does): do not open the file for that.
    Same-named functions are told apart by the receiver's type and the path: a row says which one it runs.
    `callers` and `uses` close with `text:`, git grep of the whole repository for that name less the rows: every other
    line that writes it (imports, strings, docs, tests not scanned). So send no grep of the name, with it or after it. An edited file is taken in by itself.
    - who calls f: rofl ask 'callers[rust]("f", Site, Caller)'; one of several: "Type::f" or "module::f";
      `uses` also `map(f)`; `callers_unsure` the calls whose receiver's type is not known
    - what f calls: rofl ask 'callees[rust]("f", Site, Callee)'; where f or a type is, with its text: 'defined[rust]("f", D)'
    - anything else: a rule of your own, `rofl ask 'mine(X)' mine.rofl` (`rofl --help`)

## Какая модель и что она знает

| модель | скан | вопрос | знает |
|---|---|---|---|
| `@js` | `rofl scan DIR --out code.rofl` | `callers[code]("f", Site, Caller)` | JS и TS: значения, эффекты, ошибки |
| `@rust` | `rofl scan DIR --out code.rofl @rust` | `callers[rust]("f", Site, Caller)` | Rust: типы, обобщённые функции по экземплярам, макросы |
| `@cs/software/code/graph` | `rofl scan DIR --out code.rofl @cs/software/code/graph` | `callers[graph]("f", Call, Caller)` | 22 языка: символы, вызовы, импорты |

Сколько времени и памяти это стоит, печатает `rofl --help`. Ошибки, о которых молчит компилятор, называет
`rofl ask 'check[check](What, At, With)' @js_checks code.rofl` (для Rust `@rust_checks`): откройте каждое место, прежде
чем сообщать о нём, настоящих около трети ([ASKING.md](ASKING.md), «Проверки»). Полный рассказ со всеми словами пока
только [по-английски](../AGENTS.md).

## Блокноты

Claude Code не знает, что `rofl-nb` существует. Вставьте это в `CLAUDE.md`
проекта:

    This project keeps checked invariants as ROFL notebooks (*.rofl.md). Run `rofl-nb --help` once.
    After editing a notebook or the code it names, run `rofl-nb <file.rofl.md>` (`--json` to parse).
    Exit 1: a `never` fails, fix the code or the rule. Exit 2: something was not read, see the errors.
    Exit 3: it holds only as far as the model sees; read the rows listed as out of sight.

## Команды

    rofl-nb <file.rofl.md> [--json] [--cell N]   что говорит каждая ячейка
    rofl-nb <file.rofl.md> --all                 ничего не сокращая: все ответы, а не первые 12 (JSON: 50),
                                                 каждое доказательство целиком, каждый провал, встреченный whynot
    rofl-nb <file.rofl.md> --timing              время каждой фазы, на stderr
    rofl-nb <file.rofl.md> --format F            `draw` в форме F: mermaid, dot, argdown, vega-lite, ... (DRAWING.md)
    rofl-nb edit <file.rofl.md> --cell N         новый текст ячейки N со stdin (`--lang L` для новой ячейки); единственный
                                                 безопасный способ для программы изменить блокнот: файл записывается,
                                                 только если читается обратно так, как записан
    rofl-nb translate <file.rofl.md>             модель пишет ячейку rofl под каждой ячейкой natural (rofl-nb models)
    rofl-nb vocab [<file.rofl.md>] [word]        предложения, которые может использовать ячейка; с файлом — и его собственные
    rofl-nb --help env                           переменные окружения:

<!-- BEGIN run examples/start: rofl-nb --help env -->
```
$ rofl-nb --help env
ROFL_NB_LIMIT=120        seconds a run evaluates before it stops and answers what it found (exit 3)
ROFL_NB_MEMORY=<GB>      gigabytes of heap likewise; by default most of what Node allows
ROFL_NB_DAEMON=0         run in this process; by default runs go to a kept kernel, started on first use
                         (the model loads once, 10 to 20 s; later runs take seconds)
ROFL_NB_TIMEOUT=<s>      how long to wait for the kept kernel; by default ROFL_NB_LIMIT + 180
ROFL_NB_IDLE=900         seconds the kept kernel waits for a run before it exits
                         (the evaluated world stays on disk, ~/.cache/rofl/worlds, ROFL_CACHE_GB)
ROFL_NB_MODEL_CMD=<sh>   a command that reads the prompt on stdin and prints the answer (the harness named command)
ROFL_NB_<NAME>=<path>    the binary of that harness, e.g. ROFL_NB_CLAUDE=/opt/claude
ROFL_NB_ALLOW_TOOLS=1    run a harness that cannot be run without tools (codex, copilot, hermes)
ROFL_NB_MODEL_TIMEOUT=180  seconds translate waits for the model
ROFL_NB_READ_ROUNDS=6    rounds the model may read the workspace's files before it writes; ROFL_NB_READ_BUDGET=200000 bytes in all
ROFL_NB_UNTRACKED_COMMAND=<sh>  prints the files your version control tracks, for untracked_by(command) in .rofl/read.rofl
```
<!-- END run -->

## Где живёт мир

`rofl-nb`, `rofl ask` и `rofl why` хранят посчитанный мир в одном месте, `~/.cache/rofl/worlds`
(`$XDG_CACHE_HOME/rofl/worlds`), всего не больше `ROFL_CACHE_GB` гигабайт (50). Мир блокнота хранится под
путём блокнота: новый процесс, ядро, которое ушло по простою или было остановлено по часам, или
`ROFL_NB_DAEMON=0` поднимают его оттуда, и правила считают только то, что изменила правка (в `--json`:
`ms.model` равно `edited`). `rofl ask` по тем же файлам отвечает из сохранённого мира, ничего не считая.

## Коды выхода

0 каждый `never` выполняется · 1 какой-то `never` не выполняется · 2 что-то
не прочитано · 3 выполняется, но какие-то лишь насколько модель видит, либо
запуск упёрся в предел по времени или памяти.

## `--json`

Один объект. `status` — это `ok`, `fails`, `unread` или `blind` (коды
выхода 0, 1, 2, 3). `errors` перечисляет, что не было прочитано;
`unresolved`, когда есть, — импорты, за которыми модель не смогла пойти.
В `cells[]` у каждой ячейки `index`, `kind` (`rofl`, `datalog`, `natural`,
`prose`), `line`, `errors` и `lines[]`. У каждой строки `kind` (`answers`,
`never`, `why`, `whynot`, `unsure`, `extends`, `excise`), `text`, `verdict`
(`answers`, `holds`, `fails`, `blind`, `explained`, `unasked`), `total` и
`answers[]` из `{ sentence, literal, at }`, где `at` — место в коде.

## Рисование

Когда просят картинку, прочтите `@viewpoints`: шестьдесят
точек зрения, у каждой — вопрос, на который она отвечает, что значат её
прямоугольники, линии и рамки, и её раскладка. Выберите одну по вопросу
(`? V answers Q`, `? V is recognised by the words W`), затем напишите
правила, которые отображают собственные предложения блокнота на
`@graph`, и закончите ячейку строкой `draw graph`. Слова,
раскладки и шаги описаны в [docs/schemas.md](../../docs/schemas.md); каждый
вид картинки — в [DRAWING.md](DRAWING.md).

## За пределами блокнота

Вопрос о коде из командной строки, без блокнота, задают `rofl ask`,
`rofl why` и `rofl whynot` ([ASKING.md](ASKING.md)). Все команды, миры,
которые они хранят, коды выхода и протокол `rofl serve` описаны в
[docs/cli.md](../../docs/cli.md). Мир вычисляется в одной куче: прежде чем
направить его на тысячи файлов, прочтите там раздел *A corpus larger than
one heap*.
