Status: current; red until TB2 (B6) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 E26 clause 5, decision N14-L623: each FET gate net has a resistor to its FET's source net, or the driver facet states `gate_out_state` `.low` for `unpowered`, `uvlo` and `reset`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
// no gate-source resistor on q[3]; drv states no gate_out_state
```

Expected: refused `C52602 gate_float`: bridge `bridge_a`: gate net of `q[3]` has no resistor to its source net. Accept side: a 10 kohm gate-source resistor, or a sourced `gate_out_state`. Fix: add the resistor.
