Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: Decision N14-L625: v0 reads a Band factor at its lowest value over its whole temperature domain, ignoring `part_temp`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
derating.voltage = band(0.7..=0.9) over temperature
```

Expected: accepted; the cli asserts the lowest end (0.7) is read.
