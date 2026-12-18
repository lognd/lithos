Status: current; red until TB2 (B6) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 E26 clause 4: the driver's `phase_sh[i]` pin is on the channel's switch node.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
drv.sha on channel b's phase node
```

Expected: refused `C52601` (note `power_topology`): `phase_sh[0]` on the wrong node.
