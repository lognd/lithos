Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 H14, decision N14-L622: `C_bus.lo` is the sum of the bus capacitors' `c` lower ends read from `derating_curves` at bias `v_bus_limit` over `temp_amb`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
bus caps: class II MLCC, nominal 100 uF, `derating_curves` 40 percent at 30 V; v_bus_limit 35 V
```

Expected: refused `C53730 regen_bus_overvoltage` with `C_bus.lo` the derated sum (accept side: the same board with nominal-only capacitance would wrongly pass).
