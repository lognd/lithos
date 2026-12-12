Status: current

Rule: E10: the logic levels of every device on one bus are compatible; fixture `fx_spi_m0_18` drives `sdo` at 1.8 V levels (`voh_min` 1.35V) into the controller's `vih_min` 2.0V. The same pin pair is an E8 refusal on net `miso`, listed in `also_allow`.

Refused, `C51004 bus_level_mismatch`: `part u5: fx_spi_m0_18;` (src/board.cup)

Fix: `part u5: fx_spi_m0;` (src/board.cup)
