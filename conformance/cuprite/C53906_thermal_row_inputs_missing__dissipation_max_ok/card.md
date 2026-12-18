Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: Decision N14-L622: a `dissipation` band with `basis: .max` is read as an upper bound as stated, no ratio needed.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
dissipation: [{ drive: 0W..=2.5W, basis: .max, valid: { .. } }] source ".."
```

Expected: accepted: no `C53906`, no `R26328`; the row grades by its source.
