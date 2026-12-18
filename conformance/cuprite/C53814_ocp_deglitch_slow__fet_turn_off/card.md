Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 H11, decision N14-L626: the short-clear time is `t_ocp_deg.hi + t_pd_off.hi + t_fet_off.hi`, strictly below `t_sc_withstand.lo`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
deglitch 3 us, `t_pd_off` 0.5 us, `t_fet_off` 1 us, `t_sc_withstand.lo` 4 us
```

Expected: refused `C53814 ocp_deglitch_slow`: 4.5 us not below 4 us (deglitch plus propagation alone, 3.5 us, would pass).
