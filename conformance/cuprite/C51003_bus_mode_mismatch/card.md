Status: current

Rule: E10: every device on one SPI bus uses one mode (CPOL, CPHA); fixture `fx_spi_m0` is mode 0, `fx_spi_m3` mode 3.

Refused, `C51003 bus_mode_mismatch`: `part u5: fx_spi_m3;` (src/board.cup)

Fix: `part u5: fx_spi_m0;` (src/board.cup)
