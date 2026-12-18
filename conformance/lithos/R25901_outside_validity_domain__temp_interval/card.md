Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, decision N14-L621: part of the interval `temp_amb.lo ..= limit.hi` that no facet `dissipation` row covers is `R25901 outside_validity_domain`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
dissipation rows valid for t_pad 25degC..=100degC; `require part_temp q: <= 125degC ..`
```

Expected: refused `R25901 outside_validity_domain` naming the uncovered temperature interval (note `temp_interval`).
