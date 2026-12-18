Status: current

Rule: Lifecycle (7.12): an authored `release_refuses: []` replaces the default, so an `unknown` part is accepted at release (still counted in the lifecycle line).

Refused, `C53503 lifecycle_refused`: `part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA rank by cost` (src/board.cup)

Fix: author `policy { ..std.policy, cuprite.release_refuses: [] }` (src/board.cup)
