---
reads:
  - rofl:visual/graph.rofl.md
---

# What a change reaches, picked by hand

> A picture that answers back, in the manner of a code atlas: the
> functions of a small HTTP client and who calls whom. Pick a function in
> the picture and it comes back as `picked(F)`: it is the change, every
> function that reaches it through calls is tagged `affected`, and a card
> says how many call it straight and how many in all. Each count is
> derived, so `why` on it is the list of calls it stands on. Here
> `dispatch` is picked as a fact, so the notebook answers without a page;
> in a page (`workbench/embed.ts`) a click picks instead.

```datalog
calls(get, request). calls(post, request). calls(request, dispatch).
calls(request, interceptors). calls(dispatch, adapter). calls(dispatch, transform).
calls(adapter, build_url). calls(adapter, settle). calls(settle, create_error).
calls(transform, merge). calls(interceptors, merge). calls(create_instance, merge).

fn(F) :- calls(F, _).
fn(F) :- calls(_, F).
reaches(G, F) :- calls(G, F).
reaches(H, F) :- calls(H, G), reaches(G, F).

changed(F) :- picked(F).
affected(G) :- changed(F), reaches(G, F).
direct(F, N) :- changed(F), N is count(G : calls(G, F)).
total(F, N) :- changed(F), N is count(G : affected(G)).

node(F) :- fn(F).
link(A, B) :- calls(A, B).
tagged(F, changed) :- changed(F).
tagged(G, affected) :- affected(G).
tag_colour(changed, red).
tag_colour(affected, orange).

imports(main, ui).
adapter(ui, render, "workbench").
capability(ui_heading, ui, shows). arg(ui_heading, 1, text, text). component(ui_heading, heading).
capability(ui_card, ui, shows). arg(ui_card, 1, title, text). arg(ui_card, 2, body, text). component(ui_card, card).
want ui_heading("Pick a function: what does its change reach?") :- fn(_), not changed(_).
want ui_heading(F) :- changed(F).
want ui_card("called straight by", N) :- direct(_, N).
want ui_card("reached through calls by", N) :- total(_, N).

picked(dispatch).
```

```rofl
? total(F, N)
never reaches(F, F)
draw graph
```
