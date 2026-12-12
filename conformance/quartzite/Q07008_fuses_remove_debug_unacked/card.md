### Q07008 fuses_remove_debug_unacked
Status: current

Rule: the board binds its reset pin as a GPIO, leaving only high-voltage programming, without acknowledgement (quartzite 16.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a reset pin bound as a GPIO, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
