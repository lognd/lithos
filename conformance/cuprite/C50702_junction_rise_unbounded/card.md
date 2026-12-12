Status: current

Rule: E7 (v0.5), second code: a part with a junction limit carries a facet `theta_jp`, a `ref .junction` row, or the waiver `theta_jp_unwaived`; fixture `fx_ldo_nojp` states `t_j_max` and no `theta_jp`, `fx_ldo_jp` adds `theta_jp`.

Refused, `C50702 junction_rise_unbounded`: `part u1: fx_ldo_nojp;` (src/board.cup)

Fix: `part u1: fx_ldo_jp;` (src/board.cup)
