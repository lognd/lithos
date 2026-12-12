Status: current

Rule: Lifecycle (7.12): a part whose pinned supplier row is `at_risk(ltb: <date>)` is reported in `build_report` (level `report`; `error` when `release_refuses` names `.at_risk`).

Refused, `C53501 at_risk`: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA` (src/board.cup)

Fix: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA and lifecycle == .active` (src/board.cup)
