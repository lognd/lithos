Status: current

Rule: Diode-OR (7.3, decision N14-C177): a `from [..]` list without `arbitrated_by` names only diode cathodes whose anodes are on rails; a list of port roles is refused (note `or_entry_not_diode`), because two supplies tied with no diode backfeed one another.

Refused, `C50401 supply_back_fed`: `rail v5 from [j1.vin, j2.vin] { u1.vdd }` (src/board.cup)

Fix: `part d1: fx_diode_cc;` (src/board.cup); `rail va from j1.vin { d1.a1 }` (src/board.cup); `rail vb from j2.vin { d1.a2 }` (src/board.cup); `rail v5 from [d1.k] { u1.vdd }` (src/board.cup)
