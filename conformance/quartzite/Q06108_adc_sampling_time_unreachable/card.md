### Q06108 adc_sampling_time_unreachable
Status: current

Rule: no legal ADC sampling time for the source impedance (quartzite 12.1, 16.4). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs an ADC input whose source impedance exceeds the longest sampling time, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3); the v_bus divider is about 9.1 kohm. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
