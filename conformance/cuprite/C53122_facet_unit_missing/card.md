Status: current; red until TF (A8) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3b `thermal`, decision N14-L621: `theta_jp` carries the unit `K/W` and a positive value (decision N14-C188); a `W/K` spelling is `wrong_dimension`, see `C53122_facet_unit_missing__theta_wrong_unit`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
thermal: { t_j_max: 125degC, theta_jp: 50 } source datasheet(..)   // no unit
```

Expected: refused `C53122 facet_unit_missing`: `unit_missing` on `theta_jp`. Fix: `theta_jp: 50[K/W]`.

Fix: `theta_jp: 50[K/W]`
