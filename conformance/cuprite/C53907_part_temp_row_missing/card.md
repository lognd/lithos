Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, decision N14-L621: a bridge's FETs and driver with no `require part_temp` row are `C53907` (`report` in `check`, `error` under `--release`, counted waiver `assumed(thermal_unchecked, ..)`).

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
// no `require part_temp` row for q[0..5] or drv
```

Expected: refused `C53907 part_temp_row_missing` at `--release` only. Accept sides: a row present; and a counted waiver `assumed(thermal_unchecked, because: "..", expires: "..")`.
