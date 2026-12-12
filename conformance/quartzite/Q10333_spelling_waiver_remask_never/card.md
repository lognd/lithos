### Q10333 spelling_waiver_remask_never
Status: current

Rule: remask never(because:) instead of remask off assumed(because:) (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): needs a level-source condition member with a `remask` clause (a pmic-like part, 22.3), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
