Status: current; red until TB2 (B6) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 E26 clause 4: a driver facet with no `phase_sh` role names `bridge_phase_pin:<bridge>` on the `not checked` line.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
driver facet without `phase_sh`
```

Expected: accepted; cli expects `bridge_phase_pin:bridge_a` on the `not checked` line (TB2).
