---
world: view-motion
---

# Motion

> How what a picture draws moves from one step to the next, said as CSS
> says it: properties on targets, the most particular target winning. A
> target is a mark, a tag a mark wears, a kind of the picture's parts, or
> `all`; a mark is more particular than its tag, its tag than its kind,
> and its kind than `all`. A picture says which of its marks move
> (`moving`, the kind `pieces`) and which other parts it has that move as
> one (`moving_part`: in a stage the text between pieces, the arrows, what
> marks say and the camera).
>
> The properties are `duration` and `delay` in milliseconds, `easing` (a
> CSS timing function as a string) and `stagger`: each mark starts that
> much later than the one before it, in the order of `motion_order` where
> it is said. A set of properties under one name is a preset, as a class
> is in CSS (`preset`), and `moves_like` gives it to a target; a property
> said of the target itself wins over its preset's. Being facts, all of
> them can follow from the step shown. `motion_of(M, P, V)` is what wins,
> and the renderer reads only that.

Declared as facts:

- <a id="motion"></a>A target T moves with the property P set to V
- <a id="preset"></a>The preset N sets the property P to V
- <a id="moves_like"></a>A target T moves like the preset N
- <a id="motion_order"></a>A mark M moves at the turn I
- <a id="moving"></a>A mark M moves
- <a id="moving_part"></a>A part K of a picture moves as one
- <a id="motion_of"></a>A target M moves with P at V now

> Presets shipped: `calm` (slow and soft), `snappy` (quick), `wave`
> (marks one after another), `fade_first` (gone before the rest moves).

```datalog
preset(calm, duration, 1400). preset(calm, easing, "cubic-bezier(.45,0,.2,1)").
preset(snappy, duration, 450). preset(snappy, easing, "cubic-bezier(.3,.7,.2,1)").
preset(wave, stagger, 60).
preset(fade_first, duration, 350). preset(fade_first, delay, 0).
said_motion(T, P) :- motion(T, P, _).
set_motion(T, P, V) :- motion(T, P, V).
set_motion(T, P, V) :- moves_like(T, N), preset(N, P, V), not said_motion(T, P).
motion_rank(M, P, V, 3) :- moving(M), set_motion(M, P, V).
motion_rank(M, P, V, 2) :- moving(M), tagged(M, K), set_motion(K, P, V).
motion_rank(M, P, V, 1) :- moving(M), set_motion(pieces, P, V).
motion_rank(K, P, V, 1) :- moving_part(K), set_motion(K, P, V).
motion_rank(M, P, V, 0) :- moving(M), set_motion(all, P, V).
motion_rank(K, P, V, 0) :- moving_part(K), set_motion(all, P, V).
motion_outranked(M, P, R) :- motion_rank(M, P, _, R), motion_rank(M, P, _, R2), R2 > R.
motion_of(M, P, V) :- motion_rank(M, P, V, R), not motion_outranked(M, P, R).
```
