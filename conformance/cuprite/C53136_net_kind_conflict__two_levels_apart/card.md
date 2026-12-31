Status: current

Rule: Two sides of one wire (7.3, rule c): `holder` writes `inherited` and hands the wire on, so the side that `drive` writes meets the side of the board.

Refused, `C53136 net_kind_conflict`: `net s: open_drain { h.z.sig, c1.i }` over `holder` over `drive` (src/board.cup)

Fix: the board writes `push_pull`. (accept side, src/board.cup)
