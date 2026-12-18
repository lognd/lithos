Status: current; red until TB4 / QZ-1 (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B7 rule 4: a continuity dwell is bounded by a finite `t_no_fire`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
continuity current dwell 2 s; `t_no_fire` 100 ms
```

Expected: refused `C53816` (`no_fire`): dwell exceeds `t_no_fire`.
