Status: current

Rule: Two sides of one wire (7.3, rule d): `from` names every source of the rail. The regulator in `r` feeds `v3` too, and the board's `from` names only the port.

Refused, `C50401 supply_back_fed`: `rail v3 from vin.vin { l1.vdd, r.o.vin }` (src/board.cup)

Fix: `rail v3 from r.o.vin { l1.vdd }`, with the other supply on a rail of its own. (accept side, src/board.cup)
