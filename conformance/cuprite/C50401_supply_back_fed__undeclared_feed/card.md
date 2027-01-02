Status: current

Rule: E4 source count (7.5, decision N14-C64): a member diode cathode whose anode is on another rail is a source; a rail whose fed sources differ from its `from` list is refused.

Refused, `C50401 supply_back_fed`: `rail v5 from d1.k { d2.k, u1.vdd }` (src/board.cup)

Fix: `rail v5 from [d1.k, d2.k] { u1.vdd }` (src/board.cup)
