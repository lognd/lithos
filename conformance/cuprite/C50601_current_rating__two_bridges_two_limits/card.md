Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B6, decision N14-L620: one `phase_limit` row per `std.half_bridges` bridge, ids `cuprite:<board>.<bridge>.phase_limit`; each FET is read against its own bridge's limit.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
inst bridge_a = std.half_bridges(.. q_a ..)   // require phase_limit: i_phase(bridge_a) <= 30A
inst bridge_b = std.half_bridges(.. q_b ..)   // require phase_limit: i_phase(bridge_b) <= 12A
```

Expected: accepted: each FET inside its own bridge's bound; no `C50601`.
