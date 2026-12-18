Status: current; red until TB4 / QZ-1 (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B7 rule 2: an absent `t_no_fire` is `unproved: missing_fact <port>.t_no_fire`, named `no_fire_duration:<port>` on the `not checked` line.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
`OneShot.out` with no `t_no_fire`
```

Expected: accepted (no `C53816`); `unproved: missing_fact`.
