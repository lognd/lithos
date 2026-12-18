Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Calibration, decision N14-L626: linear range reads the facet rows `v_lin` and `bias`, asymmetric about the bias.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
bias 1.65 V; v_lin lo 0.25 V, hi 0.3 V; ripple pushes the peak to the hi margin
```

Expected: refused `C53705 csa_linear_range` on the hi side only.
