Status: current

Rule: E7 (v0.5): with `ref .pad`, `limit.hi + P.hi / theta_jp.lo <= t_j_max.lo` at the part's `part_temp` row; fixture `fx_buck`: `P` 0W..=1.5W in `run`, `theta_jp` 0.05[W/K], `t_j_max` 125degC, so 100degC + 30K = 130degC is refused and 90degC + 30K = 120degC passes. No fluorite system is in the workspace, so the row's absence code is tolerated.

Refused, `C50701 dissipation`: `require part_temp u1: <= 100degC ref .pad source "u1 pad limit, authored";` (src/board.cup)

Fix: `require part_temp u1: <= 90degC ref .pad source "u1 pad limit, authored";` (src/board.cup)
