Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, decision N14-L621: `ref .pad` needs `limit.hi <= t_pad_max.lo` when the facet states `t_pad_max`, and always `limit.hi <= t_j_max.lo`; without `t_pad_max` the row prints `limit_vs_rating: necessary_only`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
require part_temp q: <= 180degC ref .pad source ".." proved_by fluorite:loop;   // q: t_j_max 175degC, no t_pad_max
```

Expected: refused `C50703`: 180 degC above `t_j_max` 175 degC. Accept side: pad `<= 100degC`; cli expects `limit_vs_rating: necessary_only`.
