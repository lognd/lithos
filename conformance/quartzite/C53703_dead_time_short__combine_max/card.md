Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 H9, decision N14-L624: the left side is `combine(t_dead_ctl, t_dead_drv.lo)`, `combine` the facet's `dead_time_combine`, default `max`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
driver dead time 100 ns, controller 60 ns, `dead_time_combine` absent; requirement 90 ns
```

Expected: accepted: `max(60, 100) = 100 ns >= 90 ns` (a sum would also pass; with requirement 130 ns it refuses `C53703`).
