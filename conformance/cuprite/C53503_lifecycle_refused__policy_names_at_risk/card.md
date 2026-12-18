Status: current

Rule: Lifecycle (7.12): an authored `release_refuses` replaces the default (it is not a union); naming `.at_risk` refuses an `at_risk` part as `C53503 lifecycle_refused`.

Refused, `C53503 lifecycle_refused`: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA rank by cost` (src/board.cup)

Fix: add `and lifecycle == .active` to the select (src/board.cup)
