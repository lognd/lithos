Status: current

Rule: Lifecycle (7.12): naming `.sole_source` in an authored `release_refuses` refuses a `sole_source` part.

Refused, `C53503 lifecycle_refused`: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA rank by cost` (src/board.cup)

Fix: add `and lifecycle == .active` to the select (src/board.cup)
