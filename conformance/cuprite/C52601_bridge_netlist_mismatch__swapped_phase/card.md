Status: current; red until TB2 (B6) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 E26 clause 4, decision N14-L623: the source net of `high[i]` equals the drain net of `low[i]` and is distinct per channel.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
channel 1 low FET drain on channel 2's phase node
```

Expected: refused `C52601` (note `power_topology`): channel 1 low drain on channel 2's node.
