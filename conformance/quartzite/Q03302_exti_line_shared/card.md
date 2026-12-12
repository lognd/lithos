### Q03302 exti_line_shared
Status: current

Rule: two pins share one EXTI line (quartzite 5.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs two edge-source GPIO inputs on pins that share an EXTI line, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
