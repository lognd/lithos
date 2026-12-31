Status: current

Rule: Two sides of one wire (7.3, rule e): `safe` and `edge` ask something of the net, any side may write them, and sides that write one write it alike. The FET in `lowside` is off at a low gate; the board says high.

Refused, `C53140 net_clauses_differ`: `safe(off: high)` outside and `safe(off: low)` inside (src/board.cup)

Fix: both say `low`; one of them would do. (accept side, src/board.cup)
