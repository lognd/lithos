Status: current

Rule: Diode-OR (7.3, decision N14-C65): a `from [..]` list without `arbitrated_by` names only diode cathodes whose anodes are on rails; any other entry is refused (note `or_entry_not_diode`).

Refused, `C50401 supply_back_fed`: `rail v5 from [u2.out, d1.k] { u1.vdd }` (src/board.cup)

Fix: `rail v5r from u2.out { d2.a }` (src/board.cup); `testpoint tp_5r: Probe { net: v5r, class: .pogo, side: .bottom }` (src/board.cup); `rail v5 from [d2.k, d1.k] { u1.vdd }` (src/board.cup)
