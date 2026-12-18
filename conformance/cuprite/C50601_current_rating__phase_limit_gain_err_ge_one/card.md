Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B6: a chain with `gain_err >= 1` gives no finite `i_lim_true`; the readers are `unproved: missing_fact <bridge>.i_phys`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
// chain: gain_err 100%
```

Expected: accepted (no `C50601`); `unproved: missing_fact`, name `i_phys`.
