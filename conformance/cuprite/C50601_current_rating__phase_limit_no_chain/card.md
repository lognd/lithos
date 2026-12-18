Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B6: a bridge with no `Current` chain has no `i_phys`; every reader returns `unproved: missing_fact <bridge>.i_phys`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
// no sense chain for bridge_a
```

Expected: accepted (no `C50601`); `cup check` prints `unproved: missing_fact`, name `i_phys` (cli expectation, TB1).
