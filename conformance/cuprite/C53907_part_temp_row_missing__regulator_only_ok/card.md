Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: Decision N14-L621: other parts (a regulator, an LED) without a row keep decision Q44: the release record reads `thermal: partial(..)` or `unchecked`, never `C53907`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
board with a regulator and an LED, no bridge, no `part_temp` row
```

Expected: accepted (no `C53907`); cli expects `thermal: partial` or `unchecked`.
