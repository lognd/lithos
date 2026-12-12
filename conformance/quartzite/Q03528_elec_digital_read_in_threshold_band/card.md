### Q03528 elec_digital_read_in_threshold_band
Status: current

Rule: digital read of a net whose interval reaches the Vil..Vih band with no .inside handling (quartzite 16.3, 31). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a digital input on a net whose voltage interval reaches the Vil..Vih band, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
