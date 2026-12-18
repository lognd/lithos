Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, decision N14-L621: heat is the largest dissipation over `temp_amb.lo ..= limit.hi` unless the facet row states `tempco: .nonneg`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
diode d1: dissipation rows at 25 degC and 100 degC, loss falls 20 percent from 25 to 100 degC; `require part_temp d1: <= 100degC ref .pad ..`
```

Expected: accepted: heat taken at the 25 degC point; cli reads the published `bounds.heat` value.
