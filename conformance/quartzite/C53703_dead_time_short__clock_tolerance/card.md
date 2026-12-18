Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 H9, decision N14-L624: `t_dead_ctl.lo` is the register value times the clock period at the FAST end of the clock tolerance band.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
timer clock 170 MHz +/- 1%, dead-time register value giving 106.9945 ns at the fast end; requirement 107 ns
```

Expected: refused `C53703 dead_time_short`: `t_dead_ctl.lo` 106.9945 ns below the required sum; a nominal-clock read would wrongly pass.
