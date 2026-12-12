### Q03519 elec_analog_net_digital_buffer_on
Status: current

Rule: digital input buffer left on for an analog net (quartzite 16.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs an analog net read through a pin whose input buffer the program controls, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
