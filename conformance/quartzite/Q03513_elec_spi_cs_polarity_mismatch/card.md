### Q03513 elec_spi_cs_polarity_mismatch
Status: current

Rule: SPI CS polarity disagrees with the pin's polarity (quartzite 16.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs an SPI bus to a slave part (the drv8323rs SPI nets are "not in this excerpt"), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
