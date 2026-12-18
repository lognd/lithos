Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 H14: a class II capacitor with no bias curve is `unproved: missing_fact <cap>.derating_curves`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
bus caps: class II MLCC with no `derating_curves`
```

Expected: accepted (no `C53730`); `unproved: missing_fact <cap>.derating_curves`.
