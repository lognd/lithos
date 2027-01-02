Status: current

Rule: E4 source count (7.5, decision N14-C166): a member that is a port source role or a `power_out` pin is a source of its rail, so a bench supply tied to a regulator's output makes two sources where `from` names one.

Refused, `C50401 supply_back_fed`: `rail v3v3 from u1.out { j2.vin, ld.vdd }` (src/board.cup)

Fix: `rail v3v3 from u1.out { ld.vdd }` (src/board.cup)
