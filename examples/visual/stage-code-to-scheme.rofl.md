---
reads:
  - "@stage"
  - "@tour"
  - "@style"
---

# Как РОФЛ видит, что строка 4 меняет cart

> Одна вещь, несколько видов. Пять строк кода показаны сначала как код,
> потом как куски, потом как факты, потом как схема из блоков, и в конце
> снова как код. Это одни и те же куски (марки): от шага к шагу меняется
> только вид, и каждый кусок переезжает с места, где стоял, на новое место
> (domains/cs/hci/visual/stage/stage.rofl.md). Здесь руками записаны только код и то, что делает
> каждая строка. Факты, схема, раунды, ответ и его цепочка выведены
> правилами ниже.

## Код: куски и то, что делает строка

```datalog
code(1, 1, "let "). piece(p1, 1, 2, "cart", cart). code(1, 3, " = "). piece(p2, 1, 4, "{}", obj). code(1, 5, ";").
code(2, 1, "let "). piece(p3, 2, 2, "order", order). code(2, 3, " = "). piece(p4, 2, 4, "cart", cart). code(2, 5, ";").
code(3, 1, "let "). piece(p5, 3, 2, "draft", draft). code(3, 3, " = "). piece(p6, 3, 4, "order", order). code(3, 5, ";").
piece(p7, 4, 1, "draft", draft). piece(p8, 4, 2, ".total", write). code(4, 3, " = 0;").
piece(p9, 5, 1, "order", order). code(5, 2, " = "). piece(p10, 5, 3, "draft", draft). code(5, 4, ";").
does(1, new, p1, p2). does(2, assign, p3, p4). does(3, assign, p5, p6). does(4, write, p7, p8). does(5, assign, p9, p10).
head(new, "new("). head(assign, "assign("). head(write, "write(").
```

## Что из этого следует

> Значение течёт от правой части к левой. Раунд вещи: в каком раунде
> вычисления она узнаёт, что указывает на объект `{}` (`min`-решётка, как
> полунаивное вычисление: новое соединяется только с новым). Строка 5
> гонит значение обратно в order, но order его уже знает: нового нет, и
> цикл заканчивается.

```datalog
thing_of(P, E) :- piece(P, _, _, _, E).
into(X, Y, L) :- does(L, assign, A, B), thing_of(A, Y), thing_of(B, X).
into(X, Y, L) :- does(L, new, A, B), thing_of(A, Y), thing_of(B, X).
lattice round(E, min R).
round(X, 0) :- does(_, new, _, B), thing_of(B, X).
round(Y, R) :- into(X, Y, _), round(X, R0), R is R0 + 1.
writes(X, W, L) :- does(L, write, A, B), thing_of(A, X), thing_of(B, W).
answer_round(R) :- writes(X, _, _), round(X, R0), R is R0 + 1.
again(Y) :- into(X, Y, _), round(X, RX), round(Y, RY), RY <= RX.
found_by(Y, L) :- into(X, Y, L), round(X, RX), round(Y, RY), RY is RX + 1.
needed(X) :- writes(X, _, _).
needed(X) :- needed(Y), found_by(Y, L), into(X, Y, L).
why_line(L) :- writes(_, _, L).
why_line(L) :- needed(Y), found_by(Y, L).
```

## Виды

```datalog
view_kind(code, "text"). view_kind(apart, "text"). view_kind(facts, "text"). view_kind(scheme, "scheme").
view_gap(apart, 3).
view_from(code, 1). view_from(apart, 2). view_from(facts, 3). view_from(scheme, 4). view_from(code, 9).
piece_text(P, T) :- piece(P, _, _, T, _).
stands_for(P, E) :- piece(P, _, _, _, E).
labelled(P, T) :- piece(P, _, _, T, _).
piece_at(P, code, L, N) :- piece(P, L, N, _, _).
cell_at(code, L, N, T) :- code(L, N, T).
piece_at(P, apart, L, N) :- piece(P, L, N, _, _).
cell_at(facts, L, 1, H) :- does(L, K, _, _), head(K, H).
piece_at(A, facts, L, 2) :- does(L, _, A, _).
cell_at(facts, L, 3, ", ") :- does(L, _, _, _).
piece_at(B, facts, L, 4) :- does(L, _, _, B).
cell_at(facts, L, 5, ")") :- does(L, _, _, _).
block_at(E, R, 0) :- round(E, R).
block_at(W, R, 1) :- writes(X, W, _), round(X, R).
arrow(X, Y, flow) :- into(X, Y, _).
arrow(X, W, write) :- writes(X, W, _).
known(E) :- at_step(_, S), round(E, R), S >= R + 4.
tagged(P, knows) :- known(E), not changed_now(E), piece(P, _, _, _, E).
changed_now(E) :- round(E, 0), answer_round(R), at_step(_, S), S >= R + 4.
tag_colour(knows, "#3aa776").
arrow(W, obj, changes) :- writes(_, W, _), answer_round(R), at_step(_, S), S >= R + 4.
tagged(P, changed) :- changed_now(E), piece(P, _, _, _, E).
tag_colour(changed, "#e5484d"). tag_colour(changes, "#e5484d"). tag_colour(flow, "#3aa776"). tag_colour(write, "#e9a25f").
says(order, "уже знает: не новое") :- again(order), answer_round(R), at_step(_, S), S is R + 4.
says(obj, "изменён строкой 4") :- answer_round(R), at_step(_, S), S >= R + 4, S < 9.
boxed(P) :- at_step(_, 2), piece(P, _, _, _, _).
boxed(P) :- at_step(_, 9), why_line(L), piece(P, L, _, _, _).
```

## Движение

> Как в CSS: сначала связки тают, потом куски переезжают волной, строка
> за строкой, и только потом проявляются связки нового вида, а вид поворачивается чуть позже и медленнее всех. Ответ
> (объект, который изменился) переезжает спокойно.

```datalog
moves_like(cells, fade_first).
motion(cells_in, delay, 1200). motion(cells_in, duration, 400).
moves_like(pieces, wave).
motion(pieces, delay, 250).
motion(pieces, duration, 900).
motion_order(P, I) :- piece(P, L, N, _, _), I is L * 2 + N.
motion(camera, delay, 150). motion(camera, duration, 1300).
moves_like(changed, calm).
```

## Вид

> Тоже как в CSS, из библиотеки `@style`: тема на всю картинку, свойство
> у тега или у куска поверх неё. Тема зависит от шага: код на бумаге,
> схема как чертёж.

```datalog
looks_like(all, paper) :- not stage_view(scheme).
looks_like(all, blueprint) :- stage_view(scheme).
style(knows, ink, "#0b3d1f").
```

## Тур

```datalog
tour(how, "Код, факты, схема").
tour_captions(how).
tour_step(how, 1, "Код", "Пять строк. Человек видит: draft — тот же объект, что cart, значит строка 4 меняет cart. Как это увидит машина?").
tour_step(how, 2, "Куски", "Сначала код режется на куски: каждое имя и каждое значение — отдельная вещь (в рамке). Связки вроде let и = — не вещи, они уходят.").
tour_step(how, 3, "Факты", "Каждая строка становится фактом: записью о том, что она делает. Те же куски встают на новые места: строка 2 — это assign(order, cart), строка 4 — write(draft, .total).").
tour_step(how, 4, "Схема", "Одинаковые имена — одна вещь: три куска order слетаются в один блок. Стрелка показывает, куда течёт значение. Объект {} пока знает только себя.").
tour_step(how, 5, "Раунд 1", "Правило: если B = A, то B указывает туда же, куда A. Применяем его ко всем фактам сразу: cart узнаёт, что указывает на {}.").
tour_step(how, 6, "Раунд 2", "Новое соединяется только с новым: свежий факт про cart встречает assign(order, cart), и order узнаёт про {}.").
tour_step(how, 7, "Раунд 3", "Так же draft узнаёт про {} через строку 3.").
tour_step(how, 8, "Раунд 4 и фикспойнт", "Запись через draft меняет {} — это ответ. Строка 5 гонит значение обратно в order, но order его уже знает: нового нет. Раунд, в котором ничего не нашлось, — фикспойнт, вычисление останавливается.").
tour_step(how, 9, "Почему", "Снова код, но теперь с ответом. Спроси why, и РОФЛ покажет цепочку: строки 1–4 в рамках. Строка 5 сработала, но ничего не добавила, поэтому её в цепочке нет.").
step_lights(how, 8, P) :- piece(P, _, _, _, order).
step_lights(how, 8, P) :- piece(P, _, _, _, obj).
step_lights(how, 8, P) :- piece(P, _, _, _, write).
```

```rofl
never M stands nowhere
never T looks like two themes at once
draw stage
```
