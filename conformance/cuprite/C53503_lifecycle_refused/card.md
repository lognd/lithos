Status: current

Rule: Lifecycle (7.12): at `check --release` a part whose lifecycle state `release_refuses` names is refused, the witness naming the part and its state. The default is `[.obsolete, .unknown]`; an authored list replaces it (this case authors `[.obsolete]`).

Refused, `C53503 lifecycle_refused`: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA` (src/board.cup)

Fix: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA and lifecycle == .active` (src/board.cup)
