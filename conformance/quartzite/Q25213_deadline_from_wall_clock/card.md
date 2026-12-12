### Q25213 deadline_from_wall_clock
Status: current

Rule: deadline computed from Wall (quartzite 13). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): needs a `Wall` clock source (an RTC), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
