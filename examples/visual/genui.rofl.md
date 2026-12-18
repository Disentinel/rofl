---
reads:
  - "@table"
---

# Что умеет GenUI

> Витрина рисует каждый вид картинки его собственным примером из
> `examples/visual/`. Прежде чем собрать страницу, `npm run showcase`
> открывает каждый пример в браузере и записывает, что увидел. Картинка
> нарисовалась или упала. Сколько в ней меток, которые тур может
> подсветить. Какую долю своей ячейки она занимает на широком экране.
> Вылезает ли за край на телефоне. Каким текстом её можно выписать. Эти
> наблюдения стоят ниже фактами. Правила сводят их по видам, а проверки
> `never` называют дыры. Это не список того, что библиотека обещает, а
> то, что она сделала в последний раз, когда её смотрели.

Declared as facts:

- <a id="kind_family"></a>A kind K is of the family F
- <a id="ex_draws"></a>An example E draws the kind K
- <a id="ex_tours"></a>An example E tours its picture
- <a id="ex_checks"></a>An example E checks itself
- <a id="ex_lights"></a>An example E lights N marks
- <a id="ex_fills"></a>An example E fills P percent of its cell
- <a id="ex_spills"></a>An example E spills at phone width
- <a id="ex_writes"></a>An example E writes its picture as F
- <a id="ex_breaks"></a>An example E breaks with M

<!-- observed -->
```rofl
`graph` is of the family `graph`.
`time` is of the family `time`.
`table` is of the family `table`.
`argument` is of the family `argument`.
`space` is of the family `space`.
`notation` is of the family `notation`.
`timeline` is of the family `time`.
`timing` is of the family `time`.
`chart` is of the family `table`.
`heatmap` is of the family `table`.
`upset` is of the family `table`.
`euler` is of the family `table`.
`decision` is of the family `table`.
`architecture` is of the family `graph`.
`state` is of the family `graph`.
`process` is of the family `graph`.
`causal` is of the family `graph`.
`proof` is of the family `graph`.
`blocks` is of the family `blocks`.
`scene` is of the family `scene`.
`lesson` is of the family `lesson`.
`stage` is of the family `stage`.
`terrain` is of the family `terrain`.
`flowchart` is of the family `flowchart`.
`own` is of the family `own`.
`blocks_cloud_bill` draws the kind `blocks`.
`blocks_cloud_bill` tours its picture.
`blocks_cloud_bill` checks itself.
`blocks_release` draws the kind `blocks`.
`blocks_release` tours its picture.
`blocks_release` checks itself.
`scene_datacenter` draws the kind `scene`.
`scene_datacenter` tours its picture.
`scene_datacenter` checks itself.
`scene_layers` draws the kind `scene`.
`scene_layers` tours its picture.
`scene_layers` checks itself.
`terrain_island` draws the kind `terrain`.
`terrain_island` tours its picture.
`terrain_island` checks itself.
`lesson_drift` draws the kind `lesson`.
`lesson_drift` tours its picture.
`lesson_drift` checks itself.
`lesson_fixpoint` draws the kind `lesson`.
`lesson_fixpoint` tours its picture.
`lesson_fixpoint` checks itself.
`lesson_request` draws the kind `lesson`.
`lesson_request` tours its picture.
`lesson_request` checks itself.
`stage_code_to_scheme` draws the kind `stage`.
`stage_code_to_scheme` tours its picture.
`stage_code_to_scheme` checks itself.
`office_plan` draws the kind `space`.
`office_plan` checks itself.
`rail_map` draws the kind `space`.
`rail_map` checks itself.
`wardley` draws the kind `space`.
`wardley` checks itself.
`checkout_sequence` draws the kind `time`.
`checkout_sequence` checks itself.
`spat_thursday` draws the kind `time`.
`spat_thursday` checks itself.
`spat_week` draws the kind `time`.
`spat_week` checks itself.
`outage_timeline` draws the kind `timeline`.
`outage_timeline` checks itself.
`breaker_timing` draws the kind `timing`.
`breaker_timing` checks itself.
`coverage` draws the kind `table`.
`coverage` checks itself.
`suite_chart` draws the kind `chart`.
`suite_chart` checks itself.
`coverage_heatmap` draws the kind `heatmap`.
`coverage_heatmap` checks itself.
`access_upset` draws the kind `upset`.
`access_upset` checks itself.
`oncall_euler` draws the kind `euler`.
`oncall_euler` checks itself.
`shipping_decision` draws the kind `decision`.
`shipping_decision` checks itself.
`family_tree` draws the kind `notation`.
`family_tree` checks itself.
`blast_pick` draws the kind `graph`.
`blast_pick` checks itself.
`delivery_night` draws the kind `graph`.
`delivery_night` tours its picture.
`delivery_night` checks itself.
`layout_words` draws the kind `graph`.
`layout_words` checks itself.
`paint_shop` draws the kind `graph`.
`paint_shop` checks itself.
`release_week` draws the kind `graph`.
`release_week` checks itself.
`rofl_draws_itself` draws the kind `graph`.
`rofl_draws_itself` checks itself.
`service_contracts` draws the kind `graph`.
`service_contracts` checks itself.
`tour_flowchart` draws the kind `graph`.
`tour_flowchart` tours its picture.
`tour_flowchart` checks itself.
`what_to_do_first` draws the kind `graph`.
`what_to_do_first` checks itself.
`who_knows_what` draws the kind `graph`.
`who_knows_what` checks itself.
`platform_whatif` draws the kind `architecture`.
`platform_whatif` checks itself.
`shop_architecture` draws the kind `architecture`.
`shop_architecture` checks itself.
`order_states` draws the kind `state`.
`order_states` checks itself.
`claim_process` draws the kind `process`.
`claim_process` checks itself.
`burnout_loop` draws the kind `causal`.
`burnout_loop` checks itself.
`claim_proof` draws the kind `proof`.
`claim_proof` checks itself.
`deploy_argument` draws the kind `argument`.
`deploy_argument` checks itself.
`flowchart_merge_train` draws the kind `flowchart`.
`flowchart_merge_train` tours its picture.
`flowchart_merge_train` checks itself.
`access_upset` lights 8 marks.
`access_upset` fills 83 percent of its cell.
`access_upset` writes its picture as "markdown".
`blast_pick` lights 24 marks.
`blast_pick` fills 84 percent of its cell.
`blast_pick` writes its picture as "mermaid".
`blast_pick` writes its picture as "dot".
`blocks_cloud_bill` lights 48 marks.
`blocks_cloud_bill` fills 72 percent of its cell.
`blocks_cloud_bill` writes its picture as "text".
`blocks_release` lights 5 marks.
`blocks_release` fills 29 percent of its cell.
`blocks_release` writes its picture as "text".
`breaker_timing` lights 10 marks.
`breaker_timing` fills 90 percent of its cell.
`breaker_timing` writes its picture as "wavedrom".
`breaker_timing` writes its picture as "mermaid".
`burnout_loop` lights 14 marks.
`burnout_loop` fills 64 percent of its cell.
`burnout_loop` writes its picture as "mermaid".
`burnout_loop` writes its picture as "dot".
`checkout_sequence` lights 5 marks.
`checkout_sequence` fills 76 percent of its cell.
`checkout_sequence` writes its picture as "mermaid".
`claim_process` lights 17 marks.
`claim_process` fills 37 percent of its cell.
`claim_process` writes its picture as "mermaid".
`claim_process` writes its picture as "dot".
`claim_proof` lights 21 marks.
`claim_proof` fills 33 percent of its cell.
`claim_proof` writes its picture as "text".
`claim_proof` writes its picture as "mermaid".
`claim_proof` writes its picture as "dot".
`coverage_heatmap` lights 20 marks.
`coverage_heatmap` fills 90 percent of its cell.
`coverage_heatmap` writes its picture as "markdown".
`coverage` lights 3 marks.
`coverage` fills 89 percent of its cell.
`coverage` writes its picture as "markdown".
`delivery_night` lights 32 marks.
`delivery_night` fills 68 percent of its cell.
`delivery_night` writes its picture as "mermaid".
`delivery_night` writes its picture as "dot".
`deploy_argument` lights 26 marks.
`deploy_argument` fills 66 percent of its cell.
`deploy_argument` writes its picture as "argdown".
`deploy_argument` writes its picture as "mermaid".
`deploy_argument` writes its picture as "dot".
`family_tree` lights 14 marks.
`family_tree` fills 52 percent of its cell.
`family_tree` writes its picture as "gedcom".
`flowchart_merge_train` lights 16 marks.
`flowchart_merge_train` fills 76 percent of its cell.
`flowchart_merge_train` writes its picture as "text".
`layout_words` lights 12 marks.
`layout_words` fills 52 percent of its cell.
`layout_words` writes its picture as "mermaid".
`layout_words` writes its picture as "dot".
`lesson_drift` lights 4 marks.
`lesson_drift` fills 84 percent of its cell.
`lesson_drift` writes its picture as "text".
`lesson_fixpoint` lights 3 marks.
`lesson_fixpoint` fills 73 percent of its cell.
`lesson_fixpoint` writes its picture as "text".
`lesson_request` lights 1 marks.
`lesson_request` fills 60 percent of its cell.
`lesson_request` writes its picture as "text".
`office_plan` lights 6 marks.
`office_plan` fills 74 percent of its cell.
`office_plan` writes its picture as "geojson".
`oncall_euler` lights 7 marks.
`oncall_euler` fills 45 percent of its cell.
`oncall_euler` writes its picture as "markdown".
`order_states` lights 13 marks.
`order_states` fills 66 percent of its cell.
`order_states` writes its picture as "mermaid".
`order_states` writes its picture as "dot".
`outage_timeline` lights 7 marks.
`outage_timeline` fills 89 percent of its cell.
`outage_timeline` writes its picture as "mermaid".
`paint_shop` lights 11 marks.
`paint_shop` fills 36 percent of its cell.
`paint_shop` writes its picture as "mermaid".
`paint_shop` writes its picture as "dot".
`platform_whatif` lights 46 marks.
`platform_whatif` fills 44 percent of its cell.
`platform_whatif` writes its picture as "mermaid".
`platform_whatif` writes its picture as "dot".
`rail_map` lights 14 marks.
`rail_map` fills 94 percent of its cell.
`rail_map` writes its picture as "geojson".
`release_week` lights 16 marks.
`release_week` fills 50 percent of its cell.
`release_week` writes its picture as "mermaid".
`release_week` writes its picture as "dot".
`rofl_draws_itself` lights 0 marks.
`rofl_draws_itself` fills 0 percent of its cell.
`rofl_draws_itself` writes its picture as "mermaid".
`rofl_draws_itself` writes its picture as "dot".
`scene_datacenter` lights 20 marks.
`scene_datacenter` fills 100 percent of its cell.
`scene_datacenter` writes its picture as "text".
`scene_layers` lights 19 marks.
`scene_layers` fills 100 percent of its cell.
`scene_layers` writes its picture as "text".
`service_contracts` lights 11 marks.
`service_contracts` fills 55 percent of its cell.
`service_contracts` writes its picture as "mermaid".
`service_contracts` writes its picture as "dot".
`shipping_decision` lights 20 marks.
`shipping_decision` fills 93 percent of its cell.
`shipping_decision` writes its picture as "markdown".
`shop_architecture` lights 14 marks.
`shop_architecture` fills 48 percent of its cell.
`shop_architecture` writes its picture as "mermaid".
`shop_architecture` writes its picture as "dot".
`spat_thursday` lights 14 marks.
`spat_thursday` fills 88 percent of its cell.
`spat_thursday` writes its picture as "mermaid".
`spat_week` lights 72 marks.
`spat_week` fills 95 percent of its cell.
`spat_week` writes its picture as "mermaid".
`stage_code_to_scheme` lights 10 marks.
`stage_code_to_scheme` fills 27 percent of its cell.
`stage_code_to_scheme` writes its picture as "text".
`suite_chart` lights 4 marks.
`suite_chart` fills 86 percent of its cell.
`suite_chart` writes its picture as "markdown".
`suite_chart` writes its picture as "vega-lite".
`terrain_island` lights 13 marks.
`terrain_island` fills 100 percent of its cell.
`terrain_island` writes its picture as "text".
`tour_flowchart` lights 12 marks.
`tour_flowchart` fills 40 percent of its cell.
`tour_flowchart` writes its picture as "mermaid".
`tour_flowchart` writes its picture as "dot".
`wardley` lights 13 marks.
`wardley` fills 78 percent of its cell.
`wardley` writes its picture as "vega-lite".
`wardley` writes its picture as "geojson".
`what_to_do_first` lights 9 marks.
`what_to_do_first` fills 45 percent of its cell.
`what_to_do_first` writes its picture as "mermaid".
`what_to_do_first` writes its picture as "dot".
`who_knows_what` lights 19 marks.
`who_knows_what` fills 46 percent of its cell.
`who_knows_what` writes its picture as "mermaid".
`who_knows_what` writes its picture as "dot".
```

> Вид показан, если его рисует хотя бы один пример. Вид тёмный, если ни
> в одном его примере тур не нашёл ни одной метки: такую картинку нельзя
> провести шагами. Пример оставляет ячейку пустой, если занимает меньше
> четверти её площади. Именно это видно, когда граф маленький, а вокруг
> пустота.

<a id="k_shown"></a>A kind K is shown if an example E draws the kind K.

<a id="k_unshown"></a>A kind K is unshown if K is of the family F, unless K is shown.

<a id="k_lit"></a>A kind K can be lit if an example E draws the kind K, E lights N marks, and N > 0.

<a id="k_dark"></a>A kind K is dark if K is shown, unless K can be lit.

<a id="k_toured"></a>A kind K is toured if an example E draws the kind K and E tours its picture.

<a id="ex_unchecked"></a>An example E is unchecked if E draws the kind K, unless E checks itself.

<a id="ex_empty"></a>An example E leaves its cell empty if E fills P percent of its cell and P < 25.

<a id="ex_broken"></a>An example E is broken if E breaks with M.

> Справа сводка: виды по строкам, умения по столбцам. `yes` значит, что
> умение показано хотя бы одним примером этого вида. `no` значит, что
> не показано ни одним. `bad` значит, что хотя бы один пример этого вида
> его нарушает.

`bad` is coloured "#ff2a6d".

`yes` is coloured "#14b8a6".

`no` is coloured "#3d4f60".

```datalog
ability(shown). ability(lit). ability(toured). ability(checked). ability(fills). ability(phone). ability(text).
has(K, shown) :- k_shown(K).
has(K, lit) :- k_lit(K).
has(K, toured) :- k_toured(K).
has(K, checked) :- ex_draws(E, K), ex_checks(E).
has(K, fills) :- ex_draws(E, K), ex_fills(E, _).
has(K, phone) :- ex_draws(E, K), not ex_spills(E).
has(K, text) :- ex_draws(E, K), ex_writes(E, _).
bad(K, shown) :- k_unshown(K).
bad(K, lit) :- k_dark(K).
bad(K, checked) :- ex_draws(E, K), ex_unchecked(E).
bad(K, fills) :- ex_draws(E, K), ex_empty(E).
bad(K, phone) :- ex_draws(E, K), ex_spills(E).
bad(K, shown) :- ex_draws(E, K), ex_broken(E).
value(K, A, bad) :- kind_family(K, _), ability(A), bad(K, A).
value(K, A, yes) :- kind_family(K, _), ability(A), has(K, A), not bad(K, A).
value(K, A, no) :- kind_family(K, _), ability(A), not has(K, A), not bad(K, A).
```

```rofl
draw heatmap
never K is unshown
never K is dark
never E is broken
never E is unchecked
never E leaves its cell empty
never E spills at phone width
```
