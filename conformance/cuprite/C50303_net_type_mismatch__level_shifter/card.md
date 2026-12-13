Status: current

Rule: E3 net type (7.3, decision N14-C80): a series-path FET whose gate is on a rail passes only the low level, so the push-pull output behind it is an `open_drain` driver of the far net, whose high level is the pull `r2` to `v3v3`.

Refused, `C50303 net_type_mismatch`: `net din_hv: push_pull { q1.d, r2.p2, c.i }` (src/board.cup)

Fix: `net din_hv: open_drain { q1.d, r2.p2, c.i }` (src/board.cup)
