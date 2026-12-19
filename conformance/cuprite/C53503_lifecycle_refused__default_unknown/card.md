Status: current

Rule: Lifecycle (7.12): with no authored `release_refuses` the default `[.obsolete, .unknown]` refuses a part with no lifecycle evidence (`unknown`).

Refused, `C53503 lifecycle_refused`: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA rank by cost` (src/board.cup)

Fix: add `and lifecycle == .active` to the select (src/board.cup)
