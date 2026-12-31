Status: current

Rule: Two sides of one wire (7.3, rule e): `as`, `pull(..)` and `active_low` say something of a pin. A role of an instance, or of a port of the module, is no pin.

Refused, `C53141 suffix_on_port_role`: `net s: push_pull { d.y.sig active_low, c1.i }` (src/board.cup)

Fix: the word stands at the pin in the module. (accept side, src/board.cup)
