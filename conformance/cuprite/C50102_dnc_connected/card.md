Status: current

Rule: E1: a `dnc` (do not connect) pin floats; connecting it to a net is refused.

Refused, `C50102 dnc_connected`: `net n: push_pull { u.o, c.i, u.dnc1 }` (src/board.cup)

Fix: `net n: push_pull { u.o, c.i }` (src/board.cup)
