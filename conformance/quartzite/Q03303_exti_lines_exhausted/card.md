### Q03303 exti_lines_exhausted
Status: current

Rule: EXTI lines exhausted (quartzite 5.2, 22.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs more edge-source pins than the part has EXTI lines, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
