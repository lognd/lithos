Status: current

Rule: E10 (7.5, decision N14-L921): `spi.mode` may be a list. Targets on one select net that share a mode in their lists are proved: `fx_spi_ml` states `mode: [0, 3]`, `fx_spi_m0` states 0, the common mode is 0.

Refused, `C51003 bus_mode_mismatch`: `part u5: fx_spi_m3;` (src/board.cup).

Fix: `part u5: fx_spi_ml;` (src/board.cup).
