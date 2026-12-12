### Q03516 elec_i2c_speed_above_part_max
Status: current

Rule: I2C speed above a part's max (quartzite 16.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs an I2C bus with a part on it, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
