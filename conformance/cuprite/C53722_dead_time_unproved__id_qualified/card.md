Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 dead-time row, decision N14-L620: the id is always bridge-qualified, `cuprite:<board>.<bridge>.dead_time`, so adding a bridge never renames another row.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
// one bridge only; carries expected: row id cuprite:esc_a.bridge_a.dead_time
```

Expected: accepted: the expected carry names the row `cuprite:esc_a.bridge_a.dead_time` (one bridge, qualified).
