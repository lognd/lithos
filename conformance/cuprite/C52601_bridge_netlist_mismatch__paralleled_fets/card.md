Status: current; red until TB2 (B6) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 bridges, decision N14-L623: a `high[i]` or `low[i]` element may be a list of paralleled FETs on one gate net (no current-share credit in v0).

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(driver: drv, high: [[q[0], q[6]], q[2], q[4]], low: [q[1], q[3], q[5]], ..)
```

Expected: accepted: both paralleled FETs on `gate_hi_out[0]`'s net; no `C52601`.
