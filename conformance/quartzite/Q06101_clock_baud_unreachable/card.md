### Q06101 clock_baud_unreachable
Status: current

Rule: baud rate unreachable within tolerance (quartzite 12.x, 16). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a USART, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
