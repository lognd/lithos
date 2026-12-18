Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 dead-time row, decision N14-L624: an absent `margin` prints the note `dead_time_margin_zero` and caps the row at `estimated`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
no `dead_time margin` line
```

Expected: accepted; note `dead_time_margin_zero`, row grade `estimated`.
