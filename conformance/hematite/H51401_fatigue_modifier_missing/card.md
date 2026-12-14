# H51401 fatigue_modifier_missing (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H51401 fatigue_modifier_missing (hematite)`.

Rule: A fatigue check names every modifier with its source, the notch factor included. Accept derivation: net stress `2500 / ((24.9 - 10.015) * 6.3) = 26.66MPa`, times `k_f.hi` 3.1 is `S = 82.64MPa`; `R = 0.1` gives `S_a = 37.19MPa`, `S_m = 45.45MPa`, Goodman `S_ar = 44.10MPa`; `sf_eff = 400 * 0.80 * 0.95 * 0.81 = 246.2MPa`; `N = 0.5 * pow(44.10 / 246.2, 1 / b)` is `3.08e6` at `b = -0.110`; `D = 1e4 / 3.08e6 = 0.0033 <= 0.5`. (At the former 10kN the same check is refuted, `D` above `3e4`: the case this card existed to hide.)
