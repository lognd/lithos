Status: current

Rule: Lifecycle (7.12): a part whose pinned supplier row is `at_risk(ltb: <date>)` is reported in `build_report` (level `report` only; `C53501 at_risk` never refuses by itself, and the default `release_refuses` is `[.obsolete, .unknown]`. A policy that names `.at_risk` refuses it as `C53503 lifecycle_refused`).

Reported, `C53501 at_risk` (report level; expectation kept as the case's one diagnostic): `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA` (src/board.cup)

Fix: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA and lifecycle == .active` (src/board.cup)
