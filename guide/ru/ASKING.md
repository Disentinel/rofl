# Вопросы о своём коде из командной строки

[WHAT.md](WHAT.md) задал свой вопрос в блокноте, предложениями. Тот же вопрос
можно задать из командной оболочки, самому или через агента, командой
`rofl`: один вопрос на входе, один ответ на выходе, `--json`, когда читать
будет программа. Факты те же, значит, и ответ тот же. Меняется язык: командная
строка говорит на Datalog — тех же предложениях блокнота, только без лишних
слов. `rofl-nb vocab` перечисляет обе формы рядом, имя на Datalog в скобках
после каждого предложения:

<!-- BEGIN run examples/start: rofl-nb vocab throw | head -4 -->
```
$ rofl-nb vocab throw | head -4
controlflow: a call is an exit
  a function F always throws   (always_throws)
  a call C is a throwing call   (throwing_call)
  a function F throws at the top   (top_throw)
```
<!-- END run -->

`a function F may throw` — это `may_throw(F)`. Магазин из WHAT.md,
`guide/examples/first`, служит и здесь.

## Файл мира

Командная строка читает мир: файл из фактов и правил. Этот называет код,
который надо просканировать, и определяет вопрос:

<!-- BEGIN file guide/examples/first/shop.rofl -->
```rofl
-- The shop, for the command line. The scanner reads checkout.js and every file it imports.
scanner(js, "rofl scan .").
scan_request(js, "checkout.js").
scan_request(js, F) :- depends[code](_, F).

-- an exported function that may throw at its caller
risky(N) :- fn_name[code](F, N), exported_fn[code](F), may_throw[code](F).
```
<!-- END file -->

Он начинается с того, откуда берутся факты. `scanner` называет команду,
которая превращает файл JavaScript в факты, — `rofl scan`, запущенную в этой
папке. `scan_request` просит `checkout.js`, а затем каждый файл, от которого
зависит уже просканированный: `pay.js` сканируется потому, что его
импортирует `checkout.js`, а файл, который никто не импортирует, не читается
вовсе. Последняя строка — правило из WHAT.md на Datalog: `[code]` после имени
говорит, в какой *книге* лежат факты; это та, в которую пишет модель
JavaScript.

## Спросить

<!-- BEGIN run guide/examples/first: rofl ask 'risky(N)' @js shop.rofl -->
```
$ rofl ask 'risky(N)' @js shop.rofl
N = "charge"
N = "checkout"
```
<!-- END run -->

По строке на ответ: переменная и её значение. `@js` — модель
JavaScript, два десятка файлов правил, которые говорят, что значит
`may_throw`; команда `rofl` находит их в собственном пакете, так что строка
работает из любой папки. Мир — это модель плюс `shop.rofl`, а `shop.rofl`
подтягивает код.

Для программы `--json` печатает тот же ответ одним объектом на строку:

<!-- BEGIN run guide/examples/first: rofl ask 'risky(N)' --json @js shop.rofl -->
```
$ rofl ask 'risky(N)' --json @js shop.rofl
{"keys":["risky[main](\"checkout\")","risky[main](\"charge\")"],"ok":true,"partial":false,"places":{},"rows":[["\"checkout\""],["\"charge\""]],"shrugs":[],"vars":["N"]}
```
<!-- END run -->

`partial` равно `false`: каждая строка, которая следует из фактов, на месте
(другой случай — ниже, «Неполный ответ»). `places` пуст, потому что
значения здесь — имена, строки; когда значение — кусок кода, ответ говорит,
где он.

<!-- BEGIN run guide/examples/first: rofl ask 'may_throw[code](F)' @js shop.rofl -->
```
$ rofl ask 'may_throw[code](F)' @js shop.rofl
F = n017f49dbfbe9e0a8_en4a19n90pa5f
  F: checkout.js:4  export function checkout(cart) {
F = na31b9c7ff583580b_dhkic1pficov8
  F: pay.js:1  export function charge(card, amount) {
```
<!-- END run -->

Значения — имена, которые модель даёт узлам кода. За каждой строкой идёт
место её узла: файл, строка и текст этой строки. Имя остаётся в строке
ответа, так что следующий вопрос может взять его как есть; `--json` отдаёт
места как `places`: от каждого имени к его `file`, `line` и `text`.

## Почему

<!-- BEGIN run guide/examples/first: rofl why 'risky("checkout")' @js shop.rofl | head -23 -->
```
$ rofl why 'risky("checkout")' @js shop.rofl | head -23
risky[main]("checkout")  <= re667b5bf @tick 0
  fn_name[code](n017f49dbfbe9e0a8_en4a19n90pa5f,"checkout")  <= rb448fa01 @tick 0
    fn_node[code](n017f49dbfbe9e0a8_en4a19n90pa5f)  <= r631ec945 @tick 0
      body[value](n017f49dbfbe9e0a8_en4a19n90pa5f,n017f49dbfbe9e0a8_einjg9erj696f)  <= rc5fd0cdb @tick 0
        ox_fn_node[main](n017f49dbfbe9e0a8_en4a19n90pa5f,n017f49dbfbe9e0a8_en4a19n90pa5f)  <= r6e736128 @tick 0
          oxc_k[ast_oxc](n017f49dbfbe9e0a8_en4a19n90pa5f,function)  <= r30763fea @tick 0
            node[ast_oxc](n017f49dbfbe9e0a8_en4a19n90pa5f,function,"checkout.js") [axiom]
          not ox_wrapped_fn[main](n017f49dbfbe9e0a8_en4a19n90pa5f) [finite failure]
            whynot ox_wrapped_fn[main](n017f49dbfbe9e0a8_en4a19n90pa5f):
              rule r8433a96c: ox_wrapped_fn[main](?Fn)@now :- ox_method_member[main](?_$0,?Fn)@now
                failed premise: ox_method_member[main](?_$0#0,n017f49dbfbe9e0a8_en4a19n90pa5f)
              rule r295bcd7b: ox_wrapped_fn[main](?Fn)@now :- ox_type_only_method[main](?_$0,?Fn)@now
                failed premise: ox_type_only_method[main](?_$0#1,n017f49dbfbe9e0a8_en4a19n90pa5f)
        oxc_c[ast_oxc](n017f49dbfbe9e0a8_en4a19n90pa5f,body,0,n017f49dbfbe9e0a8_einjg9erj696f)  <= rce71f102 @tick 0
          child[ast_oxc](n017f49dbfbe9e0a8_en4a19n90pa5f,body,0,n017f49dbfbe9e0a8_einjg9erj696f) [axiom]
          unwrapped[ast_oxc](n017f49dbfbe9e0a8_einjg9erj696f,n017f49dbfbe9e0a8_einjg9erj696f)  <= r89ad7666 @tick 0
            node[ast_oxc](n017f49dbfbe9e0a8_einjg9erj696f,function_body,"checkout.js") [axiom]
            not ox_wrapper_kind[main](function_body) [finite failure]
              whynot ox_wrapper_kind[main](function_body):
                no rule concludes 'ox_wrapper_kind' and no matching base fact exists
    target[value](n017f49dbfbe9e0a8_en4a19n90pa5f,n017f49dbfbe9e0a8_5dtpbvqf99hq1)  <= rc88cb927 @tick 0
      oxc_k[ast_oxc](n017f49dbfbe9e0a8_en4a19n90pa5f,function) [above]
      oxc_c[ast_oxc](n017f49dbfbe9e0a8_en4a19n90pa5f,id,0,n017f49dbfbe9e0a8_5dtpbvqf99hq1)  <= rce71f102 @tick 0
```
<!-- END run -->

То же доказательство, что в блокноте, в собственной форме движка. Каждая
строка — факт; `<= re667b5bf @tick 0` называет правило, которое его вывело;
строки с отступом под ним — факты, которые это правило использовало;
`[axiom]` — факт, который был дан, сканером или файлом правил, и под аксиомой
ничего нет. Узел кода здесь — его идентификатор, а не имя:
`n017f49dbfbe9e0a8_en4a19n90pa5f` — это функция `checkout`, и строка `fn_name`
прямо под ним — то, что связывает их вместе. Целиком доказательство занимает
около 150 строк. Форма блокнота, с `[function checkout() at checkout.js:4]`
на месте идентификатора, — та, которую читают; форма командной строки — та,
которую разбирает программа.

## Почему нет

<!-- BEGIN run guide/examples/first: rofl whynot 'risky("safeCheckout")' @js shop.rofl -->
```
$ rofl whynot 'risky("safeCheckout")' @js shop.rofl
whynot risky[main]("safeCheckout"):
  rule re667b5bf: risky[main](?N)@now :- fn_name[code](?F,?N)@now, exported_fn[code](?F)@now, may_throw[code](?F)@now
    failed premise: may_throw[code](n017f49dbfbe9e0a8_0o34j1j12he7d)
      rule r254a7401: may_throw[code](?F)@now :- may_throw[code](?G)@now, sync_body[code](?G)@now, runs[code](?C,?G)@now, nearest_fn[code](?F,?C)@now, not caught_here[code](?C)@now
        failed premise: not caught_here[code](n017f49dbfbe9e0a8_fr031il3tivb6) -- blocked: caught_here[code](n017f49dbfbe9e0a8_fr031il3tivb6) holds
  (every failure: --all)
```
<!-- END run -->

Единственное правило, которое могло бы заключить `risky("safeCheckout")`, и
посылка, которая в нём не выполнилась: `may_throw` узла, который и есть
`safeCheckout`. На одно правило ниже — почему не выполнилась она. Функция
может бросить исключение, когда вызывает другую, которая может его бросить,
если только вызов не перехвачен, а здесь он перехвачен: `not caught_here(C)`
перекрыто, потому что выполняется `caught_here(C)` — вызов `checkout` стоит
внутри `try`.

`whynot` перебирает все пути, которыми правило могло бы выполниться, и
печатает ближайший — тот, где осталось меньше всего невыполненных условий.
Последняя строка, `(every failure: --all)`, говорит, что были и другие;
`rofl whynot --all` печатает их все. `--depth N` и `--nodes N` ограничивают,
как далеко заходит обход.

В большом проекте, из тех, что `rofl` режет по файлам, `whynot` не обходит
вопрос, в котором есть переменная и который выполняется. Тогда
`rofl whynot 'risky(N)'` отвечает таблицей: сколько ответов в проекте и в скольких
файлах, файлы, где их больше всего, у каждого его число, и первые файлы,
где их нет вовсе. Файл назван началом имён его узлов, например
`n017f49dbfbe9e0a8`. `--in n017f49dbfbe9e0a8` обходит вопрос в одном этом
файле тем же обходом, что выше, и в конце говорит, сколько ответов в этом
файле.

## Чего он не видел

Блокнот печатает заметку о `./log.js` раньше всего остального. В командной
строке пробел — такое же отношение, как любое другое, и о нём спрашивают:

<!-- BEGIN run guide/examples/first: rofl ask 'unresolved_relative[code](F,L,S)' @js shop.rofl -->
```
$ rofl ask 'unresolved_relative[code](F,L,S)' @js shop.rofl
F = "checkout.js", L = 2, S = "./log.js"
```
<!-- END run -->

Относительный импорт, который не называет ни одного файла кода, с его
файлом и строкой. Агент, который спрашивает о коде, должен задавать и этот
вопрос: ответ над миром с неразрешённым импортом выполняется лишь настолько,
насколько модель видит.

Импорт — не единственное место, где модель может потерять нить, и у каждого
из остальных есть своё отношение, о котором спрашивают так же:

| отношение | выполняется для |
|---|---|
| `unresolved_call[code](C, Shape)` | вызова, который модель не смогла связать с функцией, которую он запускает, с формой его вызываемого выражения |
| `may_call[code](A, F)` | функции `A`, в которой есть вызов `o[k]()` с ключом, который модель не проследила, и функции `F` из тех, что лежат в `o`: вызов может её запустить; это держится отдельно от `calls`, где только то, что известно наверняка |
| `merged_param[audit](F, I, N)` | параметра `I` функции `F`, в который вызывающие передают `N` разных функций, так что то, что он вызывает, — их объединение, а не та одна, которую передал каждый |

Код под `if (require.main === module)` выполняется, только когда его файл
запущен как скрипт. По умолчанию модель читает каждый файл как библиотеку, и
этот код для неё не выполняется никогда. Мир, в котором это не так, говорит
об этом фактом: `runs_as_script("bin/cli.js")` читает этот один файл так,
как его запускает node, а `reads_the_file_as(script)` — так читает каждый
файл.

## Как запускается программа

Код часто спрашивает, где он выполняется: `process.env.NODE_ENV`,
платформа, флаг, который экспортирует другой модуль. Модель ответа не знает и
поэтому оставляет обе ветки каждой такой проверки. Мир, который знает, говорит
это фактом книги `[assume]`. Этот сервер вне продакшена выводит своё
состояние:

<!-- BEGIN file guide/examples/assume/server.js -->
```js
export function start(state) {
  if (process.env.NODE_ENV !== 'production') dump(state);
  return serve(state);
}

function dump(state) {
  console.log(JSON.stringify(state));
}

function serve(state) {
  return { ok: true, state };
}
```
<!-- END file -->

`server.rofl` сканирует его так же, как `shop.rofl` сканирует магазин.
`dead_fn` выполняется для функции, которую никто не вызывает, и над одним
сервером такой нет, ведь `dump` может быть вызвана:

<!-- BEGIN run guide/examples/assume: rofl ask 'dead_fn[code](F)' @js server.rofl -->
```
$ rofl ask 'dead_fn[code](F)' @js server.rofl
(empty)
```
<!-- END run -->

Второй файл говорит, что сервер работает в продакшене:

<!-- BEGIN file guide/examples/assume/prod.rofl -->
```rofl
-- It runs in production.
assumed_env[assume]("NODE_ENV", "production").
```
<!-- END file -->

Над обоими файлами проверка решена, вызов в ветке, по которой она не идёт,
не происходит никогда, и `dump` мертва:

<!-- BEGIN run guide/examples/assume: rofl ask 'dead_fn[code](F)' @js server.rofl prod.rofl -->
```
$ rofl ask 'dead_fn[code](F)' @js server.rofl prod.rofl
F = na4c65ede64197e1a_2d456i6b4tf03
  F: server.js:6  function dump(state) {
```
<!-- END run -->

Сохранённый мир принимает второй файл дельтой: вопрос платит за то, что
сдвинул факт, а не за новое вычисление. `rofl excise` этого факта над теми
же двумя файлами перечисляет, что меняется без него.

Проверка решена, когда она читает значение само по себе, с `!`, `&&` или
`||`, или сравнивает его через `===` или `!==` с литералом.
`assumed_env[assume](Name, Value)` задаёт переменную `process.env`, а
`assumed_export[assume](File, Name, Value)` — значение, которое файл
экспортирует под именем, например
`assumed_export[assume]("src/platform.ts", "isWindows", false)`. Значение,
о котором нет факта, оставляет обе ветки.

## Второй вопрос ничего не стоит

Первый `rofl ask` над магазином просканировал два файла, вычислил модель и
ответил примерно за секунду. Заодно он сохранил построенный мир под
`~/.cache/rofl/worlds`, назвав его по файлам и движку. Второй вопрос над теми
же файлами, этот же или другой, получает ответ из сохранённого мира без
вычисления: 0,03 с на той же машине. Замените `<=` в `pay.js` на `<` и
спросите снова: запуск сканирует этот один файл заново, принимает изменение
дельтой вместо того, чтобы начинать сначала, и говорит об этом на stderr:

```
the kept world took 1 file by delta: pay.js (scanned again) (1 facts out, 4 overdeleted or derived again; opened and taken in 285 ms, kept again in 0 ms, 220396 bytes written over the world it was kept from)
```

Ничего включать не нужно. Кэш держит не больше `ROFL_CACHE_GB` гигабайт
(50 по умолчанию) и первым выбрасывает мир, который дольше всех не
спрашивали. Мир, слишком большой для кэша, получает ответ и не сохраняется,
о чём сказано на stderr; мир, который перерастает предел во время
вычисления, останавливается на нём, отвечает тем, что есть, как частичным
ответом (код выхода 5), и продолжает с места остановки, когда его спросят
под большим пределом. То же с памятью: мир, который перерастает память,
доступную процессу (предел его контейнера или то, что свободно на машине),
останавливается на ней, отвечает частично с кодом выхода 5, говорит об этом
на stderr и не сохраняется. Движок сообщает об этом, а не погибает на
полпути.

Вопрос вычисляет только ту часть модели, которая ему нужна: `rofl ask`, `why`
и `whynot` запускают те правила, до которых дотягивается их вопрос, и
никакие другие, а следующий вопрос о другом достраивает сохранённый мир на
то, что нужно ему. На 700 файлах VS Code с моделью JavaScript первый вопрос
занимает 49 с и 2,1 ГБ, тогда как вычисление всей модели — 104 с и 3,4 ГБ.

Повторный вопрос читает только ту часть сохранённого мира, которую обходит.
На 1 000 файлах VS Code вопрос об одном значении во второй раз занимает
0,10 с и 0,13 ГБ, а правка пишет на диск только то, что сдвинула.

## Неполный ответ

У мира два предела: память, доступная процессу, и бюджет шагов, по умолчанию
200 миллионов. Предела на число строк нет. Мир, который упёрся в любой из
них, останавливается и отвечает тем, что успел найти, а ответ говорит, что
он может быть неполным, в первой и последней строке. Здесь магазину дан
бюджет, которого ему заведомо мало:

<!-- BEGIN run+exit guide/examples/first: rofl ask 'risky(N)' --budget 1000 @js shop.rofl -->
```
$ rofl ask 'risky(N)' --budget 1000 @js shop.rofl
[partial answer: the rows below may be short of the whole answer]
? N = _  $adhoc is a shrug: budget, the evaluation ran out of steps or rows before it could answer; spent(steps, 1001, 1000)
[partial: the step budget of 1000 steps was spent; --budget sets it, a larger one goes further]
$ echo $?
5
```
<!-- END run+exit -->

Мир остановился раньше, чем нашёл хоть одну строку, поэтому строка между
ними, та, что начинается с `?`, говорит, что движок не может сказать, чему
равно `N`, и почему. Последняя строка называет предел, в который упёрлись,
и то, что его сдвигает. Когда кончилась память, она говорит, сколько её было
у процесса, и предлагает спросить о меньшем числе файлов; рядом, в stderr, названы самые
большие каталоги мира по числу фактов — их и стоит убрать первыми. `--json`
говорит `"partial":true`, код выхода — 5. Движок следит за памятью по ходу
дела: если следующий шаг перейдёт предел, он останавливается и говорит об
этом, а не бывает молча убит системой.

Вопрос, который идёт дольше 15 секунд, каждые 15 секунд печатает в stderr
строку `progress:`: сколько прошло времени, сколько сделано шагов, сколько из
них за последние 15 секунд и сколько памяти занято из доступной процессу.
Если шаги ещё растут, прогон медленный, а не зависший.

## Коды выхода

| код | значение |
|---|---|
| 0 | ответ дан, целиком |
| 1 | вызов неверен: флаг, значение, файл, который не читается |
| 2 | файл отвергнут: он не разбирается или не загружается; или мир `--kept` устарел |
| 3 | мир отвергнут при вычислении: объявленная структура не выполняется, или отрицание проходит через цикл |
| 4 | вопрос отвергнут: `why` литерала с переменной внутри, `excise` факта, который не был дан, вопрос вне объявленного конуса мира |
| 5 | ответ дан, но из мира, оборванного его бюджетом шагов, пределом памяти процесса, пределом по числу строк, заданным `--space`, или неудавшимся сканированием; строк может не хватать |
| 70 | дефект самого движка |

Отказ сильнее частичного ответа: запуск с отвергнутым вопросом завершается
кодом 4, что бы ещё ни произошло.

## Остальное

`rofl excise F` отвечает, что изменится без данного факта F: какие строки
уйдут и какие придут. `rofl load --ask L --why L --whynot L --excise F`
задаёт несколько вопросов за одно вычисление, ответы в том же порядке, с
пустой строкой после каждого. `--kept F` сохраняет мир по вашему пути, под
более строгим правилом: вычислен один раз, спрошен сколько угодно раз,
отвергнут вместо пересчёта, как только изменится файл, из которого он был
построен. Каждый флаг, формы JSON, `rofl serve` для долгоживущего процесса и
`rofl render` для формы предложений описаны в
[docs/cli.md](../../docs/cli.md).

Дальше: [QUICKSTART.md](QUICKSTART.md) про блокнот и
[CONCEPTS.md](CONCEPTS.md) про форму предложений, на которой он говорит.
