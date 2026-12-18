Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, 7.5 E7, decision N14-L621: a `ref .junction` limit needs `limit.hi <= t_j_max.lo`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
require part_temp q: <= 200degC ref .junction source ".." proved_by fluorite:loop;   // q: t_j_max 175degC
```

Expected: refused `C50703 thermal_limit_over_rating` at the row: limit 200 degC above `t_j_max` 175 degC. Accept side: `<= 125degC`.
