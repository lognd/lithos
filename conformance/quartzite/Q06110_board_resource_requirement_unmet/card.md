### Q06110 board_resource_requirement_unmet
Status: current

Rule: board resource requirement unmet (quartzite 12.1, 16.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a board resource that `requires(sensor with rails >= 1)` (a heater), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
