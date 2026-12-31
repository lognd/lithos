Status: current

Rule: Two sides of one wire (7.3, rule c): `d` is `inherited`, and the board leaves its port open, so no side says its type. Two inputs hang on that net.

Refused, `C53138 net_type_missing`: `unused { a.din.sig }: nc;` over `net d: inherited { din.sig, c.i, e.i }` (src/board.cup)

Fix: the board drives the port. (accept side, src/board.cup)
