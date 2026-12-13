Status: current

Rule: E8 behind a level-shifting FET (7.3, 7.5 E8, decision N14-C80): a series-path FET whose gate is on a rail passes only the low level, so on the far net `din_hv` the driver high level is the far pull's rail and the low level the near `vol_max` plus the channel drop. With `r2` pulled to `v1v8` (1.75 V..=1.85 V) the far high level is below `c.i` `vih_min` 2.0 V; pulled to `v3v3` (3.2 V..=3.4 V) it passes, although the 1.8 V driver's own `voh_min` (1.35 V) would not.

Refused, `C50801 logic_level`: `rail v1v8 from j1.vin { q1.g, r1.p1, r2.p1 }` and `rail v3v3 from j2.vin { c3.p1 }` (src/board.cup)

Fix: `rail v1v8 from j1.vin { q1.g, r1.p1 }` and `rail v3v3 from j2.vin { r2.p1, c3.p1 }` (src/board.cup)
