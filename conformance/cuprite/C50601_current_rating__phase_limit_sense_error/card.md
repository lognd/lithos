Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B6, decision N14-L620: a `phase_limit` bounds the controller's reading, so the FET peak rating is read against `i_pk_true.hi = i_lim_true.hi + V_bus / (8 L f_pwm)`, `i_lim_true.hi = (phase_limit.hi + o) / (1 - g)`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
FET `abs_max` current 31 A peak; `require phase_limit: i_phase(bridge_a) <= 30A ..`; the `Current` chain has `gain_err` 3 percent, `offset` 0.5 A, ripple term 0.
inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
```

Expected: refused `C50601 current_rating`: exactly one, at the FET, naming `i_pk_true` (true bound 3050/97 A = 31.443 A > 31 A). Accept side: `gain_err` 0 and `offset` 0 (30 A <= 31 A), no diagnostic.
