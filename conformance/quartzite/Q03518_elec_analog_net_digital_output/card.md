### Q03518 elec_analog_net_digital_output
Status: current

Rule: analog net also used as a digital output (quartzite 16.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a GPIO-capable pin on an analog net that the program may drive, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3); esc_a analog nets are bound `as adcN.inM`, so a digital use is a different binding. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
