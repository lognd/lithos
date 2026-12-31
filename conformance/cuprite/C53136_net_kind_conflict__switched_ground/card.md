Status: current

Rule: Two sides of one wire (7.3, rule c): a module does not make a net a ground that the board does not. Here a FET switches the low side of `lamp`, so its `g` is no reference while the FET is off.

Refused, `C53136 net_kind_conflict`: `net sw: analog { q1.d, l.sup.gnd }` with `ref g: ground { sup.gnd, u.gnd }` inside (src/board.cup)

Fix: a module that may be switched on its low side writes `net g: inherited { sup.gnd, u.gnd }`. (accept side, src/board.cup)
