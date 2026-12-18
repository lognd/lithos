Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 faults, decision N14-L626: `d_fw + t_ocp_deg.hi + t_pd_off.hi + t_fet_off.hi < t_sc_withstand.lo` (the C53814 chain).

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
`progress on fault within 2.5us`, same facet numbers as C53814
```

Expected: refused `C53718 report_only_unbudgeted`: total 6.5 us not below 4 us.
