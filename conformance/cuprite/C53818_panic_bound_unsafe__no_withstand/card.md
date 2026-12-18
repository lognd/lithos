Status: current; red until TB4 (B7) (stub: the corpus runner runs CHECKED codes only)

Rule: Decision N14-L627: a covered FET with no `t_sc_withstand` is `unproved: missing_fact`; the SOA comparison is `panic_bound_vs_soa` on the `not checked` line.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
FET facet with no `t_sc_withstand`
```

Expected: accepted (no `C53818`); `unproved: missing_fact <fet>.t_sc_withstand`; `panic_bound_vs_soa` named.
