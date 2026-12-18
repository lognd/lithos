Status: current; red until TB2 (B6) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 E26 clause 1: every FET of the element is on the channel's gate net.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
as paralleled_fets, `q[6]` listed in `high[0]` but its gate on another net
```

Expected: refused `C52601 bridge_netlist_mismatch`: q[6].gate not driven by `drv.gate_hi_out[0]`.
