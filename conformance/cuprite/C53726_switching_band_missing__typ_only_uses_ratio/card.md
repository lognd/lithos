Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 dead-time row, decision N14-L624: a typ-only switching row with `t_*_margin_ratio` `r` enters as `(1 + r) * typ`, `t_d_on.min = 0`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
FET facet: `t_d_off` typ 60 ns only, `t_*_margin_ratio` 0.3
```

Expected: accepted; the corner reads `1.3 * 60ns`, `t_d_on.min = 0`.
