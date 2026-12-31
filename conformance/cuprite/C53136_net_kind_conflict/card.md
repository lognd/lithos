Status: current

Rule: Two sides of one wire (7.3, rule c): the two sides write the same kind, or the inner one writes `inherited`. The board calls the net `open_drain`, and in `drive` a push-pull output drives it.

Refused, `C53136 net_kind_conflict`: `net s: open_drain { d.y.sig, c1.i }` (src/board.cup)

Fix: the board writes the kind that the driver gives: `push_pull`. (accept side, src/board.cup)
