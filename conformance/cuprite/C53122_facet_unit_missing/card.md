Status: current; red until TF (A8) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3b `thermal`, decision N14-L621: `theta_jp` carries a unit (`K/W` or `W/K`) and a positive value; it is stored as the conductance `g_jp`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
thermal: { t_j_max: 125degC, theta_jp: 50 } source datasheet(..)   // no unit
```

Expected: refused `C53122 facet_unit_missing`: `unit_missing` on `theta_jp`. Fix: `theta_jp: 50[K/W]`.

Fix: `theta_jp: 50[K/W]`
