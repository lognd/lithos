Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Calibration, decision N14-L626: `sqrt(n)` averaging applies only for `white: true`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
noise stated `white: false`, n = 16
```

Expected: accepted only with the unreduced noise bound; the `sqrt(n)` reduction is not taken.
