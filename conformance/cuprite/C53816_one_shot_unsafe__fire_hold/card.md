Status: current; red until TB4 / QZ-1 (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B7 rule 5, decision N14-L627: `fire`, once closed, stays closed for at least `t_fire.hi` on the nominal path (`held(fire, >= t_fire.hi)`).

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
program that closes `fire` for 5 ms; `t_fire.hi` 20 ms
```

Expected: refused `C53816` (note `fire_hold`): fire released before `t_fire.hi`.
