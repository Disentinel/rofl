# Сайт ROFL

> Каталог сайта disentinel.github.io/rofl. Каждая страница сайта стоит
> здесь фактом: как называется, где лежит, каким скриптом собирается и
> что про неё сказать в карточке. `npm run site` собирает все страницы,
> записывает ниже, что получилось (собралась ли страница, есть ли у неё
> снимок), и спрашивает этот ноутбук. Главная страница сайта
> складывается из его ответов. Если хоть одна проверка `never` не
> выполняется, сайт не собирается.

Declared as facts:

- <a id="page"></a>A page P is on the site
- <a id="title"></a>A page P is titled T
- <a id="dir"></a>A page P lies in the folder D
- <a id="builder"></a>A page P is built by the script S
- <a id="blurb"></a>A page P is described as B
- <a id="door"></a>A door D stands N on the main page
- <a id="door_says"></a>A door D says S
- <a id="door_says_ru"></a>A door D says S in russian
- <a id="door_name_ru"></a>A door D is called S in russian
- <a id="door_into"></a>A door D leads into the page P
- <a id="snap_at"></a>A page P is snapped at A
- <a id="footer"></a>A page P stands in the footer as T
- <a id="door_text"></a>A door D shows a text
- <a id="built"></a>A page P was built
- <a id="shot"></a>A page P has a snapshot

```rofl
`showcase` is on the site.
`showcase` is titled "Витрина картинок".
`showcase` lies in the folder "showcase".
`showcase` is built by the script "scripts/showcase.ts".
`showcase` is described as "Все виды картинок библиотеки, у каждого свой пример: 3D, рельеф, уроки, графы, таблицы, графики. Что и как рисовать, решают правила ноутбука.".
`course` is on the site.
`course` is titled "Курс".
`course` lies in the folder "course".
`course` is built by the script "scripts/course.ts".
`course` is described as "Уроки от фактов и правил до движка и применений. Упражнение в каждом уроке запускается в браузере.".
`atlas` is on the site.
`atlas` is titled "Атлас".
`atlas` lies in the folder "atlas".
`atlas` is built by the script "scripts/atlas.ts".
`atlas` is described as "Репозиторий ROFL в виде карты. Области раскрашены по языкам, по карте проложены туры. Клик по карте становится вопросом к модели.".
`workbench` is on the site.
`workbench` is titled "Workbench".
`workbench` lies in the folder "workbench".
`workbench` is built by the script "scripts/workbench.ts".
`workbench` is described as "Ноутбук в браузере без установки. Открывает .rofl.md с диска, папку или ссылку на GitHub.".
`playground` is on the site.
`playground` is titled "Playground".
`playground` lies in the folder "playground".
`playground` is built by the script "scripts/playground.ts".
`playground` is described as "Слева код на JavaScript, справа инварианты на ROFL над ним. Сканер, движок и модель JS работают в браузере.".
`guide` is on the site.
`guide` is titled "Руководство".
`guide` lies in the folder "guide".
`guide` is built by the script "scripts/guide_site.ts".
`guide` is described as "Книга про ноутбук на английском: что ROFL отвечает, как спрашивать, как писать модели и рисовать картинки.".
`externalize` stands 1 on the main page.
`externalize` says "Write the model down in sentences, or tell an agent and read what it wrote.".
`externalize` says "Запиши модель предложениями или расскажи агенту и прочитай, что он записал." in russian.
`externalize` is called "Вытаскивай" in russian.
`externalize` leads into the page `workbench`.
`explore` stands 2 on the main page.
`explore` says "Click a part of the map and ask it: what is this, what uses it, what a change would touch.".
`explore` says "Ткни в часть карты и спроси: что это, кто этим пользуется, что заденет изменение." in russian.
`explore` is called "Ориентируйся" in russian.
`explore` leads into the page `atlas`.
`explain` stands 3 on the main page.
`explain` says "Draw what the model concludes: graphs, lessons, scenes in 3D. Every mark has its proof.".
`explain` says "Нарисуй, что выводит модель: графы, уроки, сцены в 3D. У каждой отметки есть доказательство." in russian.
`explain` is called "Поясняй" in russian.
`explain` leads into the page `showcase`.
`enforce` stands 4 on the main page.
`enforce` says "Say what must never happen. A commit that breaks it does not get in.".
`enforce` says "Скажи, чего не должно быть никогда. Коммит, который это ломает, не пройдёт, а ты работаешь спокойно." in russian.
`enforce` is called "Работай" in russian.
`enforce` leads into the page `playground`.
`enforce` shows a text.
`evolve` stands 5 on the main page.
`evolve` says "The model follows the code. Every merge is taken by delta, and the answers move with it.".
`evolve` says "Модель идёт за кодом. Каждый мерж берётся дельтой, и ответы двигаются вместе с ним." in russian.
`evolve` is called "Обновляй" in russian.
`evolve` leads into the page `guide`.
`evolve` shows a text.
`exterminate` stands 6 on the main page.
`exterminate` says "What lives only because nobody could see it. Learn how, from lesson one.".
`exterminate` says "Всё, что живёт только потому, что его никто не видел. Как это делать: с первого урока." in russian.
`exterminate` is called "Списывай" in russian.
`exterminate` leads into the page `course`.
`exterminate` shows a text.
`showcase` is snapped at "#scene-datacenter.rofl.md".
`workbench` is snapped at "?gh=Disentinel/rofl/examples/visual/claim-proof.rofl.md".
`guide` stands in the footer as "Guide".
```

> Ниже пишет `npm run site`: страницы, которые собрались, и те, у которых
> есть снимок для карточки (`site/shots/`).

<!-- observed -->
```rofl
`atlas` was built.
`course` was built.
`guide` was built.
`playground` was built.
`showcase` was built.
`workbench` was built.
`atlas` has a snapshot.
`course` has a snapshot.
`showcase` has a snapshot.
`workbench` has a snapshot.
```

> Сборка берёт скрипт и папку каждой страницы. Снимок для карточки
> снимается с того места страницы, где она выглядит лучше всего. Дверь главной
> страницы называется глаголом (externalize, explore, explain, enforce, evolve,
> exterminate), говорит одну фразу и ведёт в собранную страницу. Дверь показывает
> снимок страницы или, если про неё сказано `shows a text`, текст из
> site/land/door-ГЛАГОЛ.txt. Страница без двери стоит в подвале, но где-то стоит.

```datalog
build(P, S, D) :- builder(P, S), dir(P, D).
snap(P, D, A) :- carded(P), dir(P, D), snap_at(P, A).
snap(P, D, "") :- carded(P), dir(P, D), not snapped(P).
snapped(P) :- snap_at(P, _).
door_card(N, W, S, R, V, P, D) :- door(W, N), door_says(W, S), door_says_ru(W, R), door_name_ru(W, V), door_into(W, P), dir(P, D).
unbuilt(P) :- page(P), not built(P).
carded(P) :- door_into(W, P), not door_text(W).
doored(P) :- door_into(_, P).
shut(W) :- door(W, _), not opens(W).
opens(W) :- door_into(W, P), built(P).
footed(P) :- footer(P, _).
bottom(P, D, T) :- footer(P, T), dir(P, D), built(P).
unshot(P) :- carded(P), not shot(P).
undescribed(P) :- page(P), not blurb(P, _).
unplaced(P) :- page(P), not doored(P), not footed(P).
```

? build(P, S, D)
? snap(P, D, A)
? door_card(N, W, S, R, V, P, D)
? bottom(P, D, T)

never unbuilt(P)
never unshot(P)
never undescribed(P)
never unplaced(P)
never shut(W)
