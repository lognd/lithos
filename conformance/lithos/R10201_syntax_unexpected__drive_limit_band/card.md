Status: current; red until TB4 (B7) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B3, decision N14-L627: `require drive_limit <port>: <= <power> source ".."` is one-sided; a band with a nonzero `lo` is the grammar's `R10201 syntax_unexpected`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
require drive_limit motor_a.port: 50W..=160W source "..";
```

Expected: refused `R10201 syntax_unexpected` at the band. Fix: `<= 160W`.

Fix: `require drive_limit motor_a.port: <= 160W source "..";`
