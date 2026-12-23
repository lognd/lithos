Status: current

Rule: E10 (7.5, decision N14-L921): two targets of one SPI bus that share a select net and have no common `spi.mode` are refused. The controller states no mode and is not counted. `fx_spi_m0` is mode 0, `fx_spi_m3` mode 3.

Refused, `C51003 bus_mode_mismatch`: `part u5: fx_spi_m3;` (src/board.cup), both targets on the one select net `cs`.

Fix: `part u5: fx_spi_m0;` (src/board.cup), or give `u5` its own select net (case `__distinct_cs`).
