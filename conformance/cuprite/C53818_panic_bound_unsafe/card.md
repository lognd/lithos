Status: current; red until TB4 (B7) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B2 row 1, decision N14-L627: `within <duration>` must be below `t_sc_withstand.lo` of every covered FET.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
require hard_fault: off(bridge_a, ..) within 8ms source ".." proved_by quartzite:esc.watchdog;   // FET t_sc_withstand 3us..=10us
```

Expected: refused `C53818 panic_bound_unsafe`: duration 8 ms not below `t_sc_withstand.lo` 3 us of `q[0]`. Fix: shorten the bound.
