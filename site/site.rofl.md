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
- <a id="order"></a>A page P comes N on the main page
- <a id="snap_at"></a>A page P is snapped at A
- <a id="footer"></a>A page P stands in the footer as T
- <a id="link"></a>A link L leads into the page P at A titled T
- <a id="built"></a>A page P was built
- <a id="shot"></a>A page P has a snapshot

```rofl
`showcase` is on the site.
`showcase` is titled "Витрина картинок".
`showcase` lies in the folder "showcase".
`showcase` is built by the script "scripts/showcase.ts".
`showcase` comes 1 on the main page.
`showcase` is described as "Каждый вид картинки, нарисованный своим ноутбуком: 3D-сцены, рельеф, уроки, графы, таблицы, графики. Картинки выводятся правилами, а не рисуются руками.".
`course` is on the site.
`course` is titled "Курс".
`course` lies in the folder "course".
`course` is built by the script "scripts/course.ts".
`course` comes 2 on the main page.
`course` is described as "ROFL с нуля: зачем он, на чём стоит, язык, правильные правила, движок, применения. Каждый урок живой ноутбук с упражнением прямо в странице.".
`atlas` is on the site.
`atlas` is titled "Атлас".
`atlas` lies in the folder "atlas".
`atlas` is built by the script "scripts/atlas.ts".
`atlas` comes 3 on the main page.
`atlas` is described as "Дерево самого ROFL как карта: области по языкам, туры по устройству, щелчок по карте становится вопросом к модели.".
`workbench` is on the site.
`workbench` is titled "Workbench".
`workbench` lies in the folder "workbench".
`workbench` is built by the script "scripts/workbench.ts".
`workbench` comes 4 on the main page.
`workbench` is described as "Ноутбук в браузере, ничего не надо ставить. Откройте свой .rofl.md, папку или ссылку на GitHub.".
`playground` is on the site.
`playground` is titled "Playground".
`playground` lies in the folder "playground".
`playground` is built by the script "scripts/playground.ts".
`playground` is described as "Код на JavaScript слева, инварианты на ROFL над ним справа. Сканер, движок и модель JS работают прямо в странице.".
`guide` is on the site.
`guide` is titled "Руководство".
`guide` lies in the folder "guide".
`guide` is built by the script "scripts/guide_site.ts".
`guide` is described as "Книга про ноутбук: что ROFL отвечает, как спрашивать, как писать модели и рисовать картинки (на английском).".
`showcase` is snapped at "#scene-datacenter.rofl.md".
`workbench` is snapped at "?gh=Disentinel/rofl/examples/visual/claim-proof.rofl.md".
`guide` stands in the footer as "Справочник (англ.)".
`play` leads into the page `playground` at "" titled "JS-код и инварианты".
`dc` leads into the page `showcase` at "#scene-datacenter.rofl.md" titled "Дата-центр в 3D".
`island` leads into the page `showcase` at "#terrain-island.rofl.md" titled "Остров: рельеф и реки".
`request` leads into the page `showcase` at "#lesson-request.rofl.md" titled "Урок: путь запроса".
`stage` leads into the page `showcase` at "#stage-code-to-scheme.rofl.md" titled "От кода к схеме".
`chart` leads into the page `showcase` at "#suite-chart.rofl.md" titled "Графики прогонов".
`why` leads into the page `course` at "#0-01-why.rofl.md" titled "Первый урок: зачем".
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
> снимается с того места страницы, где она выглядит лучше всего. Карточка главной
> страницы складывается из названия, места, описания и порядка. Быстрая
> ссылка ведёт внутрь собранной страницы. Страница без карточки стоит
> быстрой ссылкой или в подвале, но где-то стоит.

```datalog
build(P, S, D) :- builder(P, S), dir(P, D).
snap(P, D, A) :- carded(P), dir(P, D), snap_at(P, A).
snap(P, D, "") :- carded(P), dir(P, D), not snapped(P).
snapped(P) :- snap_at(P, _).
card(N, P, T, D, B) :- order(P, N), title(P, T), dir(P, D), blurb(P, B).
quick(L, D, A, T) :- link(L, P, A, T), dir(P, D), built(P).
unbuilt(P) :- page(P), not built(P).
carded(P) :- order(P, _).
linked(P) :- link(_, P, _, _).
footed(P) :- footer(P, _).
bottom(P, D, T) :- footer(P, T), dir(P, D), built(P).
unshot(P) :- carded(P), not shot(P).
undescribed(P) :- page(P), not blurb(P, _).
unplaced(P) :- page(P), not carded(P), not linked(P), not footed(P).
dead_link(L) :- link(L, P, _, _), not built(P).
```

? build(P, S, D)
? snap(P, D, A)
? card(N, P, T, D, B)
? quick(L, D, A, T)
? bottom(P, D, T)

never unbuilt(P)
never unshot(P)
never undescribed(P)
never unplaced(P)
never dead_link(L)
