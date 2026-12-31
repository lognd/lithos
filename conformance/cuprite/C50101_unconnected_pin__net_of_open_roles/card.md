Status: current

Rule: Two sides of one wire (7.3, rule a): a net that no port of its module leads out of has a pin. Here both blocks leave the role open inside, so the reset of the board goes nowhere.

Refused, `C50101 unconnected_pin`: `net rst: open_drain { x.pg.sig, y.rst.sig }`, and `nc` in both modules (src/board.cup)

Fix: the board says so too: `unused { x.pg.sig, y.rst.sig }: nc;`. (accept side, src/board.cup)
