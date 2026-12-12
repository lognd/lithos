### Q03501 pin_role_unavailable
Status: current

Rule: pin cannot carry the signal (quartzite 16.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a pin-function binding the part cannot carry, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3); the binding is in the board netlist carry, which the fixture fixes correct. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
