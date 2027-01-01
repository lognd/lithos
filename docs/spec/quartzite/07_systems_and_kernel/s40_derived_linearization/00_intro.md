# 40. Derived linearization (tier v0.5; extensions in v1)

Status: current

A plant is declared **once**, as `dx/dt = f(x, u)` in a `pure fn` with a unit on every row and parameter. The matrices `A, B, C, D`, the operating-box residual and the equilibrium check are **derived** by the engineering kernel (regolith, section 36), the residual and the equilibrium being **re-checked by the compiler** (the derivative rests on X1, 40.9), so the failure "I copied the dynamics wrong" (a dropped factor, a row in the wrong place, a hand `residual:` smaller than the truth) has no spelling in a program under `..std.policy`. 34.5's hand `ss(..., residual: 0.05[rad/s^2])` is unsound for the model it approximates (the proved residual over +/-15 deg is 0.0876815 rad/s^2, published as 0.08769); this section is the rule that notices (40.6). It adds three small grammar items and a std library; it adds no reserved word and no new numbered rule (rules 6 and 7 cover it: the profile or the model knows the number, and the waiver is counted).

Pages in this section:

- [40.0 Tier, gate, what is language](01_40_0_tier_gate_what_is_language.md)
- [40.1 Grammar: three items](02_40_1_grammar_three_items.md)
- [40.3 Residual and equilibrium](04_40_3_residual_and_equilibrium.md)
- [40.4 Cross-checks](05_40_4_cross_checks.md)
- [40.5 What no certificate catches, and the named catch](06_40_5_what_no_certificate_catches_and_the_named_c.md)
- [40.6 Hand-written plants under policy (M8)](07_40_6_hand_written_plants_under_policy_m8.md)
- [40.7 Discretization of a derived plant](08_40_7_discretization_of_a_derived_plant.md)
- [40.8 The angle and torque convention (units of a model)](09_40_8_the_angle_and_torque_convention_units_of_a.md)
- [40.9 The kernel dependency, guarantees, report, diagnostics](10_40_9_the_kernel_dependency_guarantees_report_dia.md)
- [40.10 Interactions](11_40_10_interactions.md)
