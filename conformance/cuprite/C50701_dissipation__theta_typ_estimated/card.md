Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, decision N14-L621: a `.typ` (or unstated) `theta_jp` basis makes the E7 result `estimated`; temperature ratings are never multiplied.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
thermal: { t_j_max: 125degC, theta_jp: 50[K/W] basis: .typ }; `require part_temp u1: <= 100degC ref .pad ..`
```

Expected: accepted; the E7 row grades `estimated` (cli reads the grade).
