Status: current

Rule: Two sides of one wire (7.3, rule c): `inherited` says that the net outside says the type. A net of the board has nothing outside.

Refused, `C53138 net_type_missing`: `net s: inherited { u1.o, a.din.sig }` in the board (src/board.cup)

Fix: `net s: push_pull { u1.o, a.din.sig }`. (accept side, src/board.cup)
