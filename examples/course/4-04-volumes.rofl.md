---
reads:
  - "@table"
  - "@style"
---

# Тома: что пересекает границу файла

> **Задача.** Модель JavaScript на рабочем репозитории в 11 100 файлов
> заняла в пике 23 ГБ. Скептик скажет: дайте машину побольше. Это тот
> же рефлекс, что «дайте агенту окно контекста побольше»: всё сразу в
> одну голову. Окно растёт линейно, репозиторий тоже, а соединения
> внутри головы растут быстрее.
>
> Движок делает иначе. Каждый файл считается отдельно, в своём **томе**,
> и том остывает на диск. Через границу файла идёт только то, что
> правило другого файла действительно читает: это **лемма**. Какие
> факты станут леммами, движок узнаёт из самих правил: по отношению и
> ключу, по которому правило соединяет. Ключ, который живёт внутри
> одного файла (узел дерева разбора, место импорта), ничего не тащит
> наружу. Ключ, общий для всех файлов (просто имя), тащит.
>
> Ниже правила команды записаны как данные: что правило читает и по
> какому ключу. Модель сама скажет, что пересекает границу томов и
> сколько строк. Числа строк — порядок величин с настоящего репозитория.

Declared as facts:

- A relation P has N rows
- A rule R reads a relation P by a key K
- A key K stays inside a file

The sizes:

- `ast_node` has 40000000 rows.
- `mentions` has 2000000 rows.
- `imports` has 80000 rows.
- `exports` has 50000 rows.

The keys:

- `node` stays inside a file.
- `import_site` stays inside a file.

A relation P crosses volumes if a rule R reads P by a key K, unless K stays inside a file.

A relation P is too big to cross if P crosses volumes, P has N rows and N > 1000000.

> Справа: сколько строк каждого отношения пришлось бы возить между
> томами. Ноль — отношение живёт в своих файлах.

A row P in `crossing_rows` has the value N if P crosses volumes and P has N rows.

A row P in `crossing_rows` has the value 0 if P has some number of rows, unless P crosses volumes.

The chart draws `bar`.

The channel `x` shows the column `row` as `nominal`.

The channel `y` shows the column `crossing_rows` as `quantitative`.

## Попробуй сам

> Это правила команды. `roles` читает дерево разбора по узлу: узел
> живёт в своём файле, 40 миллионов строк никуда не едут. А правило
> «неиспользуемые экспорты» написал агент: экспорт не используется,
> если его имя нигде не упоминается. Он соединил `exports` с `mentions`
> по имени. Имя `format` встречается в сотнях файлов, и чтобы ответить,
> движку пришлось бы свезти в одно место все два миллиона упоминаний.
>
> Перепиши правило так, чтобы оно читало не упоминания, а импорты:
> экспорт используется, если его кто-то импортирует. Импорт связывает
> два конкретных файла: в последней строке замени `mentions` на
> `imports`. Через границу поедут экспорты и импорты, 130
> тысяч строк вместо двух миллионов, и проверка позеленеет. Ответ правила при этом стал даже
> точнее: упоминание чужого `format` экспорт не спасает.

<!-- try -->
```rofl
`roles` reads `ast_node` by `node`.
`unused` reads `exports` by `name`.
`unused` reads `mentions` by `name`.
```

```rofl
draw chart
? P crosses volumes
never P is too big to cross
```
